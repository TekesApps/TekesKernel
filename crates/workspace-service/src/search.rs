//! Progressive `openat`-based workspace file search with noise directory and `.gitignore` pruning.
use std::fs::File;
use std::io::Read;
use std::os::fd::OwnedFd;
use std::path::Path;

use rustix::fs::{Dir, FileType, Mode, OFlags, open, openat};
use serde_json::{Value, json};

use crate::{Failure, fail};

const IGNORED_DIRS: &[&str] = &[".git", "target", "node_modules"];
const MAX_VISITED: usize = 50_000;
const MAX_GITIGNORE_BYTES: u64 = 1024 * 1024;
const MAX_DEPTH: usize = 256;

#[derive(Debug, Clone)]
struct IgnoreRule {
    negated: bool,
    dir_only: bool,
    anchored: bool,
    segments: Vec<String>,
}

struct IgnoreScope {
    base_dir: String,
    rules: Vec<IgnoreRule>,
}

struct DirFrame {
    fd: OwnedFd,
    subdirs: Vec<(String, String)>,
    ignore_depth: usize,
}

pub fn search_files(
    root: &Path,
    workspace_id: &str,
    needle: &str,
    limit: usize,
) -> Result<Value, Failure> {
    let root_fd = open(
        root,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map_err(std::io::Error::from)?;

    let mut ignore_stack: Vec<IgnoreScope> = Vec::new();
    let mut frames: Vec<DirFrame> = Vec::new();
    let mut entries = Vec::new();
    let mut visited = 0usize;
    let mut truncated = false;

    push_frame(
        root_fd,
        String::new(),
        needle,
        limit,
        &mut ignore_stack,
        &mut frames,
        &mut entries,
        &mut visited,
        &mut truncated,
    )?;

    while !truncated && let Some(top) = frames.last_mut() {
        if let Some((name, rel_path)) = top.subdirs.pop() {
            let child_fd = openat(
                &top.fd,
                name.as_str(),
                OFlags::RDONLY
                    | OFlags::DIRECTORY
                    | OFlags::NOFOLLOW
                    | OFlags::CLOEXEC
                    | OFlags::NONBLOCK,
                Mode::empty(),
            )
            .map_err(std::io::Error::from)?;
            push_frame(
                child_fd,
                rel_path,
                needle,
                limit,
                &mut ignore_stack,
                &mut frames,
                &mut entries,
                &mut visited,
                &mut truncated,
            )?;
        } else {
            let frame = frames.pop().unwrap();
            ignore_stack.truncate(frame.ignore_depth);
        }
    }

    entries.sort_by(|a, b| a["path"].as_str().cmp(&b["path"].as_str()));
    Ok(json!({
        "workspaceId": workspace_id,
        "path": "",
        "entries": entries,
        "truncated": truncated
    }))
}

#[allow(clippy::too_many_arguments)]
fn push_frame(
    fd: OwnedFd,
    rel_dir: String,
    needle: &str,
    limit: usize,
    ignore_stack: &mut Vec<IgnoreScope>,
    frames: &mut Vec<DirFrame>,
    entries: &mut Vec<Value>,
    visited: &mut usize,
    truncated: &mut bool,
) -> Result<(), Failure> {
    let ignore_depth = ignore_stack.len();
    let rules = load_gitignore(&fd)?;
    if !rules.is_empty() {
        ignore_stack.push(IgnoreScope {
            base_dir: rel_dir.clone(),
            rules,
        });
    }

    let dir_entries = Dir::read_from(&fd).map_err(std::io::Error::from)?;
    let mut subdirs = Vec::new();
    let mut entry_count = 0usize;

    for child in dir_entries {
        let child = child.map_err(std::io::Error::from)?;
        let name = child
            .file_name()
            .to_str()
            .map_err(|_| fail("invalid-output", "Filename is not UTF-8"))?;
        if name == "." || name == ".." {
            continue;
        }
        entry_count += 1;
        if entry_count >= 100_000 {
            return Err(fail("discovery-limit", "Directory entry limit exceeded"));
        }

        let file_type = child.file_type();
        let is_dir = file_type == FileType::Directory;
        if is_dir && IGNORED_DIRS.contains(&name) {
            continue;
        }

        let rel_path = if rel_dir.is_empty() {
            name.to_owned()
        } else {
            format!("{rel_dir}/{name}")
        };

        if is_ignored(ignore_stack, &rel_path, name, is_dir) {
            continue;
        }

        *visited += 1;
        if *visited > MAX_VISITED || entries.len() >= limit {
            *truncated = true;
            break;
        }

        let kind = match file_type {
            FileType::Directory => "directory",
            FileType::RegularFile => "file",
            FileType::Symlink => "symlink",
            _ => "other",
        };
        if rel_path.to_lowercase().contains(needle) {
            entries.push(json!({
                "name": name,
                "path": rel_path,
                "kind": kind,
                "hidden": rel_path.split('/').any(|segment| segment.starts_with('.'))
            }));
        }
        if is_dir && frames.len() + 1 < MAX_DEPTH {
            subdirs.push((name.to_owned(), rel_path));
        }
    }

    subdirs.sort_by(|a, b| b.0.cmp(&a.0));
    frames.push(DirFrame {
        fd,
        subdirs,
        ignore_depth,
    });
    Ok(())
}

fn load_gitignore(dir_fd: &OwnedFd) -> Result<Vec<IgnoreRule>, Failure> {
    let fd = match openat(
        dir_fd,
        ".gitignore",
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK,
        Mode::empty(),
    ) {
        Ok(fd) => fd,
        Err(
            rustix::io::Errno::NOENT
            | rustix::io::Errno::LOOP
            | rustix::io::Errno::NOTDIR
            | rustix::io::Errno::ISDIR
            | rustix::io::Errno::ACCESS,
        ) => {
            return Ok(Vec::new());
        }
        Err(err) => return Err(std::io::Error::from(err).into()),
    };
    let file = File::from(fd);
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Ok(Vec::new());
    }
    let mut bytes = Vec::new();
    (&file)
        .take(MAX_GITIGNORE_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_GITIGNORE_BYTES {
        bytes.truncate(MAX_GITIGNORE_BYTES as usize);
    }
    let content = String::from_utf8_lossy(&bytes);
    Ok(parse_gitignore(&content))
}

fn parse_gitignore(content: &str) -> Vec<IgnoreRule> {
    content.lines().filter_map(parse_ignore_line).collect()
}

fn parse_ignore_line(raw: &str) -> Option<IgnoreRule> {
    let line = raw.strip_suffix('\r').unwrap_or(raw);
    let trimmed_end = trim_unescaped_trailing_spaces(line);
    if trimmed_end.is_empty() {
        return None;
    }
    if trimmed_end.starts_with('#') {
        return None;
    }

    let (negated, mut rest) = if let Some(after) = trimmed_end.strip_prefix('!') {
        (true, after)
    } else {
        (false, trimmed_end)
    };
    if rest.is_empty() {
        return None;
    }

    let mut dir_only = false;
    while let Some(stripped) = strip_unescaped_trailing_slash(rest) {
        dir_only = true;
        rest = stripped;
    }
    if rest.is_empty() {
        return None;
    }

    let mut anchored = false;
    if let Some(after) = rest.strip_prefix('/') {
        anchored = true;
        rest = after;
    }
    if rest.is_empty() {
        return None;
    }

    let segments = split_unescaped_slashes(rest);
    if segments.len() > 1 {
        anchored = true;
    }
    if segments.is_empty() || segments.iter().all(|s| s.is_empty()) {
        return None;
    }

    Some(IgnoreRule {
        negated,
        dir_only,
        anchored,
        segments,
    })
}

fn trim_unescaped_trailing_spaces(s: &str) -> &str {
    let bytes = s.as_bytes();
    let mut end = bytes.len();
    while end > 0 && bytes[end - 1] == b' ' {
        let mut backslashes = 0usize;
        let mut idx = end - 1;
        while idx > 0 && bytes[idx - 1] == b'\\' {
            backslashes += 1;
            idx -= 1;
        }
        if backslashes % 2 == 1 {
            break;
        }
        end -= 1;
    }
    &s[..end]
}

fn strip_unescaped_trailing_slash(s: &str) -> Option<&str> {
    if !s.ends_with('/') {
        return None;
    }
    let bytes = s.as_bytes();
    let mut backslashes = 0usize;
    let mut idx = bytes.len() - 1;
    while idx > 0 && bytes[idx - 1] == b'\\' {
        backslashes += 1;
        idx -= 1;
    }
    if backslashes % 2 == 1 {
        None
    } else {
        Some(&s[..bytes.len() - 1])
    }
}

fn split_unescaped_slashes(s: &str) -> Vec<String> {
    let mut segments = Vec::new();
    let mut current = String::new();
    let mut chars = s.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            current.push(ch);
            if let Some(next) = chars.next() {
                current.push(next);
            }
        } else if ch == '/' {
            segments.push(std::mem::take(&mut current));
        } else {
            current.push(ch);
        }
    }
    segments.push(current);
    segments
}

fn is_ignored(ignore_stack: &[IgnoreScope], rel_path: &str, name: &str, is_dir: bool) -> bool {
    let mut ignored = false;
    for scope in ignore_stack {
        let rel_to_scope = if scope.base_dir.is_empty() {
            rel_path
        } else {
            rel_path
                .strip_prefix(&scope.base_dir)
                .and_then(|rest| rest.strip_prefix('/'))
                .unwrap_or(rel_path)
        };
        let path_segs: Vec<&str> = rel_to_scope.split('/').collect();
        for rule in &scope.rules {
            if rule.dir_only && !is_dir {
                continue;
            }
            let matched = if rule.anchored {
                let pat_refs: Vec<&str> = rule.segments.iter().map(String::as_str).collect();
                match_segments(&pat_refs, &path_segs)
            } else {
                glob_match(&rule.segments[0], name)
            };
            if matched {
                ignored = !rule.negated;
            }
        }
    }
    ignored
}

fn match_segments(patterns: &[&str], path: &[&str]) -> bool {
    match (patterns.first(), path.first()) {
        (None, None) => true,
        (Some(&"**"), _) if patterns.len() == 1 => !path.is_empty(),
        (Some(&"**"), _) => {
            match_segments(&patterns[1..], path)
                || (!path.is_empty() && match_segments(patterns, &path[1..]))
        }
        (Some(&pat), Some(&seg)) => {
            glob_match(pat, seg) && match_segments(&patterns[1..], &path[1..])
        }
        _ => false,
    }
}

#[derive(Clone, Debug)]
enum GlobToken {
    Star,
    Any,
    Literal(char),
    Class {
        negated: bool,
        items: Vec<ClassItem>,
    },
}

#[derive(Clone, Debug)]
enum ClassItem {
    Single(char),
    Range(char, char),
}

fn parse_glob(pattern: &str) -> Vec<GlobToken> {
    let chars: Vec<char> = pattern.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0usize;
    while i < chars.len() {
        match chars[i] {
            '*' => {
                if !matches!(tokens.last(), Some(GlobToken::Star)) {
                    tokens.push(GlobToken::Star);
                }
                i += 1;
            }
            '?' => {
                tokens.push(GlobToken::Any);
                i += 1;
            }
            '\\' => {
                if i + 1 < chars.len() {
                    tokens.push(GlobToken::Literal(chars[i + 1]));
                    i += 2;
                } else {
                    tokens.push(GlobToken::Literal('\\'));
                    i += 1;
                }
            }
            '[' => {
                if let Some((token, next_i)) = parse_char_class(&chars, i) {
                    tokens.push(token);
                    i = next_i;
                } else {
                    tokens.push(GlobToken::Literal('['));
                    i += 1;
                }
            }
            c => {
                tokens.push(GlobToken::Literal(c));
                i += 1;
            }
        }
    }
    tokens
}

fn parse_char_class(chars: &[char], start: usize) -> Option<(GlobToken, usize)> {
    let mut i = start + 1;
    if i >= chars.len() {
        return None;
    }
    let negated = if matches!(chars[i], '!' | '^') {
        i += 1;
        true
    } else {
        false
    };
    let mut items = Vec::new();
    let mut first = true;
    while i < chars.len() {
        if chars[i] == ']' && !first {
            return Some((GlobToken::Class { negated, items }, i + 1));
        }
        first = false;
        let ch = if chars[i] == '\\' && i + 1 < chars.len() {
            i += 1;
            let escaped = chars[i];
            i += 1;
            escaped
        } else {
            let c = chars[i];
            i += 1;
            c
        };
        if i + 1 < chars.len() && chars[i] == '-' && chars[i + 1] != ']' {
            i += 1;
            let end = if chars[i] == '\\' && i + 1 < chars.len() {
                i += 1;
                let escaped = chars[i];
                i += 1;
                escaped
            } else {
                let c = chars[i];
                i += 1;
                c
            };
            items.push(ClassItem::Range(ch, end));
        } else {
            items.push(ClassItem::Single(ch));
        }
    }
    None
}

fn class_matches(negated: bool, items: &[ClassItem], ch: char) -> bool {
    let matched = items.iter().any(|item| match item {
        ClassItem::Single(c) => *c == ch,
        ClassItem::Range(start, end) => *start <= ch && ch <= *end,
    });
    if negated { !matched } else { matched }
}

fn glob_match(pattern: &str, text: &str) -> bool {
    let tokens = parse_glob(pattern);
    let chars: Vec<char> = text.chars().collect();
    let mut prev = vec![false; chars.len() + 1];
    prev[0] = true;

    for token in &tokens {
        let mut curr = vec![false; chars.len() + 1];
        match token {
            GlobToken::Star => {
                let mut seen_true = false;
                for (j, &p) in prev.iter().enumerate() {
                    if p {
                        seen_true = true;
                    }
                    curr[j] = seen_true;
                }
            }
            GlobToken::Any => {
                for j in 0..chars.len() {
                    if prev[j] {
                        curr[j + 1] = true;
                    }
                }
            }
            GlobToken::Literal(expected) => {
                for (j, &ch) in chars.iter().enumerate() {
                    if prev[j] && ch == *expected {
                        curr[j + 1] = true;
                    }
                }
            }
            GlobToken::Class { negated, items } => {
                for (j, &ch) in chars.iter().enumerate() {
                    if prev[j] && class_matches(*negated, items, ch) {
                        curr[j + 1] = true;
                    }
                }
            }
        }
        prev = curr;
    }

    prev[chars.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gitignore_patterns_handle_negation_anchors_globs_and_dirs() {
        let rules = parse_gitignore(
            "\
# comment
*.log
!important.log
build/
/root-only.txt
docs/**/draft/*.md
",
        );
        let stack = vec![IgnoreScope {
            base_dir: String::new(),
            rules,
        }];
        assert!(is_ignored(&stack, "debug.log", "debug.log", false));
        assert!(is_ignored(&stack, "sub/debug.log", "debug.log", false));
        assert!(!is_ignored(&stack, "important.log", "important.log", false));
        assert!(is_ignored(&stack, "build", "build", true));
        assert!(!is_ignored(&stack, "build", "build", false));
        assert!(is_ignored(&stack, "root-only.txt", "root-only.txt", false));
        assert!(!is_ignored(
            &stack,
            "sub/root-only.txt",
            "root-only.txt",
            false
        ));
        assert!(is_ignored(&stack, "docs/draft/note.md", "note.md", false));
        assert!(is_ignored(
            &stack,
            "docs/a/b/draft/note.md",
            "note.md",
            false
        ));
        assert!(!is_ignored(
            &stack,
            "docs/a/b/final/note.md",
            "note.md",
            false
        ));
    }

    #[test]
    fn glob_handles_character_classes_and_escapes() {
        assert!(glob_match("file-[0-9]?.txt", "file-4a.txt"));
        assert!(!glob_match("file-[0-9]?.txt", "file-aa.txt"));
        assert!(glob_match("file-[!0-9].txt", "file-a.txt"));
        assert!(glob_match(r"\#temp", "#temp"));
    }
}
