# workspace-service::search

[Package atlas](index.md) · [Source](../../src/search.rs)

## Declarations

Visibility is the declaration spelling; trait members and reexports require their enclosing interface. `cfg` is not evaluated.

| Symbol | Kind | Visibility | Test / cfg |
|---|---|---|---|
| [workspace-service::search::IGNORED_DIRS](../../src/search.rs#L12) | const_item | `private` |  |
| [workspace-service::search::MAX_VISITED](../../src/search.rs#L13) | const_item | `private` |  |
| [workspace-service::search::MAX_GITIGNORE_BYTES](../../src/search.rs#L14) | const_item | `private` |  |
| [workspace-service::search::MAX_DEPTH](../../src/search.rs#L15) | const_item | `private` |  |
| [workspace-service::search::IgnoreRule](../../src/search.rs#L18) | struct_item | `private` |  |
| [workspace-service::search::IgnoreScope](../../src/search.rs#L25) | struct_item | `private` |  |
| [workspace-service::search::DirFrame](../../src/search.rs#L30) | struct_item | `private` |  |
| [workspace-service::search::search_files](../../src/search.rs#L36) | function_item | `pub` |  |
| [workspace-service::search::push_frame](../../src/search.rs#L107) | function_item | `private` |  |
| [workspace-service::search::load_gitignore](../../src/search.rs#L195) | function_item | `private` |  |
| [workspace-service::search::parse_gitignore](../../src/search.rs#L230) | function_item | `private` |  |
| [workspace-service::search::parse_ignore_line](../../src/search.rs#L234) | function_item | `private` |  |
| [workspace-service::search::trim_unescaped_trailing_spaces](../../src/search.rs#L287) | function_item | `private` |  |
| [workspace-service::search::strip_unescaped_trailing_slash](../../src/search.rs#L305) | function_item | `private` |  |
| [workspace-service::search::split_unescaped_slashes](../../src/search.rs#L323) | function_item | `private` |  |
| [workspace-service::search::is_ignored](../../src/search.rs#L343) | function_item | `private` |  |
| [workspace-service::search::match_segments](../../src/search.rs#L373) | function_item | `private` |  |
| [workspace-service::search::GlobToken](../../src/search.rs#L389) | enum_item | `private` |  |
| [workspace-service::search::ClassItem](../../src/search.rs#L400) | enum_item | `private` |  |
| [workspace-service::search::parse_glob](../../src/search.rs#L405) | function_item | `private` |  |
| [workspace-service::search::parse_char_class](../../src/search.rs#L448) | function_item | `private` |  |
| [workspace-service::search::class_matches](../../src/search.rs#L496) | function_item | `private` |  |
| [workspace-service::search::glob_match](../../src/search.rs#L504) | function_item | `private` |  |
| [workspace-service::search::tests::gitignore_patterns_handle_negation_anchors_globs_and_dirs](../../src/search.rs#L555) | function_item | `private` | test; #[cfg(test)] |
| [workspace-service::search::tests::glob_handles_character_classes_and_escapes](../../src/search.rs#L598) | function_item | `private` | test; #[cfg(test)] |

## Imports / reexports

| Local name | Source path | Visibility |
|---|---|---|
| `File` | `std::fs::File` | `private` |
| `Read` | `std::io::Read` | `private` |
| `OwnedFd` | `std::os::fd::OwnedFd` | `private` |
| `Path` | `std::path::Path` | `private` |
| `Dir` | `rustix::fs::Dir` | `private` |
| `FileType` | `rustix::fs::FileType` | `private` |
| `Mode` | `rustix::fs::Mode` | `private` |
| `OFlags` | `rustix::fs::OFlags` | `private` |
| `open` | `rustix::fs::open` | `private` |
| `openat` | `rustix::fs::openat` | `private` |
| `Value` | `serde_json::Value` | `private` |
| `json` | `serde_json::json` | `private` |
| `Failure` | `crate::Failure` | `private` |
| `fail` | `crate::fail` | `private` |
| `*` | `super::*` | `private` |

## Module declarations

| Module | Visibility | Attributes |
|---|---|---|
| `workspace-service::search::tests` | `private` | #[cfg(test)] |

## Function call graphs

Edges below are syntactically resolved calls only, including private functions. Graphs partition callers into groups of 20; they are not execution order. All unresolved sites are listed below and in the JSON inventory.

<details><summary>Functions 1–14: 15 direct edges</summary>

```mermaid
flowchart TD
  n0["workspace-service::fail"]
  n1["workspace-service::search::push_frame"]
  n2["workspace-service::search::load_gitignore"]
  n3["workspace-service::search::parse_gitignore"]
  n4["workspace-service::search::parse_ignore_line"]
  n5["workspace-service::search::trim_unescaped_trailing_spaces"]
  n6["workspace-service::search::strip_unescaped_trailing_slash"]
  n7["workspace-service::search::split_unescaped_slashes"]
  n8["workspace-service::search::is_ignored"]
  n9["workspace-service::search::search_files"]
  n10["workspace-service::search::match_segments"]
  n11["workspace-service::search::parse_glob"]
  n12["workspace-service::search::parse_char_class"]
  n13["workspace-service::search::class_matches"]
  n14["workspace-service::search::glob_match"]
  n1 --> n0
  n1 --> n2
  n1 --> n8
  n2 --> n3
  n4 --> n5
  n4 --> n6
  n4 --> n7
  n8 --> n10
  n8 --> n14
  n9 --> n1
  n10 --> n10
  n10 --> n14
  n11 --> n12
  n14 --> n11
  n14 --> n13
```

</details>

## Call sites

Includes test functions (marked in declarations). Receiver-type-required sites need type analysis/manual tracing. Calls in closures are attributed to their enclosing function; their occurrence here does not mean the closure executes immediately.

| Caller | Callee expression | Source lines | Target / classification |
|---|---|---|---|
| `search_files` | `open(         root,         OFlags::RDONLY &#124; OFlags::DIRECTORY &#124; OFlags::NOFOLLOW &#124; OFlags::CLOEXEC,         Mode::empty(),     )     .map_err` | [42](../../src/search.rs#L42) | receiver-type-required |
| `search_files` | `open` | [42](../../src/search.rs#L42) | external-constructor-callback-or-unresolved |
| `search_files` | `Mode::empty` | [45](../../src/search.rs#L45), [77](../../src/search.rs#L77) | external-constructor-callback-or-unresolved |
| `search_files` | `Vec::new` | [49](../../src/search.rs#L49), [50](../../src/search.rs#L50), [51](../../src/search.rs#L51) | external-constructor-callback-or-unresolved |
| `search_files` | `push_frame` | [55](../../src/search.rs#L55), [80](../../src/search.rs#L80) | [workspace-service::search::push_frame](../../src/search.rs#L107) |
| `search_files` | `String::new` | [57](../../src/search.rs#L57) | external-constructor-callback-or-unresolved |
| `search_files` | `frames.last_mut` | [67](../../src/search.rs#L67) | receiver-type-required |
| `search_files` | `top.subdirs.pop` | [68](../../src/search.rs#L68) | receiver-type-required |
| `search_files` | `openat(                 &top.fd,                 name.as_str(),                 OFlags::RDONLY                     &#124; OFlags::DIRECTORY                     &#124; OFlags::NOFOLLOW                     &#124; OFlags::CLOEXEC                     &#124; OFlags::NONBLOCK,                 Mode::empty(),             )             .map_err` | [69](../../src/search.rs#L69) | receiver-type-required |
| `search_files` | `openat` | [69](../../src/search.rs#L69) | external-constructor-callback-or-unresolved |
| `search_files` | `name.as_str` | [71](../../src/search.rs#L71) | receiver-type-required |
| `search_files` | `frames.pop().unwrap` | [92](../../src/search.rs#L92) | receiver-type-required |
| `search_files` | `frames.pop` | [92](../../src/search.rs#L92) | receiver-type-required |
| `search_files` | `ignore_stack.truncate` | [93](../../src/search.rs#L93) | receiver-type-required |
| `search_files` | `entries.sort_by` | [97](../../src/search.rs#L97) | receiver-type-required |
| `search_files` | `a["path"].as_str().cmp` | [97](../../src/search.rs#L97) | receiver-type-required |
| `search_files` | `a["path"].as_str` | [97](../../src/search.rs#L97) | receiver-type-required |
| `search_files` | `b["path"].as_str` | [97](../../src/search.rs#L97) | receiver-type-required |
| `search_files` | `Ok` | [98](../../src/search.rs#L98) | external-constructor-callback-or-unresolved |
| `push_frame` | `ignore_stack.len` | [118](../../src/search.rs#L118) | receiver-type-required |
| `push_frame` | `load_gitignore` | [119](../../src/search.rs#L119) | [workspace-service::search::load_gitignore](../../src/search.rs#L195) |
| `push_frame` | `rules.is_empty` | [120](../../src/search.rs#L120) | receiver-type-required |
| `push_frame` | `ignore_stack.push` | [121](../../src/search.rs#L121) | receiver-type-required |
| `push_frame` | `rel_dir.clone` | [122](../../src/search.rs#L122) | receiver-type-required |
| `push_frame` | `Dir::read_from(&fd).map_err` | [127](../../src/search.rs#L127) | receiver-type-required |
| `push_frame` | `Dir::read_from` | [127](../../src/search.rs#L127) | external-constructor-callback-or-unresolved |
| `push_frame` | `Vec::new` | [128](../../src/search.rs#L128) | external-constructor-callback-or-unresolved |
| `push_frame` | `child.map_err` | [132](../../src/search.rs#L132) | receiver-type-required |
| `push_frame` | `child             .file_name()             .to_str()             .map_err` | [133](../../src/search.rs#L133) | receiver-type-required |
| `push_frame` | `child             .file_name()             .to_str` | [133](../../src/search.rs#L133) | receiver-type-required |
| `push_frame` | `child             .file_name` | [133](../../src/search.rs#L133) | receiver-type-required |
| `push_frame` | `fail` | [136](../../src/search.rs#L136), [142](../../src/search.rs#L142) | [workspace-service::fail](../../src/lib.rs#L24) |
| `push_frame` | `Err` | [142](../../src/search.rs#L142) | external-constructor-callback-or-unresolved |
| `push_frame` | `child.file_type` | [145](../../src/search.rs#L145) | receiver-type-required |
| `push_frame` | `IGNORED_DIRS.contains` | [147](../../src/search.rs#L147) | receiver-type-required |
| `push_frame` | `rel_dir.is_empty` | [151](../../src/search.rs#L151) | receiver-type-required |
| `push_frame` | `name.to_owned` | [152](../../src/search.rs#L152), [182](../../src/search.rs#L182) | receiver-type-required |
| `push_frame` | `is_ignored` | [157](../../src/search.rs#L157) | [workspace-service::search::is_ignored](../../src/search.rs#L343) |
| `push_frame` | `entries.len` | [162](../../src/search.rs#L162) | receiver-type-required |
| `push_frame` | `rel_path.to_lowercase().contains` | [173](../../src/search.rs#L173) | receiver-type-required |
| `push_frame` | `rel_path.to_lowercase` | [173](../../src/search.rs#L173) | receiver-type-required |
| `push_frame` | `entries.push` | [174](../../src/search.rs#L174) | receiver-type-required |
| `push_frame` | `frames.len` | [181](../../src/search.rs#L181) | receiver-type-required |
| `push_frame` | `subdirs.push` | [182](../../src/search.rs#L182) | receiver-type-required |
| `push_frame` | `subdirs.sort_by` | [186](../../src/search.rs#L186) | receiver-type-required |
| `push_frame` | `b.0.cmp` | [186](../../src/search.rs#L186) | receiver-type-required |
| `push_frame` | `frames.push` | [187](../../src/search.rs#L187) | receiver-type-required |
| `push_frame` | `Ok` | [192](../../src/search.rs#L192) | external-constructor-callback-or-unresolved |
| `load_gitignore` | `openat` | [196](../../src/search.rs#L196) | external-constructor-callback-or-unresolved |
| `load_gitignore` | `Mode::empty` | [200](../../src/search.rs#L200) | external-constructor-callback-or-unresolved |
| `load_gitignore` | `Ok` | [210](../../src/search.rs#L210), [217](../../src/search.rs#L217), [227](../../src/search.rs#L227) | external-constructor-callback-or-unresolved |
| `load_gitignore` | `Vec::new` | [210](../../src/search.rs#L210), [217](../../src/search.rs#L217), [219](../../src/search.rs#L219) | external-constructor-callback-or-unresolved |
| `load_gitignore` | `Err` | [212](../../src/search.rs#L212) | external-constructor-callback-or-unresolved |
| `load_gitignore` | `std::io::Error::from(err).into` | [212](../../src/search.rs#L212) | receiver-type-required |
| `load_gitignore` | `std::io::Error::from` | [212](../../src/search.rs#L212) | external-constructor-callback-or-unresolved |
| `load_gitignore` | `File::from` | [214](../../src/search.rs#L214) | external-constructor-callback-or-unresolved |
| `load_gitignore` | `file.metadata` | [215](../../src/search.rs#L215) | receiver-type-required |
| `load_gitignore` | `metadata.is_file` | [216](../../src/search.rs#L216) | receiver-type-required |
| `load_gitignore` | `(&file)         .take(MAX_GITIGNORE_BYTES + 1)         .read_to_end` | [220](../../src/search.rs#L220) | receiver-type-required |
| `load_gitignore` | `(&file)         .take` | [220](../../src/search.rs#L220) | receiver-type-required |
| `load_gitignore` | `bytes.len` | [223](../../src/search.rs#L223) | receiver-type-required |
| `load_gitignore` | `bytes.truncate` | [224](../../src/search.rs#L224) | receiver-type-required |
| `load_gitignore` | `String::from_utf8_lossy` | [226](../../src/search.rs#L226) | external-constructor-callback-or-unresolved |
| `load_gitignore` | `parse_gitignore` | [227](../../src/search.rs#L227) | [workspace-service::search::parse_gitignore](../../src/search.rs#L230) |
| `parse_gitignore` | `content.lines().filter_map(parse_ignore_line).collect` | [231](../../src/search.rs#L231) | receiver-type-required |
| `parse_gitignore` | `content.lines().filter_map` | [231](../../src/search.rs#L231) | receiver-type-required |
| `parse_gitignore` | `content.lines` | [231](../../src/search.rs#L231) | receiver-type-required |
| `parse_ignore_line` | `raw.strip_suffix('\r').unwrap_or` | [235](../../src/search.rs#L235) | receiver-type-required |
| `parse_ignore_line` | `raw.strip_suffix` | [235](../../src/search.rs#L235) | receiver-type-required |
| `parse_ignore_line` | `trim_unescaped_trailing_spaces` | [236](../../src/search.rs#L236) | [workspace-service::search::trim_unescaped_trailing_spaces](../../src/search.rs#L287) |
| `parse_ignore_line` | `trimmed_end.is_empty` | [237](../../src/search.rs#L237) | receiver-type-required |
| `parse_ignore_line` | `trimmed_end.starts_with` | [240](../../src/search.rs#L240) | receiver-type-required |
| `parse_ignore_line` | `trimmed_end.strip_prefix` | [244](../../src/search.rs#L244) | receiver-type-required |
| `parse_ignore_line` | `rest.is_empty` | [249](../../src/search.rs#L249), [258](../../src/search.rs#L258), [267](../../src/search.rs#L267) | receiver-type-required |
| `parse_ignore_line` | `strip_unescaped_trailing_slash` | [254](../../src/search.rs#L254) | [workspace-service::search::strip_unescaped_trailing_slash](../../src/search.rs#L305) |
| `parse_ignore_line` | `rest.strip_prefix` | [263](../../src/search.rs#L263) | receiver-type-required |
| `parse_ignore_line` | `split_unescaped_slashes` | [271](../../src/search.rs#L271) | [workspace-service::search::split_unescaped_slashes](../../src/search.rs#L323) |
| `parse_ignore_line` | `segments.len` | [272](../../src/search.rs#L272) | receiver-type-required |
| `parse_ignore_line` | `segments.is_empty` | [275](../../src/search.rs#L275) | receiver-type-required |
| `parse_ignore_line` | `segments.iter().all` | [275](../../src/search.rs#L275) | receiver-type-required |
| `parse_ignore_line` | `segments.iter` | [275](../../src/search.rs#L275) | receiver-type-required |
| `parse_ignore_line` | `s.is_empty` | [275](../../src/search.rs#L275) | receiver-type-required |
| `parse_ignore_line` | `Some` | [279](../../src/search.rs#L279) | external-constructor-callback-or-unresolved |
| `trim_unescaped_trailing_spaces` | `s.as_bytes` | [288](../../src/search.rs#L288) | receiver-type-required |
| `trim_unescaped_trailing_spaces` | `bytes.len` | [289](../../src/search.rs#L289) | receiver-type-required |
| `strip_unescaped_trailing_slash` | `s.ends_with` | [306](../../src/search.rs#L306) | receiver-type-required |
| `strip_unescaped_trailing_slash` | `s.as_bytes` | [309](../../src/search.rs#L309) | receiver-type-required |
| `strip_unescaped_trailing_slash` | `bytes.len` | [311](../../src/search.rs#L311), [319](../../src/search.rs#L319) | receiver-type-required |
| `strip_unescaped_trailing_slash` | `Some` | [319](../../src/search.rs#L319) | external-constructor-callback-or-unresolved |
| `split_unescaped_slashes` | `Vec::new` | [324](../../src/search.rs#L324) | external-constructor-callback-or-unresolved |
| `split_unescaped_slashes` | `String::new` | [325](../../src/search.rs#L325) | external-constructor-callback-or-unresolved |
| `split_unescaped_slashes` | `s.chars` | [326](../../src/search.rs#L326) | receiver-type-required |
| `split_unescaped_slashes` | `chars.next` | [327](../../src/search.rs#L327), [330](../../src/search.rs#L330) | receiver-type-required |
| `split_unescaped_slashes` | `current.push` | [329](../../src/search.rs#L329), [331](../../src/search.rs#L331), [336](../../src/search.rs#L336) | receiver-type-required |
| `split_unescaped_slashes` | `segments.push` | [334](../../src/search.rs#L334), [339](../../src/search.rs#L339) | receiver-type-required |
| `split_unescaped_slashes` | `std::mem::take` | [334](../../src/search.rs#L334) | external-constructor-callback-or-unresolved |
| `is_ignored` | `scope.base_dir.is_empty` | [346](../../src/search.rs#L346) | receiver-type-required |
| `is_ignored` | `rel_path                 .strip_prefix(&scope.base_dir)                 .and_then(&#124;rest&#124; rest.strip_prefix('/'))                 .unwrap_or` | [349](../../src/search.rs#L349) | receiver-type-required |
| `is_ignored` | `rel_path                 .strip_prefix(&scope.base_dir)                 .and_then` | [349](../../src/search.rs#L349) | receiver-type-required |
| `is_ignored` | `rel_path                 .strip_prefix` | [349](../../src/search.rs#L349) | receiver-type-required |
| `is_ignored` | `rest.strip_prefix` | [351](../../src/search.rs#L351) | receiver-type-required |
| `is_ignored` | `rel_to_scope.split('/').collect` | [354](../../src/search.rs#L354) | receiver-type-required |
| `is_ignored` | `rel_to_scope.split` | [354](../../src/search.rs#L354) | receiver-type-required |
| `is_ignored` | `rule.segments.iter().map(String::as_str).collect` | [360](../../src/search.rs#L360) | receiver-type-required |
| `is_ignored` | `rule.segments.iter().map` | [360](../../src/search.rs#L360) | receiver-type-required |
| `is_ignored` | `rule.segments.iter` | [360](../../src/search.rs#L360) | receiver-type-required |
| `is_ignored` | `match_segments` | [361](../../src/search.rs#L361) | [workspace-service::search::match_segments](../../src/search.rs#L373) |
| `is_ignored` | `glob_match` | [363](../../src/search.rs#L363) | [workspace-service::search::glob_match](../../src/search.rs#L504) |
| `match_segments` | `patterns.first` | [374](../../src/search.rs#L374) | receiver-type-required |
| `match_segments` | `path.first` | [374](../../src/search.rs#L374) | receiver-type-required |
| `match_segments` | `patterns.len` | [376](../../src/search.rs#L376) | receiver-type-required |
| `match_segments` | `path.is_empty` | [376](../../src/search.rs#L376), [379](../../src/search.rs#L379) | receiver-type-required |
| `match_segments` | `match_segments` | [378](../../src/search.rs#L378), [379](../../src/search.rs#L379), [382](../../src/search.rs#L382) | [workspace-service::search::match_segments](../../src/search.rs#L373) |
| `match_segments` | `glob_match` | [382](../../src/search.rs#L382) | [workspace-service::search::glob_match](../../src/search.rs#L504) |
| `parse_glob` | `pattern.chars().collect` | [406](../../src/search.rs#L406) | receiver-type-required |
| `parse_glob` | `pattern.chars` | [406](../../src/search.rs#L406) | receiver-type-required |
| `parse_glob` | `Vec::new` | [407](../../src/search.rs#L407) | external-constructor-callback-or-unresolved |
| `parse_glob` | `chars.len` | [409](../../src/search.rs#L409), [422](../../src/search.rs#L422) | receiver-type-required |
| `parse_glob` | `tokens.push` | [413](../../src/search.rs#L413), [418](../../src/search.rs#L418), [423](../../src/search.rs#L423), [426](../../src/search.rs#L426), [432](../../src/search.rs#L432), [435](../../src/search.rs#L435), [440](../../src/search.rs#L440) | receiver-type-required |
| `parse_glob` | `GlobToken::Literal` | [423](../../src/search.rs#L423), [426](../../src/search.rs#L426), [435](../../src/search.rs#L435), [440](../../src/search.rs#L440) | external-constructor-callback-or-unresolved |
| `parse_glob` | `parse_char_class` | [431](../../src/search.rs#L431) | [workspace-service::search::parse_char_class](../../src/search.rs#L448) |
| `parse_char_class` | `chars.len` | [450](../../src/search.rs#L450), [461](../../src/search.rs#L461), [466](../../src/search.rs#L466), [476](../../src/search.rs#L476), [478](../../src/search.rs#L478) | receiver-type-required |
| `parse_char_class` | `Vec::new` | [459](../../src/search.rs#L459) | external-constructor-callback-or-unresolved |
| `parse_char_class` | `Some` | [463](../../src/search.rs#L463) | external-constructor-callback-or-unresolved |
| `parse_char_class` | `items.push` | [488](../../src/search.rs#L488), [490](../../src/search.rs#L490) | receiver-type-required |
| `parse_char_class` | `ClassItem::Range` | [488](../../src/search.rs#L488) | external-constructor-callback-or-unresolved |
| `parse_char_class` | `ClassItem::Single` | [490](../../src/search.rs#L490) | external-constructor-callback-or-unresolved |
| `class_matches` | `items.iter().any` | [497](../../src/search.rs#L497) | receiver-type-required |
| `class_matches` | `items.iter` | [497](../../src/search.rs#L497) | receiver-type-required |
| `glob_match` | `parse_glob` | [505](../../src/search.rs#L505) | [workspace-service::search::parse_glob](../../src/search.rs#L405) |
| `glob_match` | `text.chars().collect` | [506](../../src/search.rs#L506) | receiver-type-required |
| `glob_match` | `text.chars` | [506](../../src/search.rs#L506) | receiver-type-required |
| `glob_match` | `prev.iter().enumerate` | [515](../../src/search.rs#L515) | receiver-type-required |
| `glob_match` | `prev.iter` | [515](../../src/search.rs#L515) | receiver-type-required |
| `glob_match` | `chars.len` | [523](../../src/search.rs#L523), [547](../../src/search.rs#L547) | receiver-type-required |
| `glob_match` | `chars.iter().enumerate` | [530](../../src/search.rs#L530), [537](../../src/search.rs#L537) | receiver-type-required |
| `glob_match` | `chars.iter` | [530](../../src/search.rs#L530), [537](../../src/search.rs#L537) | receiver-type-required |
| `glob_match` | `class_matches` | [538](../../src/search.rs#L538) | [workspace-service::search::class_matches](../../src/search.rs#L496) |
| `gitignore_patterns_handle_negation_anchors_globs_and_dirs` | `parse_gitignore` | [556](../../src/search.rs#L556) | external-constructor-callback-or-unresolved |
