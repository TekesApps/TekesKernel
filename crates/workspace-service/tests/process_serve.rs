use base64::Engine as _;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

mod support;
use support::warm_first_exec;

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

fn write_authority(dir: &Path, root: &Path, allow_writes: bool, ops: &[&str]) -> PathBuf {
    let path = dir.join("authority.json");
    std::fs::write(
        &path,
        serde_json::to_vec(&json!({
            "stateRoot": dir.join("state"),
            "allowFileWrites": allow_writes,
            "allowedOperations": ops,
            "allowedRepositoryRoots": [root],
        }))
        .unwrap(),
    )
    .unwrap();
    path
}

#[tokio::test]
async fn persistent_serve_reuses_single_process_across_file_git_and_turn_rpcs() {
    let workspace = tempfile::tempdir().unwrap();
    let state = tempfile::tempdir().unwrap();
    let root = workspace.path();

    git(root, &["init", "-b", "main"]);
    git(root, &["config", "user.name", "Kernel Acceptance"]);
    git(
        root,
        &["config", "user.email", "kernel-test@example.invalid"],
    );
    std::fs::write(root.join("tracked.txt"), b"before\n").unwrap();
    git(root, &["add", "."]);
    git(root, &["commit", "-m", "initial"]);

    let auth = write_authority(state.path(), root, true, &["commit"]);
    let session = workspace_service::process::PersistentWorkspaceService::spawn_with_authority(
        Path::new(env!("CARGO_BIN_EXE_tekes-workspace-service")),
        root,
        Some(&auth),
    )
    .unwrap();
    let initial_pid = session.pid().expect("child pid");

    let listed = session
        .call(
            "filesList",
            json!({"workspaceId": "w"}),
            Duration::from_secs(5),
        )
        .await
        .unwrap();
    assert!(
        listed["result"]["entries"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry["name"] == "tracked.txt")
    );

    let searched = session
        .call(
            "filesSearch",
            json!({"workspaceId": "w", "query": "tracked"}),
            Duration::from_secs(5),
        )
        .await
        .unwrap();
    assert_eq!(searched["result"]["entries"][0]["path"], "tracked.txt");

    let read = session
        .call(
            "filesRead",
            json!({"workspaceId": "w", "path": "tracked.txt"}),
            Duration::from_secs(5),
        )
        .await
        .unwrap();
    let revision = read["result"]["revision"].as_str().unwrap().to_owned();
    assert_eq!(revision, format!("{:x}", Sha256::digest(b"before\n")));

    let write = session
        .call(
            "filesWrite",
            json!({
                "workspaceId": "w",
                "path": "tracked.txt",
                "content": base64::engine::general_purpose::STANDARD.encode(b"after\n"),
                "expectedRevision": revision,
            }),
            Duration::from_secs(5),
        )
        .await
        .unwrap();
    assert_eq!(write["result"]["size"], 6);

    let status = session
        .call(
            "gitStatus",
            json!({"workspaceId": "w"}),
            Duration::from_secs(5),
        )
        .await
        .unwrap();
    assert_eq!(status["result"]["changes"][0]["path"], "tracked.txt");

    let commit = session
        .call(
            "gitCommit",
            json!({"workspaceId": "w", "paths": ["tracked.txt"], "message": "via serve"}),
            Duration::from_secs(5),
        )
        .await
        .unwrap();
    assert_eq!(commit["result"]["subject"], "via serve");

    let recorded = session
        .call(
            "recordTurnEdit",
            json!({
                "workspaceId": "w",
                "sessionId": "s",
                "turnId": "t",
                "edit": {
                    "eventId": "e1",
                    "path": root.canonicalize().unwrap().join("tracked.txt"),
                    "before": "a\n",
                    "after": "b\n"
                }
            }),
            Duration::from_secs(5),
        )
        .await
        .unwrap();
    assert!(recorded.get("result").is_some(), "{recorded}");

    let changes = session
        .call(
            "turnChanges",
            json!({"workspaceId": "w", "sessionId": "s", "turnId": "t"}),
            Duration::from_secs(5),
        )
        .await
        .unwrap();
    assert_eq!(changes["result"]["files"][0]["additions"], 1);
    assert_eq!(session.pid(), Some(initial_pid));

    session.shutdown().await;
}

#[tokio::test]
async fn persistent_serve_enforces_authority_and_session_stays_healthy() {
    let workspace = tempfile::tempdir().unwrap();
    let state = tempfile::tempdir().unwrap();
    let root = workspace.path();
    git(root, &["init", "-b", "main"]);
    std::fs::write(root.join("file.txt"), b"hello").unwrap();

    // Without authority file, mutations and turn ops are rejected, yet session stays usable.
    let no_auth = workspace_service::process::WorkspaceServiceSession::spawn(
        Path::new(env!("CARGO_BIN_EXE_tekes-workspace-service")),
        root,
    )
    .unwrap();
    let denied_write = no_auth
        .call(
            "filesWrite",
            json!({
                "workspaceId": "w",
                "path": "file.txt",
                "content": base64::engine::general_purpose::STANDARD.encode(b"bad"),
                "expectedRevision": format!("{:x}", Sha256::digest(b"hello")),
            }),
            Duration::from_secs(5),
        )
        .await
        .unwrap();
    assert_eq!(denied_write["error"]["code"], "permission-denied");

    let denied_git = no_auth
        .call(
            "gitChangeBranch",
            json!({"workspaceId": "w", "operation": "create", "name": "nope"}),
            Duration::from_secs(5),
        )
        .await
        .unwrap();
    assert_eq!(denied_git["error"]["code"], "permission-denied");

    let denied_turn = no_auth
        .call(
            "turnChanges",
            json!({"workspaceId": "w", "sessionId": "s", "turnId": "t"}),
            Duration::from_secs(5),
        )
        .await
        .unwrap();
    assert_eq!(denied_turn["error"]["code"], "unavailable");

    let still_ok = no_auth
        .call(
            "filesList",
            json!({"workspaceId": "w"}),
            Duration::from_secs(5),
        )
        .await
        .unwrap();
    assert!(
        still_ok["result"]["entries"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry["name"] == "file.txt")
    );
    no_auth.shutdown().await;

    // With authority file that disables writes and branch ops, both remain denied.
    let restricted_auth = write_authority(state.path(), root, false, &[]);
    let restricted = workspace_service::process::PersistentWorkspaceService::spawn_with_authority(
        Path::new(env!("CARGO_BIN_EXE_tekes-workspace-service")),
        root,
        Some(&restricted_auth),
    )
    .unwrap();
    let write_err = restricted
        .call(
            "filesWrite",
            json!({
                "workspaceId": "w",
                "path": "file.txt",
                "content": base64::engine::general_purpose::STANDARD.encode(b"bad"),
                "expectedRevision": format!("{:x}", Sha256::digest(b"hello")),
            }),
            Duration::from_secs(5),
        )
        .await
        .unwrap();
    assert_eq!(write_err["error"]["code"], "permission-denied");
    restricted.shutdown().await;
}

#[test]
fn serve_ndjson_server_rejects_oversized_requests_and_recovers_stream() {
    let workspace = tempfile::tempdir().unwrap();
    let state = tempfile::tempdir().unwrap();
    let root = workspace.path();
    std::fs::write(root.join("proof.txt"), b"before").unwrap();
    let auth = write_authority(state.path(), root, true, &[]);

    let mut child = Command::new(env!("CARGO_BIN_EXE_tekes-workspace-service"))
        .arg("--root")
        .arg(root)
        .arg("--authority-file")
        .arg(&auth)
        .arg("--serve")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());

    let mut read_response = || -> Value {
        let mut line = String::new();
        stdout.read_line(&mut line).unwrap();
        assert!(line.ends_with('\n'), "expected NDJSON newline: {line:?}");
        serde_json::from_str(&line).unwrap()
    };

    // 1. Non-filesWrite request over 1 MiB must be rejected.
    let big_query = "x".repeat(1024 * 1024 + 32);
    let over_1m = serde_json::to_vec(&json!({
        "method": "filesList",
        "request": {"workspaceId": "w", "path": big_query}
    }))
    .unwrap();
    assert!(over_1m.len() > 1024 * 1024);
    stdin.write_all(&over_1m).unwrap();
    stdin.write_all(b"\n").unwrap();
    stdin.flush().unwrap();
    assert_eq!(read_response()["error"]["code"], "invalid-request");

    // 2. filesWrite request over 8 MiB must be rejected without desynchronizing the stream.
    let big_content = "A".repeat(8 * 1024 * 1024 + 64);
    let over_8m = serde_json::to_vec(&json!({
        "method": "filesWrite",
        "request": {
            "workspaceId": "w",
            "path": "proof.txt",
            "content": big_content,
            "expectedRevision": format!("{:x}", Sha256::digest(b"before")),
        }
    }))
    .unwrap();
    assert!(over_8m.len() > 8 * 1024 * 1024);
    stdin.write_all(&over_8m).unwrap();
    stdin.write_all(b"\n").unwrap();
    stdin.flush().unwrap();
    let err_8m = read_response();
    assert_eq!(err_8m["error"]["code"], "invalid-request");
    assert_eq!(err_8m["error"]["message"], "Request too large");

    // 3. Valid filesWrite between 1 MiB and 8 MiB must succeed right after oversized lines.
    let payload = vec![b'z'; 2 * 1024 * 1024];
    let valid_write = serde_json::to_vec(&json!({
        "method": "filesWrite",
        "request": {
            "workspaceId": "w",
            "path": "proof.txt",
            "content": base64::engine::general_purpose::STANDARD.encode(&payload),
            "expectedRevision": format!("{:x}", Sha256::digest(b"before")),
        }
    }))
    .unwrap();
    assert!(valid_write.len() > 1024 * 1024 && valid_write.len() < 8 * 1024 * 1024);
    stdin.write_all(&valid_write).unwrap();
    stdin.write_all(b"\n").unwrap();
    stdin.flush().unwrap();
    assert_eq!(read_response()["result"]["size"], payload.len());

    drop(stdin);
    let status = child.wait().unwrap();
    assert!(status.success());
}

#[cfg(unix)]
#[tokio::test]
async fn persistent_serve_timeout_and_drop_terminate_process_group() {
    use std::os::unix::fs::PermissionsExt;

    let root = tempfile::tempdir().unwrap();
    let script = root.path().join("serve-hung-helper");
    std::fs::write(
        &script,
        "#!/bin/sh\n[ \"$1\" = --warm ] && exit 0\n/bin/sleep 30 &\necho $! > \"$2/descendant.pid\"\nwait\n",
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700)).unwrap();
    warm_first_exec(&script);

    let session =
        workspace_service::process::PersistentWorkspaceService::spawn(&script, root.path())
            .unwrap();
    let err = session
        .call(
            "filesList",
            json!({"workspaceId": "w"}),
            Duration::from_secs(1),
        )
        .await
        .unwrap_err();
    assert_eq!(err.code, "timeout");

    let pid = std::fs::read_to_string(root.path().join("descendant.pid")).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    loop {
        let output = Command::new("ps")
            .args(["-o", "stat=", "-p", pid.trim()])
            .output()
            .unwrap();
        let state = String::from_utf8_lossy(&output.stdout);
        if state.trim().is_empty() || state.trim().starts_with('Z') {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "descendant survived timeout: {state}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    let closed_err = session
        .call(
            "filesList",
            json!({"workspaceId": "w"}),
            Duration::from_secs(1),
        )
        .await
        .unwrap_err();
    assert_eq!(closed_err.code, "process-failed");
    drop(session);

    // Also verify Drop alone kills an idle --serve child + descendant process group.
    let drop_pid_file = root.path().join("drop-descendant.pid");
    let drop_script = root.path().join("serve-drop-helper");
    std::fs::write(
        &drop_script,
        "#!/bin/sh\n[ \"$1\" = --warm ] && exit 0\n/bin/sleep 30 &\necho $! > \"$2/drop-descendant.pid\"\nwait\n",
    )
    .unwrap();
    std::fs::set_permissions(&drop_script, std::fs::Permissions::from_mode(0o700)).unwrap();
    warm_first_exec(&drop_script);

    let idle =
        workspace_service::process::PersistentWorkspaceService::spawn(&drop_script, root.path())
            .unwrap();
    let wait_start = std::time::Instant::now();
    while !drop_pid_file.exists() {
        assert!(wait_start.elapsed() < Duration::from_secs(5));
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let drop_pid = std::fs::read_to_string(&drop_pid_file).unwrap();
    drop(idle);

    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    loop {
        let output = Command::new("ps")
            .args(["-o", "stat=", "-p", drop_pid.trim()])
            .output()
            .unwrap();
        let state = String::from_utf8_lossy(&output.stdout);
        if state.trim().is_empty() || state.trim().starts_with('Z') {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "descendant survived drop: {state}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}
