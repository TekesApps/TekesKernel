# workspace-service::main

[Package atlas](index.md) · [Source](../../src/main.rs)

## Declarations

Visibility is the declaration spelling; trait members and reexports require their enclosing interface. `cfg` is not evaluated.

| Symbol | Kind | Visibility | Test / cfg |
|---|---|---|---|
| [workspace-service::main::MAX_WRITE_REQUEST_BYTES](../../src/main.rs#L6) | const_item | `private` |  |
| [workspace-service::main::MAX_REQUEST_BYTES](../../src/main.rs#L7) | const_item | `private` |  |
| [workspace-service::main::Request](../../src/main.rs#L11) | struct_item | `private` |  |
| [workspace-service::main::Options](../../src/main.rs#L16) | struct_item | `private` |  |
| [workspace-service::main::LineOutcome](../../src/main.rs#L22) | enum_item | `private` |  |
| [workspace-service::main::usage](../../src/main.rs#L28) | function_item | `private` |  |
| [workspace-service::main::parse_args](../../src/main.rs#L35) | function_item | `private` |  |
| [workspace-service::main::load_authority](../../src/main.rs#L72) | function_item | `private` |  |
| [workspace-service::main::dispatch_request](../../src/main.rs#L85) | function_item | `private` |  |
| [workspace-service::main::invalid_request_envelope](../../src/main.rs#L149) | function_item | `private` |  |
| [workspace-service::main::read_ndjson_line](../../src/main.rs#L153) | function_item | `private` |  |
| [workspace-service::main::run_oneshot](../../src/main.rs#L199) | function_item | `private` |  |
| [workspace-service::main::run_serve](../../src/main.rs#L220) | function_item | `private` |  |
| [workspace-service::main::main](../../src/main.rs#L266) | function_item | `private` |  |

## Imports / reexports

| Local name | Source path | Visibility |
|---|---|---|
| `Deserialize` | `serde::Deserialize` | `private` |
| `Value` | `serde_json::Value` | `private` |
| `json` | `serde_json::json` | `private` |
| `BufRead` | `std::io::BufRead` | `private` |
| `BufReader` | `std::io::BufReader` | `private` |
| `Read` | `std::io::Read` | `private` |
| `Write` | `std::io::Write` | `private` |
| `Path` | `std::path::Path` | `private` |
| `PathBuf` | `std::path::PathBuf` | `private` |

## Module declarations

| Module | Visibility | Attributes |
|---|---|---|

## Function call graphs

Edges below are syntactically resolved calls only, including private functions. Graphs partition callers into groups of 20; they are not execution order. All unresolved sites are listed below and in the JSON inventory.

<details><summary>Functions 1–9: 15 direct edges</summary>

```mermaid
flowchart TD
  n0["workspace-service::git::query"]
  n1["workspace-service::git::mutate"]
  n2["workspace-service::files"]
  n3["workspace-service::main::invalid_request_envelope"]
  n4["workspace-service::main::read_ndjson_line"]
  n5["workspace-service::main::run_oneshot"]
  n6["workspace-service::main::run_serve"]
  n7["workspace-service::main::main"]
  n8["workspace-service::main::usage"]
  n9["workspace-service::main::parse_args"]
  n10["workspace-service::main::load_authority"]
  n11["workspace-service::main::dispatch_request"]
  n12["workspace-service::turn::execute_with_roots"]
  n13["workspace-service::write::execute"]
  n5 --> n10
  n5 --> n11
  n6 --> n3
  n6 --> n4
  n6 --> n10
  n6 --> n11
  n7 --> n5
  n7 --> n6
  n7 --> n9
  n9 --> n8
  n11 --> n0
  n11 --> n1
  n11 --> n2
  n11 --> n12
  n11 --> n13
```

</details>

## Call sites

Includes test functions (marked in declarations). Receiver-type-required sites need type analysis/manual tracing. Calls in closures are attributed to their enclosing function; their occurrence here does not mean the closure executes immediately.

| Caller | Callee expression | Source lines | Target / classification |
|---|---|---|---|
| `usage` | `std::process::exit` | [32](../../src/main.rs#L32) | external-constructor-callback-or-unresolved |
| `parse_args` | `std::env::args_os().skip` | [36](../../src/main.rs#L36) | receiver-type-required |
| `parse_args` | `std::env::args_os` | [36](../../src/main.rs#L36) | external-constructor-callback-or-unresolved |
| `parse_args` | `args.next` | [41](../../src/main.rs#L41), [46](../../src/main.rs#L46), [51](../../src/main.rs#L51) | receiver-type-required |
| `parse_args` | `root.is_some` | [43](../../src/main.rs#L43) | receiver-type-required |
| `parse_args` | `usage` | [44](../../src/main.rs#L44), [46](../../src/main.rs#L46), [49](../../src/main.rs#L49), [51](../../src/main.rs#L51), [54](../../src/main.rs#L54), [58](../../src/main.rs#L58), [63](../../src/main.rs#L63) | [workspace-service::main::usage](../../src/main.rs#L28) |
| `parse_args` | `Some` | [46](../../src/main.rs#L46), [51](../../src/main.rs#L51) | external-constructor-callback-or-unresolved |
| `parse_args` | `PathBuf::from` | [46](../../src/main.rs#L46), [51](../../src/main.rs#L51) | external-constructor-callback-or-unresolved |
| `parse_args` | `args.next().unwrap_or_else` | [46](../../src/main.rs#L46), [51](../../src/main.rs#L51) | receiver-type-required |
| `parse_args` | `authority_file.is_some` | [48](../../src/main.rs#L48) | receiver-type-required |
| `load_authority` | `std::fs::read(path).map_err` | [77](../../src/main.rs#L77) | receiver-type-required |
| `load_authority` | `std::fs::read` | [77](../../src/main.rs#L77) | external-constructor-callback-or-unresolved |
| `load_authority` | `e.to_string` | [77](../../src/main.rs#L77), [78](../../src/main.rs#L78) | receiver-type-required |
| `load_authority` | `serde_json::from_slice(&bytes).map_err` | [78](../../src/main.rs#L78) | receiver-type-required |
| `load_authority` | `serde_json::from_slice` | [78](../../src/main.rs#L78) | external-constructor-callback-or-unresolved |
| `load_authority` | `Ok` | [79](../../src/main.rs#L79), [81](../../src/main.rs#L81) | external-constructor-callback-or-unresolved |
| `load_authority` | `Some` | [79](../../src/main.rs#L79) | external-constructor-callback-or-unresolved |
| `dispatch_request` | `serde_json::from_slice(raw).map_err` | [91](../../src/main.rs#L91) | receiver-type-required |
| `dispatch_request` | `serde_json::from_slice` | [91](../../src/main.rs#L91) | external-constructor-callback-or-unresolved |
| `dispatch_request` | `e.to_string` | [91](../../src/main.rs#L91), [96](../../src/main.rs#L96), [99](../../src/main.rs#L99), [106](../../src/main.rs#L106), [125](../../src/main.rs#L125), [140](../../src/main.rs#L140) | receiver-type-required |
| `dispatch_request` | `raw.len` | [92](../../src/main.rs#L92) | receiver-type-required |
| `dispatch_request` | `Err` | [93](../../src/main.rs#L93), [134](../../src/main.rs#L134) | external-constructor-callback-or-unresolved |
| `dispatch_request` | `"Request too large".into` | [93](../../src/main.rs#L93) | receiver-type-required |
| `dispatch_request` | `serde_json::from_value(envelope.request).map_err` | [96](../../src/main.rs#L96), [99](../../src/main.rs#L99), [125](../../src/main.rs#L125), [140](../../src/main.rs#L140) | receiver-type-required |
| `dispatch_request` | `serde_json::from_value` | [96](../../src/main.rs#L96), [99](../../src/main.rs#L99), [125](../../src/main.rs#L125), [140](../../src/main.rs#L140) | external-constructor-callback-or-unresolved |
| `dispatch_request` | `workspace_service::write::execute` | [97](../../src/main.rs#L97) | [workspace-service::write::execute](../../src/write.rs#L31) |
| `dispatch_request` | `envelope.method.starts_with` | [98](../../src/main.rs#L98) | receiver-type-required |
| `dispatch_request` | `tokio::runtime::Builder::new_current_thread()                     .enable_all()                     .build()                     .map_err` | [103](../../src/main.rs#L103) | receiver-type-required |
| `dispatch_request` | `tokio::runtime::Builder::new_current_thread()                     .enable_all()                     .build` | [103](../../src/main.rs#L103) | receiver-type-required |
| `dispatch_request` | `tokio::runtime::Builder::new_current_thread()                     .enable_all` | [103](../../src/main.rs#L103) | receiver-type-required |
| `dispatch_request` | `tokio::runtime::Builder::new_current_thread` | [103](../../src/main.rs#L103) | external-constructor-callback-or-unresolved |
| `dispatch_request` | `runtime.insert` | [107](../../src/main.rs#L107) | receiver-type-required |
| `dispatch_request` | `rt.block_on` | [110](../../src/main.rs#L110) | receiver-type-required |
| `dispatch_request` | `["gitCommit", "gitPush", "gitChangeBranch"].contains` | [111](../../src/main.rs#L111) | receiver-type-required |
| `dispatch_request` | `envelope.method.as_str` | [111](../../src/main.rs#L111), [123](../../src/main.rs#L123) | receiver-type-required |
| `dispatch_request` | `workspace_service::git::mutate` | [112](../../src/main.rs#L112) | [workspace-service::git::mutate](../../src/git.rs#L845) |
| `dispatch_request` | `workspace_service::git::query` | [114](../../src/main.rs#L114) | [workspace-service::git::query](../../src/git.rs#L151) |
| `dispatch_request` | `[         "turnChanges",         "recordTurnEdit",         "prepareTurnEdit",         "abortTurnEdit",     ]     .contains` | [117](../../src/main.rs#L117) | receiver-type-required |
| `dispatch_request` | `workspace_service::turn::execute_with_roots` | [127](../../src/main.rs#L127) | [workspace-service::turn::execute_with_roots](../../src/turn.rs#L146) |
| `dispatch_request` | `"Missing parent service state authority".into` | [136](../../src/main.rs#L136) | receiver-type-required |
| `dispatch_request` | `workspace_service::files` | [141](../../src/main.rs#L141) | [workspace-service::files](../../src/lib.rs#L296) |
| `dispatch_request` | `Ok` | [143](../../src/main.rs#L143) | external-constructor-callback-or-unresolved |
| `read_ndjson_line` | `Vec::new` | [154](../../src/main.rs#L154) | external-constructor-callback-or-unresolved |
| `read_ndjson_line` | `reader.fill_buf` | [157](../../src/main.rs#L157) | receiver-type-required |
| `read_ndjson_line` | `available.is_empty` | [158](../../src/main.rs#L158) | receiver-type-required |
| `read_ndjson_line` | `buf.is_empty` | [159](../../src/main.rs#L159) | receiver-type-required |
| `read_ndjson_line` | `Ok` | [160](../../src/main.rs#L160), [188](../../src/main.rs#L188), [194](../../src/main.rs#L194), [196](../../src/main.rs#L196) | external-constructor-callback-or-unresolved |
| `read_ndjson_line` | `available.iter().position` | [164](../../src/main.rs#L164) | receiver-type-required |
| `read_ndjson_line` | `available.iter` | [164](../../src/main.rs#L164) | receiver-type-required |
| `read_ndjson_line` | `buf.len` | [166](../../src/main.rs#L166), [178](../../src/main.rs#L178), [193](../../src/main.rs#L193) | receiver-type-required |
| `read_ndjson_line` | `buf.clear` | [168](../../src/main.rs#L168), [180](../../src/main.rs#L180) | receiver-type-required |
| `read_ndjson_line` | `buf.extend_from_slice` | [170](../../src/main.rs#L170), [182](../../src/main.rs#L182) | receiver-type-required |
| `read_ndjson_line` | `reader.consume` | [173](../../src/main.rs#L173), [185](../../src/main.rs#L185) | receiver-type-required |
| `read_ndjson_line` | `available.len` | [176](../../src/main.rs#L176) | receiver-type-required |
| `read_ndjson_line` | `buf.last` | [190](../../src/main.rs#L190) | receiver-type-required |
| `read_ndjson_line` | `Some` | [190](../../src/main.rs#L190) | external-constructor-callback-or-unresolved |
| `read_ndjson_line` | `buf.pop` | [191](../../src/main.rs#L191) | receiver-type-required |
| `read_ndjson_line` | `LineOutcome::Line` | [196](../../src/main.rs#L196) | external-constructor-callback-or-unresolved |
| `run_oneshot` | `Vec::new` | [200](../../src/main.rs#L200) | external-constructor-callback-or-unresolved |
| `run_oneshot` | `(&#124;&#124; {         std::io::stdin()             .take(MAX_WRITE_REQUEST_BYTES as u64 + 1)             .read_to_end(&mut input)             .map_err(&#124;e&#124; e.to_string())?;         if input.len() > MAX_WRITE_REQUEST_BYTES {             return Err("Request too large".into());         }         let authority = load_authority(options.authority_file.as_deref())?;         dispatch_request(&options.root, authority.as_ref(), &mut runtime, &input)     })` | [202](../../src/main.rs#L202) | external-constructor-callback-or-unresolved |
| `run_oneshot` | `std::io::stdin()             .take(MAX_WRITE_REQUEST_BYTES as u64 + 1)             .read_to_end(&mut input)             .map_err` | [203](../../src/main.rs#L203) | receiver-type-required |
| `run_oneshot` | `std::io::stdin()             .take(MAX_WRITE_REQUEST_BYTES as u64 + 1)             .read_to_end` | [203](../../src/main.rs#L203) | receiver-type-required |
| `run_oneshot` | `std::io::stdin()             .take` | [203](../../src/main.rs#L203) | receiver-type-required |
| `run_oneshot` | `std::io::stdin` | [203](../../src/main.rs#L203) | external-constructor-callback-or-unresolved |
| `run_oneshot` | `e.to_string` | [206](../../src/main.rs#L206) | receiver-type-required |
| `run_oneshot` | `input.len` | [207](../../src/main.rs#L207) | receiver-type-required |
| `run_oneshot` | `Err` | [208](../../src/main.rs#L208) | external-constructor-callback-or-unresolved |
| `run_oneshot` | `"Request too large".into` | [208](../../src/main.rs#L208) | receiver-type-required |
| `run_oneshot` | `load_authority` | [210](../../src/main.rs#L210) | [workspace-service::main::load_authority](../../src/main.rs#L72) |
| `run_oneshot` | `options.authority_file.as_deref` | [210](../../src/main.rs#L210) | receiver-type-required |
| `run_oneshot` | `dispatch_request` | [211](../../src/main.rs#L211) | [workspace-service::main::dispatch_request](../../src/main.rs#L85) |
| `run_oneshot` | `authority.as_ref` | [211](../../src/main.rs#L211) | receiver-type-required |
| `run_oneshot` | `result.unwrap_or_else` | [213](../../src/main.rs#L213) | receiver-type-required |
| `run_oneshot` | `serde_json::to_vec(&value).expect` | [214](../../src/main.rs#L214) | receiver-type-required |
| `run_oneshot` | `serde_json::to_vec` | [214](../../src/main.rs#L214) | external-constructor-callback-or-unresolved |
| `run_oneshot` | `std::io::stdout().write_all(&output).is_err` | [215](../../src/main.rs#L215) | receiver-type-required |
| `run_oneshot` | `std::io::stdout().write_all` | [215](../../src/main.rs#L215) | receiver-type-required |
| `run_oneshot` | `std::io::stdout` | [215](../../src/main.rs#L215) | external-constructor-callback-or-unresolved |
| `run_oneshot` | `std::process::exit` | [216](../../src/main.rs#L216) | external-constructor-callback-or-unresolved |
| `run_serve` | `load_authority` | [221](../../src/main.rs#L221) | [workspace-service::main::load_authority](../../src/main.rs#L72) |
| `run_serve` | `options.authority_file.as_deref` | [221](../../src/main.rs#L221) | receiver-type-required |
| `run_serve` | `Some` | [222](../../src/main.rs#L222) | external-constructor-callback-or-unresolved |
| `run_serve` | `tokio::runtime::Builder::new_current_thread()             .enable_all()             .build()             .expect` | [223](../../src/main.rs#L223) | receiver-type-required |
| `run_serve` | `tokio::runtime::Builder::new_current_thread()             .enable_all()             .build` | [223](../../src/main.rs#L223) | receiver-type-required |
| `run_serve` | `tokio::runtime::Builder::new_current_thread()             .enable_all` | [223](../../src/main.rs#L223) | receiver-type-required |
| `run_serve` | `tokio::runtime::Builder::new_current_thread` | [223](../../src/main.rs#L223) | external-constructor-callback-or-unresolved |
| `run_serve` | `std::io::stdin` | [228](../../src/main.rs#L228) | external-constructor-callback-or-unresolved |
| `run_serve` | `std::io::stdout` | [229](../../src/main.rs#L229) | external-constructor-callback-or-unresolved |
| `run_serve` | `BufReader::new` | [230](../../src/main.rs#L230) | external-constructor-callback-or-unresolved |
| `run_serve` | `stdin.lock` | [230](../../src/main.rs#L230) | receiver-type-required |
| `run_serve` | `stdout.lock` | [231](../../src/main.rs#L231) | receiver-type-required |
| `run_serve` | `read_ndjson_line` | [234](../../src/main.rs#L234) | [workspace-service::main::read_ndjson_line](../../src/main.rs#L153) |
| `run_serve` | `invalid_request_envelope` | [237](../../src/main.rs#L237), [247](../../src/main.rs#L247), [253](../../src/main.rs#L253) | [workspace-service::main::invalid_request_envelope](../../src/main.rs#L149) |
| `run_serve` | `error.to_string` | [237](../../src/main.rs#L237) | receiver-type-required |
| `run_serve` | `serde_json::to_vec(&value).expect` | [238](../../src/main.rs#L238), [256](../../src/main.rs#L256) | receiver-type-required |
| `run_serve` | `serde_json::to_vec` | [238](../../src/main.rs#L238), [256](../../src/main.rs#L256) | external-constructor-callback-or-unresolved |
| `run_serve` | `writer.write_all` | [239](../../src/main.rs#L239), [240](../../src/main.rs#L240), [257](../../src/main.rs#L257), [258](../../src/main.rs#L258) | receiver-type-required |
| `run_serve` | `writer.flush` | [241](../../src/main.rs#L241), [259](../../src/main.rs#L259) | receiver-type-required |
| `run_serve` | `std::process::exit` | [242](../../src/main.rs#L242), [261](../../src/main.rs#L261) | external-constructor-callback-or-unresolved |
| `run_serve` | `"Request too large".into` | [247](../../src/main.rs#L247) | receiver-type-required |
| `run_serve` | `dispatch_request(&options.root, authority.as_ref(), &mut runtime, &line)                         .unwrap_or_else` | [250](../../src/main.rs#L250) | receiver-type-required |
| `run_serve` | `dispatch_request` | [250](../../src/main.rs#L250) | [workspace-service::main::dispatch_request](../../src/main.rs#L85) |
| `run_serve` | `authority.as_ref` | [250](../../src/main.rs#L250) | receiver-type-required |
| `run_serve` | `message.clone` | [253](../../src/main.rs#L253) | receiver-type-required |
| `run_serve` | `writer.write_all(&output).is_err` | [257](../../src/main.rs#L257) | receiver-type-required |
| `run_serve` | `writer.write_all(b"\n").is_err` | [258](../../src/main.rs#L258) | receiver-type-required |
| `run_serve` | `writer.flush().is_err` | [259](../../src/main.rs#L259) | receiver-type-required |
| `main` | `parse_args` | [268](../../src/main.rs#L268) | [workspace-service::main::parse_args](../../src/main.rs#L35) |
| `main` | `run_serve` | [270](../../src/main.rs#L270) | [workspace-service::main::run_serve](../../src/main.rs#L220) |
| `main` | `run_oneshot` | [272](../../src/main.rs#L272) | [workspace-service::main::run_oneshot](../../src/main.rs#L199) |
