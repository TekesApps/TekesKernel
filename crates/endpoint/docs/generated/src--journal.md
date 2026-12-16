# endpoint::journal

[Package atlas](index.md) · [Source](../../src/journal.rs)

## Declarations

Visibility is the declaration spelling; trait members and reexports require their enclosing interface. `cfg` is not evaluated.

| Symbol | Kind | Visibility | Test / cfg |
|---|---|---|---|
| [endpoint::journal::JOURNAL_RECORD_VERSION](../../src/journal.rs#L18) | const_item | `pub` |  |
| [endpoint::journal::JournalRecord](../../src/journal.rs#L22) | struct_item | `pub` |  |
| [endpoint::journal::JournalRecord::validate](../../src/journal.rs#L30) | function_item | `pub` |  |
| [endpoint::journal::JournalRecord::canonical_bytes](../../src/journal.rs#L53) | function_item | `pub` |  |
| [endpoint::journal::JOURNAL_FILE](../../src/journal.rs#L61) | const_item | `pub` |  |
| [endpoint::journal::LOCK_FILE](../../src/journal.rs#L62) | const_item | `pub` |  |
| [endpoint::journal::retire_outdated_journal](../../src/journal.rs#L74) | function_item | `private` |  |
| [endpoint::journal::retire_legacy_journal](../../src/journal.rs#L108) | function_item | `private` |  |
| [endpoint::journal::FileFingerprint](../../src/journal.rs#L132) | struct_item | `pub(crate)` |  |
| [endpoint::journal::FileFingerprint::from_metadata](../../src/journal.rs#L146) | function_item | `pub` |  |
| [endpoint::journal::FileFingerprint::from_path](../../src/journal.rs#L163) | function_item | `pub` |  |
| [endpoint::journal::FileFingerprint::from_path_opt](../../src/journal.rs#L167) | function_item | `pub` |  |
| [endpoint::journal::FileFingerprint::same_identity](../../src/journal.rs#L175) | function_item | `pub` |  |
| [endpoint::journal::JournalTail](../../src/journal.rs#L190) | struct_item | `pub` |  |
| [endpoint::journal::EndpointJournal](../../src/journal.rs#L201) | struct_item | `pub` |  |
| [endpoint::journal::JournalCache](../../src/journal.rs#L208) | struct_item | `private` |  |
| [endpoint::journal::JournalCache::new](../../src/journal.rs#L217) | function_item | `private` |  |
| [endpoint::journal::JournalStreamHash](../../src/journal.rs#L242) | struct_item | `private` |  |
| [endpoint::journal::hash_file_stream](../../src/journal.rs#L248) | function_item | `private` |  |
| [endpoint::journal::EndpointJournal::open](../../src/journal.rs#L291) | function_item | `pub` |  |
| [endpoint::journal::EndpointJournal::path](../../src/journal.rs#L325) | function_item | `pub` |  |
| [endpoint::journal::EndpointJournal::thread_folder](../../src/journal.rs#L330) | function_item | `pub` |  |
| [endpoint::journal::EndpointJournal::records](../../src/journal.rs#L336) | function_item | `pub` |  |
| [endpoint::journal::EndpointJournal::event](../../src/journal.rs#L349) | function_item | `pub` |  |
| [endpoint::journal::EndpointJournal::last_seq](../../src/journal.rs#L367) | function_item | `pub` |  |
| [endpoint::journal::EndpointJournal::tail_summary](../../src/journal.rs#L373) | function_item | `pub` |  |
| [endpoint::journal::EndpointJournal::last_settled_endpoint_seq](../../src/journal.rs#L402) | function_item | `pub` |  |
| [endpoint::journal::EndpointJournal::kernel_anchor_for_endpoint_seq](../../src/journal.rs#L435) | function_item | `pub` |  |
| [endpoint::journal::EndpointJournal::append_kernel](../../src/journal.rs#L454) | function_item | `pub` |  |
| [endpoint::journal::EndpointJournal::append_kernel_batch](../../src/journal.rs#L467) | function_item | `pub` |  |
| [endpoint::journal::EndpointJournal::append_batch](../../src/journal.rs#L495) | function_item | `private` |  |
| [endpoint::journal::EndpointJournal::replace_verified](../../src/journal.rs#L554) | function_item | `pub` |  |
| [endpoint::journal::EndpointJournal::repair_tail](../../src/journal.rs#L587) | function_item | `private` |  |
| [endpoint::journal::EndpointJournal::refresh_cache_unlocked](../../src/journal.rs#L608) | function_item | `private` |  |
| [endpoint::journal::EndpointJournal::append_verified_tail](../../src/journal.rs#L640) | function_item | `pub(crate)` |  |
| [endpoint::journal::parse_records](../../src/journal.rs#L694) | function_item | `private` |  |
| [endpoint::journal::identity](../../src/journal.rs#L733) | function_item | `private` |  |
| [endpoint::journal::JournalError](../../src/journal.rs#L741) | enum_item | `pub` |  |
| [endpoint::journal::tests::event](../../src/journal.rs#L768) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::journal::tests::append_is_durable_and_idempotent](../../src/journal.rs#L781) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::journal::tests::an_outdated_record_version_retires_the_journal_on_open](../../src/journal.rs#L796) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::journal::tests::a_legacy_journal_is_retired_on_open_and_rebuilt_from_the_ledger](../../src/journal.rs#L815) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::journal::tests::partial_tail_is_truncated](../../src/journal.rs#L827) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::journal::tests::fork_anchor_requires_the_last_projection_slot](../../src/journal.rs#L844) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::journal::tests::outdated_version_retires_using_first_nonempty_line_only](../../src/journal.rs#L866) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::journal::repair_cache_tests::open_keeps_the_validated_records_so_the_first_use_does_not_parse_again](../../src/journal.rs#L898) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::journal::repair_cache_tests::tail_summary_length_and_rows_come_from_one_snapshot](../../src/journal.rs#L934) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::journal::repair_cache_tests::same_length_in_place_mutation_is_detected_by_prefix_checksum](../../src/journal.rs#L963) | function_item | `private` | test; #[cfg(test)] |

## Imports / reexports

| Local name | Source path | Visibility |
|---|---|---|
| `HashMap` | `std::collections::HashMap` | `private` |
| `HashSet` | `std::collections::HashSet` | `private` |
| `fs` | `std::fs` | `private` |
| `OpenOptions` | `std::fs::OpenOptions` | `private` |
| `BufRead` | `std::io::BufRead` | `private` |
| `BufReader` | `std::io::BufReader` | `private` |
| `Read` | `std::io::Read` | `private` |
| `Write` | `std::io::Write` | `private` |
| `Path` | `std::path::Path` | `private` |
| `PathBuf` | `std::path::PathBuf` | `private` |
| `Mutex` | `std::sync::Mutex` | `private` |
| `Deserialize` | `serde::Deserialize` | `private` |
| `Serialize` | `serde::Serialize` | `private` |
| `Digest` | `sha2::Digest` | `private` |
| `Sha256` | `sha2::Sha256` | `private` |
| `DirectoryLock` | `store::DirectoryLock` | `private` |
| `FullSync` | `store::FullSync` | `private` |
| `NamedLock` | `store::NamedLock` | `private` |
| `Error` | `thiserror::Error` | `private` |
| `EndpointTypeError` | `crate::types::EndpointTypeError` | `private` |
| `MAX_SAFE_SEQUENCE` | `crate::types::MAX_SAFE_SEQUENCE` | `private` |
| `SessionEvent` | `crate::types::SessionEvent` | `private` |
| `IJsonValue` | `schema::IJsonValue` | `private` |
| `*` | `super::*` | `private` |
| `*` | `super::*` | `private` |

## Module declarations

| Module | Visibility | Attributes |
|---|---|---|
| `endpoint::journal::tests` | `private` | #[cfg(test)] |
| `endpoint::journal::repair_cache_tests` | `private` | #[cfg(test)] |

## Function call graphs

Edges below are syntactically resolved calls only, including private functions. Graphs partition callers into groups of 20; they are not execution order. All unresolved sites are listed below and in the JSON inventory.

<details><summary>Functions 1–20: 15 direct edges</summary>

```mermaid
flowchart TD
  n0["endpoint::journal::retire_legacy_journal"]
  n1["endpoint::journal::FileFingerprint::from_metadata"]
  n2["endpoint::journal::FileFingerprint::from_path"]
  n3["endpoint::journal::FileFingerprint::from_path_opt"]
  n4["endpoint::journal::FileFingerprint::same_identity"]
  n5["endpoint::journal::JournalCache::new"]
  n6["endpoint::journal::hash_file_stream"]
  n7["endpoint::journal::EndpointJournal::open"]
  n8["endpoint::journal::JournalRecord::validate"]
  n9["endpoint::journal::EndpointJournal::path"]
  n10["endpoint::journal::EndpointJournal::thread_folder"]
  n11["endpoint::journal::EndpointJournal::records"]
  n12["endpoint::journal::EndpointJournal::event"]
  n13["endpoint::journal::EndpointJournal::last_seq"]
  n14["endpoint::journal::EndpointJournal::tail_summary"]
  n15["endpoint::journal::EndpointJournal::last_settled_endpoint_seq"]
  n16["endpoint::journal::EndpointJournal::kernel_anchor_for_endpoint_seq"]
  n17["endpoint::journal::EndpointJournal::append_kernel"]
  n18["endpoint::journal::EndpointJournal::append_kernel_batch"]
  n19["endpoint::journal::JournalRecord::canonical_bytes"]
  n20["endpoint::journal::EndpointJournal::refresh_cache_unlocked"]
  n21["endpoint::journal::retire_outdated_journal"]
  n22["store::platform::DirectoryLock::shared"]
  n23["store::platform::NamedLock::shared"]
  n2 --> n1
  n3 --> n1
  n7 --> n0
  n7 --> n21
  n7 --> n22
  n11 --> n20
  n11 --> n23
  n12 --> n20
  n12 --> n23
  n13 --> n14
  n14 --> n20
  n14 --> n23
  n15 --> n11
  n16 --> n11
  n17 --> n18
```

</details>

<details><summary>Functions 21–28: 24 direct edges</summary>

```mermaid
flowchart TD
  n0["endpoint::journal::FileFingerprint::from_metadata"]
  n1["endpoint::journal::FileFingerprint::from_path"]
  n2["endpoint::journal::FileFingerprint::from_path_opt"]
  n3["endpoint::journal::JournalCache::new"]
  n4["endpoint::journal::hash_file_stream"]
  n5["endpoint::journal::EndpointJournal::thread_folder"]
  n6["endpoint::journal::EndpointJournal::append_kernel_batch"]
  n7["endpoint::journal::EndpointJournal::append_batch"]
  n8["endpoint::journal::EndpointJournal::replace_verified"]
  n9["endpoint::journal::EndpointJournal::repair_tail"]
  n10["endpoint::journal::EndpointJournal::refresh_cache_unlocked"]
  n11["endpoint::journal::EndpointJournal::append_verified_tail"]
  n12["endpoint::journal::parse_records"]
  n13["endpoint::journal::identity"]
  n14["schema::metrics::note_journal_parse"]
  n15["store::platform::NamedLock::exclusive"]
  n16["store::platform::FullSync::full_sync"]
  n17["store::platform::DirectoryLock::shared"]
  n6 --> n7
  n7 --> n10
  n7 --> n13
  n7 --> n15
  n7 --> n16
  n8 --> n3
  n8 --> n5
  n8 --> n15
  n8 --> n16
  n9 --> n3
  n9 --> n12
  n9 --> n15
  n9 --> n16
  n10 --> n3
  n10 --> n4
  n10 --> n12
  n11 --> n0
  n11 --> n1
  n11 --> n2
  n11 --> n13
  n11 --> n15
  n11 --> n16
  n11 --> n17
  n12 --> n14
```

</details>

## Call sites

Includes test functions (marked in declarations). Receiver-type-required sites need type analysis/manual tracing. Calls in closures are attributed to their enclosing function; their occurrence here does not mean the closure executes immediately.

| Caller | Callee expression | Source lines | Target / classification |
|---|---|---|---|
| `validate` | `Err` | [32](../../src/journal.rs#L32), [41](../../src/journal.rs#L41), [46](../../src/journal.rs#L46) | external-constructor-callback-or-unresolved |
| `validate` | `JournalError::Corruption` | [32](../../src/journal.rs#L32), [41](../../src/journal.rs#L41), [46](../../src/journal.rs#L46) | external-constructor-callback-or-unresolved |
| `validate` | `self.event.validate` | [37](../../src/journal.rs#L37) | receiver-type-required |
| `validate` | `self.kernel_seqs.iter().any` | [38](../../src/journal.rs#L38) | receiver-type-required |
| `validate` | `self.kernel_seqs.iter` | [38](../../src/journal.rs#L38) | receiver-type-required |
| `validate` | `self.kernel_seqs.windows(2).any` | [39](../../src/journal.rs#L39) | receiver-type-required |
| `validate` | `self.kernel_seqs.windows` | [39](../../src/journal.rs#L39) | receiver-type-required |
| `validate` | `"kernel_seqs must be sorted and unique".to_owned` | [42](../../src/journal.rs#L42) | receiver-type-required |
| `validate` | `self.slot.is_empty` | [45](../../src/journal.rs#L45) | receiver-type-required |
| `validate` | `self.kernel_seqs.is_empty` | [45](../../src/journal.rs#L45) | receiver-type-required |
| `validate` | `"record must name its kernel slot and causal seqs".to_owned` | [47](../../src/journal.rs#L47) | receiver-type-required |
| `validate` | `Ok` | [50](../../src/journal.rs#L50) | external-constructor-callback-or-unresolved |
| `canonical_bytes` | `serde_json_canonicalizer::to_vec(self)             .map_err` | [54](../../src/journal.rs#L54) | receiver-type-required |
| `canonical_bytes` | `serde_json_canonicalizer::to_vec` | [54](../../src/journal.rs#L54) | external-constructor-callback-or-unresolved |
| `canonical_bytes` | `JournalError::Canonical` | [55](../../src/journal.rs#L55) | external-constructor-callback-or-unresolved |
| `canonical_bytes` | `error.to_string` | [55](../../src/journal.rs#L55) | receiver-type-required |
| `retire_outdated_journal` | `journal.exists` | [75](../../src/journal.rs#L75) | receiver-type-required |
| `retire_outdated_journal` | `Ok` | [76](../../src/journal.rs#L76), [85](../../src/journal.rs#L85), [98](../../src/journal.rs#L98), [105](../../src/journal.rs#L105) | external-constructor-callback-or-unresolved |
| `retire_outdated_journal` | `fs::File::open` | [78](../../src/journal.rs#L78), [104](../../src/journal.rs#L104) | external-constructor-callback-or-unresolved |
| `retire_outdated_journal` | `BufReader::new` | [79](../../src/journal.rs#L79) | external-constructor-callback-or-unresolved |
| `retire_outdated_journal` | `Vec::new` | [80](../../src/journal.rs#L80) | external-constructor-callback-or-unresolved |
| `retire_outdated_journal` | `first.clear` | [82](../../src/journal.rs#L82) | receiver-type-required |
| `retire_outdated_journal` | `reader.read_until` | [83](../../src/journal.rs#L83) | receiver-type-required |
| `retire_outdated_journal` | `first.last` | [87](../../src/journal.rs#L87) | receiver-type-required |
| `retire_outdated_journal` | `Some` | [87](../../src/journal.rs#L87), [97](../../src/journal.rs#L97) | external-constructor-callback-or-unresolved |
| `retire_outdated_journal` | `first.pop` | [88](../../src/journal.rs#L88) | receiver-type-required |
| `retire_outdated_journal` | `first.is_empty` | [90](../../src/journal.rs#L90) | receiver-type-required |
| `retire_outdated_journal` | `serde_json::from_slice::<serde_json::Value>(&first)         .ok()         .and_then` | [94](../../src/journal.rs#L94) | receiver-type-required |
| `retire_outdated_journal` | `serde_json::from_slice::<serde_json::Value>(&first)         .ok` | [94](../../src/journal.rs#L94) | receiver-type-required |
| `retire_outdated_journal` | `serde_json::from_slice::<serde_json::Value>` | [94](../../src/journal.rs#L94) | external-constructor-callback-or-unresolved |
| `retire_outdated_journal` | `value.get("v").and_then` | [96](../../src/journal.rs#L96) | receiver-type-required |
| `retire_outdated_journal` | `value.get` | [96](../../src/journal.rs#L96) | receiver-type-required |
| `retire_outdated_journal` | `fs::remove_file` | [100](../../src/journal.rs#L100), [102](../../src/journal.rs#L102) | external-constructor-callback-or-unresolved |
| `retire_outdated_journal` | `lock.exists` | [101](../../src/journal.rs#L101) | receiver-type-required |
| `retire_outdated_journal` | `fs::File::open(folder)?.sync_all` | [104](../../src/journal.rs#L104) | receiver-type-required |
| `retire_legacy_journal` | `journal.exists` | [109](../../src/journal.rs#L109) | receiver-type-required |
| `retire_legacy_journal` | `Ok` | [110](../../src/journal.rs#L110), [128](../../src/journal.rs#L128) | external-constructor-callback-or-unresolved |
| `retire_legacy_journal` | `folder.join` | [119](../../src/journal.rs#L119) | receiver-type-required |
| `retire_legacy_journal` | `legacy.exists` | [120](../../src/journal.rs#L120) | receiver-type-required |
| `retire_legacy_journal` | `fs::remove_file` | [121](../../src/journal.rs#L121) | external-constructor-callback-or-unresolved |
| `retire_legacy_journal` | `fs::File::open(folder)?.sync_all` | [126](../../src/journal.rs#L126) | receiver-type-required |
| `retire_legacy_journal` | `fs::File::open` | [126](../../src/journal.rs#L126) | external-constructor-callback-or-unresolved |
| `from_metadata` | `meta.len` | [150](../../src/journal.rs#L150) | receiver-type-required |
| `from_metadata` | `meta.modified().ok` | [151](../../src/journal.rs#L151) | receiver-type-required |
| `from_metadata` | `meta.modified` | [151](../../src/journal.rs#L151) | receiver-type-required |
| `from_metadata` | `meta.dev` | [153](../../src/journal.rs#L153) | receiver-type-required |
| `from_metadata` | `meta.ino` | [155](../../src/journal.rs#L155) | receiver-type-required |
| `from_metadata` | `meta.ctime` | [157](../../src/journal.rs#L157) | receiver-type-required |
| `from_metadata` | `meta.ctime_nsec` | [159](../../src/journal.rs#L159) | receiver-type-required |
| `from_path` | `Ok` | [164](../../src/journal.rs#L164) | external-constructor-callback-or-unresolved |
| `from_path` | `Self::from_metadata` | [164](../../src/journal.rs#L164) | [endpoint::journal::FileFingerprint::from_metadata](../../src/journal.rs#L146) |
| `from_path` | `fs::metadata` | [164](../../src/journal.rs#L164) | external-constructor-callback-or-unresolved |
| `from_path_opt` | `fs::metadata` | [168](../../src/journal.rs#L168) | external-constructor-callback-or-unresolved |
| `from_path_opt` | `Ok` | [169](../../src/journal.rs#L169), [170](../../src/journal.rs#L170) | external-constructor-callback-or-unresolved |
| `from_path_opt` | `Some` | [169](../../src/journal.rs#L169) | external-constructor-callback-or-unresolved |
| `from_path_opt` | `Self::from_metadata` | [169](../../src/journal.rs#L169) | [endpoint::journal::FileFingerprint::from_metadata](../../src/journal.rs#L146) |
| `from_path_opt` | `error.kind` | [170](../../src/journal.rs#L170) | receiver-type-required |
| `from_path_opt` | `Err` | [171](../../src/journal.rs#L171) | external-constructor-callback-or-unresolved |
| `new` | `HashMap::with_capacity` | [222](../../src/journal.rs#L222) | external-constructor-callback-or-unresolved |
| `new` | `records.len` | [222](../../src/journal.rs#L222) | receiver-type-required |
| `new` | `records.iter().enumerate` | [223](../../src/journal.rs#L223) | receiver-type-required |
| `new` | `records.iter` | [223](../../src/journal.rs#L223) | receiver-type-required |
| `new` | `identity` | [224](../../src/journal.rs#L224) | external-constructor-callback-or-unresolved |
| `new` | `identities.insert(identity, index).is_some` | [225](../../src/journal.rs#L225) | receiver-type-required |
| `new` | `identities.insert` | [225](../../src/journal.rs#L225) | receiver-type-required |
| `new` | `Err` | [226](../../src/journal.rs#L226) | external-constructor-callback-or-unresolved |
| `new` | `JournalError::Corruption` | [226](../../src/journal.rs#L226) | external-constructor-callback-or-unresolved |
| `new` | `"duplicate projection identity".to_owned` | [227](../../src/journal.rs#L227) | receiver-type-required |
| `new` | `hasher.clone().finalize().into` | [231](../../src/journal.rs#L231) | receiver-type-required |
| `new` | `hasher.clone().finalize` | [231](../../src/journal.rs#L231) | receiver-type-required |
| `new` | `hasher.clone` | [231](../../src/journal.rs#L231) | receiver-type-required |
| `new` | `Ok` | [232](../../src/journal.rs#L232) | external-constructor-callback-or-unresolved |
| `hash_file_stream` | `fs::File::open` | [252](../../src/journal.rs#L252) | external-constructor-callback-or-unresolved |
| `hash_file_stream` | `Sha256::new` | [253](../../src/journal.rs#L253) | external-constructor-callback-or-unresolved |
| `hash_file_stream` | `prefix_len.and_then` | [255](../../src/journal.rs#L255) | receiver-type-required |
| `hash_file_stream` | `(limit == 0).then` | [255](../../src/journal.rs#L255) | receiver-type-required |
| `hash_file_stream` | `Sha256::digest([]).into` | [255](../../src/journal.rs#L255) | receiver-type-required |
| `hash_file_stream` | `Sha256::digest` | [255](../../src/journal.rs#L255) | external-constructor-callback-or-unresolved |
| `hash_file_stream` | `file.read` | [259](../../src/journal.rs#L259) | receiver-type-required |
| `hash_file_stream` | `prefix_hash.is_none` | [265](../../src/journal.rs#L265) | receiver-type-required |
| `hash_file_stream` | `usize::try_from(limit - total).unwrap_or` | [268](../../src/journal.rs#L268) | receiver-type-required |
| `hash_file_stream` | `usize::try_from` | [268](../../src/journal.rs#L268) | external-constructor-callback-or-unresolved |
| `hash_file_stream` | `hasher.update` | [270](../../src/journal.rs#L270), [273](../../src/journal.rs#L273), [276](../../src/journal.rs#L276), [279](../../src/journal.rs#L279) | receiver-type-required |
| `hash_file_stream` | `Some` | [271](../../src/journal.rs#L271) | external-constructor-callback-or-unresolved |
| `hash_file_stream` | `hasher.clone().finalize().into` | [271](../../src/journal.rs#L271) | receiver-type-required |
| `hash_file_stream` | `hasher.clone().finalize` | [271](../../src/journal.rs#L271) | receiver-type-required |
| `hash_file_stream` | `hasher.clone` | [271](../../src/journal.rs#L271) | receiver-type-required |
| `hash_file_stream` | `total.saturating_add` | [281](../../src/journal.rs#L281) | receiver-type-required |
| `hash_file_stream` | `Ok` | [283](../../src/journal.rs#L283) | external-constructor-callback-or-unresolved |
| `hash_file_stream` | `hasher.finalize().into` | [286](../../src/journal.rs#L286) | receiver-type-required |
| `hash_file_stream` | `hasher.finalize` | [286](../../src/journal.rs#L286) | receiver-type-required |
| `open` | `thread_folder.as_ref` | [292](../../src/journal.rs#L292) | receiver-type-required |
| `open` | `folder.is_dir` | [293](../../src/journal.rs#L293) | receiver-type-required |
| `open` | `Err` | [294](../../src/journal.rs#L294) | external-constructor-callback-or-unresolved |
| `open` | `JournalError::Corruption` | [294](../../src/journal.rs#L294) | external-constructor-callback-or-unresolved |
| `open` | `DirectoryLock::shared` | [299](../../src/journal.rs#L299) | [store::platform::DirectoryLock::shared](../../../store/src/platform.rs#L58) |
| `open` | `folder.join` | [300](../../src/journal.rs#L300), [301](../../src/journal.rs#L301) | receiver-type-required |
| `open` | `retire_legacy_journal` | [302](../../src/journal.rs#L302) | [endpoint::journal::retire_legacy_journal](../../src/journal.rs#L108) |
| `open` | `retire_outdated_journal` | [303](../../src/journal.rs#L303) | [endpoint::journal::retire_outdated_journal](../../src/journal.rs#L74) |
| `open` | `path.exists` | [304](../../src/journal.rs#L304) | receiver-type-required |
| `open` | `lock_path.exists` | [305](../../src/journal.rs#L305) | receiver-type-required |
| `open` | `OpenOptions::new().create(true).append(true).open` | [306](../../src/journal.rs#L306) | receiver-type-required |
| `open` | `OpenOptions::new().create(true).append` | [306](../../src/journal.rs#L306) | receiver-type-required |
| `open` | `OpenOptions::new().create` | [306](../../src/journal.rs#L306) | receiver-type-required |
| `open` | `OpenOptions::new` | [306](../../src/journal.rs#L306), [307](../../src/journal.rs#L307) | external-constructor-callback-or-unresolved |
| `open` | `OpenOptions::new()             .create(true)             .append(true)             .open` | [307](../../src/journal.rs#L307) | receiver-type-required |
| `open` | `OpenOptions::new()             .create(true)             .append` | [307](../../src/journal.rs#L307) | receiver-type-required |
| `open` | `OpenOptions::new()             .create` | [307](../../src/journal.rs#L307) | receiver-type-required |
| `open` | `std::fs::File::open(folder)?.sync_all` | [312](../../src/journal.rs#L312) | receiver-type-required |
| `open` | `std::fs::File::open` | [312](../../src/journal.rs#L312) | external-constructor-callback-or-unresolved |
| `open` | `Mutex::new` | [318](../../src/journal.rs#L318) | external-constructor-callback-or-unresolved |
| `open` | `journal.repair_tail` | [320](../../src/journal.rs#L320) | receiver-type-required |
| `open` | `Ok` | [321](../../src/journal.rs#L321) | external-constructor-callback-or-unresolved |
| `thread_folder` | `self.path             .parent()             .expect` | [331](../../src/journal.rs#L331) | receiver-type-required |
| `thread_folder` | `self.path             .parent` | [331](../../src/journal.rs#L331) | receiver-type-required |
| `records` | `NamedLock::shared` | [337](../../src/journal.rs#L337) | [store::platform::NamedLock::shared](../../../store/src/platform.rs#L99) |
| `records` | `self             .cache             .lock()             .unwrap_or_else` | [338](../../src/journal.rs#L338) | receiver-type-required |
| `records` | `self             .cache             .lock` | [338](../../src/journal.rs#L338) | receiver-type-required |
| `records` | `self.refresh_cache_unlocked` | [342](../../src/journal.rs#L342) | [endpoint::journal::EndpointJournal::refresh_cache_unlocked](../../src/journal.rs#L608) |
| `records` | `Ok` | [343](../../src/journal.rs#L343) | external-constructor-callback-or-unresolved |
| `records` | `cache.as_ref().expect("cache was refreshed").records.clone` | [343](../../src/journal.rs#L343) | receiver-type-required |
| `records` | `cache.as_ref().expect` | [343](../../src/journal.rs#L343) | receiver-type-required |
| `records` | `cache.as_ref` | [343](../../src/journal.rs#L343) | receiver-type-required |
| `event` | `NamedLock::shared` | [350](../../src/journal.rs#L350) | [store::platform::NamedLock::shared](../../../store/src/platform.rs#L99) |
| `event` | `self             .cache             .lock()             .unwrap_or_else` | [351](../../src/journal.rs#L351) | receiver-type-required |
| `event` | `self             .cache             .lock` | [351](../../src/journal.rs#L351) | receiver-type-required |
| `event` | `self.refresh_cache_unlocked` | [355](../../src/journal.rs#L355) | [endpoint::journal::EndpointJournal::refresh_cache_unlocked](../../src/journal.rs#L608) |
| `event` | `usize::try_from` | [356](../../src/journal.rs#L356) | external-constructor-callback-or-unresolved |
| `event` | `Ok` | [357](../../src/journal.rs#L357), [359](../../src/journal.rs#L359) | external-constructor-callback-or-unresolved |
| `event` | `cache             .as_ref()             .expect("cache was refreshed")             .records             .get(index)             .map` | [359](../../src/journal.rs#L359) | receiver-type-required |
| `event` | `cache             .as_ref()             .expect("cache was refreshed")             .records             .get` | [359](../../src/journal.rs#L359) | receiver-type-required |
| `event` | `cache             .as_ref()             .expect` | [359](../../src/journal.rs#L359) | receiver-type-required |
| `event` | `cache             .as_ref` | [359](../../src/journal.rs#L359) | receiver-type-required |
| `event` | `record.event.clone` | [364](../../src/journal.rs#L364) | receiver-type-required |
| `last_seq` | `Ok` | [368](../../src/journal.rs#L368) | external-constructor-callback-or-unresolved |
| `last_seq` | `self.tail_summary` | [368](../../src/journal.rs#L368) | [endpoint::journal::EndpointJournal::tail_summary](../../src/journal.rs#L373) |
| `tail_summary` | `NamedLock::shared` | [374](../../src/journal.rs#L374) | [store::platform::NamedLock::shared](../../../store/src/platform.rs#L99) |
| `tail_summary` | `self             .cache             .lock()             .unwrap_or_else` | [375](../../src/journal.rs#L375) | receiver-type-required |
| `tail_summary` | `self             .cache             .lock` | [375](../../src/journal.rs#L375) | receiver-type-required |
| `tail_summary` | `self.refresh_cache_unlocked` | [379](../../src/journal.rs#L379) | [endpoint::journal::EndpointJournal::refresh_cache_unlocked](../../src/journal.rs#L608) |
| `tail_summary` | `cache.as_ref().expect` | [380](../../src/journal.rs#L380) | receiver-type-required |
| `tail_summary` | `cache.as_ref` | [380](../../src/journal.rs#L380) | receiver-type-required |
| `tail_summary` | `records.last` | [382](../../src/journal.rs#L382) | receiver-type-required |
| `tail_summary` | `Ok` | [383](../../src/journal.rs#L383) | external-constructor-callback-or-unresolved |
| `tail_summary` | `records.len` | [385](../../src/journal.rs#L385) | receiver-type-required |
| `tail_summary` | `last.map` | [386](../../src/journal.rs#L386) | receiver-type-required |
| `tail_summary` | `last                 .and_then(&#124;record&#124; record.kernel_seqs.last().copied())                 .unwrap_or` | [387](../../src/journal.rs#L387) | receiver-type-required |
| `tail_summary` | `last                 .and_then` | [387](../../src/journal.rs#L387) | receiver-type-required |
| `tail_summary` | `record.kernel_seqs.last().copied` | [388](../../src/journal.rs#L388) | receiver-type-required |
| `tail_summary` | `record.kernel_seqs.last` | [388](../../src/journal.rs#L388) | receiver-type-required |
| `last_settled_endpoint_seq` | `self.records` | [403](../../src/journal.rs#L403) | [endpoint::journal::EndpointJournal::records](../../src/journal.rs#L336) |
| `last_settled_endpoint_seq` | `records.last` | [404](../../src/journal.rs#L404) | receiver-type-required |
| `last_settled_endpoint_seq` | `Ok` | [405](../../src/journal.rs#L405), [419](../../src/journal.rs#L419), [422](../../src/journal.rs#L422), [432](../../src/journal.rs#L432) | external-constructor-callback-or-unresolved |
| `last_settled_endpoint_seq` | `records             .iter()             .rposition` | [407](../../src/journal.rs#L407), [410](../../src/journal.rs#L410) | receiver-type-required |
| `last_settled_endpoint_seq` | `records             .iter` | [407](../../src/journal.rs#L407), [410](../../src/journal.rs#L410) | receiver-type-required |
| `last_settled_endpoint_seq` | `Some` | [419](../../src/journal.rs#L419), [432](../../src/journal.rs#L432) | external-constructor-callback-or-unresolved |
| `last_settled_endpoint_seq` | `records[end].kernel_seqs.last().copied` | [424](../../src/journal.rs#L424) | receiver-type-required |
| `last_settled_endpoint_seq` | `records[end].kernel_seqs.last` | [424](../../src/journal.rs#L424) | receiver-type-required |
| `last_settled_endpoint_seq` | `records             .get(index + 1)             .is_some_and` | [426](../../src/journal.rs#L426) | receiver-type-required |
| `last_settled_endpoint_seq` | `records             .get` | [426](../../src/journal.rs#L426) | receiver-type-required |
| `last_settled_endpoint_seq` | `next.kernel_seqs.last().copied` | [428](../../src/journal.rs#L428) | receiver-type-required |
| `last_settled_endpoint_seq` | `next.kernel_seqs.last` | [428](../../src/journal.rs#L428) | receiver-type-required |
| `kernel_anchor_for_endpoint_seq` | `self.records` | [436](../../src/journal.rs#L436) | [endpoint::journal::EndpointJournal::records](../../src/journal.rs#L336) |
| `kernel_anchor_for_endpoint_seq` | `usize::try_from(endpoint_seq)             .map_err` | [437](../../src/journal.rs#L437) | receiver-type-required |
| `kernel_anchor_for_endpoint_seq` | `usize::try_from` | [437](../../src/journal.rs#L437) | external-constructor-callback-or-unresolved |
| `kernel_anchor_for_endpoint_seq` | `JournalError::EndpointSeqNotFound` | [438](../../src/journal.rs#L438), [441](../../src/journal.rs#L441) | external-constructor-callback-or-unresolved |
| `kernel_anchor_for_endpoint_seq` | `records             .get(index)             .ok_or` | [439](../../src/journal.rs#L439) | receiver-type-required |
| `kernel_anchor_for_endpoint_seq` | `records             .get` | [439](../../src/journal.rs#L439), [445](../../src/journal.rs#L445) | receiver-type-required |
| `kernel_anchor_for_endpoint_seq` | `record.kernel_seqs.last().copied().ok_or_else` | [442](../../src/journal.rs#L442) | receiver-type-required |
| `kernel_anchor_for_endpoint_seq` | `record.kernel_seqs.last().copied` | [442](../../src/journal.rs#L442) | receiver-type-required |
| `kernel_anchor_for_endpoint_seq` | `record.kernel_seqs.last` | [442](../../src/journal.rs#L442) | receiver-type-required |
| `kernel_anchor_for_endpoint_seq` | `JournalError::Corruption` | [443](../../src/journal.rs#L443) | external-constructor-callback-or-unresolved |
| `kernel_anchor_for_endpoint_seq` | `"kernel projection lacks causal anchor".to_owned` | [443](../../src/journal.rs#L443) | receiver-type-required |
| `kernel_anchor_for_endpoint_seq` | `records             .get(index + 1)             .is_some_and` | [445](../../src/journal.rs#L445) | receiver-type-required |
| `kernel_anchor_for_endpoint_seq` | `next.kernel_seqs.last().copied` | [447](../../src/journal.rs#L447) | receiver-type-required |
| `kernel_anchor_for_endpoint_seq` | `next.kernel_seqs.last` | [447](../../src/journal.rs#L447) | receiver-type-required |
| `kernel_anchor_for_endpoint_seq` | `Some` | [447](../../src/journal.rs#L447) | external-constructor-callback-or-unresolved |
| `kernel_anchor_for_endpoint_seq` | `Err` | [449](../../src/journal.rs#L449) | external-constructor-callback-or-unresolved |
| `kernel_anchor_for_endpoint_seq` | `JournalError::IncompleteProjectionGroup` | [449](../../src/journal.rs#L449) | external-constructor-callback-or-unresolved |
| `kernel_anchor_for_endpoint_seq` | `Ok` | [451](../../src/journal.rs#L451) | external-constructor-callback-or-unresolved |
| `append_kernel` | `self.append_kernel_batch(vec![(kernel_seqs, slot.into(), event)])             .map` | [460](../../src/journal.rs#L460) | receiver-type-required |
| `append_kernel` | `self.append_kernel_batch` | [460](../../src/journal.rs#L460) | [endpoint::journal::EndpointJournal::append_kernel_batch](../../src/journal.rs#L467) |
| `append_kernel` | `events.remove` | [461](../../src/journal.rs#L461) | receiver-type-required |
| `append_kernel_batch` | `projections.is_empty` | [471](../../src/journal.rs#L471) | receiver-type-required |
| `append_kernel_batch` | `Ok` | [472](../../src/journal.rs#L472) | external-constructor-callback-or-unresolved |
| `append_kernel_batch` | `Vec::new` | [472](../../src/journal.rs#L472) | external-constructor-callback-or-unresolved |
| `append_kernel_batch` | `projections             .iter()             .map` | [474](../../src/journal.rs#L474) | receiver-type-required |
| `append_kernel_batch` | `projections             .iter` | [474](../../src/journal.rs#L474) | receiver-type-required |
| `append_kernel_batch` | `kernel_seqs.last().copied` | [476](../../src/journal.rs#L476) | receiver-type-required |
| `append_kernel_batch` | `kernel_seqs.last` | [476](../../src/journal.rs#L476) | receiver-type-required |
| `append_kernel_batch` | `anchors.next().flatten` | [477](../../src/journal.rs#L477) | receiver-type-required |
| `append_kernel_batch` | `anchors.next` | [477](../../src/journal.rs#L477) | receiver-type-required |
| `append_kernel_batch` | `anchor.is_none` | [478](../../src/journal.rs#L478) | receiver-type-required |
| `append_kernel_batch` | `anchors.any` | [478](../../src/journal.rs#L478) | receiver-type-required |
| `append_kernel_batch` | `Err` | [479](../../src/journal.rs#L479) | external-constructor-callback-or-unresolved |
| `append_kernel_batch` | `JournalError::Corruption` | [479](../../src/journal.rs#L479) | external-constructor-callback-or-unresolved |
| `append_kernel_batch` | `"kernel projection batch must share one causal anchor".to_owned` | [480](../../src/journal.rs#L480) | receiver-type-required |
| `append_kernel_batch` | `projections             .into_iter()             .map(&#124;(kernel_seqs, slot, event)&#124; JournalRecord {                 v: JOURNAL_RECORD_VERSION,                 event,                 kernel_seqs,                 slot,             })             .collect` | [483](../../src/journal.rs#L483) | receiver-type-required |
| `append_kernel_batch` | `projections             .into_iter()             .map` | [483](../../src/journal.rs#L483) | receiver-type-required |
| `append_kernel_batch` | `projections             .into_iter` | [483](../../src/journal.rs#L483) | receiver-type-required |
| `append_kernel_batch` | `self.append_batch` | [492](../../src/journal.rs#L492) | [endpoint::journal::EndpointJournal::append_batch](../../src/journal.rs#L495) |
| `append_batch` | `candidates.is_empty` | [499](../../src/journal.rs#L499) | receiver-type-required |
| `append_batch` | `Ok` | [500](../../src/journal.rs#L500), [549](../../src/journal.rs#L549) | external-constructor-callback-or-unresolved |
| `append_batch` | `Vec::new` | [500](../../src/journal.rs#L500), [510](../../src/journal.rs#L510) | external-constructor-callback-or-unresolved |
| `append_batch` | `NamedLock::exclusive` | [502](../../src/journal.rs#L502) | [store::platform::NamedLock::exclusive](../../../store/src/platform.rs#L103) |
| `append_batch` | `self             .cache             .lock()             .unwrap_or_else` | [503](../../src/journal.rs#L503) | receiver-type-required |
| `append_batch` | `self             .cache             .lock` | [503](../../src/journal.rs#L503) | receiver-type-required |
| `append_batch` | `self.refresh_cache_unlocked` | [507](../../src/journal.rs#L507) | [endpoint::journal::EndpointJournal::refresh_cache_unlocked](../../src/journal.rs#L608) |
| `append_batch` | `cache_slot.as_mut().expect` | [508](../../src/journal.rs#L508) | receiver-type-required |
| `append_batch` | `cache_slot.as_mut` | [508](../../src/journal.rs#L508) | receiver-type-required |
| `append_batch` | `Vec::with_capacity` | [509](../../src/journal.rs#L509) | external-constructor-callback-or-unresolved |
| `append_batch` | `candidates.len` | [509](../../src/journal.rs#L509) | receiver-type-required |
| `append_batch` | `candidates.drain` | [512](../../src/journal.rs#L512) | receiver-type-required |
| `append_batch` | `identity` | [513](../../src/journal.rs#L513) | [endpoint::journal::identity](../../src/journal.rs#L733) |
| `append_batch` | `cache.identities.get(&candidate_identity).copied` | [514](../../src/journal.rs#L514) | receiver-type-required |
| `append_batch` | `cache.identities.get` | [514](../../src/journal.rs#L514) | receiver-type-required |
| `append_batch` | `Err` | [517](../../src/journal.rs#L517), [523](../../src/journal.rs#L523) | external-constructor-callback-or-unresolved |
| `append_batch` | `JournalError::Corruption` | [517](../../src/journal.rs#L517), [530](../../src/journal.rs#L530) | external-constructor-callback-or-unresolved |
| `append_batch` | `"projection batch has an existing slot after a missing slot".to_owned` | [518](../../src/journal.rs#L518) | receiver-type-required |
| `append_batch` | `candidate.canonical_bytes` | [522](../../src/journal.rs#L522), [532](../../src/journal.rs#L532) | receiver-type-required |
| `append_batch` | `existing.canonical_bytes` | [522](../../src/journal.rs#L522) | receiver-type-required |
| `append_batch` | `JournalError::IdentityConflict` | [523](../../src/journal.rs#L523) | external-constructor-callback-or-unresolved |
| `append_batch` | `results.push` | [525](../../src/journal.rs#L525), [535](../../src/journal.rs#L535) | receiver-type-required |
| `append_batch` | `existing.event.clone` | [525](../../src/journal.rs#L525) | receiver-type-required |
| `append_batch` | `u64::try_from(cache.records.len())                 .map_err` | [529](../../src/journal.rs#L529) | receiver-type-required |
| `append_batch` | `u64::try_from` | [529](../../src/journal.rs#L529) | external-constructor-callback-or-unresolved |
| `append_batch` | `cache.records.len` | [529](../../src/journal.rs#L529), [538](../../src/journal.rs#L538) | receiver-type-required |
| `append_batch` | `"journal length overflow".to_owned` | [530](../../src/journal.rs#L530) | receiver-type-required |
| `append_batch` | `candidate.validate` | [531](../../src/journal.rs#L531) | receiver-type-required |
| `append_batch` | `line.push` | [533](../../src/journal.rs#L533) | receiver-type-required |
| `append_batch` | `bytes.extend_from_slice` | [534](../../src/journal.rs#L534) | receiver-type-required |
| `append_batch` | `candidate.event.clone` | [535](../../src/journal.rs#L535) | receiver-type-required |
| `append_batch` | `cache                 .identities                 .insert` | [536](../../src/journal.rs#L536) | receiver-type-required |
| `append_batch` | `cache.records.push` | [539](../../src/journal.rs#L539) | receiver-type-required |
| `append_batch` | `bytes.is_empty` | [541](../../src/journal.rs#L541) | receiver-type-required |
| `append_batch` | `OpenOptions::new().append(true).open` | [542](../../src/journal.rs#L542) | receiver-type-required |
| `append_batch` | `OpenOptions::new().append` | [542](../../src/journal.rs#L542) | receiver-type-required |
| `append_batch` | `OpenOptions::new` | [542](../../src/journal.rs#L542) | external-constructor-callback-or-unresolved |
| `append_batch` | `file.write_all` | [543](../../src/journal.rs#L543) | receiver-type-required |
| `append_batch` | `FullSync::full_sync` | [544](../../src/journal.rs#L544) | [store::platform::FullSync::full_sync](../../../store/src/platform.rs#L31) |
| `append_batch` | `cache.file_len.saturating_add` | [545](../../src/journal.rs#L545) | receiver-type-required |
| `append_batch` | `bytes.len` | [545](../../src/journal.rs#L545) | receiver-type-required |
| `append_batch` | `cache.hasher.update` | [546](../../src/journal.rs#L546) | receiver-type-required |
| `append_batch` | `cache.hasher.clone().finalize().into` | [547](../../src/journal.rs#L547) | receiver-type-required |
| `append_batch` | `cache.hasher.clone().finalize` | [547](../../src/journal.rs#L547) | receiver-type-required |
| `append_batch` | `cache.hasher.clone` | [547](../../src/journal.rs#L547) | receiver-type-required |
| `replace_verified` | `NamedLock::exclusive` | [555](../../src/journal.rs#L555) | [store::platform::NamedLock::exclusive](../../../store/src/platform.rs#L103) |
| `replace_verified` | `Vec::new` | [556](../../src/journal.rs#L556) | external-constructor-callback-or-unresolved |
| `replace_verified` | `records.iter().enumerate` | [557](../../src/journal.rs#L557) | receiver-type-required |
| `replace_verified` | `records.iter` | [557](../../src/journal.rs#L557) | receiver-type-required |
| `replace_verified` | `record.validate` | [558](../../src/journal.rs#L558) | receiver-type-required |
| `replace_verified` | `record.canonical_bytes` | [559](../../src/journal.rs#L559) | receiver-type-required |
| `replace_verified` | `line.push` | [560](../../src/journal.rs#L560) | receiver-type-required |
| `replace_verified` | `bytes.extend_from_slice` | [561](../../src/journal.rs#L561) | receiver-type-required |
| `replace_verified` | `Sha256::new` | [563](../../src/journal.rs#L563) | external-constructor-callback-or-unresolved |
| `replace_verified` | `hasher.update` | [564](../../src/journal.rs#L564) | receiver-type-required |
| `replace_verified` | `JournalCache::new` | [565](../../src/journal.rs#L565) | [endpoint::journal::JournalCache::new](../../src/journal.rs#L217) |
| `replace_verified` | `bytes.len` | [565](../../src/journal.rs#L565) | receiver-type-required |
| `replace_verified` | `self             .thread_folder()             .join` | [566](../../src/journal.rs#L566) | receiver-type-required |
| `replace_verified` | `self             .thread_folder` | [566](../../src/journal.rs#L566) | [endpoint::journal::EndpointJournal::thread_folder](../../src/journal.rs#L330) |
| `replace_verified` | `OpenOptions::new()                 .write(true)                 .create(true)                 .truncate(true)                 .open` | [570](../../src/journal.rs#L570) | receiver-type-required |
| `replace_verified` | `OpenOptions::new()                 .write(true)                 .create(true)                 .truncate` | [570](../../src/journal.rs#L570) | receiver-type-required |
| `replace_verified` | `OpenOptions::new()                 .write(true)                 .create` | [570](../../src/journal.rs#L570) | receiver-type-required |
| `replace_verified` | `OpenOptions::new()                 .write` | [570](../../src/journal.rs#L570) | receiver-type-required |
| `replace_verified` | `OpenOptions::new` | [570](../../src/journal.rs#L570) | external-constructor-callback-or-unresolved |
| `replace_verified` | `file.write_all` | [575](../../src/journal.rs#L575) | receiver-type-required |
| `replace_verified` | `FullSync::full_sync` | [576](../../src/journal.rs#L576) | [store::platform::FullSync::full_sync](../../../store/src/platform.rs#L31) |
| `replace_verified` | `fs::rename` | [578](../../src/journal.rs#L578) | external-constructor-callback-or-unresolved |
| `replace_verified` | `fs::File::open(self.thread_folder())?.sync_all` | [579](../../src/journal.rs#L579) | receiver-type-required |
| `replace_verified` | `fs::File::open` | [579](../../src/journal.rs#L579) | external-constructor-callback-or-unresolved |
| `replace_verified` | `self.thread_folder` | [579](../../src/journal.rs#L579) | [endpoint::journal::EndpointJournal::thread_folder](../../src/journal.rs#L330) |
| `replace_verified` | `self             .cache             .lock()             .unwrap_or_else` | [580](../../src/journal.rs#L580) | receiver-type-required |
| `replace_verified` | `self             .cache             .lock` | [580](../../src/journal.rs#L580) | receiver-type-required |
| `replace_verified` | `Some` | [583](../../src/journal.rs#L583) | external-constructor-callback-or-unresolved |
| `replace_verified` | `Ok` | [584](../../src/journal.rs#L584) | external-constructor-callback-or-unresolved |
| `repair_tail` | `NamedLock::exclusive` | [588](../../src/journal.rs#L588) | [store::platform::NamedLock::exclusive](../../../store/src/platform.rs#L103) |
| `repair_tail` | `fs::read` | [589](../../src/journal.rs#L589) | external-constructor-callback-or-unresolved |
| `repair_tail` | `parse_records` | [590](../../src/journal.rs#L590) | [endpoint::journal::parse_records](../../src/journal.rs#L694) |
| `repair_tail` | `bytes.len` | [591](../../src/journal.rs#L591) | receiver-type-required |
| `repair_tail` | `OpenOptions::new().write(true).open` | [592](../../src/journal.rs#L592) | receiver-type-required |
| `repair_tail` | `OpenOptions::new().write` | [592](../../src/journal.rs#L592) | receiver-type-required |
| `repair_tail` | `OpenOptions::new` | [592](../../src/journal.rs#L592) | external-constructor-callback-or-unresolved |
| `repair_tail` | `file.set_len` | [593](../../src/journal.rs#L593) | receiver-type-required |
| `repair_tail` | `FullSync::full_sync` | [594](../../src/journal.rs#L594) | [store::platform::FullSync::full_sync](../../../store/src/platform.rs#L31) |
| `repair_tail` | `Sha256::new` | [598](../../src/journal.rs#L598) | external-constructor-callback-or-unresolved |
| `repair_tail` | `hasher.update` | [599](../../src/journal.rs#L599) | receiver-type-required |
| `repair_tail` | `JournalCache::new` | [600](../../src/journal.rs#L600) | [endpoint::journal::JournalCache::new](../../src/journal.rs#L217) |
| `repair_tail` | `self             .cache             .lock()             .unwrap_or_else` | [601](../../src/journal.rs#L601) | receiver-type-required |
| `repair_tail` | `self             .cache             .lock` | [601](../../src/journal.rs#L601) | receiver-type-required |
| `repair_tail` | `Some` | [604](../../src/journal.rs#L604) | external-constructor-callback-or-unresolved |
| `repair_tail` | `Ok` | [605](../../src/journal.rs#L605) | external-constructor-callback-or-unresolved |
| `refresh_cache_unlocked` | `cache.as_ref` | [609](../../src/journal.rs#L609) | receiver-type-required |
| `refresh_cache_unlocked` | `hash_file_stream` | [610](../../src/journal.rs#L610) | [endpoint::journal::hash_file_stream](../../src/journal.rs#L248) |
| `refresh_cache_unlocked` | `Some` | [610](../../src/journal.rs#L610), [619](../../src/journal.rs#L619), [632](../../src/journal.rs#L632) | external-constructor-callback-or-unresolved |
| `refresh_cache_unlocked` | `Ok` | [613](../../src/journal.rs#L613), [633](../../src/journal.rs#L633) | external-constructor-callback-or-unresolved |
| `refresh_cache_unlocked` | `Err` | [615](../../src/journal.rs#L615), [620](../../src/journal.rs#L620), [628](../../src/journal.rs#L628) | external-constructor-callback-or-unresolved |
| `refresh_cache_unlocked` | `JournalError::Corruption` | [615](../../src/journal.rs#L615), [620](../../src/journal.rs#L620), [628](../../src/journal.rs#L628) | external-constructor-callback-or-unresolved |
| `refresh_cache_unlocked` | `"endpoint journal prefix checksum mismatch".to_owned` | [616](../../src/journal.rs#L616), [621](../../src/journal.rs#L621) | receiver-type-required |
| `refresh_cache_unlocked` | `fs::read` | [625](../../src/journal.rs#L625) | external-constructor-callback-or-unresolved |
| `refresh_cache_unlocked` | `parse_records` | [626](../../src/journal.rs#L626) | [endpoint::journal::parse_records](../../src/journal.rs#L694) |
| `refresh_cache_unlocked` | `bytes.len` | [627](../../src/journal.rs#L627), [632](../../src/journal.rs#L632) | receiver-type-required |
| `refresh_cache_unlocked` | `"partial journal tail".to_owned` | [628](../../src/journal.rs#L628) | receiver-type-required |
| `refresh_cache_unlocked` | `Sha256::new` | [630](../../src/journal.rs#L630) | external-constructor-callback-or-unresolved |
| `refresh_cache_unlocked` | `hasher.update` | [631](../../src/journal.rs#L631) | receiver-type-required |
| `refresh_cache_unlocked` | `JournalCache::new` | [632](../../src/journal.rs#L632) | [endpoint::journal::JournalCache::new](../../src/journal.rs#L217) |
| `append_verified_tail` | `records.is_empty` | [645](../../src/journal.rs#L645) | receiver-type-required |
| `append_verified_tail` | `Ok` | [646](../../src/journal.rs#L646), [659](../../src/journal.rs#L659), [664](../../src/journal.rs#L664), [669](../../src/journal.rs#L669), [672](../../src/journal.rs#L672), [690](../../src/journal.rs#L690) | external-constructor-callback-or-unresolved |
| `append_verified_tail` | `Some` | [646](../../src/journal.rs#L646), [690](../../src/journal.rs#L690) | external-constructor-callback-or-unresolved |
| `append_verified_tail` | `expected_fp.clone` | [646](../../src/journal.rs#L646) | receiver-type-required |
| `append_verified_tail` | `thread_folder.as_ref` | [648](../../src/journal.rs#L648) | receiver-type-required |
| `append_verified_tail` | `folder.is_dir` | [649](../../src/journal.rs#L649) | receiver-type-required |
| `append_verified_tail` | `Err` | [650](../../src/journal.rs#L650), [665](../../src/journal.rs#L665), [680](../../src/journal.rs#L680) | external-constructor-callback-or-unresolved |
| `append_verified_tail` | `JournalError::Corruption` | [650](../../src/journal.rs#L650), [680](../../src/journal.rs#L680) | external-constructor-callback-or-unresolved |
| `append_verified_tail` | `DirectoryLock::shared` | [655](../../src/journal.rs#L655) | [store::platform::DirectoryLock::shared](../../../store/src/platform.rs#L58) |
| `append_verified_tail` | `folder.join` | [656](../../src/journal.rs#L656), [657](../../src/journal.rs#L657) | receiver-type-required |
| `append_verified_tail` | `path.is_file` | [658](../../src/journal.rs#L658) | receiver-type-required |
| `append_verified_tail` | `lock_path.is_file` | [658](../../src/journal.rs#L658) | receiver-type-required |
| `append_verified_tail` | `NamedLock::exclusive` | [661](../../src/journal.rs#L661) | [store::platform::NamedLock::exclusive](../../../store/src/platform.rs#L103) |
| `append_verified_tail` | `OpenOptions::new().read(true).append(true).open` | [662](../../src/journal.rs#L662) | receiver-type-required |
| `append_verified_tail` | `OpenOptions::new().read(true).append` | [662](../../src/journal.rs#L662) | receiver-type-required |
| `append_verified_tail` | `OpenOptions::new().read` | [662](../../src/journal.rs#L662) | receiver-type-required |
| `append_verified_tail` | `OpenOptions::new` | [662](../../src/journal.rs#L662) | external-constructor-callback-or-unresolved |
| `append_verified_tail` | `error.kind` | [664](../../src/journal.rs#L664) | receiver-type-required |
| `append_verified_tail` | `error.into` | [665](../../src/journal.rs#L665) | receiver-type-required |
| `append_verified_tail` | `FileFingerprint::from_metadata` | [667](../../src/journal.rs#L667) | [endpoint::journal::FileFingerprint::from_metadata](../../src/journal.rs#L146) |
| `append_verified_tail` | `file.metadata` | [667](../../src/journal.rs#L667) | receiver-type-required |
| `append_verified_tail` | `FileFingerprint::from_path_opt` | [668](../../src/journal.rs#L668) | [endpoint::journal::FileFingerprint::from_path_opt](../../src/journal.rs#L167) |
| `append_verified_tail` | `Vec::new` | [674](../../src/journal.rs#L674) | external-constructor-callback-or-unresolved |
| `append_verified_tail` | `HashSet::with_capacity` | [675](../../src/journal.rs#L675) | external-constructor-callback-or-unresolved |
| `append_verified_tail` | `records.len` | [675](../../src/journal.rs#L675) | receiver-type-required |
| `append_verified_tail` | `record.validate` | [677](../../src/journal.rs#L677) | receiver-type-required |
| `append_verified_tail` | `identity` | [678](../../src/journal.rs#L678) | [endpoint::journal::identity](../../src/journal.rs#L733) |
| `append_verified_tail` | `batch_identities.insert` | [679](../../src/journal.rs#L679) | receiver-type-required |
| `append_verified_tail` | `"duplicate projection identity".to_owned` | [681](../../src/journal.rs#L681) | receiver-type-required |
| `append_verified_tail` | `record.canonical_bytes` | [684](../../src/journal.rs#L684) | receiver-type-required |
| `append_verified_tail` | `line.push` | [685](../../src/journal.rs#L685) | receiver-type-required |
| `append_verified_tail` | `bytes.extend_from_slice` | [686](../../src/journal.rs#L686) | receiver-type-required |
| `append_verified_tail` | `file.write_all` | [688](../../src/journal.rs#L688) | receiver-type-required |
| `append_verified_tail` | `FullSync::full_sync` | [689](../../src/journal.rs#L689) | [store::platform::FullSync::full_sync](../../../store/src/platform.rs#L31) |
| `append_verified_tail` | `FileFingerprint::from_path` | [690](../../src/journal.rs#L690) | [endpoint::journal::FileFingerprint::from_path](../../src/journal.rs#L163) |
| `parse_records` | `schema::metrics::note_journal_parse` | [698](../../src/journal.rs#L698) | [schema::metrics::note_journal_parse](../../../schema/src/metrics.rs#L56) |
| `parse_records` | `bytes.len` | [698](../../src/journal.rs#L698), [702](../../src/journal.rs#L702) | receiver-type-required |
| `parse_records` | `Vec::new` | [699](../../src/journal.rs#L699) | external-constructor-callback-or-unresolved |
| `parse_records` | `HashSet::new` | [701](../../src/journal.rs#L701) | external-constructor-callback-or-unresolved |
| `parse_records` | `bytes[offset..].iter().position` | [703](../../src/journal.rs#L703) | receiver-type-required |
| `parse_records` | `bytes[offset..].iter` | [703](../../src/journal.rs#L703) | receiver-type-required |
| `parse_records` | `Ok` | [705](../../src/journal.rs#L705), [730](../../src/journal.rs#L730) | external-constructor-callback-or-unresolved |
| `parse_records` | `Err` | [707](../../src/journal.rs#L707), [711](../../src/journal.rs#L711), [716](../../src/journal.rs#L716), [723](../../src/journal.rs#L723) | external-constructor-callback-or-unresolved |
| `parse_records` | `JournalError::Corruption` | [707](../../src/journal.rs#L707), [711](../../src/journal.rs#L711), [716](../../src/journal.rs#L716), [723](../../src/journal.rs#L723) | external-constructor-callback-or-unresolved |
| `parse_records` | `"partial journal tail".to_owned` | [707](../../src/journal.rs#L707) | receiver-type-required |
| `parse_records` | `"blank journal line".to_owned` | [711](../../src/journal.rs#L711) | receiver-type-required |
| `parse_records` | `serde_json::from_slice` | [714](../../src/journal.rs#L714) | external-constructor-callback-or-unresolved |
| `parse_records` | `record.canonical_bytes` | [715](../../src/journal.rs#L715) | receiver-type-required |
| `parse_records` | `"journal line is not canonical JSON".to_owned` | [717](../../src/journal.rs#L717) | receiver-type-required |
| `parse_records` | `record.validate` | [720](../../src/journal.rs#L720) | receiver-type-required |
| `parse_records` | `records.len` | [720](../../src/journal.rs#L720) | receiver-type-required |
| `parse_records` | `identity` | [721](../../src/journal.rs#L721) | external-constructor-callback-or-unresolved |
| `parse_records` | `identities.insert` | [722](../../src/journal.rs#L722) | receiver-type-required |
| `parse_records` | `"duplicate projection identity".to_owned` | [724](../../src/journal.rs#L724) | receiver-type-required |
| `parse_records` | `records.push` | [727](../../src/journal.rs#L727) | receiver-type-required |
| `identity` | `record.kernel_seqs.last().ok_or_else` | [734](../../src/journal.rs#L734) | receiver-type-required |
| `identity` | `record.kernel_seqs.last` | [734](../../src/journal.rs#L734) | receiver-type-required |
| `identity` | `JournalError::Corruption` | [735](../../src/journal.rs#L735) | external-constructor-callback-or-unresolved |
| `identity` | `"kernel projection lacks causal anchor".to_owned` | [735](../../src/journal.rs#L735) | receiver-type-required |
| `identity` | `Ok` | [737](../../src/journal.rs#L737) | external-constructor-callback-or-unresolved |
| `event` | `event_type.to_owned` | [770](../../src/journal.rs#L770) | receiver-type-required |
| `event` | `IJsonValue::parse_str("{}").expect` | [773](../../src/journal.rs#L773) | receiver-type-required |
| `event` | `IJsonValue::parse_str` | [773](../../src/journal.rs#L773) | [schema::ijson::IJsonValue::parse_str](../../../schema/src/ijson.rs#L23) |
| `append_is_durable_and_idempotent` | `tempfile::tempdir().expect` | [782](../../src/journal.rs#L782) | receiver-type-required |
| `append_is_durable_and_idempotent` | `tempfile::tempdir` | [782](../../src/journal.rs#L782) | external-constructor-callback-or-unresolved |
| `append_is_durable_and_idempotent` | `EndpointJournal::open(folder.path()).expect` | [783](../../src/journal.rs#L783) | receiver-type-required |
| `append_is_durable_and_idempotent` | `EndpointJournal::open` | [783](../../src/journal.rs#L783) | external-constructor-callback-or-unresolved |
| `append_is_durable_and_idempotent` | `folder.path` | [783](../../src/journal.rs#L783) | receiver-type-required |
| `append_is_durable_and_idempotent` | `journal             .append_kernel(vec![3], "turn-start", event("turn/start"))             .expect` | [784](../../src/journal.rs#L784), [788](../../src/journal.rs#L788) | receiver-type-required |
| `append_is_durable_and_idempotent` | `journal             .append_kernel` | [784](../../src/journal.rs#L784), [788](../../src/journal.rs#L788) | receiver-type-required |
| `append_is_durable_and_idempotent` | `event` | [785](../../src/journal.rs#L785), [789](../../src/journal.rs#L789) | [endpoint::journal::tests::event](../../src/journal.rs#L768) |
| `an_outdated_record_version_retires_the_journal_on_open` | `tempfile::tempdir().expect` | [797](../../src/journal.rs#L797) | receiver-type-required |
| `an_outdated_record_version_retires_the_journal_on_open` | `tempfile::tempdir` | [797](../../src/journal.rs#L797) | external-constructor-callback-or-unresolved |
| `an_outdated_record_version_retires_the_journal_on_open` | `fs::write(             folder.path().join(JOURNAL_FILE),             b"{\"event\":{\"data\":{},\"eventType\":\"turn/start\",\"seq\":0,\"time\":1.0},\"kernel_seqs\":[1],\"slot\":\"turn-start\",\"v\":2}\n",         )         .expect` | [798](../../src/journal.rs#L798) | receiver-type-required |
| `an_outdated_record_version_retires_the_journal_on_open` | `fs::write` | [798](../../src/journal.rs#L798), [803](../../src/journal.rs#L803) | external-constructor-callback-or-unresolved |
| `an_outdated_record_version_retires_the_journal_on_open` | `folder.path().join` | [799](../../src/journal.rs#L799), [803](../../src/journal.rs#L803) | receiver-type-required |
| `an_outdated_record_version_retires_the_journal_on_open` | `folder.path` | [799](../../src/journal.rs#L799), [803](../../src/journal.rs#L803), [804](../../src/journal.rs#L804), [810](../../src/journal.rs#L810) | receiver-type-required |
| `an_outdated_record_version_retires_the_journal_on_open` | `fs::write(folder.path().join(LOCK_FILE), b"").expect` | [803](../../src/journal.rs#L803) | receiver-type-required |
| `an_outdated_record_version_retires_the_journal_on_open` | `EndpointJournal::open(folder.path()).expect` | [804](../../src/journal.rs#L804), [810](../../src/journal.rs#L810) | receiver-type-required |
| `an_outdated_record_version_retires_the_journal_on_open` | `EndpointJournal::open` | [804](../../src/journal.rs#L804), [810](../../src/journal.rs#L810) | external-constructor-callback-or-unresolved |
| `an_outdated_record_version_retires_the_journal_on_open` | `drop` | [809](../../src/journal.rs#L809) | external-constructor-callback-or-unresolved |
| `a_legacy_journal_is_retired_on_open_and_rebuilt_from_the_ledger` | `tempfile::tempdir().expect` | [816](../../src/journal.rs#L816) | receiver-type-required |
| `a_legacy_journal_is_retired_on_open_and_rebuilt_from_the_ledger` | `tempfile::tempdir` | [816](../../src/journal.rs#L816) | external-constructor-callback-or-unresolved |
| `a_legacy_journal_is_retired_on_open_and_rebuilt_from_the_ledger` | `fs::write(folder.path().join("endpoint-v2.jsonl"), b"{\"v\":2}\n").expect` | [817](../../src/journal.rs#L817) | receiver-type-required |
| `a_legacy_journal_is_retired_on_open_and_rebuilt_from_the_ledger` | `fs::write` | [817](../../src/journal.rs#L817), [818](../../src/journal.rs#L818) | external-constructor-callback-or-unresolved |
| `a_legacy_journal_is_retired_on_open_and_rebuilt_from_the_ledger` | `folder.path().join` | [817](../../src/journal.rs#L817), [818](../../src/journal.rs#L818) | receiver-type-required |
| `a_legacy_journal_is_retired_on_open_and_rebuilt_from_the_ledger` | `folder.path` | [817](../../src/journal.rs#L817), [818](../../src/journal.rs#L818), [819](../../src/journal.rs#L819) | receiver-type-required |
| `a_legacy_journal_is_retired_on_open_and_rebuilt_from_the_ledger` | `fs::write(folder.path().join("endpoint-v2.lock"), b"").expect` | [818](../../src/journal.rs#L818) | receiver-type-required |
| `a_legacy_journal_is_retired_on_open_and_rebuilt_from_the_ledger` | `EndpointJournal::open(folder.path()).expect` | [819](../../src/journal.rs#L819) | receiver-type-required |
| `a_legacy_journal_is_retired_on_open_and_rebuilt_from_the_ledger` | `EndpointJournal::open` | [819](../../src/journal.rs#L819) | external-constructor-callback-or-unresolved |
| `partial_tail_is_truncated` | `tempfile::tempdir().expect` | [828](../../src/journal.rs#L828) | receiver-type-required |
| `partial_tail_is_truncated` | `tempfile::tempdir` | [828](../../src/journal.rs#L828) | external-constructor-callback-or-unresolved |
| `partial_tail_is_truncated` | `EndpointJournal::open(folder.path()).expect` | [829](../../src/journal.rs#L829), [839](../../src/journal.rs#L839) | receiver-type-required |
| `partial_tail_is_truncated` | `EndpointJournal::open` | [829](../../src/journal.rs#L829), [839](../../src/journal.rs#L839) | external-constructor-callback-or-unresolved |
| `partial_tail_is_truncated` | `folder.path` | [829](../../src/journal.rs#L829), [839](../../src/journal.rs#L839) | receiver-type-required |
| `partial_tail_is_truncated` | `journal             .append_kernel(vec![3], "turn-start", event("turn/start"))             .expect` | [830](../../src/journal.rs#L830) | receiver-type-required |
| `partial_tail_is_truncated` | `journal             .append_kernel` | [830](../../src/journal.rs#L830) | receiver-type-required |
| `partial_tail_is_truncated` | `event` | [831](../../src/journal.rs#L831) | [endpoint::journal::tests::event](../../src/journal.rs#L768) |
| `partial_tail_is_truncated` | `OpenOptions::new()             .append(true)             .open(journal.path())             .expect` | [833](../../src/journal.rs#L833) | receiver-type-required |
| `partial_tail_is_truncated` | `OpenOptions::new()             .append(true)             .open` | [833](../../src/journal.rs#L833) | receiver-type-required |
| `partial_tail_is_truncated` | `OpenOptions::new()             .append` | [833](../../src/journal.rs#L833) | receiver-type-required |
| `partial_tail_is_truncated` | `OpenOptions::new` | [833](../../src/journal.rs#L833) | external-constructor-callback-or-unresolved |
| `partial_tail_is_truncated` | `journal.path` | [835](../../src/journal.rs#L835) | receiver-type-required |
| `partial_tail_is_truncated` | `file.write_all(b"{\"v\":2").expect` | [837](../../src/journal.rs#L837) | receiver-type-required |
| `partial_tail_is_truncated` | `file.write_all` | [837](../../src/journal.rs#L837) | receiver-type-required |
| `partial_tail_is_truncated` | `drop` | [838](../../src/journal.rs#L838) | external-constructor-callback-or-unresolved |
| `fork_anchor_requires_the_last_projection_slot` | `tempfile::tempdir().expect` | [845](../../src/journal.rs#L845) | receiver-type-required |
| `fork_anchor_requires_the_last_projection_slot` | `tempfile::tempdir` | [845](../../src/journal.rs#L845) | external-constructor-callback-or-unresolved |
| `fork_anchor_requires_the_last_projection_slot` | `EndpointJournal::open(folder.path()).expect` | [846](../../src/journal.rs#L846) | receiver-type-required |
| `fork_anchor_requires_the_last_projection_slot` | `EndpointJournal::open` | [846](../../src/journal.rs#L846) | external-constructor-callback-or-unresolved |
| `fork_anchor_requires_the_last_projection_slot` | `folder.path` | [846](../../src/journal.rs#L846) | receiver-type-required |
| `fork_anchor_requires_the_last_projection_slot` | `journal             .append_kernel_batch(vec![                 (vec![3, 4], "turn-start".to_owned(), event("turn/start")),                 (vec![3, 4], "user-message".to_owned(), event("user/message")),             ])             .expect` | [847](../../src/journal.rs#L847) | receiver-type-required |
| `fork_anchor_requires_the_last_projection_slot` | `journal             .append_kernel_batch` | [847](../../src/journal.rs#L847) | receiver-type-required |
| `outdated_version_retires_using_first_nonempty_line_only` | `tempfile::tempdir().expect` | [867](../../src/journal.rs#L867) | receiver-type-required |
| `outdated_version_retires_using_first_nonempty_line_only` | `tempfile::tempdir` | [867](../../src/journal.rs#L867) | external-constructor-callback-or-unresolved |
| `outdated_version_retires_using_first_nonempty_line_only` | `b"\n\n{\"v\":2,\"seq\":0}\n".to_vec` | [868](../../src/journal.rs#L868) | receiver-type-required |
| `outdated_version_retires_using_first_nonempty_line_only` | `outdated.extend` | [869](../../src/journal.rs#L869) | receiver-type-required |
| `outdated_version_retires_using_first_nonempty_line_only` | `std::iter::repeat_n` | [869](../../src/journal.rs#L869) | external-constructor-callback-or-unresolved |
| `outdated_version_retires_using_first_nonempty_line_only` | `fs::write(folder.path().join(JOURNAL_FILE), outdated).expect` | [870](../../src/journal.rs#L870) | receiver-type-required |
| `outdated_version_retires_using_first_nonempty_line_only` | `fs::write` | [870](../../src/journal.rs#L870), [871](../../src/journal.rs#L871), [887](../../src/journal.rs#L887) | external-constructor-callback-or-unresolved |
| `outdated_version_retires_using_first_nonempty_line_only` | `folder.path().join` | [870](../../src/journal.rs#L870), [871](../../src/journal.rs#L871), [887](../../src/journal.rs#L887) | receiver-type-required |
| `outdated_version_retires_using_first_nonempty_line_only` | `folder.path` | [870](../../src/journal.rs#L870), [871](../../src/journal.rs#L871), [872](../../src/journal.rs#L872), [887](../../src/journal.rs#L887), [888](../../src/journal.rs#L888) | receiver-type-required |
| `outdated_version_retires_using_first_nonempty_line_only` | `fs::write(folder.path().join(LOCK_FILE), b"").expect` | [871](../../src/journal.rs#L871) | receiver-type-required |
| `outdated_version_retires_using_first_nonempty_line_only` | `EndpointJournal::open(folder.path()).expect` | [872](../../src/journal.rs#L872), [888](../../src/journal.rs#L888) | receiver-type-required |
| `outdated_version_retires_using_first_nonempty_line_only` | `EndpointJournal::open` | [872](../../src/journal.rs#L872), [888](../../src/journal.rs#L888) | external-constructor-callback-or-unresolved |
| `outdated_version_retires_using_first_nonempty_line_only` | `drop` | [875](../../src/journal.rs#L875) | external-constructor-callback-or-unresolved |
| `outdated_version_retires_using_first_nonempty_line_only` | `event` | [880](../../src/journal.rs#L880) | [endpoint::journal::tests::event](../../src/journal.rs#L768) |
| `outdated_version_retires_using_first_nonempty_line_only` | `"turn-start".to_owned` | [883](../../src/journal.rs#L883) | receiver-type-required |
| `outdated_version_retires_using_first_nonempty_line_only` | `current_record.canonical_bytes().expect` | [885](../../src/journal.rs#L885) | receiver-type-required |
| `outdated_version_retires_using_first_nonempty_line_only` | `current_record.canonical_bytes` | [885](../../src/journal.rs#L885) | receiver-type-required |
| `outdated_version_retires_using_first_nonempty_line_only` | `current_line.push` | [886](../../src/journal.rs#L886) | receiver-type-required |
| `outdated_version_retires_using_first_nonempty_line_only` | `fs::write(folder.path().join(JOURNAL_FILE), &current_line).expect` | [887](../../src/journal.rs#L887) | receiver-type-required |
| `open_keeps_the_validated_records_so_the_first_use_does_not_parse_again` | `tempfile::tempdir().unwrap` | [899](../../src/journal.rs#L899) | receiver-type-required |
| `open_keeps_the_validated_records_so_the_first_use_does_not_parse_again` | `tempfile::tempdir` | [899](../../src/journal.rs#L899) | external-constructor-callback-or-unresolved |
| `open_keeps_the_validated_records_so_the_first_use_does_not_parse_again` | `EndpointJournal::open(folder.path()).unwrap` | [901](../../src/journal.rs#L901), [925](../../src/journal.rs#L925) | receiver-type-required |
| `open_keeps_the_validated_records_so_the_first_use_does_not_parse_again` | `EndpointJournal::open` | [901](../../src/journal.rs#L901), [925](../../src/journal.rs#L925) | external-constructor-callback-or-unresolved |
| `open_keeps_the_validated_records_so_the_first_use_does_not_parse_again` | `folder.path` | [901](../../src/journal.rs#L901), [921](../../src/journal.rs#L921), [925](../../src/journal.rs#L925) | receiver-type-required |
| `open_keeps_the_validated_records_so_the_first_use_does_not_parse_again` | `journal                     .append_kernel(                         vec![index + 1],                         format!("slot-{index}"),                         SessionEvent {                             event_type: "turn/start".to_owned(),                             seq: 0,                             time: 1.0,                             data: schema::IJsonValue::parse_str(r#"{"turn":0}"#).unwrap(),                             ignorable: None,                             source_event_seqs: None,                             surface_op: None,                         },                     )                     .unwrap` | [903](../../src/journal.rs#L903) | receiver-type-required |
| `open_keeps_the_validated_records_so_the_first_use_does_not_parse_again` | `journal                     .append_kernel` | [903](../../src/journal.rs#L903) | receiver-type-required |
| `open_keeps_the_validated_records_so_the_first_use_does_not_parse_again` | `"turn/start".to_owned` | [908](../../src/journal.rs#L908) | receiver-type-required |
| `open_keeps_the_validated_records_so_the_first_use_does_not_parse_again` | `schema::IJsonValue::parse_str(r#"{"turn":0}"#).unwrap` | [911](../../src/journal.rs#L911) | receiver-type-required |
| `open_keeps_the_validated_records_so_the_first_use_does_not_parse_again` | `schema::IJsonValue::parse_str` | [911](../../src/journal.rs#L911) | [schema::ijson::IJsonValue::parse_str](../../../schema/src/ijson.rs#L23) |
| `open_keeps_the_validated_records_so_the_first_use_does_not_parse_again` | `folder.path().join` | [921](../../src/journal.rs#L921) | receiver-type-required |
| `open_keeps_the_validated_records_so_the_first_use_does_not_parse_again` | `std::fs::read(&path).unwrap` | [922](../../src/journal.rs#L922) | receiver-type-required |
| `open_keeps_the_validated_records_so_the_first_use_does_not_parse_again` | `std::fs::read` | [922](../../src/journal.rs#L922) | external-constructor-callback-or-unresolved |
| `open_keeps_the_validated_records_so_the_first_use_does_not_parse_again` | `bytes.extend_from_slice` | [923](../../src/journal.rs#L923) | receiver-type-required |
| `open_keeps_the_validated_records_so_the_first_use_does_not_parse_again` | `std::fs::write(&path, bytes).unwrap` | [924](../../src/journal.rs#L924) | receiver-type-required |
| `open_keeps_the_validated_records_so_the_first_use_does_not_parse_again` | `std::fs::write` | [924](../../src/journal.rs#L924) | external-constructor-callback-or-unresolved |
| `tail_summary_length_and_rows_come_from_one_snapshot` | `tempfile::tempdir().unwrap` | [935](../../src/journal.rs#L935) | receiver-type-required |
| `tail_summary_length_and_rows_come_from_one_snapshot` | `tempfile::tempdir` | [935](../../src/journal.rs#L935) | external-constructor-callback-or-unresolved |
| `tail_summary_length_and_rows_come_from_one_snapshot` | `EndpointJournal::open(folder.path()).unwrap` | [936](../../src/journal.rs#L936) | receiver-type-required |
| `tail_summary_length_and_rows_come_from_one_snapshot` | `EndpointJournal::open` | [936](../../src/journal.rs#L936) | external-constructor-callback-or-unresolved |
| `tail_summary_length_and_rows_come_from_one_snapshot` | `folder.path` | [936](../../src/journal.rs#L936), [937](../../src/journal.rs#L937) | receiver-type-required |
| `tail_summary_length_and_rows_come_from_one_snapshot` | `folder.path().join` | [937](../../src/journal.rs#L937) | receiver-type-required |
| `tail_summary_length_and_rows_come_from_one_snapshot` | `journal                 .append_kernel(                     vec![index + 1],                     format!("slot-{index}"),                     SessionEvent {                         event_type: "turn/start".to_owned(),                         seq: 0,                         time: 1.0,                         data: schema::IJsonValue::parse_str(r#"{"turn":0}"#).unwrap(),                         ignorable: None,                         source_event_seqs: None,                         surface_op: None,                     },                 )                 .unwrap` | [939](../../src/journal.rs#L939) | receiver-type-required |
| `tail_summary_length_and_rows_come_from_one_snapshot` | `journal                 .append_kernel` | [939](../../src/journal.rs#L939) | receiver-type-required |
| `tail_summary_length_and_rows_come_from_one_snapshot` | `"turn/start".to_owned` | [944](../../src/journal.rs#L944) | receiver-type-required |
| `tail_summary_length_and_rows_come_from_one_snapshot` | `schema::IJsonValue::parse_str(r#"{"turn":0}"#).unwrap` | [947](../../src/journal.rs#L947) | receiver-type-required |
| `tail_summary_length_and_rows_come_from_one_snapshot` | `schema::IJsonValue::parse_str` | [947](../../src/journal.rs#L947) | [schema::ijson::IJsonValue::parse_str](../../../schema/src/ijson.rs#L23) |
| `tail_summary_length_and_rows_come_from_one_snapshot` | `journal.tail_summary().unwrap` | [954](../../src/journal.rs#L954) | receiver-type-required |
| `tail_summary_length_and_rows_come_from_one_snapshot` | `journal.tail_summary` | [954](../../src/journal.rs#L954) | receiver-type-required |
| `same_length_in_place_mutation_is_detected_by_prefix_checksum` | `tempfile::tempdir().unwrap` | [964](../../src/journal.rs#L964) | receiver-type-required |
| `same_length_in_place_mutation_is_detected_by_prefix_checksum` | `tempfile::tempdir` | [964](../../src/journal.rs#L964) | external-constructor-callback-or-unresolved |
| `same_length_in_place_mutation_is_detected_by_prefix_checksum` | `EndpointJournal::open(folder.path()).unwrap` | [965](../../src/journal.rs#L965) | receiver-type-required |
| `same_length_in_place_mutation_is_detected_by_prefix_checksum` | `EndpointJournal::open` | [965](../../src/journal.rs#L965) | external-constructor-callback-or-unresolved |
| `same_length_in_place_mutation_is_detected_by_prefix_checksum` | `folder.path` | [965](../../src/journal.rs#L965), [983](../../src/journal.rs#L983) | receiver-type-required |
| `same_length_in_place_mutation_is_detected_by_prefix_checksum` | `journal                 .append_kernel(                     vec![index + 1],                     format!("slot-{index}"),                     SessionEvent {                         event_type: "turn/start".to_owned(),                         seq: 0,                         time: 1.0,                         data: schema::IJsonValue::parse_str(r#"{"turn":0}"#).unwrap(),                         ignorable: None,                         source_event_seqs: None,                         surface_op: None,                     },                 )                 .unwrap` | [967](../../src/journal.rs#L967) | receiver-type-required |
| `same_length_in_place_mutation_is_detected_by_prefix_checksum` | `journal                 .append_kernel` | [967](../../src/journal.rs#L967) | receiver-type-required |
| `same_length_in_place_mutation_is_detected_by_prefix_checksum` | `"turn/start".to_owned` | [972](../../src/journal.rs#L972) | receiver-type-required |
| `same_length_in_place_mutation_is_detected_by_prefix_checksum` | `schema::IJsonValue::parse_str(r#"{"turn":0}"#).unwrap` | [975](../../src/journal.rs#L975) | receiver-type-required |
| `same_length_in_place_mutation_is_detected_by_prefix_checksum` | `schema::IJsonValue::parse_str` | [975](../../src/journal.rs#L975) | [schema::ijson::IJsonValue::parse_str](../../../schema/src/ijson.rs#L23) |
| `same_length_in_place_mutation_is_detected_by_prefix_checksum` | `folder.path().join` | [983](../../src/journal.rs#L983) | receiver-type-required |
| `same_length_in_place_mutation_is_detected_by_prefix_checksum` | `std::fs::read(&path).unwrap` | [984](../../src/journal.rs#L984) | receiver-type-required |
| `same_length_in_place_mutation_is_detected_by_prefix_checksum` | `std::fs::read` | [984](../../src/journal.rs#L984) | external-constructor-callback-or-unresolved |
| `same_length_in_place_mutation_is_detected_by_prefix_checksum` | `original.clone` | [985](../../src/journal.rs#L985) | receiver-type-required |
| `same_length_in_place_mutation_is_detected_by_prefix_checksum` | `mutated             .windows(b"slot-1".len())             .position(&#124;window&#124; window == b"slot-1")             .expect` | [986](../../src/journal.rs#L986) | receiver-type-required |
| `same_length_in_place_mutation_is_detected_by_prefix_checksum` | `mutated             .windows(b"slot-1".len())             .position` | [986](../../src/journal.rs#L986) | receiver-type-required |
| `same_length_in_place_mutation_is_detected_by_prefix_checksum` | `mutated             .windows` | [986](../../src/journal.rs#L986) | receiver-type-required |
| `same_length_in_place_mutation_is_detected_by_prefix_checksum` | `b"slot-1".len` | [987](../../src/journal.rs#L987) | receiver-type-required |
| `same_length_in_place_mutation_is_detected_by_prefix_checksum` | `mutated[pos..pos + 6].copy_from_slice` | [990](../../src/journal.rs#L990) | receiver-type-required |
| `same_length_in_place_mutation_is_detected_by_prefix_checksum` | `std::fs::write(&path, &mutated).unwrap` | [992](../../src/journal.rs#L992) | receiver-type-required |
| `same_length_in_place_mutation_is_detected_by_prefix_checksum` | `std::fs::write` | [992](../../src/journal.rs#L992) | external-constructor-callback-or-unresolved |
| `same_length_in_place_mutation_is_detected_by_prefix_checksum` | `journal             .tail_summary()             .expect_err` | [994](../../src/journal.rs#L994) | receiver-type-required |
| `same_length_in_place_mutation_is_detected_by_prefix_checksum` | `journal             .tail_summary` | [994](../../src/journal.rs#L994) | receiver-type-required |
