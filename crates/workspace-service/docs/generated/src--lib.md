# workspace-service

[Package atlas](index.md) · [Source](../../src/lib.rs)

## Declarations

Visibility is the declaration spelling; trait members and reexports require their enclosing interface. `cfg` is not evaluated.

| Symbol | Kind | Visibility | Test / cfg |
|---|---|---|---|
| [workspace-service::Failure](../../src/lib.rs#L19) | struct_item | `pub` |  |
| [workspace-service::fail](../../src/lib.rs#L24) | function_item | `private` |  |
| [workspace-service::Failure::from](../../src/lib.rs#L32) | function_item | `private` |  |
| [workspace-service::FilesRequest](../../src/lib.rs#L46) | struct_item | `pub` |  |
| [workspace-service::locate](../../src/lib.rs#L55) | function_item | `private` |  |
| [workspace-service::bounded](../../src/lib.rs#L74) | function_item | `private` |  |
| [workspace-service::file_snapshot](../../src/lib.rs#L84) | function_item | `pub` |  |
| [workspace-service::file_version](../../src/lib.rs#L112) | function_item | `private` |  |
| [workspace-service::file_text_page](../../src/lib.rs#L129) | function_item | `pub` |  |
| [workspace-service::file_text_page::MAX_PAGE](../../src/lib.rs#L136) | const_item | `private` |  |
| [workspace-service::file_byte_page](../../src/lib.rs#L200) | function_item | `pub` |  |
| [workspace-service::open_scoped](../../src/lib.rs#L236) | function_item | `private` |  |
| [workspace-service::directory_entries](../../src/lib.rs#L262) | function_item | `private` |  |
| [workspace-service::files](../../src/lib.rs#L296) | function_item | `pub` |  |
| [workspace-service::scoped_tests::text_pages_preserve_empty_lines_unicode_and_eof](../../src/lib.rs#L364) | function_item | `private` | test; #[cfg(all(test, unix))] |
| [workspace-service::scoped_tests::byte_pages_are_bounded_and_detect_same_size_replacement](../../src/lib.rs#L398) | function_item | `private` | test; #[cfg(all(test, unix))] |
| [workspace-service::scoped_tests::byte_page_reads_large_sparse_file_without_full_snapshot](../../src/lib.rs#L426) | function_item | `private` | test; #[cfg(all(test, unix))] |
| [workspace-service::scoped_tests::complete_snapshot_is_bounded_scoped_and_independent_of_later_writes](../../src/lib.rs#L441) | function_item | `private` | test; #[cfg(all(test, unix))] |
| [workspace-service::scoped_tests::replacement_after_resolution_cannot_escape_descriptor_walk](../../src/lib.rs#L463) | function_item | `private` | test; #[cfg(all(test, unix))] |

## Imports / reexports

| Local name | Source path | Visibility |
|---|---|---|
| `fs` | `std::fs` | `private` |
| `Read` | `std::io::Read` | `private` |
| `Component` | `std::path::Component` | `private` |
| `Path` | `std::path::Path` | `private` |
| `PathBuf` | `std::path::PathBuf` | `private` |
| `_` | `base64::Engine` | `private` |
| `Deserialize` | `serde::Deserialize` | `private` |
| `Serialize` | `serde::Serialize` | `private` |
| `Value` | `serde_json::Value` | `private` |
| `json` | `serde_json::json` | `private` |
| `Digest` | `sha2::Digest` | `private` |
| `Sha256` | `sha2::Sha256` | `private` |
| `*` | `super::*` | `private` |

## Module declarations

| Module | Visibility | Attributes |
|---|---|---|
| `workspace-service::git` | `pub` |  |
| `workspace-service::observation` | `pub` |  |
| `workspace-service::process` | `pub` |  |
| `workspace-service::search` | `private` |  |
| `workspace-service::turn` | `pub` |  |
| `workspace-service::write` | `pub` |  |
| `workspace-service::scoped_tests` | `private` | #[cfg(all(test, unix))] |

## Function call graphs

Edges below are syntactically resolved calls only, including private functions. Graphs partition callers into groups of 20; they are not execution order. All unresolved sites are listed below and in the JSON inventory.

<details><summary>Functions 1–11: 23 direct edges</summary>

```mermaid
flowchart TD
  n0["workspace-service::file_version"]
  n1["workspace-service::file_text_page"]
  n2["workspace-service::file_byte_page"]
  n3["workspace-service::open_scoped"]
  n4["workspace-service::fail"]
  n5["workspace-service::directory_entries"]
  n6["workspace-service::files"]
  n7["workspace-service::Failure::from"]
  n8["workspace-service::locate"]
  n9["workspace-service::bounded"]
  n10["workspace-service::file_snapshot"]
  n11["workspace-service::search::search_files"]
  n1 --> n0
  n1 --> n3
  n1 --> n4
  n1 --> n8
  n2 --> n0
  n2 --> n3
  n2 --> n4
  n2 --> n8
  n3 --> n4
  n5 --> n3
  n5 --> n4
  n6 --> n3
  n6 --> n4
  n6 --> n5
  n6 --> n8
  n6 --> n9
  n6 --> n11
  n7 --> n4
  n8 --> n4
  n9 --> n4
  n10 --> n3
  n10 --> n4
  n10 --> n8
```

</details>

## Call sites

Includes test functions (marked in declarations). Receiver-type-required sites need type analysis/manual tracing. Calls in closures are attributed to their enclosing function; their occurrence here does not mean the closure executes immediately.

| Caller | Callee expression | Source lines | Target / classification |
|---|---|---|---|
| `fail` | `message.into` | [27](../../src/lib.rs#L27) | receiver-type-required |
| `from` | `fail` | [33](../../src/lib.rs#L33) | [workspace-service::fail](../../src/lib.rs#L24) |
| `from` | `error.kind` | [34](../../src/lib.rs#L34) | receiver-type-required |
| `from` | `error.to_string` | [39](../../src/lib.rs#L39) | receiver-type-required |
| `locate` | `Path::new` | [56](../../src/lib.rs#L56) | external-constructor-callback-or-unresolved |
| `locate` | `path.is_absolute` | [57](../../src/lib.rs#L57) | receiver-type-required |
| `locate` | `relative.contains` | [58](../../src/lib.rs#L58) | receiver-type-required |
| `locate` | `path.components().any` | [59](../../src/lib.rs#L59) | receiver-type-required |
| `locate` | `path.components` | [59](../../src/lib.rs#L59) | receiver-type-required |
| `locate` | `Err` | [61](../../src/lib.rs#L61), [69](../../src/lib.rs#L69) | external-constructor-callback-or-unresolved |
| `locate` | `fail` | [61](../../src/lib.rs#L61), [69](../../src/lib.rs#L69) | [workspace-service::fail](../../src/lib.rs#L24) |
| `locate` | `root.canonicalize` | [66](../../src/lib.rs#L66) | receiver-type-required |
| `locate` | `root.join(path).canonicalize` | [67](../../src/lib.rs#L67) | receiver-type-required |
| `locate` | `root.join` | [67](../../src/lib.rs#L67) | receiver-type-required |
| `locate` | `target.starts_with` | [68](../../src/lib.rs#L68) | receiver-type-required |
| `locate` | `Ok` | [71](../../src/lib.rs#L71) | external-constructor-callback-or-unresolved |
| `bounded` | `value.unwrap_or` | [75](../../src/lib.rs#L75) | receiver-type-required |
| `bounded` | `Err` | [77](../../src/lib.rs#L77) | external-constructor-callback-or-unresolved |
| `bounded` | `fail` | [77](../../src/lib.rs#L77) | [workspace-service::fail](../../src/lib.rs#L24) |
| `bounded` | `Ok` | [79](../../src/lib.rs#L79) | external-constructor-callback-or-unresolved |
| `file_snapshot` | `Err` | [86](../../src/lib.rs#L86), [92](../../src/lib.rs#L92), [95](../../src/lib.rs#L95), [101](../../src/lib.rs#L101), [107](../../src/lib.rs#L107) | external-constructor-callback-or-unresolved |
| `file_snapshot` | `fail` | [86](../../src/lib.rs#L86), [92](../../src/lib.rs#L92), [95](../../src/lib.rs#L95), [101](../../src/lib.rs#L101), [107](../../src/lib.rs#L107) | [workspace-service::fail](../../src/lib.rs#L24) |
| `file_snapshot` | `locate` | [88](../../src/lib.rs#L88) | [workspace-service::locate](../../src/lib.rs#L55) |
| `file_snapshot` | `open_scoped` | [89](../../src/lib.rs#L89) | [workspace-service::open_scoped](../../src/lib.rs#L236) |
| `file_snapshot` | `file.metadata` | [90](../../src/lib.rs#L90), [99](../../src/lib.rs#L99) | receiver-type-required |
| `file_snapshot` | `before.is_file` | [91](../../src/lib.rs#L91) | receiver-type-required |
| `file_snapshot` | `before.len` | [94](../../src/lib.rs#L94), [103](../../src/lib.rs#L103) | receiver-type-required |
| `file_snapshot` | `Vec::new` | [97](../../src/lib.rs#L97) | external-constructor-callback-or-unresolved |
| `file_snapshot` | `(&file).take(maximum as u64 + 1).read_to_end` | [98](../../src/lib.rs#L98) | receiver-type-required |
| `file_snapshot` | `(&file).take` | [98](../../src/lib.rs#L98) | receiver-type-required |
| `file_snapshot` | `bytes.len` | [100](../../src/lib.rs#L100), [104](../../src/lib.rs#L104) | receiver-type-required |
| `file_snapshot` | `after.len` | [103](../../src/lib.rs#L103), [104](../../src/lib.rs#L104) | receiver-type-required |
| `file_snapshot` | `before.modified` | [105](../../src/lib.rs#L105) | receiver-type-required |
| `file_snapshot` | `after.modified` | [105](../../src/lib.rs#L105) | receiver-type-required |
| `file_snapshot` | `Ok` | [109](../../src/lib.rs#L109) | external-constructor-callback-or-unresolved |
| `file_text_page` | `Err` | [138](../../src/lib.rs#L138), [144](../../src/lib.rs#L144), [166](../../src/lib.rs#L166), [182](../../src/lib.rs#L182), [190](../../src/lib.rs#L190) | external-constructor-callback-or-unresolved |
| `file_text_page` | `fail` | [138](../../src/lib.rs#L138), [144](../../src/lib.rs#L144), [166](../../src/lib.rs#L166), [182](../../src/lib.rs#L182), [190](../../src/lib.rs#L190) | [workspace-service::fail](../../src/lib.rs#L24) |
| `file_text_page` | `locate` | [140](../../src/lib.rs#L140) | [workspace-service::locate](../../src/lib.rs#L55) |
| `file_text_page` | `open_scoped` | [141](../../src/lib.rs#L141) | [workspace-service::open_scoped](../../src/lib.rs#L236) |
| `file_text_page` | `file.metadata` | [142](../../src/lib.rs#L142) | receiver-type-required |
| `file_text_page` | `before.is_file` | [143](../../src/lib.rs#L143) | receiver-type-required |
| `file_text_page` | `file_version` | [146](../../src/lib.rs#L146), [189](../../src/lib.rs#L189) | [workspace-service::file_version](../../src/lib.rs#L112) |
| `file_text_page` | `BufReader::new` | [147](../../src/lib.rs#L147) | external-constructor-callback-or-unresolved |
| `file_text_page` | `Vec::new` | [149](../../src/lib.rs#L149), [157](../../src/lib.rs#L157) | external-constructor-callback-or-unresolved |
| `file_text_page` | `lines.len` | [153](../../src/lib.rs#L153) | receiver-type-required |
| `file_text_page` | `reader.fill_buf()?.is_empty` | [154](../../src/lib.rs#L154) | receiver-type-required |
| `file_text_page` | `reader.fill_buf` | [154](../../src/lib.rs#L154) | receiver-type-required |
| `file_text_page` | `(&mut reader)             .take(MAX_PAGE as u64 + 1)             .read_until` | [158](../../src/lib.rs#L158) | receiver-type-required |
| `file_text_page` | `(&mut reader)             .take` | [158](../../src/lib.rs#L158) | receiver-type-required |
| `file_text_page` | `line.last` | [172](../../src/lib.rs#L172), [174](../../src/lib.rs#L174) | receiver-type-required |
| `file_text_page` | `Some` | [172](../../src/lib.rs#L172), [174](../../src/lib.rs#L174) | external-constructor-callback-or-unresolved |
| `file_text_page` | `line.pop` | [173](../../src/lib.rs#L173), [175](../../src/lib.rs#L175) | receiver-type-required |
| `file_text_page` | `String::from_utf8_lossy(&line).into_owned` | [178](../../src/lib.rs#L178) | receiver-type-required |
| `file_text_page` | `String::from_utf8_lossy` | [178](../../src/lib.rs#L178) | external-constructor-callback-or-unresolved |
| `file_text_page` | `line.len` | [179](../../src/lib.rs#L179) | receiver-type-required |
| `file_text_page` | `usize::from` | [179](../../src/lib.rs#L179) | external-constructor-callback-or-unresolved |
| `file_text_page` | `lines.is_empty` | [179](../../src/lib.rs#L179), [181](../../src/lib.rs#L181) | receiver-type-required |
| `file_text_page` | `lines.push` | [187](../../src/lib.rs#L187) | receiver-type-required |
| `file_text_page` | `reader.get_ref().metadata` | [189](../../src/lib.rs#L189) | receiver-type-required |
| `file_text_page` | `reader.get_ref` | [189](../../src/lib.rs#L189) | receiver-type-required |
| `file_text_page` | `Ok` | [192](../../src/lib.rs#L192) | external-constructor-callback-or-unresolved |
| `file_byte_page` | `Err` | [208](../../src/lib.rs#L208), [214](../../src/lib.rs#L214), [217](../../src/lib.rs#L217), [227](../../src/lib.rs#L227) | external-constructor-callback-or-unresolved |
| `file_byte_page` | `fail` | [208](../../src/lib.rs#L208), [214](../../src/lib.rs#L214), [217](../../src/lib.rs#L217), [227](../../src/lib.rs#L227) | [workspace-service::fail](../../src/lib.rs#L24) |
| `file_byte_page` | `locate` | [210](../../src/lib.rs#L210) | [workspace-service::locate](../../src/lib.rs#L55) |
| `file_byte_page` | `open_scoped` | [211](../../src/lib.rs#L211) | [workspace-service::open_scoped](../../src/lib.rs#L236) |
| `file_byte_page` | `file.metadata` | [212](../../src/lib.rs#L212), [223](../../src/lib.rs#L223) | receiver-type-required |
| `file_byte_page` | `before.is_file` | [213](../../src/lib.rs#L213) | receiver-type-required |
| `file_byte_page` | `before.len` | [216](../../src/lib.rs#L216), [225](../../src/lib.rs#L225) | receiver-type-required |
| `file_byte_page` | `file_version` | [219](../../src/lib.rs#L219), [224](../../src/lib.rs#L224) | [workspace-service::file_version](../../src/lib.rs#L112) |
| `file_byte_page` | `file.seek` | [220](../../src/lib.rs#L220) | receiver-type-required |
| `file_byte_page` | `SeekFrom::Start` | [220](../../src/lib.rs#L220) | external-constructor-callback-or-unresolved |
| `file_byte_page` | `Vec::new` | [221](../../src/lib.rs#L221) | external-constructor-callback-or-unresolved |
| `file_byte_page` | `(&file).take(length as u64).read_to_end` | [222](../../src/lib.rs#L222) | receiver-type-required |
| `file_byte_page` | `(&file).take` | [222](../../src/lib.rs#L222) | receiver-type-required |
| `file_byte_page` | `bytes.len` | [225](../../src/lib.rs#L225) | receiver-type-required |
| `file_byte_page` | `(before.len() - offset).min` | [225](../../src/lib.rs#L225) | receiver-type-required |
| `file_byte_page` | `Ok` | [229](../../src/lib.rs#L229) | external-constructor-callback-or-unresolved |
| `open_scoped` | `open(         root,         OFlags::RDONLY &#124; OFlags::DIRECTORY &#124; OFlags::NOFOLLOW &#124; OFlags::CLOEXEC,         Mode::empty(),     )     .map_err` | [238](../../src/lib.rs#L238) | receiver-type-required |
| `open_scoped` | `open` | [238](../../src/lib.rs#L238) | external-constructor-callback-or-unresolved |
| `open_scoped` | `Mode::empty` | [241](../../src/lib.rs#L241), [257](../../src/lib.rs#L257) | external-constructor-callback-or-unresolved |
| `open_scoped` | `target         .strip_prefix(root)         .map_err` | [244](../../src/lib.rs#L244) | receiver-type-required |
| `open_scoped` | `target         .strip_prefix` | [244](../../src/lib.rs#L244) | receiver-type-required |
| `open_scoped` | `fail` | [246](../../src/lib.rs#L246), [250](../../src/lib.rs#L250) | [workspace-service::fail](../../src/lib.rs#L24) |
| `open_scoped` | `relative.components().collect::<Vec<_>>` | [247](../../src/lib.rs#L247) | receiver-type-required |
| `open_scoped` | `relative.components` | [247](../../src/lib.rs#L247) | receiver-type-required |
| `open_scoped` | `components.iter().enumerate` | [248](../../src/lib.rs#L248) | receiver-type-required |
| `open_scoped` | `components.iter` | [248](../../src/lib.rs#L248) | receiver-type-required |
| `open_scoped` | `Err` | [250](../../src/lib.rs#L250) | external-constructor-callback-or-unresolved |
| `open_scoped` | `components.len` | [253](../../src/lib.rs#L253) | receiver-type-required |
| `open_scoped` | `openat(&descriptor, *name, flags, Mode::empty()).map_err` | [257](../../src/lib.rs#L257) | receiver-type-required |
| `open_scoped` | `openat` | [257](../../src/lib.rs#L257) | external-constructor-callback-or-unresolved |
| `open_scoped` | `Ok` | [259](../../src/lib.rs#L259) | external-constructor-callback-or-unresolved |
| `open_scoped` | `fs::File::from` | [259](../../src/lib.rs#L259) | external-constructor-callback-or-unresolved |
| `directory_entries` | `open_scoped` | [264](../../src/lib.rs#L264) | [workspace-service::open_scoped](../../src/lib.rs#L236) |
| `directory_entries` | `Dir::read_from(&file).map_err` | [265](../../src/lib.rs#L265) | receiver-type-required |
| `directory_entries` | `Dir::read_from` | [265](../../src/lib.rs#L265) | external-constructor-callback-or-unresolved |
| `directory_entries` | `Vec::new` | [266](../../src/lib.rs#L266) | external-constructor-callback-or-unresolved |
| `directory_entries` | `child.map_err` | [268](../../src/lib.rs#L268) | receiver-type-required |
| `directory_entries` | `child             .file_name()             .to_str()             .map_err` | [269](../../src/lib.rs#L269) | receiver-type-required |
| `directory_entries` | `child             .file_name()             .to_str` | [269](../../src/lib.rs#L269) | receiver-type-required |
| `directory_entries` | `child             .file_name` | [269](../../src/lib.rs#L269) | receiver-type-required |
| `directory_entries` | `fail` | [272](../../src/lib.rs#L272), [277](../../src/lib.rs#L277) | [workspace-service::fail](../../src/lib.rs#L24) |
| `directory_entries` | `result.len` | [276](../../src/lib.rs#L276) | receiver-type-required |
| `directory_entries` | `Err` | [277](../../src/lib.rs#L277) | external-constructor-callback-or-unresolved |
| `directory_entries` | `target             .join(name)             .strip_prefix(root)             .unwrap()             .to_string_lossy()             .into_owned` | [279](../../src/lib.rs#L279) | receiver-type-required |
| `directory_entries` | `target             .join(name)             .strip_prefix(root)             .unwrap()             .to_string_lossy` | [279](../../src/lib.rs#L279) | receiver-type-required |
| `directory_entries` | `target             .join(name)             .strip_prefix(root)             .unwrap` | [279](../../src/lib.rs#L279) | receiver-type-required |
| `directory_entries` | `target             .join(name)             .strip_prefix` | [279](../../src/lib.rs#L279) | receiver-type-required |
| `directory_entries` | `target             .join` | [279](../../src/lib.rs#L279) | receiver-type-required |
| `directory_entries` | `child.file_type` | [285](../../src/lib.rs#L285) | receiver-type-required |
| `directory_entries` | `result.push` | [291](../../src/lib.rs#L291) | receiver-type-required |
| `directory_entries` | `Ok` | [293](../../src/lib.rs#L293) | external-constructor-callback-or-unresolved |
| `files` | `request.workspace_id.is_empty` | [297](../../src/lib.rs#L297) | receiver-type-required |
| `files` | `Err` | [298](../../src/lib.rs#L298), [315](../../src/lib.rs#L315), [330](../../src/lib.rs#L330), [343](../../src/lib.rs#L343), [356](../../src/lib.rs#L356) | external-constructor-callback-or-unresolved |
| `files` | `fail` | [298](../../src/lib.rs#L298), [315](../../src/lib.rs#L315), [330](../../src/lib.rs#L330), [343](../../src/lib.rs#L343), [356](../../src/lib.rs#L356) | [workspace-service::fail](../../src/lib.rs#L24) |
| `files` | `locate` | [300](../../src/lib.rs#L300) | [workspace-service::locate](../../src/lib.rs#L55) |
| `files` | `bounded` | [303](../../src/lib.rs#L303), [312](../../src/lib.rs#L312), [325](../../src/lib.rs#L325) | [workspace-service::bounded](../../src/lib.rs#L74) |
| `files` | `directory_entries` | [304](../../src/lib.rs#L304) | [workspace-service::directory_entries](../../src/lib.rs#L262) |
| `files` | `children.sort_by` | [305](../../src/lib.rs#L305) | receiver-type-required |
| `files` | `a["name"].as_str().cmp` | [305](../../src/lib.rs#L305) | receiver-type-required |
| `files` | `a["name"].as_str` | [305](../../src/lib.rs#L305) | receiver-type-required |
| `files` | `b["name"].as_str` | [305](../../src/lib.rs#L305) | receiver-type-required |
| `files` | `children.iter().take(limit).cloned().collect::<Vec<_>>` | [306](../../src/lib.rs#L306) | receiver-type-required |
| `files` | `children.iter().take(limit).cloned` | [306](../../src/lib.rs#L306) | receiver-type-required |
| `files` | `children.iter().take` | [306](../../src/lib.rs#L306) | receiver-type-required |
| `files` | `children.iter` | [306](../../src/lib.rs#L306) | receiver-type-required |
| `files` | `Ok` | [307](../../src/lib.rs#L307), [351](../../src/lib.rs#L351) | external-constructor-callback-or-unresolved |
| `files` | `request.query.as_deref().unwrap_or("").trim().to_lowercase` | [313](../../src/lib.rs#L313) | receiver-type-required |
| `files` | `request.query.as_deref().unwrap_or("").trim` | [313](../../src/lib.rs#L313) | receiver-type-required |
| `files` | `request.query.as_deref().unwrap_or` | [313](../../src/lib.rs#L313) | receiver-type-required |
| `files` | `request.query.as_deref` | [313](../../src/lib.rs#L313) | receiver-type-required |
| `files` | `needle.is_empty` | [314](../../src/lib.rs#L314) | receiver-type-required |
| `files` | `needle.chars().count` | [314](../../src/lib.rs#L314) | receiver-type-required |
| `files` | `needle.chars` | [314](../../src/lib.rs#L314) | receiver-type-required |
| `files` | `search::search_files` | [318](../../src/lib.rs#L318) | [workspace-service::search::search_files](../../src/search.rs#L36) |
| `files` | `Some` | [322](../../src/lib.rs#L322), [325](../../src/lib.rs#L325) | external-constructor-callback-or-unresolved |
| `files` | `open_scoped` | [327](../../src/lib.rs#L327) | [workspace-service::open_scoped](../../src/lib.rs#L236) |
| `files` | `file.metadata` | [328](../../src/lib.rs#L328), [341](../../src/lib.rs#L341) | receiver-type-required |
| `files` | `before.is_file` | [329](../../src/lib.rs#L329) | receiver-type-required |
| `files` | `Vec::new` | [332](../../src/lib.rs#L332) | external-constructor-callback-or-unresolved |
| `files` | `(&file).take(maximum as u64 + 1).read_to_end` | [335](../../src/lib.rs#L335) | receiver-type-required |
| `files` | `(&file).take` | [335](../../src/lib.rs#L335) | receiver-type-required |
| `files` | `(&file).read_to_end` | [338](../../src/lib.rs#L338) | receiver-type-required |
| `files` | `before.len` | [342](../../src/lib.rs#L342) | receiver-type-required |
| `files` | `after.len` | [342](../../src/lib.rs#L342), [346](../../src/lib.rs#L346) | receiver-type-required |
| `files` | `before.modified` | [342](../../src/lib.rs#L342) | receiver-type-required |
| `files` | `after.modified` | [342](../../src/lib.rs#L342) | receiver-type-required |
| `files` | `maximum.is_some_and` | [345](../../src/lib.rs#L345) | receiver-type-required |
| `files` | `bytes.len` | [345](../../src/lib.rs#L345), [346](../../src/lib.rs#L346) | receiver-type-required |
| `files` | `bytes.truncate` | [348](../../src/lib.rs#L348) | receiver-type-required |
| `files` | `(!truncated).then` | [350](../../src/lib.rs#L350) | receiver-type-required |
| `text_pages_preserve_empty_lines_unicode_and_eof` | `tempfile::tempdir().unwrap` | [365](../../src/lib.rs#L365) | receiver-type-required |
| `text_pages_preserve_empty_lines_unicode_and_eof` | `tempfile::tempdir` | [365](../../src/lib.rs#L365) | external-constructor-callback-or-unresolved |
| `text_pages_preserve_empty_lines_unicode_and_eof` | `fs::write(workspace.path().join("text"), "第一行\r\n\nlast\n").unwrap` | [366](../../src/lib.rs#L366) | receiver-type-required |
| `text_pages_preserve_empty_lines_unicode_and_eof` | `fs::write` | [366](../../src/lib.rs#L366), [380](../../src/lib.rs#L380), [385](../../src/lib.rs#L385) | external-constructor-callback-or-unresolved |
| `text_pages_preserve_empty_lines_unicode_and_eof` | `workspace.path().join` | [366](../../src/lib.rs#L366), [380](../../src/lib.rs#L380), [386](../../src/lib.rs#L386) | receiver-type-required |
| `text_pages_preserve_empty_lines_unicode_and_eof` | `workspace.path` | [366](../../src/lib.rs#L366), [367](../../src/lib.rs#L367), [371](../../src/lib.rs#L371), [376](../../src/lib.rs#L376), [380](../../src/lib.rs#L380), [386](../../src/lib.rs#L386) | receiver-type-required |
| `text_pages_preserve_empty_lines_unicode_and_eof` | `file_text_page(workspace.path(), "text", 1, 2).unwrap` | [367](../../src/lib.rs#L367) | receiver-type-required |
| `text_pages_preserve_empty_lines_unicode_and_eof` | `file_text_page` | [367](../../src/lib.rs#L367), [371](../../src/lib.rs#L371), [376](../../src/lib.rs#L376) | external-constructor-callback-or-unresolved |
| `text_pages_preserve_empty_lines_unicode_and_eof` | `file_text_page(workspace.path(), "text", 3, 2).unwrap` | [371](../../src/lib.rs#L371) | receiver-type-required |
| `text_pages_preserve_empty_lines_unicode_and_eof` | `file_text_page(workspace.path(), "text", 4, 2).unwrap` | [376](../../src/lib.rs#L376) | receiver-type-required |
| `text_pages_preserve_empty_lines_unicode_and_eof` | `fs::write(workspace.path().join("text"), "no newline").unwrap` | [380](../../src/lib.rs#L380) | receiver-type-required |
| `text_pages_preserve_empty_lines_unicode_and_eof` | `fs::write(             workspace.path().join("text"),             vec![b'x'; 4 * 1024 * 1024 + 1],         )         .unwrap` | [385](../../src/lib.rs#L385) | receiver-type-required |
| `byte_pages_are_bounded_and_detect_same_size_replacement` | `tempfile::tempdir().unwrap` | [399](../../src/lib.rs#L399) | receiver-type-required |
| `byte_pages_are_bounded_and_detect_same_size_replacement` | `tempfile::tempdir` | [399](../../src/lib.rs#L399) | external-constructor-callback-or-unresolved |
| `byte_pages_are_bounded_and_detect_same_size_replacement` | `fs::write(workspace.path().join("file"), [0, 255, 2, 3, 4]).unwrap` | [400](../../src/lib.rs#L400) | receiver-type-required |
| `byte_pages_are_bounded_and_detect_same_size_replacement` | `fs::write` | [400](../../src/lib.rs#L400), [410](../../src/lib.rs#L410) | external-constructor-callback-or-unresolved |
| `byte_pages_are_bounded_and_detect_same_size_replacement` | `workspace.path().join` | [400](../../src/lib.rs#L400), [410](../../src/lib.rs#L410), [412](../../src/lib.rs#L412), [413](../../src/lib.rs#L413) | receiver-type-required |
| `byte_pages_are_bounded_and_detect_same_size_replacement` | `workspace.path` | [400](../../src/lib.rs#L400), [401](../../src/lib.rs#L401), [402](../../src/lib.rs#L402), [410](../../src/lib.rs#L410), [412](../../src/lib.rs#L412), [413](../../src/lib.rs#L413) | receiver-type-required |
| `byte_pages_are_bounded_and_detect_same_size_replacement` | `file_byte_page(workspace.path(), "file", 0, 2).unwrap` | [401](../../src/lib.rs#L401) | receiver-type-required |
| `byte_pages_are_bounded_and_detect_same_size_replacement` | `file_byte_page` | [401](../../src/lib.rs#L401), [402](../../src/lib.rs#L402) | external-constructor-callback-or-unresolved |
| `byte_pages_are_bounded_and_detect_same_size_replacement` | `file_byte_page(workspace.path(), "file", 2, 3).unwrap` | [402](../../src/lib.rs#L402) | receiver-type-required |
| `byte_pages_are_bounded_and_detect_same_size_replacement` | `fs::write(workspace.path().join("replacement"), [5, 6, 7, 8, 9]).unwrap` | [410](../../src/lib.rs#L410) | receiver-type-required |
| `byte_pages_are_bounded_and_detect_same_size_replacement` | `fs::rename(             workspace.path().join("replacement"),             workspace.path().join("file"),         )         .unwrap` | [411](../../src/lib.rs#L411) | receiver-type-required |
| `byte_pages_are_bounded_and_detect_same_size_replacement` | `fs::rename` | [411](../../src/lib.rs#L411) | external-constructor-callback-or-unresolved |
| `byte_page_reads_large_sparse_file_without_full_snapshot` | `tempfile::tempdir().unwrap` | [428](../../src/lib.rs#L428) | receiver-type-required |
| `byte_page_reads_large_sparse_file_without_full_snapshot` | `tempfile::tempdir` | [428](../../src/lib.rs#L428) | external-constructor-callback-or-unresolved |
| `byte_page_reads_large_sparse_file_without_full_snapshot` | `fs::File::create(workspace.path().join("large")).unwrap` | [429](../../src/lib.rs#L429) | receiver-type-required |
| `byte_page_reads_large_sparse_file_without_full_snapshot` | `fs::File::create` | [429](../../src/lib.rs#L429) | external-constructor-callback-or-unresolved |
| `byte_page_reads_large_sparse_file_without_full_snapshot` | `workspace.path().join` | [429](../../src/lib.rs#L429) | receiver-type-required |
| `byte_page_reads_large_sparse_file_without_full_snapshot` | `workspace.path` | [429](../../src/lib.rs#L429), [434](../../src/lib.rs#L434) | receiver-type-required |
| `byte_page_reads_large_sparse_file_without_full_snapshot` | `file.set_len(size).unwrap` | [431](../../src/lib.rs#L431) | receiver-type-required |
| `byte_page_reads_large_sparse_file_without_full_snapshot` | `file.set_len` | [431](../../src/lib.rs#L431) | receiver-type-required |
| `byte_page_reads_large_sparse_file_without_full_snapshot` | `file.seek(SeekFrom::Start(size - 4)).unwrap` | [432](../../src/lib.rs#L432) | receiver-type-required |
| `byte_page_reads_large_sparse_file_without_full_snapshot` | `file.seek` | [432](../../src/lib.rs#L432) | receiver-type-required |
| `byte_page_reads_large_sparse_file_without_full_snapshot` | `SeekFrom::Start` | [432](../../src/lib.rs#L432) | external-constructor-callback-or-unresolved |
| `byte_page_reads_large_sparse_file_without_full_snapshot` | `file.write_all(b"tail").unwrap` | [433](../../src/lib.rs#L433) | receiver-type-required |
| `byte_page_reads_large_sparse_file_without_full_snapshot` | `file.write_all` | [433](../../src/lib.rs#L433) | receiver-type-required |
| `byte_page_reads_large_sparse_file_without_full_snapshot` | `file_byte_page(workspace.path(), "large", size - 4, 4).unwrap` | [434](../../src/lib.rs#L434) | receiver-type-required |
| `byte_page_reads_large_sparse_file_without_full_snapshot` | `file_byte_page` | [434](../../src/lib.rs#L434) | external-constructor-callback-or-unresolved |
| `complete_snapshot_is_bounded_scoped_and_independent_of_later_writes` | `tempfile::tempdir().unwrap` | [442](../../src/lib.rs#L442), [443](../../src/lib.rs#L443) | receiver-type-required |
| `complete_snapshot_is_bounded_scoped_and_independent_of_later_writes` | `tempfile::tempdir` | [442](../../src/lib.rs#L442), [443](../../src/lib.rs#L443) | external-constructor-callback-or-unresolved |
| `complete_snapshot_is_bounded_scoped_and_independent_of_later_writes` | `fs::write(workspace.path().join("file"), b"original").unwrap` | [444](../../src/lib.rs#L444) | receiver-type-required |
| `complete_snapshot_is_bounded_scoped_and_independent_of_later_writes` | `fs::write` | [444](../../src/lib.rs#L444), [446](../../src/lib.rs#L446), [453](../../src/lib.rs#L453) | external-constructor-callback-or-unresolved |
| `complete_snapshot_is_bounded_scoped_and_independent_of_later_writes` | `workspace.path().join` | [444](../../src/lib.rs#L444), [446](../../src/lib.rs#L446), [454](../../src/lib.rs#L454) | receiver-type-required |
| `complete_snapshot_is_bounded_scoped_and_independent_of_later_writes` | `workspace.path` | [444](../../src/lib.rs#L444), [445](../../src/lib.rs#L445), [446](../../src/lib.rs#L446), [454](../../src/lib.rs#L454) | receiver-type-required |
| `complete_snapshot_is_bounded_scoped_and_independent_of_later_writes` | `file_snapshot(workspace.path(), "file", 8).unwrap` | [445](../../src/lib.rs#L445) | receiver-type-required |
| `complete_snapshot_is_bounded_scoped_and_independent_of_later_writes` | `file_snapshot` | [445](../../src/lib.rs#L445) | external-constructor-callback-or-unresolved |
| `complete_snapshot_is_bounded_scoped_and_independent_of_later_writes` | `fs::write(workspace.path().join("file"), b"changed!").unwrap` | [446](../../src/lib.rs#L446) | receiver-type-required |
| `complete_snapshot_is_bounded_scoped_and_independent_of_later_writes` | `fs::write(outside.path().join("secret"), b"outside").unwrap` | [453](../../src/lib.rs#L453) | receiver-type-required |
| `complete_snapshot_is_bounded_scoped_and_independent_of_later_writes` | `outside.path().join` | [453](../../src/lib.rs#L453), [454](../../src/lib.rs#L454) | receiver-type-required |
| `complete_snapshot_is_bounded_scoped_and_independent_of_later_writes` | `outside.path` | [453](../../src/lib.rs#L453), [454](../../src/lib.rs#L454) | receiver-type-required |
| `complete_snapshot_is_bounded_scoped_and_independent_of_later_writes` | `std::os::unix::fs::symlink(outside.path().join("secret"), workspace.path().join("link"))             .unwrap` | [454](../../src/lib.rs#L454) | receiver-type-required |
| `complete_snapshot_is_bounded_scoped_and_independent_of_later_writes` | `std::os::unix::fs::symlink` | [454](../../src/lib.rs#L454) | external-constructor-callback-or-unresolved |
| `replacement_after_resolution_cannot_escape_descriptor_walk` | `tempfile::tempdir().unwrap` | [464](../../src/lib.rs#L464), [465](../../src/lib.rs#L465) | receiver-type-required |
| `replacement_after_resolution_cannot_escape_descriptor_walk` | `tempfile::tempdir` | [464](../../src/lib.rs#L464), [465](../../src/lib.rs#L465) | external-constructor-callback-or-unresolved |
| `replacement_after_resolution_cannot_escape_descriptor_walk` | `fs::create_dir(workspace.path().join("folder")).unwrap` | [466](../../src/lib.rs#L466) | receiver-type-required |
| `replacement_after_resolution_cannot_escape_descriptor_walk` | `fs::create_dir` | [466](../../src/lib.rs#L466) | external-constructor-callback-or-unresolved |
| `replacement_after_resolution_cannot_escape_descriptor_walk` | `workspace.path().join` | [466](../../src/lib.rs#L466), [467](../../src/lib.rs#L467), [471](../../src/lib.rs#L471), [472](../../src/lib.rs#L472), [475](../../src/lib.rs#L475) | receiver-type-required |
| `replacement_after_resolution_cannot_escape_descriptor_walk` | `workspace.path` | [466](../../src/lib.rs#L466), [467](../../src/lib.rs#L467), [469](../../src/lib.rs#L469), [471](../../src/lib.rs#L471), [472](../../src/lib.rs#L472), [475](../../src/lib.rs#L475) | receiver-type-required |
| `replacement_after_resolution_cannot_escape_descriptor_walk` | `fs::write(workspace.path().join("folder/data"), "allowed").unwrap` | [467](../../src/lib.rs#L467) | receiver-type-required |
| `replacement_after_resolution_cannot_escape_descriptor_walk` | `fs::write` | [467](../../src/lib.rs#L467), [468](../../src/lib.rs#L468) | external-constructor-callback-or-unresolved |
| `replacement_after_resolution_cannot_escape_descriptor_walk` | `fs::write(outside.path().join("data"), "must not read").unwrap` | [468](../../src/lib.rs#L468) | receiver-type-required |
| `replacement_after_resolution_cannot_escape_descriptor_walk` | `outside.path().join` | [468](../../src/lib.rs#L468) | receiver-type-required |
| `replacement_after_resolution_cannot_escape_descriptor_walk` | `outside.path` | [468](../../src/lib.rs#L468), [475](../../src/lib.rs#L475) | receiver-type-required |
| `replacement_after_resolution_cannot_escape_descriptor_walk` | `locate(workspace.path(), "folder/data").unwrap` | [469](../../src/lib.rs#L469) | receiver-type-required |
| `replacement_after_resolution_cannot_escape_descriptor_walk` | `locate` | [469](../../src/lib.rs#L469) | external-constructor-callback-or-unresolved |
| `replacement_after_resolution_cannot_escape_descriptor_walk` | `fs::rename(             workspace.path().join("folder"),             workspace.path().join("original"),         )         .unwrap` | [470](../../src/lib.rs#L470) | receiver-type-required |
| `replacement_after_resolution_cannot_escape_descriptor_walk` | `fs::rename` | [470](../../src/lib.rs#L470) | external-constructor-callback-or-unresolved |
| `replacement_after_resolution_cannot_escape_descriptor_walk` | `std::os::unix::fs::symlink(outside.path(), workspace.path().join("folder")).unwrap` | [475](../../src/lib.rs#L475) | receiver-type-required |
| `replacement_after_resolution_cannot_escape_descriptor_walk` | `std::os::unix::fs::symlink` | [475](../../src/lib.rs#L475) | external-constructor-callback-or-unresolved |
