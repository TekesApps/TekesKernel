# workspace-service::git

[Package atlas](index.md) · [Source](../../src/git.rs)

## Declarations

Visibility is the declaration spelling; trait members and reexports require their enclosing interface. `cfg` is not evaluated.

| Symbol | Kind | Visibility | Test / cfg |
|---|---|---|---|
| [workspace-service::git::Query](../../src/git.rs#L15) | struct_item | `pub` |  |
| [workspace-service::git::Output](../../src/git.rs#L31) | struct_item | `private` |  |
| [workspace-service::git::read](../../src/git.rs#L37) | function_item | `private` |  |
| [workspace-service::git::run](../../src/git.rs#L49) | function_item | `private` |  |
| [workspace-service::git::run_deadline](../../src/git.rs#L53) | function_item | `private` |  |
| [workspace-service::git::checked](../../src/git.rs#L99) | function_item | `private` |  |
| [workspace-service::git::repository](../../src/git.rs#L106) | function_item | `private` |  |
| [workspace-service::git::require_repository](../../src/git.rs#L124) | function_item | `private` |  |
| [workspace-service::git::query](../../src/git.rs#L151) | function_item | `pub` |  |
| [workspace-service::git::status](../../src/git.rs#L234) | function_item | `private` |  |
| [workspace-service::git::status_with_metadata](../../src/git.rs#L238) | function_item | `private` |  |
| [workspace-service::git::branches](../../src/git.rs#L337) | function_item | `private` |  |
| [workspace-service::git::diff](../../src/git.rs#L396) | function_item | `private` |  |
| [workspace-service::git::counts](../../src/git.rs#L527) | function_item | `private` |  |
| [workspace-service::git::counts_from_records](../../src/git.rs#L532) | function_item | `private` |  |
| [workspace-service::git::navigator_file](../../src/git.rs#L572) | function_item | `private` |  |
| [workspace-service::git::repository_paths](../../src/git.rs#L587) | function_item | `private` |  |
| [workspace-service::git::OUTGOING_COMMIT_MARKER](../../src/git.rs#L616) | const_item | `private` |  |
| [workspace-service::git::parse_outgoing_log](../../src/git.rs#L618) | function_item | `private` |  |
| [workspace-service::git::navigator](../../src/git.rs#L688) | function_item | `private` |  |
| [workspace-service::git::MutationAuthority](../../src/git.rs#L780) | struct_item | `pub` |  |
| [workspace-service::git::mutation_lock](../../src/git.rs#L790) | function_item | `private` |  |
| [workspace-service::git::mutate](../../src/git.rs#L845) | function_item | `pub` |  |

## Imports / reexports

| Local name | Source path | Visibility |
|---|---|---|
| `Path` | `std::path::Path` | `private` |
| `PathBuf` | `std::path::PathBuf` | `private` |
| `Stdio` | `std::process::Stdio` | `private` |
| `Duration` | `std::time::Duration` | `private` |
| `Deserialize` | `serde::Deserialize` | `private` |
| `Value` | `serde_json::Value` | `private` |
| `json` | `serde_json::json` | `private` |
| `AsyncReadExt` | `tokio::io::AsyncReadExt` | `private` |
| `Command` | `tokio::process::Command` | `private` |
| `Failure` | `crate::Failure` | `private` |
| `bounded` | `crate::bounded` | `private` |
| `fail` | `crate::fail` | `private` |
| `locate` | `crate::locate` | `private` |

## Module declarations

| Module | Visibility | Attributes |
|---|---|---|

## Function call graphs

Edges below are syntactically resolved calls only, including private functions. Graphs partition callers into groups of 20; they are not execution order. All unresolved sites are listed below and in the JSON inventory.

<details><summary>Functions 1–19: 54 direct edges</summary>

```mermaid
flowchart TD
  n0["workspace-service::git::repository"]
  n1["workspace-service::git::require_repository"]
  n2["workspace-service::git::query"]
  n3["workspace-service::git::status"]
  n4["workspace-service::git::status_with_metadata"]
  n5["workspace-service::git::branches"]
  n6["workspace-service::git::read"]
  n7["workspace-service::git::diff"]
  n8["workspace-service::git::run"]
  n9["workspace-service::git::counts"]
  n10["workspace-service::git::counts_from_records"]
  n11["workspace-service::git::run_deadline"]
  n12["workspace-service::git::navigator_file"]
  n13["workspace-service::git::repository_paths"]
  n14["workspace-service::git::parse_outgoing_log"]
  n15["workspace-service::git::navigator"]
  n16["workspace-service::git::mutation_lock"]
  n17["workspace-service::git::mutate"]
  n18["workspace-service::git::checked"]
  n19["workspace-service::fail"]
  n20["workspace-service::locate"]
  n21["workspace-service::bounded"]
  n0 --> n8
  n0 --> n18
  n0 --> n19
  n0 --> n20
  n1 --> n0
  n1 --> n13
  n1 --> n19
  n2 --> n1
  n2 --> n3
  n2 --> n5
  n2 --> n7
  n2 --> n8
  n2 --> n15
  n2 --> n18
  n2 --> n19
  n2 --> n21
  n3 --> n4
  n4 --> n8
  n4 --> n18
  n4 --> n19
  n5 --> n8
  n5 --> n18
  n5 --> n19
  n6 --> n19
  n7 --> n3
  n7 --> n8
  n7 --> n18
  n7 --> n19
  n7 --> n20
  n8 --> n11
  n9 --> n10
  n10 --> n19
  n11 --> n19
  n13 --> n19
  n14 --> n10
  n14 --> n12
  n14 --> n19
  n15 --> n0
  n15 --> n4
  n15 --> n8
  n15 --> n12
  n15 --> n13
  n15 --> n14
  n15 --> n18
  n15 --> n19
  n16 --> n19
  n17 --> n1
  n17 --> n3
  n17 --> n8
  n17 --> n11
  n17 --> n16
  n17 --> n18
  n17 --> n19
  n18 --> n19
```

</details>

## Call sites

Includes test functions (marked in declarations). Receiver-type-required sites need type analysis/manual tracing. Calls in closures are attributed to their enclosing function; their occurrence here does not mean the closure executes immediately.

| Caller | Callee expression | Source lines | Target / classification |
|---|---|---|---|
| `read` | `Vec::new` | [38](../../src/git.rs#L38) | external-constructor-callback-or-unresolved |
| `read` | `(&mut reader)         .take(4 * 1024 * 1024 + 1)         .read_to_end` | [39](../../src/git.rs#L39) | receiver-type-required |
| `read` | `(&mut reader)         .take` | [39](../../src/git.rs#L39) | receiver-type-required |
| `read` | `bytes.len` | [43](../../src/git.rs#L43) | receiver-type-required |
| `read` | `Err` | [44](../../src/git.rs#L44) | external-constructor-callback-or-unresolved |
| `read` | `fail` | [44](../../src/git.rs#L44) | [workspace-service::fail](../../src/lib.rs#L24) |
| `read` | `Ok` | [46](../../src/git.rs#L46) | external-constructor-callback-or-unresolved |
| `run` | `run_deadline` | [50](../../src/git.rs#L50) | [workspace-service::git::run_deadline](../../src/git.rs#L53) |
| `run` | `Duration::from_secs` | [50](../../src/git.rs#L50) | external-constructor-callback-or-unresolved |
| `run_deadline` | `Command::new` | [54](../../src/git.rs#L54) | external-constructor-callback-or-unresolved |
| `run_deadline` | `command         .arg("--no-pager")         .args(args)         .current_dir(root)         .stdin(Stdio::null())         .stdout(Stdio::piped())         .stderr(Stdio::piped())         .kill_on_drop` | [55](../../src/git.rs#L55) | receiver-type-required |
| `run_deadline` | `command         .arg("--no-pager")         .args(args)         .current_dir(root)         .stdin(Stdio::null())         .stdout(Stdio::piped())         .stderr` | [55](../../src/git.rs#L55) | receiver-type-required |
| `run_deadline` | `command         .arg("--no-pager")         .args(args)         .current_dir(root)         .stdin(Stdio::null())         .stdout` | [55](../../src/git.rs#L55) | receiver-type-required |
| `run_deadline` | `command         .arg("--no-pager")         .args(args)         .current_dir(root)         .stdin` | [55](../../src/git.rs#L55) | receiver-type-required |
| `run_deadline` | `command         .arg("--no-pager")         .args(args)         .current_dir` | [55](../../src/git.rs#L55) | receiver-type-required |
| `run_deadline` | `command         .arg("--no-pager")         .args` | [55](../../src/git.rs#L55) | receiver-type-required |
| `run_deadline` | `command         .arg` | [55](../../src/git.rs#L55) | receiver-type-required |
| `run_deadline` | `Stdio::null` | [59](../../src/git.rs#L59) | external-constructor-callback-or-unresolved |
| `run_deadline` | `Stdio::piped` | [60](../../src/git.rs#L60), [61](../../src/git.rs#L61) | external-constructor-callback-or-unresolved |
| `run_deadline` | `std::env::vars_os` | [63](../../src/git.rs#L63) | external-constructor-callback-or-unresolved |
| `run_deadline` | `key.to_string_lossy().starts_with` | [64](../../src/git.rs#L64) | receiver-type-required |
| `run_deadline` | `key.to_string_lossy` | [64](../../src/git.rs#L64) | receiver-type-required |
| `run_deadline` | `command.env_remove` | [65](../../src/git.rs#L65) | receiver-type-required |
| `run_deadline` | `command         .env("LC_ALL", "C")         .env("GIT_TERMINAL_PROMPT", "0")         .env("GIT_OPTIONAL_LOCKS", "0")         .env` | [68](../../src/git.rs#L68) | receiver-type-required |
| `run_deadline` | `command         .env("LC_ALL", "C")         .env("GIT_TERMINAL_PROMPT", "0")         .env` | [68](../../src/git.rs#L68) | receiver-type-required |
| `run_deadline` | `command         .env("LC_ALL", "C")         .env` | [68](../../src/git.rs#L68) | receiver-type-required |
| `run_deadline` | `command         .env` | [68](../../src/git.rs#L68) | receiver-type-required |
| `run_deadline` | `command.spawn` | [73](../../src/git.rs#L73) | receiver-type-required |
| `run_deadline` | `child.stdout.take().unwrap` | [74](../../src/git.rs#L74) | receiver-type-required |
| `run_deadline` | `child.stdout.take` | [74](../../src/git.rs#L74) | receiver-type-required |
| `run_deadline` | `child.stderr.take().unwrap` | [75](../../src/git.rs#L75) | receiver-type-required |
| `run_deadline` | `child.stderr.take` | [75](../../src/git.rs#L75) | receiver-type-required |
| `run_deadline` | `tokio::time::timeout` | [76](../../src/git.rs#L76) | external-constructor-callback-or-unresolved |
| `run_deadline` | `Ok` | [83](../../src/git.rs#L83) | external-constructor-callback-or-unresolved |
| `run_deadline` | `status.code` | [84](../../src/git.rs#L84) | receiver-type-required |
| `run_deadline` | `child.kill` | [89](../../src/git.rs#L89) | receiver-type-required |
| `run_deadline` | `child.wait` | [90](../../src/git.rs#L90) | receiver-type-required |
| `run_deadline` | `Err` | [91](../../src/git.rs#L91) | external-constructor-callback-or-unresolved |
| `run_deadline` | `fail` | [93](../../src/git.rs#L93) | [workspace-service::fail](../../src/lib.rs#L24) |
| `checked` | `Some` | [100](../../src/git.rs#L100) | external-constructor-callback-or-unresolved |
| `checked` | `Err` | [101](../../src/git.rs#L101) | external-constructor-callback-or-unresolved |
| `checked` | `fail` | [101](../../src/git.rs#L101), [103](../../src/git.rs#L103) | [workspace-service::fail](../../src/lib.rs#L24) |
| `checked` | `String::from_utf8_lossy` | [101](../../src/git.rs#L101) | external-constructor-callback-or-unresolved |
| `checked` | `String::from_utf8(output.stdout).map_err` | [103](../../src/git.rs#L103) | receiver-type-required |
| `checked` | `String::from_utf8` | [103](../../src/git.rs#L103) | external-constructor-callback-or-unresolved |
| `repository` | `locate` | [107](../../src/git.rs#L107) | [workspace-service::locate](../../src/lib.rs#L55) |
| `repository` | `request.repository_path.as_deref().unwrap_or` | [107](../../src/git.rs#L107) | receiver-type-required |
| `repository` | `request.repository_path.as_deref` | [107](../../src/git.rs#L107) | receiver-type-required |
| `repository` | `run` | [108](../../src/git.rs#L108) | [workspace-service::git::run](../../src/git.rs#L49) |
| `repository` | `Some` | [109](../../src/git.rs#L109), [121](../../src/git.rs#L121) | external-constructor-callback-or-unresolved |
| `repository` | `String::from_utf8_lossy(&output.stderr).contains` | [110](../../src/git.rs#L110) | receiver-type-required |
| `repository` | `String::from_utf8_lossy` | [110](../../src/git.rs#L110) | external-constructor-callback-or-unresolved |
| `repository` | `Ok` | [112](../../src/git.rs#L112), [121](../../src/git.rs#L121) | external-constructor-callback-or-unresolved |
| `repository` | `PathBuf::from(checked(output)?.trim_end_matches('\n')).canonicalize` | [114](../../src/git.rs#L114) | receiver-type-required |
| `repository` | `PathBuf::from` | [114](../../src/git.rs#L114) | external-constructor-callback-or-unresolved |
| `repository` | `checked(output)?.trim_end_matches` | [114](../../src/git.rs#L114) | receiver-type-required |
| `repository` | `checked` | [114](../../src/git.rs#L114) | [workspace-service::git::checked](../../src/git.rs#L99) |
| `repository` | `path.starts_with` | [115](../../src/git.rs#L115) | receiver-type-required |
| `repository` | `Err` | [116](../../src/git.rs#L116) | external-constructor-callback-or-unresolved |
| `repository` | `fail` | [116](../../src/git.rs#L116) | [workspace-service::fail](../../src/lib.rs#L24) |
| `require_repository` | `repository` | [125](../../src/git.rs#L125), [143](../../src/git.rs#L143) | [workspace-service::git::repository](../../src/git.rs#L106) |
| `require_repository` | `Ok` | [126](../../src/git.rs#L126), [144](../../src/git.rs#L144) | external-constructor-callback-or-unresolved |
| `require_repository` | `request.repository_path.is_none` | [128](../../src/git.rs#L128) | receiver-type-required |
| `require_repository` | `root.canonicalize` | [129](../../src/git.rs#L129) | receiver-type-required |
| `require_repository` | `repository_paths` | [130](../../src/git.rs#L130) | [workspace-service::git::repository_paths](../../src/git.rs#L587) |
| `require_repository` | `candidates.len` | [131](../../src/git.rs#L131) | receiver-type-required |
| `require_repository` | `Err` | [132](../../src/git.rs#L132), [148](../../src/git.rs#L148) | external-constructor-callback-or-unresolved |
| `require_repository` | `fail` | [132](../../src/git.rs#L132), [148](../../src/git.rs#L148) | [workspace-service::fail](../../src/lib.rs#L24) |
| `require_repository` | `candidates.first` | [137](../../src/git.rs#L137) | receiver-type-required |
| `require_repository` | `serde_json::from_value(json!({                 "workspaceId": request.workspace_id,                 "repositoryPath": path.strip_prefix(&root).unwrap().to_string_lossy()             }))             .unwrap` | [138](../../src/git.rs#L138) | receiver-type-required |
| `require_repository` | `serde_json::from_value` | [138](../../src/git.rs#L138) | external-constructor-callback-or-unresolved |
| `query` | `request.workspace_id.is_empty` | [152](../../src/git.rs#L152) | receiver-type-required |
| `query` | `Err` | [153](../../src/git.rs#L153), [180](../../src/git.rs#L180), [219](../../src/git.rs#L219), [230](../../src/git.rs#L230) | external-constructor-callback-or-unresolved |
| `query` | `fail` | [153](../../src/git.rs#L153), [180](../../src/git.rs#L180), [219](../../src/git.rs#L219), [230](../../src/git.rs#L230) | [workspace-service::fail](../../src/lib.rs#L24) |
| `query` | `navigator` | [156](../../src/git.rs#L156) | [workspace-service::git::navigator](../../src/git.rs#L688) |
| `query` | `request.include_clean.unwrap_or` | [156](../../src/git.rs#L156) | receiver-type-required |
| `query` | `repository` | [159](../../src/git.rs#L159) | external-constructor-callback-or-unresolved |
| `query` | `Ok` | [160](../../src/git.rs#L160), [194](../../src/git.rs#L194), [228](../../src/git.rs#L228) | external-constructor-callback-or-unresolved |
| `query` | `require_repository` | [164](../../src/git.rs#L164) | [workspace-service::git::require_repository](../../src/git.rs#L124) |
| `query` | `status` | [166](../../src/git.rs#L166) | [workspace-service::git::status](../../src/git.rs#L234) |
| `query` | `branches` | [167](../../src/git.rs#L167) | [workspace-service::git::branches](../../src/git.rs#L337) |
| `query` | `diff` | [168](../../src/git.rs#L168) | [workspace-service::git::diff](../../src/git.rs#L396) |
| `query` | `bounded` | [170](../../src/git.rs#L170) | [workspace-service::bounded](../../src/lib.rs#L74) |
| `query` | `request.offset.unwrap_or` | [171](../../src/git.rs#L171) | receiver-type-required |
| `query` | `request.head.as_ref().is_some_and` | [173](../../src/git.rs#L173) | receiver-type-required |
| `query` | `request.head.as_ref` | [173](../../src/git.rs#L173) | receiver-type-required |
| `query` | `[40, 64].contains` | [174](../../src/git.rs#L174) | receiver-type-required |
| `query` | `head.len` | [174](../../src/git.rs#L174) | receiver-type-required |
| `query` | `head                             .bytes()                             .all` | [175](../../src/git.rs#L175) | receiver-type-required |
| `query` | `head                             .bytes` | [175](../../src/git.rs#L175) | receiver-type-required |
| `query` | `c.is_ascii_digit` | [177](../../src/git.rs#L177) | receiver-type-required |
| `query` | `(b'a'..=b'f').contains` | [177](../../src/git.rs#L177) | receiver-type-required |
| `query` | `Some` | [183](../../src/git.rs#L183), [186](../../src/git.rs#L186), [189](../../src/git.rs#L189) | external-constructor-callback-or-unresolved |
| `query` | `run` | [185](../../src/git.rs#L185), [197](../../src/git.rs#L197) | [workspace-service::git::run](../../src/git.rs#L49) |
| `query` | `checked(result)?.trim().to_owned` | [189](../../src/git.rs#L189) | receiver-type-required |
| `query` | `checked(result)?.trim` | [189](../../src/git.rs#L189) | receiver-type-required |
| `query` | `checked` | [189](../../src/git.rs#L189), [196](../../src/git.rs#L196) | [workspace-service::git::checked](../../src/git.rs#L99) |
| `query` | `raw                 .strip_suffix('\0')                 .unwrap_or(&raw)                 .split('\0')                 .collect::<Vec<_>>` | [211](../../src/git.rs#L211) | receiver-type-required |
| `query` | `raw                 .strip_suffix('\0')                 .unwrap_or(&raw)                 .split` | [211](../../src/git.rs#L211) | receiver-type-required |
| `query` | `raw                 .strip_suffix('\0')                 .unwrap_or` | [211](../../src/git.rs#L211) | receiver-type-required |
| `query` | `raw                 .strip_suffix` | [211](../../src/git.rs#L211) | receiver-type-required |
| `query` | `Vec::new` | [216](../../src/git.rs#L216) | external-constructor-callback-or-unresolved |
| `query` | `raw.is_empty` | [217](../../src/git.rs#L217) | receiver-type-required |
| `query` | `fields.len` | [218](../../src/git.rs#L218) | receiver-type-required |
| `query` | `fields.chunks_exact` | [221](../../src/git.rs#L221) | receiver-type-required |
| `query` | `commits                         .push` | [222](../../src/git.rs#L222) | receiver-type-required |
| `query` | `(commits.len() > limit).then_some` | [226](../../src/git.rs#L226) | receiver-type-required |
| `query` | `commits.len` | [226](../../src/git.rs#L226) | receiver-type-required |
| `query` | `commits.truncate` | [227](../../src/git.rs#L227) | receiver-type-required |
| `status` | `status_with_metadata` | [235](../../src/git.rs#L235) | [workspace-service::git::status_with_metadata](../../src/git.rs#L238) |
| `status_with_metadata` | `checked` | [239](../../src/git.rs#L239), [325](../../src/git.rs#L325) | [workspace-service::git::checked](../../src/git.rs#L99) |
| `status_with_metadata` | `run` | [240](../../src/git.rs#L240), [325](../../src/git.rs#L325) | [workspace-service::git::run](../../src/git.rs#L49) |
| `status_with_metadata` | `raw.split` | [255](../../src/git.rs#L255) | receiver-type-required |
| `status_with_metadata` | `Vec::new` | [256](../../src/git.rs#L256) | external-constructor-callback-or-unresolved |
| `status_with_metadata` | `records.next` | [257](../../src/git.rs#L257) | receiver-type-required |
| `status_with_metadata` | `row.is_empty` | [258](../../src/git.rs#L258) | receiver-type-required |
| `status_with_metadata` | `row.strip_prefix` | [261](../../src/git.rs#L261), [265](../../src/git.rs#L265), [270](../../src/git.rs#L270), [272](../../src/git.rs#L272), [289](../../src/git.rs#L289) | receiver-type-required |
| `status_with_metadata` | `ab.split(' ').collect::<Vec<_>>` | [273](../../src/git.rs#L273) | receiver-type-required |
| `status_with_metadata` | `ab.split` | [273](../../src/git.rs#L273) | receiver-type-required |
| `status_with_metadata` | `parts.len` | [274](../../src/git.rs#L274) | receiver-type-required |
| `status_with_metadata` | `Err` | [275](../../src/git.rs#L275), [300](../../src/git.rs#L300), [314](../../src/git.rs#L314) | external-constructor-callback-or-unresolved |
| `status_with_metadata` | `fail` | [275](../../src/git.rs#L275), [300](../../src/git.rs#L300), [309](../../src/git.rs#L309), [314](../../src/git.rs#L314), [329](../../src/git.rs#L329) | [workspace-service::fail](../../src/lib.rs#L24) |
| `status_with_metadata` | `changes.push` | [290](../../src/git.rs#L290), [312](../../src/git.rs#L312) | receiver-type-required |
| `status_with_metadata` | `row.starts_with` | [291](../../src/git.rs#L291), [313](../../src/git.rs#L313) | receiver-type-required |
| `status_with_metadata` | `row.as_bytes` | [292](../../src/git.rs#L292) | receiver-type-required |
| `status_with_metadata` | `row.splitn(count + 1, ' ').collect::<Vec<_>>` | [298](../../src/git.rs#L298) | receiver-type-required |
| `status_with_metadata` | `row.splitn` | [298](../../src/git.rs#L298) | receiver-type-required |
| `status_with_metadata` | `fields.len` | [299](../../src/git.rs#L299) | receiver-type-required |
| `status_with_metadata` | `fields[1].len` | [299](../../src/git.rs#L299) | receiver-type-required |
| `status_with_metadata` | `fields[1].is_ascii` | [299](../../src/git.rs#L299) | receiver-type-required |
| `status_with_metadata` | `records                     .next()                     .filter(&#124;s&#124; !s.is_empty())                     .ok_or_else` | [306](../../src/git.rs#L306) | receiver-type-required |
| `status_with_metadata` | `records                     .next()                     .filter` | [306](../../src/git.rs#L306) | receiver-type-required |
| `status_with_metadata` | `records                     .next` | [306](../../src/git.rs#L306) | receiver-type-required |
| `status_with_metadata` | `s.is_empty` | [308](../../src/git.rs#L308) | receiver-type-required |
| `status_with_metadata` | `value["head"].as_str` | [324](../../src/git.rs#L324) | receiver-type-required |
| `status_with_metadata` | `metadata                 .trim_end_matches('\n')                 .split_once('\0')                 .ok_or_else` | [326](../../src/git.rs#L326) | receiver-type-required |
| `status_with_metadata` | `metadata                 .trim_end_matches('\n')                 .split_once` | [326](../../src/git.rs#L326) | receiver-type-required |
| `status_with_metadata` | `metadata                 .trim_end_matches` | [326](../../src/git.rs#L326) | receiver-type-required |
| `status_with_metadata` | `Ok` | [334](../../src/git.rs#L334) | external-constructor-callback-or-unresolved |
| `branches` | `checked` | [338](../../src/git.rs#L338), [367](../../src/git.rs#L367), [377](../../src/git.rs#L377) | [workspace-service::git::checked](../../src/git.rs#L99) |
| `branches` | `run` | [338](../../src/git.rs#L338), [356](../../src/git.rs#L356), [378](../../src/git.rs#L378) | [workspace-service::git::run](../../src/git.rs#L49) |
| `branches` | `raw.split('\0').collect::<Vec<_>>` | [339](../../src/git.rs#L339) | receiver-type-required |
| `branches` | `raw.split` | [339](../../src/git.rs#L339) | receiver-type-required |
| `branches` | `Vec::new` | [340](../../src/git.rs#L340) | external-constructor-callback-or-unresolved |
| `branches` | `fields.chunks_exact` | [341](../../src/git.rs#L341) | receiver-type-required |
| `branches` | `row[0].strip_prefix('\n').unwrap_or` | [342](../../src/git.rs#L342) | receiver-type-required |
| `branches` | `row[0].strip_prefix` | [342](../../src/git.rs#L342) | receiver-type-required |
| `branches` | `tracking                 .split_once(key)                 .and_then(&#124;(_, tail)&#124; tail.split(&#124;c: char&#124; !c.is_ascii_digit()).next())                 .and_then(&#124;n&#124; n.parse().ok())                 .unwrap_or` | [345](../../src/git.rs#L345) | receiver-type-required |
| `branches` | `tracking                 .split_once(key)                 .and_then(&#124;(_, tail)&#124; tail.split(&#124;c: char&#124; !c.is_ascii_digit()).next())                 .and_then` | [345](../../src/git.rs#L345) | receiver-type-required |
| `branches` | `tracking                 .split_once(key)                 .and_then` | [345](../../src/git.rs#L345) | receiver-type-required |
| `branches` | `tracking                 .split_once` | [345](../../src/git.rs#L345) | receiver-type-required |
| `branches` | `tail.split(&#124;c: char&#124; !c.is_ascii_digit()).next` | [347](../../src/git.rs#L347) | receiver-type-required |
| `branches` | `tail.split` | [347](../../src/git.rs#L347) | receiver-type-required |
| `branches` | `c.is_ascii_digit` | [347](../../src/git.rs#L347) | receiver-type-required |
| `branches` | `n.parse().ok` | [348](../../src/git.rs#L348) | receiver-type-required |
| `branches` | `n.parse` | [348](../../src/git.rs#L348) | receiver-type-required |
| `branches` | `row[2].is_empty` | [351](../../src/git.rs#L351) | receiver-type-required |
| `branches` | `branches.push` | [352](../../src/git.rs#L352) | receiver-type-required |
| `branches` | `Some` | [366](../../src/git.rs#L366), [367](../../src/git.rs#L367), [368](../../src/git.rs#L368) | external-constructor-callback-or-unresolved |
| `branches` | `checked(remote)?.trim().to_owned` | [367](../../src/git.rs#L367) | receiver-type-required |
| `branches` | `checked(remote)?.trim` | [367](../../src/git.rs#L367) | receiver-type-required |
| `branches` | `["main", "master"]             .iter()             .find(&#124;name&#124; branches.iter().any(&#124;b&#124; b["name"] == **name))             .map` | [369](../../src/git.rs#L369) | receiver-type-required |
| `branches` | `["main", "master"]             .iter()             .find` | [369](../../src/git.rs#L369) | receiver-type-required |
| `branches` | `["main", "master"]             .iter` | [369](../../src/git.rs#L369) | receiver-type-required |
| `branches` | `branches.iter().any` | [371](../../src/git.rs#L371) | receiver-type-required |
| `branches` | `branches.iter` | [371](../../src/git.rs#L371) | receiver-type-required |
| `branches` | `s.to_string` | [372](../../src/git.rs#L372) | receiver-type-required |
| `branches` | `Err` | [374](../../src/git.rs#L374) | external-constructor-callback-or-unresolved |
| `branches` | `fail` | [374](../../src/git.rs#L374) | [workspace-service::fail](../../src/lib.rs#L24) |
| `branches` | `String::from_utf8_lossy` | [374](../../src/git.rs#L374) | external-constructor-callback-or-unresolved |
| `branches` | `Ok` | [393](../../src/git.rs#L393) | external-constructor-callback-or-unresolved |
| `diff` | `request.paths.as_deref().unwrap_or` | [397](../../src/git.rs#L397) | receiver-type-required |
| `diff` | `request.paths.as_deref` | [397](../../src/git.rs#L397) | receiver-type-required |
| `diff` | `path.is_empty` | [399](../../src/git.rs#L399) | receiver-type-required |
| `diff` | `path.contains` | [400](../../src/git.rs#L400) | receiver-type-required |
| `diff` | `Path::new(path).is_absolute` | [401](../../src/git.rs#L401) | receiver-type-required |
| `diff` | `Path::new` | [401](../../src/git.rs#L401) | external-constructor-callback-or-unresolved |
| `diff` | `path.split(['/', '\\']).any` | [402](../../src/git.rs#L402) | receiver-type-required |
| `diff` | `path.split` | [402](../../src/git.rs#L402) | receiver-type-required |
| `diff` | `Err` | [404](../../src/git.rs#L404), [431](../../src/git.rs#L431), [475](../../src/git.rs#L475), [495](../../src/git.rs#L495), [517](../../src/git.rs#L517) | external-constructor-callback-or-unresolved |
| `diff` | `fail` | [404](../../src/git.rs#L404), [431](../../src/git.rs#L431), [475](../../src/git.rs#L475), [495](../../src/git.rs#L495), [517](../../src/git.rs#L517) | [workspace-service::fail](../../src/lib.rs#L24) |
| `diff` | `request.scope.as_deref().unwrap_or` | [410](../../src/git.rs#L410) | receiver-type-required |
| `diff` | `request.scope.as_deref` | [410](../../src/git.rs#L410) | receiver-type-required |
| `diff` | `request                 .revision                 .as_deref()                 .unwrap_or` | [422](../../src/git.rs#L422) | receiver-type-required |
| `diff` | `request                 .revision                 .as_deref` | [422](../../src/git.rs#L422) | receiver-type-required |
| `diff` | `revision.is_empty` | [430](../../src/git.rs#L430) | receiver-type-required |
| `diff` | `revision.contains` | [430](../../src/git.rs#L430) | receiver-type-required |
| `diff` | `revision.len` | [430](../../src/git.rs#L430) | receiver-type-required |
| `diff` | `checked` | [433](../../src/git.rs#L433), [459](../../src/git.rs#L459), [472](../../src/git.rs#L472), [479](../../src/git.rs#L479), [515](../../src/git.rs#L515) | [workspace-service::git::checked](../../src/git.rs#L99) |
| `diff` | `run` | [434](../../src/git.rs#L434), [459](../../src/git.rs#L459), [466](../../src/git.rs#L466), [479](../../src/git.rs#L479), [497](../../src/git.rs#L497) | [workspace-service::git::run](../../src/git.rs#L49) |
| `diff` | `resolved_revision.trim` | [459](../../src/git.rs#L459) | receiver-type-required |
| `diff` | `args.push` | [460](../../src/git.rs#L460), [463](../../src/git.rs#L463), [468](../../src/git.rs#L468), [470](../../src/git.rs#L470), [477](../../src/git.rs#L477) | receiver-type-required |
| `diff` | `ancestor.trim` | [460](../../src/git.rs#L460) | receiver-type-required |
| `diff` | `Some` | [467](../../src/git.rs#L467), [469](../../src/git.rs#L469), [512](../../src/git.rs#L512), [513](../../src/git.rs#L513) | external-constructor-callback-or-unresolved |
| `diff` | `args.extend` | [478](../../src/git.rs#L478) | receiver-type-required |
| `diff` | `paths.iter().map` | [478](../../src/git.rs#L478) | receiver-type-required |
| `diff` | `paths.iter` | [478](../../src/git.rs#L478) | receiver-type-required |
| `diff` | `paths.is_empty` | [480](../../src/git.rs#L480) | receiver-type-required |
| `diff` | `status` | [481](../../src/git.rs#L481) | [workspace-service::git::status](../../src/git.rs#L234) |
| `diff` | `std::collections::BTreeSet::new` | [482](../../src/git.rs#L482) | external-constructor-callback-or-unresolved |
| `diff` | `seen.insert` | [484](../../src/git.rs#L484) | receiver-type-required |
| `diff` | `state["changes"]                     .as_array()                     .unwrap()                     .iter()                     .any` | [485](../../src/git.rs#L485) | receiver-type-required |
| `diff` | `state["changes"]                     .as_array()                     .unwrap()                     .iter` | [485](../../src/git.rs#L485) | receiver-type-required |
| `diff` | `state["changes"]                     .as_array()                     .unwrap` | [485](../../src/git.rs#L485) | receiver-type-required |
| `diff` | `state["changes"]                     .as_array` | [485](../../src/git.rs#L485) | receiver-type-required |
| `diff` | `locate` | [493](../../src/git.rs#L493) | [workspace-service::locate](../../src/lib.rs#L55) |
| `diff` | `target.metadata()?.is_file` | [494](../../src/git.rs#L494) | receiver-type-required |
| `diff` | `target.metadata` | [494](../../src/git.rs#L494) | receiver-type-required |
| `diff` | `unified.push_str` | [515](../../src/git.rs#L515) | receiver-type-required |
| `diff` | `unified.len` | [516](../../src/git.rs#L516) | receiver-type-required |
| `diff` | `Ok` | [521](../../src/git.rs#L521) | external-constructor-callback-or-unresolved |
| `counts` | `raw.split` | [528](../../src/git.rs#L528) | receiver-type-required |
| `counts` | `counts_from_records` | [529](../../src/git.rs#L529) | [workspace-service::git::counts_from_records](../../src/git.rs#L532) |
| `counts_from_records` | `std::collections::BTreeMap::new` | [535](../../src/git.rs#L535) | external-constructor-callback-or-unresolved |
| `counts_from_records` | `records.next` | [536](../../src/git.rs#L536) | receiver-type-required |
| `counts_from_records` | `row.is_empty` | [537](../../src/git.rs#L537) | receiver-type-required |
| `counts_from_records` | `row.splitn(3, '\t').collect::<Vec<_>>` | [540](../../src/git.rs#L540) | receiver-type-required |
| `counts_from_records` | `row.splitn` | [540](../../src/git.rs#L540) | receiver-type-required |
| `counts_from_records` | `fields.len` | [541](../../src/git.rs#L541) | receiver-type-required |
| `counts_from_records` | `Err` | [542](../../src/git.rs#L542) | external-constructor-callback-or-unresolved |
| `counts_from_records` | `fail` | [542](../../src/git.rs#L542), [550](../../src/git.rs#L550), [559](../../src/git.rs#L559), [563](../../src/git.rs#L563) | [workspace-service::fail](../../src/lib.rs#L24) |
| `counts_from_records` | `Ok` | [546](../../src/git.rs#L546), [569](../../src/git.rs#L569) | external-constructor-callback-or-unresolved |
| `counts_from_records` | `s.parse()                     .map(Some)                     .map_err` | [548](../../src/git.rs#L548) | receiver-type-required |
| `counts_from_records` | `s.parse()                     .map` | [548](../../src/git.rs#L548) | receiver-type-required |
| `counts_from_records` | `s.parse` | [548](../../src/git.rs#L548) | receiver-type-required |
| `counts_from_records` | `parse` | [553](../../src/git.rs#L553), [554](../../src/git.rs#L554) | external-constructor-callback-or-unresolved |
| `counts_from_records` | `fields[2].is_empty` | [555](../../src/git.rs#L555) | receiver-type-required |
| `counts_from_records` | `records                 .next()                 .filter(&#124;s&#124; !s.is_empty())                 .ok_or_else` | [556](../../src/git.rs#L556), [560](../../src/git.rs#L560) | receiver-type-required |
| `counts_from_records` | `records                 .next()                 .filter` | [556](../../src/git.rs#L556), [560](../../src/git.rs#L560) | receiver-type-required |
| `counts_from_records` | `records                 .next` | [556](../../src/git.rs#L556), [560](../../src/git.rs#L560) | receiver-type-required |
| `counts_from_records` | `s.is_empty` | [558](../../src/git.rs#L558), [562](../../src/git.rs#L562) | receiver-type-required |
| `counts_from_records` | `result.insert` | [567](../../src/git.rs#L567) | receiver-type-required |
| `counts_from_records` | `path.to_owned` | [567](../../src/git.rs#L567) | receiver-type-required |
| `navigator_file` | `counts.get` | [579](../../src/git.rs#L579) | receiver-type-required |
| `navigator_file` | `count[key].clone` | [581](../../src/git.rs#L581) | receiver-type-required |
| `repository_paths` | `Vec::new` | [588](../../src/git.rs#L588) | external-constructor-callback-or-unresolved |
| `repository_paths` | `std::fs::symlink_metadata` | [590](../../src/git.rs#L590) | external-constructor-callback-or-unresolved |
| `repository_paths` | `path.join` | [590](../../src/git.rs#L590) | receiver-type-required |
| `repository_paths` | `Ok` | [591](../../src/git.rs#L591), [592](../../src/git.rs#L592), [613](../../src/git.rs#L613) | external-constructor-callback-or-unresolved |
| `repository_paths` | `e.kind` | [592](../../src/git.rs#L592) | receiver-type-required |
| `repository_paths` | `Err` | [593](../../src/git.rs#L593), [605](../../src/git.rs#L605) | external-constructor-callback-or-unresolved |
| `repository_paths` | `e.into` | [593](../../src/git.rs#L593) | receiver-type-required |
| `repository_paths` | `marker` | [596](../../src/git.rs#L596), [607](../../src/git.rs#L607) | external-constructor-callback-or-unresolved |
| `repository_paths` | `paths.push` | [597](../../src/git.rs#L597), [608](../../src/git.rs#L608) | receiver-type-required |
| `repository_paths` | `root.to_path_buf` | [597](../../src/git.rs#L597) | receiver-type-required |
| `repository_paths` | `std::fs::read_dir` | [600](../../src/git.rs#L600) | external-constructor-callback-or-unresolved |
| `repository_paths` | `child.file_type()?.is_dir` | [602](../../src/git.rs#L602) | receiver-type-required |
| `repository_paths` | `child.file_type` | [602](../../src/git.rs#L602) | receiver-type-required |
| `repository_paths` | `child.file_name().to_string_lossy().starts_with` | [602](../../src/git.rs#L602) | receiver-type-required |
| `repository_paths` | `child.file_name().to_string_lossy` | [602](../../src/git.rs#L602) | receiver-type-required |
| `repository_paths` | `child.file_name` | [602](../../src/git.rs#L602) | receiver-type-required |
| `repository_paths` | `fail` | [605](../../src/git.rs#L605) | [workspace-service::fail](../../src/lib.rs#L24) |
| `repository_paths` | `child.path` | [607](../../src/git.rs#L607), [608](../../src/git.rs#L608) | receiver-type-required |
| `repository_paths` | `paths.sort` | [612](../../src/git.rs#L612) | receiver-type-required |
| `parse_outgoing_log` | `raw.is_empty` | [619](../../src/git.rs#L619) | receiver-type-required |
| `parse_outgoing_log` | `Ok` | [620](../../src/git.rs#L620), [685](../../src/git.rs#L685) | external-constructor-callback-or-unresolved |
| `parse_outgoing_log` | `Vec::new` | [620](../../src/git.rs#L620), [625](../../src/git.rs#L625), [638](../../src/git.rs#L638), [641](../../src/git.rs#L641) | external-constructor-callback-or-unresolved |
| `parse_outgoing_log` | `raw         .strip_prefix(OUTGOING_COMMIT_MARKER)         .ok_or_else` | [622](../../src/git.rs#L622) | receiver-type-required |
| `parse_outgoing_log` | `raw         .strip_prefix` | [622](../../src/git.rs#L622) | receiver-type-required |
| `parse_outgoing_log` | `fail` | [624](../../src/git.rs#L624), [629](../../src/git.rs#L629), [632](../../src/git.rs#L632), [635](../../src/git.rs#L635), [659](../../src/git.rs#L659), [663](../../src/git.rs#L663), [669](../../src/git.rs#L669) | [workspace-service::fail](../../src/lib.rs#L24) |
| `parse_outgoing_log` | `body.split` | [626](../../src/git.rs#L626) | receiver-type-required |
| `parse_outgoing_log` | `chunk             .split_once('\0')             .ok_or_else` | [627](../../src/git.rs#L627) | receiver-type-required |
| `parse_outgoing_log` | `chunk             .split_once` | [627](../../src/git.rs#L627) | receiver-type-required |
| `parse_outgoing_log` | `rest             .split_once('\0')             .ok_or_else` | [630](../../src/git.rs#L630), [633](../../src/git.rs#L633) | receiver-type-required |
| `parse_outgoing_log` | `rest             .split_once` | [630](../../src/git.rs#L630), [633](../../src/git.rs#L633) | receiver-type-required |
| `parse_outgoing_log` | `rest.strip_prefix('\n').unwrap_or` | [636](../../src/git.rs#L636) | receiver-type-required |
| `parse_outgoing_log` | `rest.strip_prefix` | [636](../../src/git.rs#L636) | receiver-type-required |
| `parse_outgoing_log` | `diff_body.is_empty` | [637](../../src/git.rs#L637) | receiver-type-required |
| `parse_outgoing_log` | `diff_body.split('\0').peekable` | [640](../../src/git.rs#L640) | receiver-type-required |
| `parse_outgoing_log` | `diff_body.split` | [640](../../src/git.rs#L640) | receiver-type-required |
| `parse_outgoing_log` | `records.peek` | [642](../../src/git.rs#L642) | receiver-type-required |
| `parse_outgoing_log` | `rec.is_empty` | [643](../../src/git.rs#L643) | receiver-type-required |
| `parse_outgoing_log` | `records.next` | [644](../../src/git.rs#L644), [650](../../src/git.rs#L650) | receiver-type-required |
| `parse_outgoing_log` | `rec.starts_with` | [647](../../src/git.rs#L647) | receiver-type-required |
| `parse_outgoing_log` | `records.next().unwrap` | [650](../../src/git.rs#L650) | receiver-type-required |
| `parse_outgoing_log` | `rec.split` | [651](../../src/git.rs#L651) | receiver-type-required |
| `parse_outgoing_log` | `fields.next` | [652](../../src/git.rs#L652), [653](../../src/git.rs#L653), [654](../../src/git.rs#L654), [655](../../src/git.rs#L655), [658](../../src/git.rs#L658) | receiver-type-required |
| `parse_outgoing_log` | `fields                     .next()                     .filter(&#124;s&#124; !s.is_empty() && fields.next().is_none())                     .ok_or_else` | [656](../../src/git.rs#L656) | receiver-type-required |
| `parse_outgoing_log` | `fields                     .next()                     .filter` | [656](../../src/git.rs#L656) | receiver-type-required |
| `parse_outgoing_log` | `fields                     .next` | [656](../../src/git.rs#L656) | receiver-type-required |
| `parse_outgoing_log` | `s.is_empty` | [658](../../src/git.rs#L658), [662](../../src/git.rs#L662), [668](../../src/git.rs#L668) | receiver-type-required |
| `parse_outgoing_log` | `fields.next().is_none` | [658](../../src/git.rs#L658) | receiver-type-required |
| `parse_outgoing_log` | `records                     .next()                     .filter(&#124;s&#124; !s.is_empty())                     .ok_or_else` | [660](../../src/git.rs#L660) | receiver-type-required |
| `parse_outgoing_log` | `records                     .next()                     .filter` | [660](../../src/git.rs#L660) | receiver-type-required |
| `parse_outgoing_log` | `records                     .next` | [660](../../src/git.rs#L660) | receiver-type-required |
| `parse_outgoing_log` | `status.starts_with` | [664](../../src/git.rs#L664) | receiver-type-required |
| `parse_outgoing_log` | `records                         .next()                         .filter(&#124;s&#124; !s.is_empty())                         .ok_or_else` | [666](../../src/git.rs#L666) | receiver-type-required |
| `parse_outgoing_log` | `records                         .next()                         .filter` | [666](../../src/git.rs#L666) | receiver-type-required |
| `parse_outgoing_log` | `records                         .next` | [666](../../src/git.rs#L666) | receiver-type-required |
| `parse_outgoing_log` | `raw_entries.push` | [673](../../src/git.rs#L673) | receiver-type-required |
| `parse_outgoing_log` | `renamed.then_some` | [673](../../src/git.rs#L673) | receiver-type-required |
| `parse_outgoing_log` | `counts_from_records` | [675](../../src/git.rs#L675) | [workspace-service::git::counts_from_records](../../src/git.rs#L532) |
| `parse_outgoing_log` | `raw_entries                 .into_iter()                 .map(&#124;(target, original, status)&#124; {                     navigator_file(target, original, status, &commit_counts)                 })                 .collect` | [676](../../src/git.rs#L676) | receiver-type-required |
| `parse_outgoing_log` | `raw_entries                 .into_iter()                 .map` | [676](../../src/git.rs#L676) | receiver-type-required |
| `parse_outgoing_log` | `raw_entries                 .into_iter` | [676](../../src/git.rs#L676) | receiver-type-required |
| `parse_outgoing_log` | `navigator_file` | [679](../../src/git.rs#L679) | [workspace-service::git::navigator_file](../../src/git.rs#L572) |
| `parse_outgoing_log` | `outgoing.push` | [683](../../src/git.rs#L683) | receiver-type-required |
| `navigator` | `workspace.canonicalize` | [689](../../src/git.rs#L689) | receiver-type-required |
| `navigator` | `repository_paths` | [690](../../src/git.rs#L690) | [workspace-service::git::repository_paths](../../src/git.rs#L587) |
| `navigator` | `Vec::new` | [691](../../src/git.rs#L691), [767](../../src/git.rs#L767) | external-constructor-callback-or-unresolved |
| `navigator` | `serde_json::from_value(json!({"workspaceId":"internal", "repositoryPath":path.strip_prefix(&root).unwrap().to_string_lossy()})).unwrap` | [694](../../src/git.rs#L694) | receiver-type-required |
| `navigator` | `serde_json::from_value` | [694](../../src/git.rs#L694) | external-constructor-callback-or-unresolved |
| `navigator` | `repository(&root, &request)             .await?             .ok_or_else` | [695](../../src/git.rs#L695) | receiver-type-required |
| `navigator` | `repository` | [695](../../src/git.rs#L695) | [workspace-service::git::repository](../../src/git.rs#L106) |
| `navigator` | `fail` | [697](../../src/git.rs#L697) | [workspace-service::fail](../../src/lib.rs#L24) |
| `navigator` | `status_with_metadata` | [698](../../src/git.rs#L698) | [workspace-service::git::status_with_metadata](../../src/git.rs#L238) |
| `navigator` | `state["head"].is_null` | [699](../../src/git.rs#L699) | receiver-type-required |
| `navigator` | `counts` | [704](../../src/git.rs#L704) | external-constructor-callback-or-unresolved |
| `navigator` | `checked` | [704](../../src/git.rs#L704), [743](../../src/git.rs#L743), [745](../../src/git.rs#L745) | [workspace-service::git::checked](../../src/git.rs#L99) |
| `navigator` | `run` | [705](../../src/git.rs#L705), [743](../../src/git.rs#L743), [746](../../src/git.rs#L746) | [workspace-service::git::run](../../src/git.rs#L49) |
| `navigator` | `state["changes"]             .as_array()             .unwrap()             .iter()             .map(&#124;change&#124; {                 let status = if change["isConflict"] == true {                     "U"                 } else if change["kind"] == "untracked" {                     "?"                 } else if change["workTreeStatus"] != "." {                     change["workTreeStatus"].as_str().unwrap()                 } else {                     change["indexStatus"].as_str().unwrap()                 };                 navigator_file(                     change["path"].as_str().unwrap(),                     change["originalPath"].as_str(),                     status,                     &counts,                 )             })             .collect::<Vec<_>>` | [719](../../src/git.rs#L719) | receiver-type-required |
| `navigator` | `state["changes"]             .as_array()             .unwrap()             .iter()             .map` | [719](../../src/git.rs#L719) | receiver-type-required |
| `navigator` | `state["changes"]             .as_array()             .unwrap()             .iter` | [719](../../src/git.rs#L719) | receiver-type-required |
| `navigator` | `state["changes"]             .as_array()             .unwrap` | [719](../../src/git.rs#L719) | receiver-type-required |
| `navigator` | `state["changes"]             .as_array` | [719](../../src/git.rs#L719) | receiver-type-required |
| `navigator` | `change["workTreeStatus"].as_str().unwrap` | [729](../../src/git.rs#L729) | receiver-type-required |
| `navigator` | `change["workTreeStatus"].as_str` | [729](../../src/git.rs#L729) | receiver-type-required |
| `navigator` | `change["indexStatus"].as_str().unwrap` | [731](../../src/git.rs#L731) | receiver-type-required |
| `navigator` | `change["indexStatus"].as_str` | [731](../../src/git.rs#L731) | receiver-type-required |
| `navigator` | `navigator_file` | [733](../../src/git.rs#L733) | [workspace-service::git::navigator_file](../../src/git.rs#L572) |
| `navigator` | `change["path"].as_str().unwrap` | [734](../../src/git.rs#L734) | receiver-type-required |
| `navigator` | `change["path"].as_str` | [734](../../src/git.rs#L734) | receiver-type-required |
| `navigator` | `change["originalPath"].as_str` | [735](../../src/git.rs#L735) | receiver-type-required |
| `navigator` | `state["upstream"].is_string` | [741](../../src/git.rs#L741) | receiver-type-required |
| `navigator` | `state["ahead"].as_u64().unwrap_or` | [741](../../src/git.rs#L741) | receiver-type-required |
| `navigator` | `state["ahead"].as_u64` | [741](../../src/git.rs#L741) | receiver-type-required |
| `navigator` | `parse_outgoing_log` | [765](../../src/git.rs#L765) | [workspace-service::git::parse_outgoing_log](../../src/git.rs#L618) |
| `navigator` | `uncommitted.is_empty` | [769](../../src/git.rs#L769) | receiver-type-required |
| `navigator` | `outgoing.is_empty` | [769](../../src/git.rs#L769) | receiver-type-required |
| `navigator` | `repositories.push` | [770](../../src/git.rs#L770) | receiver-type-required |
| `navigator` | `Ok` | [774](../../src/git.rs#L774) | external-constructor-callback-or-unresolved |
| `mutation_lock` | `authority         .allowed_operations         .iter()         .any` | [795](../../src/git.rs#L795) | receiver-type-required |
| `mutation_lock` | `authority         .allowed_operations         .iter` | [795](../../src/git.rs#L795) | receiver-type-required |
| `mutation_lock` | `Err` | [800](../../src/git.rs#L800), [809](../../src/git.rs#L809), [812](../../src/git.rs#L812), [836](../../src/git.rs#L836), [840](../../src/git.rs#L840) | external-constructor-callback-or-unresolved |
| `mutation_lock` | `fail` | [800](../../src/git.rs#L800), [809](../../src/git.rs#L809), [812](../../src/git.rs#L812), [836](../../src/git.rs#L836) | [workspace-service::fail](../../src/lib.rs#L24) |
| `mutation_lock` | `candidate.is_absolute` | [804](../../src/git.rs#L804) | receiver-type-required |
| `mutation_lock` | `candidate.canonicalize` | [804](../../src/git.rs#L804) | receiver-type-required |
| `mutation_lock` | `authority.state_root.is_absolute` | [811](../../src/git.rs#L811) | receiver-type-required |
| `mutation_lock` | `authority.state_root.join` | [818](../../src/git.rs#L818) | receiver-type-required |
| `mutation_lock` | `std::fs::create_dir_all` | [819](../../src/git.rs#L819) | external-constructor-callback-or-unresolved |
| `mutation_lock` | `std::fs::OpenOptions::new()         .create(true)         .truncate(false)         .read(true)         .write(true)         .open` | [824](../../src/git.rs#L824) | receiver-type-required |
| `mutation_lock` | `std::fs::OpenOptions::new()         .create(true)         .truncate(false)         .read(true)         .write` | [824](../../src/git.rs#L824) | receiver-type-required |
| `mutation_lock` | `std::fs::OpenOptions::new()         .create(true)         .truncate(false)         .read` | [824](../../src/git.rs#L824) | receiver-type-required |
| `mutation_lock` | `std::fs::OpenOptions::new()         .create(true)         .truncate` | [824](../../src/git.rs#L824) | receiver-type-required |
| `mutation_lock` | `std::fs::OpenOptions::new()         .create` | [824](../../src/git.rs#L824) | receiver-type-required |
| `mutation_lock` | `std::fs::OpenOptions::new` | [824](../../src/git.rs#L824) | external-constructor-callback-or-unresolved |
| `mutation_lock` | `directory.join` | [829](../../src/git.rs#L829) | receiver-type-required |
| `mutation_lock` | `std::time::Instant::now` | [830](../../src/git.rs#L830) | external-constructor-callback-or-unresolved |
| `mutation_lock` | `rustix::fs::flock` | [832](../../src/git.rs#L832) | external-constructor-callback-or-unresolved |
| `mutation_lock` | `Ok` | [833](../../src/git.rs#L833) | external-constructor-callback-or-unresolved |
| `mutation_lock` | `start.elapsed` | [835](../../src/git.rs#L835) | receiver-type-required |
| `mutation_lock` | `Duration::from_secs` | [835](../../src/git.rs#L835) | external-constructor-callback-or-unresolved |
| `mutation_lock` | `tokio::time::sleep` | [838](../../src/git.rs#L838) | external-constructor-callback-or-unresolved |
| `mutation_lock` | `Duration::from_millis` | [838](../../src/git.rs#L838) | external-constructor-callback-or-unresolved |
| `mutation_lock` | `std::io::Error::from(error).into` | [840](../../src/git.rs#L840) | receiver-type-required |
| `mutation_lock` | `std::io::Error::from` | [840](../../src/git.rs#L840) | external-constructor-callback-or-unresolved |
| `mutate` | `authority.ok_or_else` | [852](../../src/git.rs#L852) | receiver-type-required |
| `mutate` | `fail` | [852](../../src/git.rs#L852), [854](../../src/git.rs#L854), [863](../../src/git.rs#L863), [865](../../src/git.rs#L865), [874](../../src/git.rs#L874), [890](../../src/git.rs#L890), [895](../../src/git.rs#L895), [902](../../src/git.rs#L902), [908](../../src/git.rs#L908), [916](../../src/git.rs#L916), [960](../../src/git.rs#L960), [970](../../src/git.rs#L970), [978](../../src/git.rs#L978), [982](../../src/git.rs#L982), [985](../../src/git.rs#L985), [992](../../src/git.rs#L992), [996](../../src/git.rs#L996) | [workspace-service::fail](../../src/lib.rs#L24) |
| `mutate` | `request.workspace_id.is_empty` | [853](../../src/git.rs#L853) | receiver-type-required |
| `mutate` | `Err` | [854](../../src/git.rs#L854), [863](../../src/git.rs#L863), [865](../../src/git.rs#L865), [902](../../src/git.rs#L902), [908](../../src/git.rs#L908), [978](../../src/git.rs#L978), [992](../../src/git.rs#L992), [996](../../src/git.rs#L996) | external-constructor-callback-or-unresolved |
| `mutate` | `require_repository` | [856](../../src/git.rs#L856) | [workspace-service::git::require_repository](../../src/git.rs#L124) |
| `mutate` | `request.operation.as_deref` | [860](../../src/git.rs#L860) | receiver-type-required |
| `mutate` | `mutation_lock` | [867](../../src/git.rs#L867) | [workspace-service::git::mutation_lock](../../src/git.rs#L790) |
| `mutate` | `request                 .name                 .as_deref()                 .filter(&#124;name&#124; !name.is_empty() && !name.starts_with('-') && !name.contains('\0'))                 .ok_or_else` | [870](../../src/git.rs#L870) | receiver-type-required |
| `mutate` | `request                 .name                 .as_deref()                 .filter` | [870](../../src/git.rs#L870) | receiver-type-required |
| `mutate` | `request                 .name                 .as_deref` | [870](../../src/git.rs#L870) | receiver-type-required |
| `mutate` | `name.is_empty` | [873](../../src/git.rs#L873) | receiver-type-required |
| `mutate` | `name.starts_with` | [873](../../src/git.rs#L873) | receiver-type-required |
| `mutate` | `name.contains` | [873](../../src/git.rs#L873) | receiver-type-required |
| `mutate` | `checked` | [875](../../src/git.rs#L875), [882](../../src/git.rs#L882), [928](../../src/git.rs#L928), [949](../../src/git.rs#L949), [951](../../src/git.rs#L951), [952](../../src/git.rs#L952), [956](../../src/git.rs#L956), [1001](../../src/git.rs#L1001), [1022](../../src/git.rs#L1022), [1029](../../src/git.rs#L1029) | [workspace-service::git::checked](../../src/git.rs#L99) |
| `mutate` | `run` | [875](../../src/git.rs#L875), [882](../../src/git.rs#L882), [928](../../src/git.rs#L928), [940](../../src/git.rs#L940), [949](../../src/git.rs#L949), [952](../../src/git.rs#L952), [956](../../src/git.rs#L956), [1023](../../src/git.rs#L1023), [1030](../../src/git.rs#L1030) | [workspace-service::git::run](../../src/git.rs#L49) |
| `mutate` | `Ok` | [883](../../src/git.rs#L883), [961](../../src/git.rs#L961), [1041](../../src/git.rs#L1041) | external-constructor-callback-or-unresolved |
| `mutate` | `request                 .message                 .as_deref()                 .filter(&#124;m&#124; !m.trim().is_empty() && m.len() <= 10000 && !m.contains('\0'))                 .ok_or_else` | [886](../../src/git.rs#L886) | receiver-type-required |
| `mutate` | `request                 .message                 .as_deref()                 .filter` | [886](../../src/git.rs#L886) | receiver-type-required |
| `mutate` | `request                 .message                 .as_deref` | [886](../../src/git.rs#L886) | receiver-type-required |
| `mutate` | `m.trim().is_empty` | [889](../../src/git.rs#L889) | receiver-type-required |
| `mutate` | `m.trim` | [889](../../src/git.rs#L889) | receiver-type-required |
| `mutate` | `m.len` | [889](../../src/git.rs#L889) | receiver-type-required |
| `mutate` | `m.contains` | [889](../../src/git.rs#L889) | receiver-type-required |
| `mutate` | `request                 .paths                 .as_deref()                 .filter(&#124;p&#124; !p.is_empty())                 .ok_or_else` | [891](../../src/git.rs#L891) | receiver-type-required |
| `mutate` | `request                 .paths                 .as_deref()                 .filter` | [891](../../src/git.rs#L891) | receiver-type-required |
| `mutate` | `request                 .paths                 .as_deref` | [891](../../src/git.rs#L891) | receiver-type-required |
| `mutate` | `p.is_empty` | [894](../../src/git.rs#L894) | receiver-type-required |
| `mutate` | `path.is_empty` | [897](../../src/git.rs#L897) | receiver-type-required |
| `mutate` | `path.contains` | [898](../../src/git.rs#L898) | receiver-type-required |
| `mutate` | `Path::new(path).is_absolute` | [899](../../src/git.rs#L899) | receiver-type-required |
| `mutate` | `Path::new` | [899](../../src/git.rs#L899) | external-constructor-callback-or-unresolved |
| `mutate` | `path.split(['/', '\\']).any` | [900](../../src/git.rs#L900) | receiver-type-required |
| `mutate` | `path.split` | [900](../../src/git.rs#L900) | receiver-type-required |
| `mutate` | `status` | [905](../../src/git.rs#L905), [971](../../src/git.rs#L971) | [workspace-service::git::status](../../src/git.rs#L234) |
| `mutate` | `state["changes"].as_array().unwrap` | [906](../../src/git.rs#L906) | receiver-type-required |
| `mutate` | `state["changes"].as_array` | [906](../../src/git.rs#L906) | receiver-type-required |
| `mutate` | `changes.iter().any` | [907](../../src/git.rs#L907) | receiver-type-required |
| `mutate` | `changes.iter` | [907](../../src/git.rs#L907) | receiver-type-required |
| `mutate` | `std::collections::BTreeSet::new` | [910](../../src/git.rs#L910) | external-constructor-callback-or-unresolved |
| `mutate` | `Vec::new` | [911](../../src/git.rs#L911) | external-constructor-callback-or-unresolved |
| `mutate` | `changes                     .iter()                     .find(&#124;c&#124; c["path"] == *path)                     .ok_or_else` | [913](../../src/git.rs#L913) | receiver-type-required |
| `mutate` | `changes                     .iter()                     .find` | [913](../../src/git.rs#L913) | receiver-type-required |
| `mutate` | `changes                     .iter` | [913](../../src/git.rs#L913) | receiver-type-required |
| `mutate` | `effective.insert` | [917](../../src/git.rs#L917), [919](../../src/git.rs#L919) | receiver-type-required |
| `mutate` | `path.as_str` | [917](../../src/git.rs#L917), [922](../../src/git.rs#L922) | receiver-type-required |
| `mutate` | `change["originalPath"].as_str` | [918](../../src/git.rs#L918) | receiver-type-required |
| `mutate` | `untracked.push` | [922](../../src/git.rs#L922) | receiver-type-required |
| `mutate` | `untracked.is_empty` | [925](../../src/git.rs#L925), [941](../../src/git.rs#L941) | receiver-type-required |
| `mutate` | `args.extend` | [927](../../src/git.rs#L927), [938](../../src/git.rs#L938) | receiver-type-required |
| `mutate` | `untracked.iter().copied` | [927](../../src/git.rs#L927) | receiver-type-required |
| `mutate` | `untracked.iter` | [927](../../src/git.rs#L927) | receiver-type-required |
| `mutate` | `Some` | [941](../../src/git.rs#L941) | external-constructor-callback-or-unresolved |
| `mutate` | `cleanup.extend` | [948](../../src/git.rs#L948) | receiver-type-required |
| `mutate` | `checked(run(&root, &["rev-parse", "HEAD"]).await?)?                 .trim()                 .to_owned` | [952](../../src/git.rs#L952) | receiver-type-required |
| `mutate` | `checked(run(&root, &["rev-parse", "HEAD"]).await?)?                 .trim` | [952](../../src/git.rs#L952) | receiver-type-required |
| `mutate` | `metadata                 .trim_end_matches('\n')                 .split_once('\0')                 .ok_or_else` | [957](../../src/git.rs#L957) | receiver-type-required |
| `mutate` | `metadata                 .trim_end_matches('\n')                 .split_once` | [957](../../src/git.rs#L957) | receiver-type-required |
| `mutate` | `metadata                 .trim_end_matches` | [957](../../src/git.rs#L957) | receiver-type-required |
| `mutate` | `request                 .remote                 .as_deref()                 .filter(&#124;r&#124; !r.is_empty() && !r.starts_with('-') && !r.contains('\0'))                 .ok_or_else` | [966](../../src/git.rs#L966) | receiver-type-required |
| `mutate` | `request                 .remote                 .as_deref()                 .filter` | [966](../../src/git.rs#L966) | receiver-type-required |
| `mutate` | `request                 .remote                 .as_deref` | [966](../../src/git.rs#L966) | receiver-type-required |
| `mutate` | `r.is_empty` | [969](../../src/git.rs#L969) | receiver-type-required |
| `mutate` | `r.starts_with` | [969](../../src/git.rs#L969) | receiver-type-required |
| `mutate` | `r.contains` | [969](../../src/git.rs#L969) | receiver-type-required |
| `mutate` | `state["remotes"]                 .as_array()                 .unwrap()                 .iter()                 .any` | [972](../../src/git.rs#L972) | receiver-type-required |
| `mutate` | `state["remotes"]                 .as_array()                 .unwrap()                 .iter` | [972](../../src/git.rs#L972) | receiver-type-required |
| `mutate` | `state["remotes"]                 .as_array()                 .unwrap` | [972](../../src/git.rs#L972) | receiver-type-required |
| `mutate` | `state["remotes"]                 .as_array` | [972](../../src/git.rs#L972) | receiver-type-required |
| `mutate` | `state["branch"]                 .as_str()                 .ok_or_else` | [980](../../src/git.rs#L980) | receiver-type-required |
| `mutate` | `state["branch"]                 .as_str` | [980](../../src/git.rs#L980) | receiver-type-required |
| `mutate` | `state["head"]                 .as_str()                 .ok_or_else` | [983](../../src/git.rs#L983) | receiver-type-required |
| `mutate` | `state["head"]                 .as_str` | [983](../../src/git.rs#L983) | receiver-type-required |
| `mutate` | `state["changes"]                 .as_array()                 .unwrap()                 .iter()                 .any` | [986](../../src/git.rs#L986) | receiver-type-required |
| `mutate` | `state["changes"]                 .as_array()                 .unwrap()                 .iter` | [986](../../src/git.rs#L986) | receiver-type-required |
| `mutate` | `state["changes"]                 .as_array()                 .unwrap` | [986](../../src/git.rs#L986) | receiver-type-required |
| `mutate` | `state["changes"]                 .as_array` | [986](../../src/git.rs#L986) | receiver-type-required |
| `mutate` | `state["upstream"].as_str().is_some_and` | [995](../../src/git.rs#L995) | receiver-type-required |
| `mutate` | `state["upstream"].as_str` | [995](../../src/git.rs#L995) | receiver-type-required |
| `mutate` | `run_deadline` | [1002](../../src/git.rs#L1002) | [workspace-service::git::run_deadline](../../src/git.rs#L53) |
| `mutate` | `Duration::from_secs` | [1016](../../src/git.rs#L1016) | external-constructor-callback-or-unresolved |
| `mutate` | `state["upstream"].is_null` | [1020](../../src/git.rs#L1020) | receiver-type-required |
