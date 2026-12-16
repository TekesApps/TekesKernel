use serde::Deserialize;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};

const MAX_WRITE_REQUEST_BYTES: usize = 8 * 1024 * 1024;
const MAX_REQUEST_BYTES: usize = 1024 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    method: String,
    request: Value,
}

struct Options {
    root: PathBuf,
    authority_file: Option<PathBuf>,
    serve: bool,
}

enum LineOutcome {
    Eof,
    Line(Vec<u8>),
    TooLarge,
}

fn usage() -> ! {
    eprintln!(
        "usage: tekes-workspace-service --root REGISTERED_ROOT [--authority-file PATH] [--serve]"
    );
    std::process::exit(64);
}

fn parse_args() -> Options {
    let mut args = std::env::args_os().skip(1);
    let mut root: Option<PathBuf> = None;
    let mut authority_file: Option<PathBuf> = None;
    let mut serve = false;

    while let Some(arg) = args.next() {
        if arg == "--root" {
            if root.is_some() {
                usage();
            }
            root = Some(PathBuf::from(args.next().unwrap_or_else(|| usage())));
        } else if arg == "--authority-file" {
            if authority_file.is_some() {
                usage();
            }
            authority_file = Some(PathBuf::from(args.next().unwrap_or_else(|| usage())));
        } else if arg == "--serve" {
            if serve {
                usage();
            }
            serve = true;
        } else {
            usage();
        }
    }

    let Some(root) = root else {
        usage();
    };
    Options {
        root,
        authority_file,
        serve,
    }
}

fn load_authority(
    authority_file: Option<&Path>,
) -> Result<Option<workspace_service::git::MutationAuthority>, String> {
    match authority_file {
        Some(path) => {
            let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
            let authority = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
            Ok(Some(authority))
        }
        None => Ok(None),
    }
}

fn dispatch_request(
    root: &Path,
    authority: Option<&workspace_service::git::MutationAuthority>,
    runtime: &mut Option<tokio::runtime::Runtime>,
    raw: &[u8],
) -> Result<Value, String> {
    let envelope: Request = serde_json::from_slice(raw).map_err(|e| e.to_string())?;
    if envelope.method != "filesWrite" && raw.len() > MAX_REQUEST_BYTES {
        return Err("Request too large".into());
    }
    let result = if envelope.method == "filesWrite" {
        let request = serde_json::from_value(envelope.request).map_err(|e| e.to_string())?;
        workspace_service::write::execute(root, request, authority)
    } else if envelope.method.starts_with("git") {
        let request = serde_json::from_value(envelope.request).map_err(|e| e.to_string())?;
        let rt = match runtime {
            Some(rt) => rt,
            None => {
                let built = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(|e| e.to_string())?;
                runtime.insert(built)
            }
        };
        rt.block_on(async {
            if ["gitCommit", "gitPush", "gitChangeBranch"].contains(&envelope.method.as_str()) {
                workspace_service::git::mutate(root, &envelope.method, request, authority).await
            } else {
                workspace_service::git::query(root, &envelope.method, request).await
            }
        })
    } else if [
        "turnChanges",
        "recordTurnEdit",
        "prepareTurnEdit",
        "abortTurnEdit",
    ]
    .contains(&envelope.method.as_str())
    {
        let request = serde_json::from_value(envelope.request).map_err(|e| e.to_string())?;
        match authority {
            Some(authority) => workspace_service::turn::execute_with_roots(
                &authority.state_root,
                root,
                &authority.workspace_roots,
                &envelope.method,
                request,
            ),
            None => Err(workspace_service::Failure {
                code: "unavailable",
                message: "Missing parent service state authority".into(),
            }),
        }
    } else {
        let request = serde_json::from_value(envelope.request).map_err(|e| e.to_string())?;
        workspace_service::files(root, &envelope.method, request)
    };
    Ok(match result {
        Ok(value) => json!({"result":value}),
        Err(error) => json!({"error":error}),
    })
}

fn invalid_request_envelope(message: String) -> Value {
    json!({"error":{"code":"invalid-request","message":message}})
}

fn read_ndjson_line<R: BufRead>(reader: &mut R, max_bytes: usize) -> std::io::Result<LineOutcome> {
    let mut buf = Vec::new();
    let mut too_large = false;
    loop {
        let available = reader.fill_buf()?;
        if available.is_empty() {
            if buf.is_empty() && !too_large {
                return Ok(LineOutcome::Eof);
            }
            break;
        }
        if let Some(pos) = available.iter().position(|&b| b == b'\n') {
            if !too_large {
                if buf.len() + pos > max_bytes + 1 {
                    too_large = true;
                    buf.clear();
                } else {
                    buf.extend_from_slice(&available[..pos]);
                }
            }
            reader.consume(pos + 1);
            break;
        }
        let len = available.len();
        if !too_large {
            if buf.len() + len > max_bytes + 1 {
                too_large = true;
                buf.clear();
            } else {
                buf.extend_from_slice(available);
            }
        }
        reader.consume(len);
    }
    if too_large {
        return Ok(LineOutcome::TooLarge);
    }
    if buf.last() == Some(&b'\r') {
        buf.pop();
    }
    if buf.len() > max_bytes {
        return Ok(LineOutcome::TooLarge);
    }
    Ok(LineOutcome::Line(buf))
}

fn run_oneshot(options: &Options) {
    let mut input = Vec::new();
    let mut runtime = None;
    let result: Result<Value, String> = (|| {
        std::io::stdin()
            .take(MAX_WRITE_REQUEST_BYTES as u64 + 1)
            .read_to_end(&mut input)
            .map_err(|e| e.to_string())?;
        if input.len() > MAX_WRITE_REQUEST_BYTES {
            return Err("Request too large".into());
        }
        let authority = load_authority(options.authority_file.as_deref())?;
        dispatch_request(&options.root, authority.as_ref(), &mut runtime, &input)
    })();
    let value = result.unwrap_or_else(invalid_request_envelope);
    let output = serde_json::to_vec(&value).expect("JSON response");
    if std::io::stdout().write_all(&output).is_err() {
        std::process::exit(74);
    }
}

fn run_serve(options: &Options) {
    let authority = load_authority(options.authority_file.as_deref());
    let mut runtime = Some(
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("tokio runtime"),
    );
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut reader = BufReader::new(stdin.lock());
    let mut writer = stdout.lock();

    loop {
        let outcome = match read_ndjson_line(&mut reader, MAX_WRITE_REQUEST_BYTES) {
            Ok(outcome) => outcome,
            Err(error) => {
                let value = invalid_request_envelope(error.to_string());
                let output = serde_json::to_vec(&value).expect("JSON response");
                let _ = writer.write_all(&output);
                let _ = writer.write_all(b"\n");
                let _ = writer.flush();
                std::process::exit(74);
            }
        };
        let value = match outcome {
            LineOutcome::Eof => break,
            LineOutcome::TooLarge => invalid_request_envelope("Request too large".into()),
            LineOutcome::Line(line) => match &authority {
                Ok(authority) => {
                    dispatch_request(&options.root, authority.as_ref(), &mut runtime, &line)
                        .unwrap_or_else(invalid_request_envelope)
                }
                Err(message) => invalid_request_envelope(message.clone()),
            },
        };
        let output = serde_json::to_vec(&value).expect("JSON response");
        if writer.write_all(&output).is_err()
            || writer.write_all(b"\n").is_err()
            || writer.flush().is_err()
        {
            std::process::exit(74);
        }
    }
}

fn main() {
    // This executable is an internal child protocol, not a public root-authority API.
    let options = parse_args();
    if options.serve {
        run_serve(&options);
    } else {
        run_oneshot(&options);
    }
}
