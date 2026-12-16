use serde_json::{Value, json};
use std::path::Path;
use std::process::Command;
use std::time::Duration;

fn git(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

async fn call(root: &Path, method: &str, request: Value) -> Value {
    workspace_service::process::invoke(
        Path::new(env!("CARGO_BIN_EXE_tekes-workspace-service")),
        root,
        method,
        request,
        Duration::from_secs(10),
    )
    .await
    .unwrap()
}

#[tokio::test]
async fn committed_and_branch_diffs_resolve_revisions_without_options() {
    let workspace = tempfile::tempdir().unwrap();
    let root = workspace.path();
    git(root, &["init", "-b", "main"]);
    git(root, &["config", "user.name", "Kernel Acceptance"]);
    git(
        root,
        &["config", "user.email", "kernel-test@example.invalid"],
    );
    std::fs::write(root.join("tracked"), "initial\n").unwrap();
    git(root, &["add", "."]);
    git(root, &["commit", "-m", "initial"]);
    let initial = git(root, &["rev-parse", "HEAD"]);
    std::fs::write(root.join("tracked"), "committed\n").unwrap();
    git(root, &["commit", "-am", "second"]);
    std::fs::write(root.join("tracked"), "working\n").unwrap();
    for (scope, revision, added, excluded) in [
        ("committed", "HEAD", "+committed", "+working"),
        ("committed", initial.as_str(), "+initial", "+committed"),
        ("branch", initial.as_str(), "+working", "+committed"),
    ] {
        let response = call(
            root,
            "gitDiff",
            json!({"workspaceId":"w", "scope":scope, "revision":revision}),
        )
        .await;
        let patch = response["result"]["unifiedDiff"]
            .as_str()
            .expect("diff response");
        assert!(
            patch.contains(added) && !patch.contains(excluded),
            "{patch}"
        );
    }
    let response = call(
        root,
        "gitDiff",
        json!({"workspaceId":"w", "scope":"committed", "revision":"--all"}),
    )
    .await;
    assert!(response["error"].is_object(), "{response}");
}

#[tokio::test]
async fn history_pages_are_pinned_across_new_commits() {
    let workspace = tempfile::tempdir().unwrap();
    let root = workspace.path();
    git(root, &["init", "-b", "main"]);
    git(root, &["config", "user.name", "Kernel Acceptance"]);
    git(
        root,
        &["config", "user.email", "kernel-test@example.invalid"],
    );
    let empty = call(root, "gitLog", json!({"workspaceId":"w"})).await;
    assert_eq!(empty["result"]["commits"], json!([]));
    for subject in ["first", "second"] {
        git(root, &["commit", "--allow-empty", "-m", subject]);
    }
    let first = call(root, "gitLog", json!({"workspaceId":"w", "limit":1})).await;
    assert_eq!(first["result"]["commits"][0]["subject"], "second");
    assert_eq!(first["result"]["nextOffset"], 1);
    git(root, &["commit", "--allow-empty", "-m", "third"]);
    let next = call(
        root,
        "gitLog",
        json!({"workspaceId":"w", "limit":1, "offset":1, "head":first["result"]["head"]}),
    )
    .await;
    assert_eq!(next["result"]["commits"][0]["subject"], "first");
    assert!(next["result"]["nextOffset"].is_null());
    assert_eq!(
        call(root, "gitLog", json!({"workspaceId":"w","head":"--all"})).await["error"]["code"],
        "invalid-request"
    );
}

#[tokio::test]
async fn repository_lookup_distinguishes_non_repo_and_parent_escape() {
    let workspace = tempfile::tempdir().unwrap();
    let root = workspace.path();
    assert_eq!(
        call(root, "gitRepository", json!({"workspaceId":"w"})).await["result"]["isRepository"],
        false
    );
    git(root, &["init", "-b", "main"]);
    let repository = call(root, "gitRepository", json!({"workspaceId":"w"})).await;
    assert_eq!(
        repository["result"]["repositoryRoot"],
        root.canonicalize().unwrap().to_string_lossy().as_ref()
    );
    std::fs::create_dir(root.join("nested")).unwrap();
    assert_eq!(
        call(
            &root.join("nested"),
            "gitRepository",
            json!({"workspaceId":"w"})
        )
        .await["error"]["code"],
        "repository-outside-workspace"
    );
}

#[tokio::test]
async fn status_preserves_rename_and_unusual_paths() {
    let workspace = tempfile::tempdir().unwrap();
    let root = workspace.path();
    git(root, &["init", "-b", "main"]);
    git(root, &["config", "user.name", "Kernel Acceptance"]);
    git(
        root,
        &["config", "user.email", "kernel-test@example.invalid"],
    );
    std::fs::write(root.join("old file\nname"), "initial\n").unwrap();
    git(root, &["add", "."]);
    git(root, &["commit", "-m", "initial"]);
    git(root, &["mv", "old file\nname", "new file\nname"]);
    std::fs::write(root.join("untracked\nfile"), "new\n").unwrap();
    let state = call(root, "gitStatus", json!({"workspaceId":"w"})).await;
    let result = &state["result"];
    assert_eq!(result["branch"], "main");
    assert_eq!(result["lastCommitSubject"], "initial");
    let changes = result["changes"].as_array().unwrap();
    let rename = changes.iter().find(|c| c["kind"] == "renamed").unwrap();
    assert_eq!(rename["path"], "new file\nname");
    assert_eq!(rename["originalPath"], "old file\nname");
    assert!(
        changes
            .iter()
            .any(|c| c["path"] == "untracked\nfile" && c["kind"] == "untracked")
    );
}

#[tokio::test]
async fn diff_and_branches_match_scopes_without_pathspec_expansion() {
    let workspace = tempfile::tempdir().unwrap();
    let root = workspace.path();
    git(root, &["init", "-b", "main"]);
    git(root, &["config", "user.name", "Kernel Acceptance"]);
    git(
        root,
        &["config", "user.email", "kernel-test@example.invalid"],
    );
    std::fs::write(root.join("tracked"), "alpha\n").unwrap();
    git(root, &["add", "."]);
    git(root, &["commit", "-m", "initial"]);
    git(root, &["branch", "feature"]);
    std::fs::write(root.join("tracked"), "beta\n").unwrap();
    git(root, &["add", "tracked"]);
    std::fs::write(root.join("tracked"), "gamma\n").unwrap();
    std::fs::write(root.join(":(glob)*"), "literal\n").unwrap();
    let branches = call(root, "gitBranches", json!({"workspaceId":"w"})).await;
    assert_eq!(branches["result"]["defaultBranch"], "main");
    assert_eq!(branches["result"]["branches"].as_array().unwrap().len(), 2);
    for (scope, added, deleted) in [
        ("staged", "+beta", "-alpha"),
        ("unstaged", "+gamma", "-beta"),
        ("all", "+gamma", "-alpha"),
    ] {
        let response = call(
            root,
            "gitDiff",
            json!({"workspaceId":"w","scope":scope,"paths":["tracked"]}),
        )
        .await;
        let patch = response["result"]["unifiedDiff"].as_str().unwrap();
        assert!(patch.contains(added) && patch.contains(deleted), "{patch}");
    }
    let literal = call(
        root,
        "gitDiff",
        json!({"workspaceId":"w","paths":[":(glob)*"]}),
    )
    .await;
    let patch = literal["result"]["unifiedDiff"].as_str().unwrap();
    assert!(patch.contains("+literal"));
    assert!(!patch.contains("+gamma"));
    assert_eq!(
        call(
            root,
            "gitDiff",
            json!({"workspaceId":"w","paths":["../escape"]})
        )
        .await["error"]["code"],
        "invalid-request"
    );
}

#[tokio::test]
async fn navigator_discovers_clean_children_and_outgoing_commit_files() {
    let workspace = tempfile::tempdir().unwrap();
    let remote = tempfile::tempdir().unwrap();
    git(remote.path(), &["init", "--bare"]);
    for name in ["first", "second"] {
        let root = workspace.path().join(name);
        std::fs::create_dir(&root).unwrap();
        git(&root, &["init", "-b", "main"]);
        git(&root, &["config", "user.name", "Kernel Acceptance"]);
        git(
            &root,
            &["config", "user.email", "kernel-test@example.invalid"],
        );
        std::fs::write(root.join("proof"), "first\n").unwrap();
        git(&root, &["add", "."]);
        git(&root, &["commit", "-m", "initial"]);
    }
    let root = workspace.path().join("first");
    git(
        &root,
        &["remote", "add", "origin", remote.path().to_str().unwrap()],
    );
    git(&root, &["push", "-u", "origin", "main"]);
    std::fs::write(root.join("proof"), "second\n").unwrap();
    git(&root, &["commit", "-am", "outgoing"]);
    std::fs::write(root.join("proof"), "third\n").unwrap();
    let result = call(
        workspace.path(),
        "gitChangesNavigator",
        json!({"workspaceId":"w","includeClean":true}),
    )
    .await;
    let repositories = result["result"]["repositories"].as_array().unwrap();
    assert_eq!(repositories.len(), 2);
    let first = &repositories[0];
    assert_eq!(first["name"], "first");
    assert_eq!(first["uncommitted"][0]["additions"], 1);
    assert_eq!(first["uncommitted"][0]["deletions"], 1);
    assert_eq!(first["unpushedCommits"][0]["subject"], "outgoing");
    assert_eq!(first["unpushedCommits"][0]["files"][0]["path"], "proof");
    assert_eq!(first["unpushedCommits"][0]["files"][0]["additions"], 1);
    let dirty = call(
        workspace.path(),
        "gitChangesNavigator",
        json!({"workspaceId":"w"}),
    )
    .await;
    assert_eq!(dirty["result"]["repositories"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn container_workspace_selects_only_child_but_requires_choice_for_multiple() {
    let workspace = tempfile::tempdir().unwrap();
    let root = workspace.path();
    let first = root.join("first");
    std::fs::create_dir(&first).unwrap();
    git(&first, &["init", "-b", "main"]);
    assert_eq!(
        call(root, "gitRepository", json!({"workspaceId":"w"})).await["result"]["isRepository"],
        false
    );
    let selected = call(root, "gitStatus", json!({"workspaceId":"w"})).await;
    assert!(selected.get("result").is_some(), "{selected}");
    let explicit = call(
        root,
        "gitStatus",
        json!({"workspaceId":"w", "repositoryPath":""}),
    )
    .await;
    assert_eq!(explicit["error"]["code"], "not-repository", "{explicit}");
    let second = root.join("second");
    std::fs::create_dir(&second).unwrap();
    git(&second, &["init", "-b", "main"]);
    let ambiguous = call(root, "gitStatus", json!({"workspaceId":"w"})).await;
    assert_eq!(
        ambiguous["error"]["code"], "repository-selection-required",
        "{ambiguous}"
    );
    let explicit = call(
        root,
        "gitStatus",
        json!({"workspaceId":"w", "repositoryPath":"second"}),
    )
    .await;
    assert!(explicit.get("result").is_some(), "{explicit}");
}

#[cfg(unix)]
#[tokio::test]
async fn navigator_batches_20_outgoing_commits_within_spawn_bound() {
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;
    use std::process::Stdio;

    let workspace = tempfile::tempdir().unwrap();
    let remote = tempfile::tempdir().unwrap();
    let bin = tempfile::tempdir().unwrap();
    let root = workspace.path();

    git(remote.path(), &["init", "--bare"]);
    git(root, &["init", "-b", "main"]);
    git(root, &["config", "user.name", "Kernel Acceptance"]);
    git(
        root,
        &["config", "user.email", "kernel-test@example.invalid"],
    );
    std::fs::write(root.join("base.txt"), "base\n").unwrap();
    std::fs::write(root.join("old_name.txt"), "rename me\n").unwrap();
    git(root, &["add", "."]);
    git(root, &["commit", "-m", "initial"]);
    git(
        root,
        &["remote", "add", "origin", remote.path().to_str().unwrap()],
    );
    git(root, &["push", "-u", "origin", "main"]);

    // Commits 1..=16: simple modifications/additions (commits 1 and 2 will be truncated beyond 20).
    for i in 1..=16 {
        std::fs::write(root.join("base.txt"), format!("line {i}\n")).unwrap();
        git(root, &["commit", "-am", &format!("commit {i}")]);
    }
    // Commit 17: side branch commit + Commit 18: main branch commit + Commit 19: --no-ff merge.
    git(root, &["checkout", "-b", "side"]);
    std::fs::write(root.join("side.txt"), "from side\n").unwrap();
    git(root, &["add", "side.txt"]);
    git(root, &["commit", "-m", "side commit"]);
    git(root, &["checkout", "main"]);
    std::fs::write(root.join("main_only.txt"), "on main\n").unwrap();
    git(root, &["add", "main_only.txt"]);
    git(root, &["commit", "-m", "main commit"]);
    git(
        root,
        &["merge", "--no-ff", "side", "-m", "merge side into main"],
    );
    // Commit 20: rename + binary file.
    git(root, &["mv", "old_name.txt", "new_name.txt"]);
    std::fs::write(root.join("blob.bin"), [0u8, 1, 2, 3, 255]).unwrap();
    git(root, &["add", "."]);
    git(root, &["commit", "-m", "rename and binary"]);
    // Commit 21: empty commit.
    git(root, &["commit", "--allow-empty", "-m", "empty commit"]);
    // Commit 22: unusual filename with space and tab.
    let weird = "weird name\tfile.txt";
    std::fs::write(root.join(weird), "weird\n").unwrap();
    git(root, &["add", weird]);
    git(root, &["commit", "-m", "weird filename"]);

    let real_git = std::env::var_os("PATH")
        .and_then(|paths| {
            std::env::split_paths(&paths)
                .map(|dir| dir.join("git"))
                .find(|candidate| candidate.is_file())
        })
        .expect("git binary on PATH");
    let count_log = bin.path().join("git.calls");
    let wrapper = bin.path().join("git");
    std::fs::write(
        &wrapper,
        format!(
            "#!/bin/sh\n[ \"$1\" = --warm ] && exit 0\necho 1 >> \"{}\"\nexec \"{}\" \"$@\"\n",
            count_log.display(),
            real_git.display(),
        ),
    )
    .unwrap();
    std::fs::set_permissions(&wrapper, std::fs::Permissions::from_mode(0o700)).unwrap();
    let _ = Command::new(&wrapper).arg("--warm").status().unwrap();

    let mut pathed = vec![bin.path().to_path_buf()];
    if let Some(orig) = std::env::var_os("PATH") {
        pathed.extend(std::env::split_paths(&orig));
    }
    let joined_path = std::env::join_paths(pathed).unwrap();

    let mut child = Command::new(env!("CARGO_BIN_EXE_tekes-workspace-service"))
        .arg("--root")
        .arg(root)
        .env("PATH", &joined_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(
            &serde_json::to_vec(&json!({
                "method": "gitChangesNavigator",
                "request": {"workspaceId": "w"}
            }))
            .unwrap(),
        )
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let response: Value = serde_json::from_slice(&output.stdout).unwrap();
    let repo = &response["result"]["repositories"][0];

    let spawns = std::fs::read_to_string(&count_log).unwrap().lines().count();
    assert!(spawns <= 6, "expected <= 6 git spawns, got {spawns}");
    assert_eq!(repo["unpushedCommitsTruncated"], true);

    let commits = repo["unpushedCommits"].as_array().unwrap();
    assert_eq!(commits.len(), 20);
    assert_eq!(commits[0]["subject"], "weird filename");
    assert_eq!(commits[0]["files"][0]["path"], weird);
    assert_eq!(commits[0]["files"][0]["additions"], 1);
    assert_eq!(commits[1]["subject"], "empty commit");
    assert_eq!(commits[1]["files"], json!([]));

    let rename_commit = &commits[2];
    assert_eq!(rename_commit["subject"], "rename and binary");
    let rename_files = rename_commit["files"].as_array().unwrap();
    let bin_file = rename_files
        .iter()
        .find(|f| f["path"] == "blob.bin")
        .unwrap();
    assert_eq!(bin_file["status"], "A");
    assert_eq!(bin_file["isBinary"], true);
    assert!(bin_file["additions"].is_null());
    assert!(bin_file["deletions"].is_null());
    let renamed = rename_files
        .iter()
        .find(|f| f["path"] == "new_name.txt")
        .unwrap();
    assert_eq!(renamed["status"], "R");
    assert_eq!(renamed["originalPath"], "old_name.txt");

    let merge_commit = commits
        .iter()
        .find(|c| c["subject"] == "merge side into main")
        .unwrap();
    assert_eq!(merge_commit["files"].as_array().unwrap().len(), 1);
    assert_eq!(merge_commit["files"][0]["path"], "side.txt");
    assert_eq!(merge_commit["files"][0]["status"], "A");
    assert_eq!(merge_commit["files"][0]["additions"], 1);
}

#[tokio::test]
async fn navigator_handles_root_commit_in_outgoing_range() {
    let workspace = tempfile::tempdir().unwrap();
    let remote = tempfile::tempdir().unwrap();
    let root = workspace.path();

    git(remote.path(), &["init", "--bare"]);
    git(root, &["init", "-b", "main"]);
    git(root, &["config", "user.name", "Kernel Acceptance"]);
    git(
        root,
        &["config", "user.email", "kernel-test@example.invalid"],
    );
    std::fs::write(root.join("main.txt"), "main\n").unwrap();
    git(root, &["add", "."]);
    git(root, &["commit", "-m", "main root"]);
    git(
        root,
        &["remote", "add", "origin", remote.path().to_str().unwrap()],
    );
    git(root, &["push", "-u", "origin", "main"]);

    git(root, &["checkout", "--orphan", "unrelated"]);
    git(root, &["rm", "-rf", "."]);
    std::fs::write(root.join("orphan.txt"), "orphan\n").unwrap();
    git(root, &["add", "."]);
    git(root, &["commit", "-m", "orphan root"]);
    git(root, &["checkout", "main"]);
    git(
        root,
        &[
            "merge",
            "--allow-unrelated-histories",
            "--no-ff",
            "unrelated",
            "-m",
            "merge unrelated",
        ],
    );

    let response = call(root, "gitChangesNavigator", json!({"workspaceId": "w"})).await;
    let commits = response["result"]["repositories"][0]["unpushedCommits"]
        .as_array()
        .unwrap();
    let orphan = commits
        .iter()
        .find(|c| c["subject"] == "orphan root")
        .unwrap();
    assert_eq!(orphan["files"][0]["path"], "orphan.txt");
    assert_eq!(orphan["files"][0]["status"], "A");
    assert_eq!(orphan["files"][0]["additions"], 1);
}
