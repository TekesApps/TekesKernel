//! Bounded, cancellable invocation of the installed workspace helper.
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use serde_json::Value;
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command};
use tokio::sync::Mutex;

use crate::{Failure, fail};

const MAX_DEFAULT_REQUEST_BYTES: usize = 1024 * 1024;
const MAX_WRITE_REQUEST_BYTES: usize = 8 * 1024 * 1024;
const MAX_DEFAULT_RESPONSE_BYTES: usize = 8 * 1024 * 1024;
const MAX_STDERR_BYTES: u64 = 64 * 1024;

async fn read_bounded(reader: impl AsyncRead + Unpin, maximum: u64) -> Result<Vec<u8>, Failure> {
    let mut bytes = Vec::new();
    reader.take(maximum + 1).read_to_end(&mut bytes).await?;
    if bytes.len() as u64 > maximum {
        return Err(fail(
            "output-limit",
            "Workspace service output exceeded limit",
        ));
    }
    Ok(bytes)
}

fn prepare_request(method: &str, request: Value) -> Result<(Vec<u8>, bool), Failure> {
    let complete_file = method == "filesRead" && request["maxBytes"].as_u64() == Some(0);
    let input = serde_json::to_vec(&serde_json::json!({"method":method,"request":request}))
        .map_err(|error| fail("invalid-request", error.to_string()))?;
    let maximum = if method == "filesWrite" {
        MAX_WRITE_REQUEST_BYTES
    } else {
        MAX_DEFAULT_REQUEST_BYTES
    };
    if input.len() > maximum {
        return Err(fail("invalid-request", "Request too large"));
    }
    Ok((input, complete_file))
}

fn parse_envelope(bytes: &[u8]) -> Result<Value, Failure> {
    let envelope: Value = serde_json::from_slice(bytes).map_err(|_| {
        fail(
            "invalid-response",
            "Workspace service returned invalid JSON",
        )
    })?;
    if !envelope.is_object()
        || (envelope.get("result").is_some() == envelope.get("error").is_some())
    {
        return Err(fail(
            "invalid-response",
            "Expected exactly one result or error",
        ));
    }
    Ok(envelope)
}

fn spawn_child(
    executable: &Path,
    registered_root: &Path,
    authority_file: Option<&Path>,
    serve: bool,
) -> Result<(Child, Option<u32>, ProcessGroup), Failure> {
    let mut command = Command::new(executable);
    command.arg("--root").arg(registered_root);
    if let Some(authority_file) = authority_file {
        command.arg("--authority-file").arg(authority_file);
    }
    if serve {
        command.arg("--serve");
    }
    #[cfg(unix)]
    command.process_group(0);
    let child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()?;
    let pid = child.id();
    let group = ProcessGroup(
        #[cfg(unix)]
        pid.and_then(|id| rustix::process::Pid::from_raw(id as i32)),
    );
    Ok((child, pid, group))
}

/// `executable` and `registered_root` are parent-owned installation/registry values.
/// JSON payloads cannot select an executable or inject command-line arguments.
pub async fn invoke(
    executable: &Path,
    registered_root: &Path,
    method: &str,
    request: Value,
    deadline: Duration,
) -> Result<Value, Failure> {
    invoke_with_authority(executable, registered_root, None, method, request, deadline).await
}

pub async fn invoke_with_authority(
    executable: &Path,
    registered_root: &Path,
    authority_file: Option<&Path>,
    method: &str,
    request: Value,
    deadline: Duration,
) -> Result<Value, Failure> {
    let (input, complete_file) = prepare_request(method, request)?;
    let (mut child, _, _group) = spawn_child(executable, registered_root, authority_file, false)?;
    // The helper and Git descendants share this owned process group. Dropping
    // the request future must terminate all of them, not only the helper PID.
    let mut stdin = child.stdin.take().expect("piped stdin");
    let stdout = child.stdout.take().expect("piped stdout");
    let stderr = child.stderr.take().expect("piped stderr");
    let result = tokio::time::timeout(deadline, async {
        tokio::try_join!(
            async move {
                stdin.write_all(&input).await?;
                stdin.shutdown().await?;
                drop(stdin);
                Ok::<_, Failure>(())
            },
            async move {
                if complete_file {
                    let mut stdout = stdout;
                    let mut bytes = Vec::new();
                    stdout.read_to_end(&mut bytes).await?;
                    Ok::<_, Failure>(bytes)
                } else {
                    read_bounded(stdout, MAX_DEFAULT_RESPONSE_BYTES as u64).await
                }
            },
            read_bounded(stderr, MAX_STDERR_BYTES),
            async { child.wait().await.map_err(Failure::from) },
        )
    })
    .await;
    let (_, output, stderr, exit) = match result {
        Ok(Ok(result)) => result,
        failure => {
            let _ = child.kill().await;
            let _ = child.wait().await;
            return Err(match failure {
                Ok(Err(error)) => error,
                _ => fail("timeout", "Workspace service timed out"),
            });
        }
    };
    if !exit.success() {
        return Err(fail(
            "process-failed",
            format!(
                "Workspace service exited {exit}: {}",
                String::from_utf8_lossy(&stderr)
            ),
        ));
    }
    parse_envelope(&output)
}

/// Reusable persistent `--serve` NDJSON client with per-request timeout,
/// authority support, and process-group cleanup on drop or cancellation.
pub struct PersistentWorkspaceService {
    pid: Option<u32>,
    #[cfg(unix)]
    group_pid: Option<rustix::process::Pid>,
    _group: ProcessGroup,
    inner: Mutex<Option<SessionInner>>,
}

pub type WorkspaceServiceSession = PersistentWorkspaceService;

struct SessionInner {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    stderr: ChildStderr,
}

impl PersistentWorkspaceService {
    pub fn spawn(executable: &Path, registered_root: &Path) -> Result<Self, Failure> {
        Self::spawn_with_authority(executable, registered_root, None)
    }

    pub fn spawn_with_authority(
        executable: &Path,
        registered_root: &Path,
        authority_file: Option<&Path>,
    ) -> Result<Self, Failure> {
        let (mut child, pid, group) =
            spawn_child(executable, registered_root, authority_file, true)?;
        let stdin = child.stdin.take().expect("piped stdin");
        let stdout = BufReader::new(child.stdout.take().expect("piped stdout"));
        let stderr = child.stderr.take().expect("piped stderr");
        Ok(Self {
            pid,
            #[cfg(unix)]
            group_pid: group.0,
            _group: group,
            inner: Mutex::new(Some(SessionInner {
                child,
                stdin,
                stdout,
                stderr,
            })),
        })
    }

    pub fn pid(&self) -> Option<u32> {
        self.pid
    }

    pub async fn call(
        &self,
        method: &str,
        request: Value,
        deadline: Duration,
    ) -> Result<Value, Failure> {
        let (mut input, complete_file) = prepare_request(method, request)?;
        input.push(b'\n');

        let mut guard = self.inner.lock().await;
        let Some(mut session) = guard.take() else {
            return Err(fail(
                "process-failed",
                "Workspace service session is closed",
            ));
        };

        let mut on_cancel = KillGroupOnDrop {
            #[cfg(unix)]
            pid: self.group_pid,
            armed: true,
        };
        let maximum = (!complete_file).then_some(MAX_DEFAULT_RESPONSE_BYTES);
        let outcome = tokio::time::timeout(deadline, async {
            session.stdin.write_all(&input).await?;
            session.stdin.flush().await?;
            read_line_bounded(&mut session.stdout, maximum).await
        })
        .await;

        match outcome {
            Ok(Ok(line)) => match parse_envelope(&line) {
                Ok(envelope) => {
                    on_cancel.armed = false;
                    *guard = Some(session);
                    Ok(envelope)
                }
                Err(error) => {
                    terminate_session(&mut session, &mut on_cancel).await;
                    Err(error)
                }
            },
            Ok(Err(error)) => {
                let mut stderr_bytes = Vec::new();
                let _ = tokio::time::timeout(
                    Duration::from_millis(50),
                    (&mut session.stderr)
                        .take(MAX_STDERR_BYTES)
                        .read_to_end(&mut stderr_bytes),
                )
                .await;
                terminate_session(&mut session, &mut on_cancel).await;
                if !stderr_bytes.is_empty() && error.code == "process-failed" {
                    return Err(fail(
                        "process-failed",
                        format!(
                            "{}: {}",
                            error.message,
                            String::from_utf8_lossy(&stderr_bytes)
                        ),
                    ));
                }
                Err(error)
            }
            Err(_) => {
                terminate_session(&mut session, &mut on_cancel).await;
                Err(fail("timeout", "Workspace service timed out"))
            }
        }
    }

    pub async fn shutdown(&self) {
        let mut guard = self.inner.lock().await;
        if let Some(mut session) = guard.take() {
            drop(session.stdin);
            let exited = tokio::time::timeout(Duration::from_millis(500), session.child.wait())
                .await
                .is_ok_and(|res| res.is_ok());
            if !exited {
                #[cfg(unix)]
                if let Some(pid) = self.group_pid {
                    let _ = rustix::process::kill_process_group(pid, rustix::process::Signal::KILL);
                }
                let _ = session.child.kill().await;
                let _ = session.child.wait().await;
            }
        }
    }
}

async fn terminate_session(session: &mut SessionInner, on_cancel: &mut KillGroupOnDrop) {
    on_cancel.kill_now();
    on_cancel.armed = false;
    let _ = session.child.kill().await;
    let _ = session.child.wait().await;
}

async fn read_line_bounded<R: AsyncBufRead + Unpin>(
    reader: &mut R,
    maximum: Option<usize>,
) -> Result<Vec<u8>, Failure> {
    let mut line = Vec::new();
    loop {
        let available = reader.fill_buf().await?;
        if available.is_empty() {
            if line.is_empty() {
                return Err(fail(
                    "process-failed",
                    "Workspace service exited unexpectedly",
                ));
            }
            break;
        }
        let (done, take) = match available.iter().position(|&b| b == b'\n') {
            Some(pos) => (true, pos + 1),
            None => (false, available.len()),
        };
        if let Some(max) = maximum
            && line.len() + take > max + 1
        {
            return Err(fail(
                "output-limit",
                "Workspace service output exceeded limit",
            ));
        }
        line.extend_from_slice(&available[..take]);
        reader.consume(take);
        if done {
            break;
        }
    }
    if line.last() == Some(&b'\n') {
        line.pop();
        if line.last() == Some(&b'\r') {
            line.pop();
        }
    }
    if let Some(max) = maximum
        && line.len() > max
    {
        return Err(fail(
            "output-limit",
            "Workspace service output exceeded limit",
        ));
    }
    Ok(line)
}

struct ProcessGroup(#[cfg(unix)] Option<rustix::process::Pid>);

impl Drop for ProcessGroup {
    fn drop(&mut self) {
        #[cfg(unix)]
        if let Some(pid) = self.0 {
            let _ = rustix::process::kill_process_group(pid, rustix::process::Signal::KILL);
        }
    }
}

struct KillGroupOnDrop {
    #[cfg(unix)]
    pid: Option<rustix::process::Pid>,
    armed: bool,
}

impl KillGroupOnDrop {
    fn kill_now(&self) {
        #[cfg(unix)]
        if let Some(pid) = self.pid {
            let _ = rustix::process::kill_process_group(pid, rustix::process::Signal::KILL);
        }
    }
}

impl Drop for KillGroupOnDrop {
    fn drop(&mut self) {
        if self.armed {
            self.kill_now();
        }
    }
}
