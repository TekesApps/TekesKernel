# workspace-service::process

[Package atlas](index.md) · [Source](../../src/process.rs)

## Declarations

Visibility is the declaration spelling; trait members and reexports require their enclosing interface. `cfg` is not evaluated.

| Symbol | Kind | Visibility | Test / cfg |
|---|---|---|---|
| [workspace-service::process::MAX_DEFAULT_REQUEST_BYTES](../../src/process.rs#L13) | const_item | `private` |  |
| [workspace-service::process::MAX_WRITE_REQUEST_BYTES](../../src/process.rs#L14) | const_item | `private` |  |
| [workspace-service::process::MAX_DEFAULT_RESPONSE_BYTES](../../src/process.rs#L15) | const_item | `private` |  |
| [workspace-service::process::MAX_STDERR_BYTES](../../src/process.rs#L16) | const_item | `private` |  |
| [workspace-service::process::read_bounded](../../src/process.rs#L18) | function_item | `private` |  |
| [workspace-service::process::prepare_request](../../src/process.rs#L30) | function_item | `private` |  |
| [workspace-service::process::parse_envelope](../../src/process.rs#L45) | function_item | `private` |  |
| [workspace-service::process::spawn_child](../../src/process.rs#L63) | function_item | `private` |  |
| [workspace-service::process::invoke](../../src/process.rs#L95) | function_item | `pub` |  |
| [workspace-service::process::invoke_with_authority](../../src/process.rs#L105) | function_item | `pub` |  |
| [workspace-service::process::PersistentWorkspaceService](../../src/process.rs#L168) | struct_item | `pub` |  |
| [workspace-service::process::WorkspaceServiceSession](../../src/process.rs#L176) | type_item | `pub` |  |
| [workspace-service::process::SessionInner](../../src/process.rs#L178) | struct_item | `private` |  |
| [workspace-service::process::PersistentWorkspaceService::spawn](../../src/process.rs#L186) | function_item | `pub` |  |
| [workspace-service::process::PersistentWorkspaceService::spawn_with_authority](../../src/process.rs#L190) | function_item | `pub` |  |
| [workspace-service::process::PersistentWorkspaceService::pid](../../src/process.rs#L214) | function_item | `pub` |  |
| [workspace-service::process::PersistentWorkspaceService::call](../../src/process.rs#L218) | function_item | `pub` |  |
| [workspace-service::process::PersistentWorkspaceService::shutdown](../../src/process.rs#L289) | function_item | `pub` |  |
| [workspace-service::process::terminate_session](../../src/process.rs#L308) | function_item | `private` |  |
| [workspace-service::process::read_line_bounded](../../src/process.rs#L315) | function_item | `private` |  |
| [workspace-service::process::ProcessGroup](../../src/process.rs#L366) | struct_item | `private` |  |
| [workspace-service::process::ProcessGroup::drop](../../src/process.rs#L369) | function_item | `private` |  |
| [workspace-service::process::KillGroupOnDrop](../../src/process.rs#L377) | struct_item | `private` |  |
| [workspace-service::process::KillGroupOnDrop::kill_now](../../src/process.rs#L384) | function_item | `private` |  |
| [workspace-service::process::KillGroupOnDrop::drop](../../src/process.rs#L393) | function_item | `private` |  |

## Imports / reexports

| Local name | Source path | Visibility |
|---|---|---|
| `Path` | `std::path::Path` | `private` |
| `Stdio` | `std::process::Stdio` | `private` |
| `Duration` | `std::time::Duration` | `private` |
| `Value` | `serde_json::Value` | `private` |
| `AsyncBufRead` | `tokio::io::AsyncBufRead` | `private` |
| `AsyncBufReadExt` | `tokio::io::AsyncBufReadExt` | `private` |
| `AsyncRead` | `tokio::io::AsyncRead` | `private` |
| `AsyncReadExt` | `tokio::io::AsyncReadExt` | `private` |
| `AsyncWriteExt` | `tokio::io::AsyncWriteExt` | `private` |
| `BufReader` | `tokio::io::BufReader` | `private` |
| `Child` | `tokio::process::Child` | `private` |
| `ChildStderr` | `tokio::process::ChildStderr` | `private` |
| `ChildStdin` | `tokio::process::ChildStdin` | `private` |
| `ChildStdout` | `tokio::process::ChildStdout` | `private` |
| `Command` | `tokio::process::Command` | `private` |
| `Mutex` | `tokio::sync::Mutex` | `private` |
| `Failure` | `crate::Failure` | `private` |
| `fail` | `crate::fail` | `private` |

## Module declarations

| Module | Visibility | Attributes |
|---|---|---|

## Function call graphs

Edges below are syntactically resolved calls only, including private functions. Graphs partition callers into groups of 20; they are not execution order. All unresolved sites are listed below and in the JSON inventory.

<details><summary>Functions 1–16: 16 direct edges</summary>

```mermaid
flowchart TD
  n0["workspace-service::fail"]
  n1["workspace-service::process::invoke_with_authority"]
  n2["workspace-service::process::PersistentWorkspaceService::spawn"]
  n3["workspace-service::process::read_bounded"]
  n4["workspace-service::process::PersistentWorkspaceService::spawn_with_authority"]
  n5["workspace-service::process::PersistentWorkspaceService::pid"]
  n6["workspace-service::process::PersistentWorkspaceService::call"]
  n7["workspace-service::process::PersistentWorkspaceService::shutdown"]
  n8["workspace-service::process::terminate_session"]
  n9["workspace-service::process::prepare_request"]
  n10["workspace-service::process::read_line_bounded"]
  n11["workspace-service::process::ProcessGroup::drop"]
  n12["workspace-service::process::KillGroupOnDrop::kill_now"]
  n13["workspace-service::process::KillGroupOnDrop::drop"]
  n14["workspace-service::process::parse_envelope"]
  n15["workspace-service::process::spawn_child"]
  n16["workspace-service::process::invoke"]
  n1 --> n0
  n1 --> n9
  n1 --> n14
  n1 --> n15
  n2 --> n4
  n3 --> n0
  n4 --> n15
  n6 --> n0
  n6 --> n8
  n6 --> n9
  n6 --> n10
  n6 --> n14
  n9 --> n0
  n10 --> n0
  n14 --> n0
  n16 --> n1
```

</details>

## Call sites

Includes test functions (marked in declarations). Receiver-type-required sites need type analysis/manual tracing. Calls in closures are attributed to their enclosing function; their occurrence here does not mean the closure executes immediately.

| Caller | Callee expression | Source lines | Target / classification |
|---|---|---|---|
| `read_bounded` | `Vec::new` | [19](../../src/process.rs#L19) | external-constructor-callback-or-unresolved |
| `read_bounded` | `reader.take(maximum + 1).read_to_end` | [20](../../src/process.rs#L20) | receiver-type-required |
| `read_bounded` | `reader.take` | [20](../../src/process.rs#L20) | receiver-type-required |
| `read_bounded` | `bytes.len` | [21](../../src/process.rs#L21) | receiver-type-required |
| `read_bounded` | `Err` | [22](../../src/process.rs#L22) | external-constructor-callback-or-unresolved |
| `read_bounded` | `fail` | [22](../../src/process.rs#L22) | [workspace-service::fail](../../src/lib.rs#L24) |
| `read_bounded` | `Ok` | [27](../../src/process.rs#L27) | external-constructor-callback-or-unresolved |
| `prepare_request` | `request["maxBytes"].as_u64` | [31](../../src/process.rs#L31) | receiver-type-required |
| `prepare_request` | `Some` | [31](../../src/process.rs#L31) | external-constructor-callback-or-unresolved |
| `prepare_request` | `serde_json::to_vec(&serde_json::json!({"method":method,"request":request}))         .map_err` | [32](../../src/process.rs#L32) | receiver-type-required |
| `prepare_request` | `serde_json::to_vec` | [32](../../src/process.rs#L32) | external-constructor-callback-or-unresolved |
| `prepare_request` | `fail` | [33](../../src/process.rs#L33), [40](../../src/process.rs#L40) | [workspace-service::fail](../../src/lib.rs#L24) |
| `prepare_request` | `error.to_string` | [33](../../src/process.rs#L33) | receiver-type-required |
| `prepare_request` | `input.len` | [39](../../src/process.rs#L39) | receiver-type-required |
| `prepare_request` | `Err` | [40](../../src/process.rs#L40) | external-constructor-callback-or-unresolved |
| `prepare_request` | `Ok` | [42](../../src/process.rs#L42) | external-constructor-callback-or-unresolved |
| `parse_envelope` | `serde_json::from_slice(bytes).map_err` | [46](../../src/process.rs#L46) | receiver-type-required |
| `parse_envelope` | `serde_json::from_slice` | [46](../../src/process.rs#L46) | external-constructor-callback-or-unresolved |
| `parse_envelope` | `fail` | [47](../../src/process.rs#L47), [55](../../src/process.rs#L55) | [workspace-service::fail](../../src/lib.rs#L24) |
| `parse_envelope` | `envelope.is_object` | [52](../../src/process.rs#L52) | receiver-type-required |
| `parse_envelope` | `envelope.get("result").is_some` | [53](../../src/process.rs#L53) | receiver-type-required |
| `parse_envelope` | `envelope.get` | [53](../../src/process.rs#L53) | receiver-type-required |
| `parse_envelope` | `envelope.get("error").is_some` | [53](../../src/process.rs#L53) | receiver-type-required |
| `parse_envelope` | `Err` | [55](../../src/process.rs#L55) | external-constructor-callback-or-unresolved |
| `parse_envelope` | `Ok` | [60](../../src/process.rs#L60) | external-constructor-callback-or-unresolved |
| `spawn_child` | `Command::new` | [69](../../src/process.rs#L69) | external-constructor-callback-or-unresolved |
| `spawn_child` | `command.arg("--root").arg` | [70](../../src/process.rs#L70) | receiver-type-required |
| `spawn_child` | `command.arg` | [70](../../src/process.rs#L70), [72](../../src/process.rs#L72), [75](../../src/process.rs#L75) | receiver-type-required |
| `spawn_child` | `command.arg("--authority-file").arg` | [72](../../src/process.rs#L72) | receiver-type-required |
| `spawn_child` | `command.process_group` | [78](../../src/process.rs#L78) | receiver-type-required |
| `spawn_child` | `command         .stdin(Stdio::piped())         .stdout(Stdio::piped())         .stderr(Stdio::piped())         .kill_on_drop(true)         .spawn` | [79](../../src/process.rs#L79) | receiver-type-required |
| `spawn_child` | `command         .stdin(Stdio::piped())         .stdout(Stdio::piped())         .stderr(Stdio::piped())         .kill_on_drop` | [79](../../src/process.rs#L79) | receiver-type-required |
| `spawn_child` | `command         .stdin(Stdio::piped())         .stdout(Stdio::piped())         .stderr` | [79](../../src/process.rs#L79) | receiver-type-required |
| `spawn_child` | `command         .stdin(Stdio::piped())         .stdout` | [79](../../src/process.rs#L79) | receiver-type-required |
| `spawn_child` | `command         .stdin` | [79](../../src/process.rs#L79) | receiver-type-required |
| `spawn_child` | `Stdio::piped` | [80](../../src/process.rs#L80), [81](../../src/process.rs#L81), [82](../../src/process.rs#L82) | external-constructor-callback-or-unresolved |
| `spawn_child` | `child.id` | [85](../../src/process.rs#L85) | receiver-type-required |
| `spawn_child` | `ProcessGroup` | [86](../../src/process.rs#L86) | external-constructor-callback-or-unresolved |
| `spawn_child` | `pid.and_then` | [88](../../src/process.rs#L88) | receiver-type-required |
| `spawn_child` | `rustix::process::Pid::from_raw` | [88](../../src/process.rs#L88) | external-constructor-callback-or-unresolved |
| `spawn_child` | `Ok` | [90](../../src/process.rs#L90) | external-constructor-callback-or-unresolved |
| `invoke` | `invoke_with_authority` | [102](../../src/process.rs#L102) | [workspace-service::process::invoke_with_authority](../../src/process.rs#L105) |
| `invoke_with_authority` | `prepare_request` | [113](../../src/process.rs#L113) | [workspace-service::process::prepare_request](../../src/process.rs#L30) |
| `invoke_with_authority` | `spawn_child` | [114](../../src/process.rs#L114) | [workspace-service::process::spawn_child](../../src/process.rs#L63) |
| `invoke_with_authority` | `child.stdin.take().expect` | [117](../../src/process.rs#L117) | receiver-type-required |
| `invoke_with_authority` | `child.stdin.take` | [117](../../src/process.rs#L117) | receiver-type-required |
| `invoke_with_authority` | `child.stdout.take().expect` | [118](../../src/process.rs#L118) | receiver-type-required |
| `invoke_with_authority` | `child.stdout.take` | [118](../../src/process.rs#L118) | receiver-type-required |
| `invoke_with_authority` | `child.stderr.take().expect` | [119](../../src/process.rs#L119) | receiver-type-required |
| `invoke_with_authority` | `child.stderr.take` | [119](../../src/process.rs#L119) | receiver-type-required |
| `invoke_with_authority` | `tokio::time::timeout` | [120](../../src/process.rs#L120) | external-constructor-callback-or-unresolved |
| `invoke_with_authority` | `child.kill` | [146](../../src/process.rs#L146) | receiver-type-required |
| `invoke_with_authority` | `child.wait` | [147](../../src/process.rs#L147) | receiver-type-required |
| `invoke_with_authority` | `Err` | [148](../../src/process.rs#L148), [155](../../src/process.rs#L155) | external-constructor-callback-or-unresolved |
| `invoke_with_authority` | `fail` | [150](../../src/process.rs#L150), [155](../../src/process.rs#L155) | [workspace-service::fail](../../src/lib.rs#L24) |
| `invoke_with_authority` | `exit.success` | [154](../../src/process.rs#L154) | receiver-type-required |
| `invoke_with_authority` | `parse_envelope` | [163](../../src/process.rs#L163) | [workspace-service::process::parse_envelope](../../src/process.rs#L45) |
| `spawn` | `Self::spawn_with_authority` | [187](../../src/process.rs#L187) | [workspace-service::process::PersistentWorkspaceService::spawn_with_authority](../../src/process.rs#L190) |
| `spawn_with_authority` | `spawn_child` | [196](../../src/process.rs#L196) | [workspace-service::process::spawn_child](../../src/process.rs#L63) |
| `spawn_with_authority` | `child.stdin.take().expect` | [197](../../src/process.rs#L197) | receiver-type-required |
| `spawn_with_authority` | `child.stdin.take` | [197](../../src/process.rs#L197) | receiver-type-required |
| `spawn_with_authority` | `BufReader::new` | [198](../../src/process.rs#L198) | external-constructor-callback-or-unresolved |
| `spawn_with_authority` | `child.stdout.take().expect` | [198](../../src/process.rs#L198) | receiver-type-required |
| `spawn_with_authority` | `child.stdout.take` | [198](../../src/process.rs#L198) | receiver-type-required |
| `spawn_with_authority` | `child.stderr.take().expect` | [199](../../src/process.rs#L199) | receiver-type-required |
| `spawn_with_authority` | `child.stderr.take` | [199](../../src/process.rs#L199) | receiver-type-required |
| `spawn_with_authority` | `Ok` | [200](../../src/process.rs#L200) | external-constructor-callback-or-unresolved |
| `spawn_with_authority` | `Mutex::new` | [205](../../src/process.rs#L205) | external-constructor-callback-or-unresolved |
| `spawn_with_authority` | `Some` | [205](../../src/process.rs#L205) | external-constructor-callback-or-unresolved |
| `call` | `prepare_request` | [224](../../src/process.rs#L224) | [workspace-service::process::prepare_request](../../src/process.rs#L30) |
| `call` | `input.push` | [225](../../src/process.rs#L225) | receiver-type-required |
| `call` | `self.inner.lock` | [227](../../src/process.rs#L227) | receiver-type-required |
| `call` | `guard.take` | [228](../../src/process.rs#L228) | receiver-type-required |
| `call` | `Err` | [229](../../src/process.rs#L229), [257](../../src/process.rs#L257), [271](../../src/process.rs#L271), [280](../../src/process.rs#L280), [284](../../src/process.rs#L284) | external-constructor-callback-or-unresolved |
| `call` | `fail` | [229](../../src/process.rs#L229), [271](../../src/process.rs#L271), [284](../../src/process.rs#L284) | [workspace-service::fail](../../src/lib.rs#L24) |
| `call` | `(!complete_file).then_some` | [240](../../src/process.rs#L240) | receiver-type-required |
| `call` | `tokio::time::timeout` | [241](../../src/process.rs#L241), [262](../../src/process.rs#L262) | external-constructor-callback-or-unresolved |
| `call` | `session.stdin.write_all` | [242](../../src/process.rs#L242) | receiver-type-required |
| `call` | `session.stdin.flush` | [243](../../src/process.rs#L243) | receiver-type-required |
| `call` | `read_line_bounded` | [244](../../src/process.rs#L244) | [workspace-service::process::read_line_bounded](../../src/process.rs#L315) |
| `call` | `parse_envelope` | [249](../../src/process.rs#L249) | [workspace-service::process::parse_envelope](../../src/process.rs#L45) |
| `call` | `Some` | [252](../../src/process.rs#L252) | external-constructor-callback-or-unresolved |
| `call` | `Ok` | [253](../../src/process.rs#L253) | external-constructor-callback-or-unresolved |
| `call` | `terminate_session` | [256](../../src/process.rs#L256), [269](../../src/process.rs#L269), [283](../../src/process.rs#L283) | [workspace-service::process::terminate_session](../../src/process.rs#L308) |
| `call` | `Vec::new` | [261](../../src/process.rs#L261) | external-constructor-callback-or-unresolved |
| `call` | `Duration::from_millis` | [263](../../src/process.rs#L263) | external-constructor-callback-or-unresolved |
| `call` | `(&mut session.stderr)                         .take(MAX_STDERR_BYTES)                         .read_to_end` | [264](../../src/process.rs#L264) | receiver-type-required |
| `call` | `(&mut session.stderr)                         .take` | [264](../../src/process.rs#L264) | receiver-type-required |
| `call` | `stderr_bytes.is_empty` | [270](../../src/process.rs#L270) | receiver-type-required |
| `shutdown` | `self.inner.lock` | [290](../../src/process.rs#L290) | receiver-type-required |
| `shutdown` | `guard.take` | [291](../../src/process.rs#L291) | receiver-type-required |
| `shutdown` | `drop` | [292](../../src/process.rs#L292) | external-constructor-callback-or-unresolved |
| `shutdown` | `tokio::time::timeout(Duration::from_millis(500), session.child.wait())                 .await                 .is_ok_and` | [293](../../src/process.rs#L293) | receiver-type-required |
| `shutdown` | `tokio::time::timeout` | [293](../../src/process.rs#L293) | external-constructor-callback-or-unresolved |
| `shutdown` | `Duration::from_millis` | [293](../../src/process.rs#L293) | external-constructor-callback-or-unresolved |
| `shutdown` | `session.child.wait` | [293](../../src/process.rs#L293), [302](../../src/process.rs#L302) | receiver-type-required |
| `shutdown` | `res.is_ok` | [295](../../src/process.rs#L295) | receiver-type-required |
| `shutdown` | `rustix::process::kill_process_group` | [299](../../src/process.rs#L299) | external-constructor-callback-or-unresolved |
| `shutdown` | `session.child.kill` | [301](../../src/process.rs#L301) | receiver-type-required |
| `terminate_session` | `on_cancel.kill_now` | [309](../../src/process.rs#L309) | receiver-type-required |
| `terminate_session` | `session.child.kill` | [311](../../src/process.rs#L311) | receiver-type-required |
| `terminate_session` | `session.child.wait` | [312](../../src/process.rs#L312) | receiver-type-required |
| `read_line_bounded` | `Vec::new` | [319](../../src/process.rs#L319) | external-constructor-callback-or-unresolved |
| `read_line_bounded` | `reader.fill_buf` | [321](../../src/process.rs#L321) | receiver-type-required |
| `read_line_bounded` | `available.is_empty` | [322](../../src/process.rs#L322) | receiver-type-required |
| `read_line_bounded` | `line.is_empty` | [323](../../src/process.rs#L323) | receiver-type-required |
| `read_line_bounded` | `Err` | [324](../../src/process.rs#L324), [338](../../src/process.rs#L338), [358](../../src/process.rs#L358) | external-constructor-callback-or-unresolved |
| `read_line_bounded` | `fail` | [324](../../src/process.rs#L324), [338](../../src/process.rs#L338), [358](../../src/process.rs#L358) | [workspace-service::fail](../../src/lib.rs#L24) |
| `read_line_bounded` | `available.iter().position` | [331](../../src/process.rs#L331) | receiver-type-required |
| `read_line_bounded` | `available.iter` | [331](../../src/process.rs#L331) | receiver-type-required |
| `read_line_bounded` | `available.len` | [333](../../src/process.rs#L333) | receiver-type-required |
| `read_line_bounded` | `line.len` | [336](../../src/process.rs#L336), [356](../../src/process.rs#L356) | receiver-type-required |
| `read_line_bounded` | `line.extend_from_slice` | [343](../../src/process.rs#L343) | receiver-type-required |
| `read_line_bounded` | `reader.consume` | [344](../../src/process.rs#L344) | receiver-type-required |
| `read_line_bounded` | `line.last` | [349](../../src/process.rs#L349), [351](../../src/process.rs#L351) | receiver-type-required |
| `read_line_bounded` | `Some` | [349](../../src/process.rs#L349), [351](../../src/process.rs#L351) | external-constructor-callback-or-unresolved |
| `read_line_bounded` | `line.pop` | [350](../../src/process.rs#L350), [352](../../src/process.rs#L352) | receiver-type-required |
| `read_line_bounded` | `Ok` | [363](../../src/process.rs#L363) | external-constructor-callback-or-unresolved |
| `drop` | `rustix::process::kill_process_group` | [372](../../src/process.rs#L372) | external-constructor-callback-or-unresolved |
| `kill_now` | `rustix::process::kill_process_group` | [387](../../src/process.rs#L387) | external-constructor-callback-or-unresolved |
| `drop` | `self.kill_now` | [395](../../src/process.rs#L395) | receiver-type-required |
