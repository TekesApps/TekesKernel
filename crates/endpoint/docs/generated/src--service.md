# endpoint::service

[Package atlas](index.md) · [Source](../../src/service.rs)

## Declarations

Visibility is the declaration spelling; trait members and reexports require their enclosing interface. `cfg` is not evaluated.

| Symbol | Kind | Visibility | Test / cfg |
|---|---|---|---|
| [endpoint::service::AUTOMATIC_TITLE_SEED_OPERATION](../../src/service.rs#L19) | const_item | `pub` |  |
| [endpoint::service::AUTOMATIC_TITLE_REFINE_OPERATION](../../src/service.rs#L20) | const_item | `pub` |  |
| [endpoint::service::SESSION_NOTICE_OPERATION](../../src/service.rs#L21) | const_item | `pub` |  |
| [endpoint::service::SessionNotice](../../src/service.rs#L28) | struct_item | `pub` |  |
| [endpoint::service::SessionNoticeSeverity](../../src/service.rs#L36) | enum_item | `pub` |  |
| [endpoint::service::SessionNoticeSeverity::as_str](../../src/service.rs#L43) | function_item | `pub` |  |
| [endpoint::service::MutationReceipt](../../src/service.rs#L52) | struct_item | `pub` |  |
| [endpoint::service::MutationReceipt::from](../../src/service.rs#L58) | function_item | `private` |  |
| [endpoint::service::ArchiveResult](../../src/service.rs#L67) | struct_item | `pub` |  |
| [endpoint::service::UnarchiveResult](../../src/service.rs#L72) | struct_item | `pub` |  |
| [endpoint::service::SessionInventoryItem](../../src/service.rs#L77) | struct_item | `pub` |  |
| [endpoint::service::PERMISSION_MODE_FILE](../../src/service.rs#L102) | const_item | `private` |  |
| [endpoint::service::DEFAULT_PERMISSION_MODE](../../src/service.rs#L103) | const_item | `private` |  |
| [endpoint::service::genesis_cwd](../../src/service.rs#L107) | function_item | `pub` |  |
| [endpoint::service::genesis_preset_summary](../../src/service.rs#L116) | function_item | `pub` |  |
| [endpoint::service::permission_mode_of](../../src/service.rs#L122) | function_item | `pub` |  |
| [endpoint::service::card_item](../../src/service.rs#L139) | function_item | `private` |  |
| [endpoint::service::card_updated_ms](../../src/service.rs#L178) | function_item | `pub` |  |
| [endpoint::service::last_record_updated_ms](../../src/service.rs#L193) | function_item | `pub` |  |
| [endpoint::service::last_record_updated_ms::WINDOW](../../src/service.rs#L195) | const_item | `private` |  |
| [endpoint::service::card_summary](../../src/service.rs#L216) | function_item | `pub` |  |
| [endpoint::service::MAX_PROJECTION_CACHE_SESSIONS](../../src/service.rs#L264) | const_item | `private` |  |
| [endpoint::service::SessionProjectionEntry](../../src/service.rs#L266) | struct_item | `private` |  |
| [endpoint::service::SessionProjectionCache](../../src/service.rs#L277) | struct_item | `private` |  |
| [endpoint::service::SessionProjectionCache::touch_get](../../src/service.rs#L284) | function_item | `private` |  |
| [endpoint::service::SessionProjectionCache::insert](../../src/service.rs#L301) | function_item | `private` |  |
| [endpoint::service::SessionProjectionCache::session_lock](../../src/service.rs#L317) | function_item | `private` |  |
| [endpoint::service::NativeEndpoint](../../src/service.rs#L329) | struct_item | `pub` |  |
| [endpoint::service::NativeEndpoint::open](../../src/service.rs#L335) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::open_with_sync](../../src/service.rs#L342) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::capabilities](../../src/service.rs#L353) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::list_sessions](../../src/service.rs#L372) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::list_sessions_cached](../../src/service.rs#L382) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::list_sessions_with](../../src/service.rs#L389) | function_item | `private` |  |
| [endpoint::service::NativeEndpoint::models](../../src/service.rs#L453) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::session_config_snapshot](../../src/service.rs#L517) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::submission_snapshot](../../src/service.rs#L529) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::submission_metadata](../../src/service.rs#L536) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::hydrate_historical_submissions](../../src/service.rs#L559) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::create_session](../../src/service.rs#L667) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::prompt](../../src/service.rs#L696) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::prompt_for_endpoint](../../src/service.rs#L707) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::prompt_with_operation](../../src/service.rs#L725) | function_item | `private` |  |
| [endpoint::service::NativeEndpoint::update_queue](../../src/service.rs#L759) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::rename_session](../../src/service.rs#L774) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::rename_session_for_endpoint](../../src/service.rs#L784) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::rename_session_with_operation](../../src/service.rs#L794) | function_item | `private` |  |
| [endpoint::service::NativeEndpoint::seed_automatic_title_if_missing](../../src/service.rs#L813) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::record_session_notice](../../src/service.rs#L846) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::refine_automatic_title](../../src/service.rs#L900) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::author_keyed_with_ledger](../../src/service.rs#L941) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::cancel](../../src/service.rs#L964) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::cancel_for_endpoint](../../src/service.rs#L973) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::cancel_with_operation](../../src/service.rs#L982) | function_item | `private` |  |
| [endpoint::service::NativeEndpoint::fork_session](../../src/service.rs#L1012) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::archive_session](../../src/service.rs#L1030) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::unarchive_session](../../src/service.rs#L1039) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::reconcile_projection](../../src/service.rs#L1051) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::invalidate_session_cache](../../src/service.rs#L1059) | function_item | `private` |  |
| [endpoint::service::NativeEndpoint::reconciled_records](../../src/service.rs#L1067) | function_item | `private` |  |
| [endpoint::service::NativeEndpoint::history](../../src/service.rs#L1170) | function_item | `pub` |  |
| [endpoint::service::NativeEndpoint::keyed](../../src/service.rs#L1180) | function_item | `private` |  |
| [endpoint::service::NativeEndpoint::validate_origin](../../src/service.rs#L1198) | function_item | `private` |  |
| [endpoint::service::NativeEndpoint::active_folder](../../src/service.rs#L1211) | function_item | `private` |  |
| [endpoint::service::scan_prefix_lines](../../src/service.rs#L1224) | function_item | `private` |  |
| [endpoint::service::try_incremental_catchup](../../src/service.rs#L1250) | function_item | `private` |  |
| [endpoint::service::reconcile_cold](../../src/service.rs#L1299) | function_item | `private` |  |
| [endpoint::service::event](../../src/service.rs#L1342) | function_item | `private` |  |
| [endpoint::service::store_error](../../src/service.rs#L1347) | function_item | `private` |  |
| [endpoint::service::map_store_error](../../src/service.rs#L1351) | function_item | `private` |  |
| [endpoint::service::NativeEndpointError](../../src/service.rs#L1360) | enum_item | `pub` |  |
| [endpoint::service::cache_tests::test_origin](../../src/service.rs#L1399) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::service::cache_tests::session_id_for](../../src/service.rs#L1409) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::service::cache_tests::test_execution](../../src/service.rs#L1413) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::service::cache_tests::bounded_cache_evicts_lru_and_mutations_invalidate](../../src/service.rs#L1419) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::service::cache_tests::partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines](../../src/service.rs#L1483) | function_item | `private` | test; #[cfg(test)] |

## Imports / reexports

| Local name | Source path | Visibility |
|---|---|---|
| `BTreeSet` | `std::collections::BTreeSet` | `private` |
| `HashMap` | `std::collections::HashMap` | `private` |
| `HashSet` | `std::collections::HashSet` | `private` |
| `fs` | `std::fs` | `private` |
| `Read` | `std::io::Read` | `private` |
| `Seek` | `std::io::Seek` | `private` |
| `SeekFrom` | `std::io::SeekFrom` | `private` |
| `Path` | `std::path::Path` | `private` |
| `Arc` | `std::sync::Arc` | `private` |
| `Mutex` | `std::sync::Mutex` | `private` |
| `Weak` | `std::sync::Weak` | `private` |
| `Event` | `schema::Event` | `private` |
| `EventKind` | `schema::EventKind` | `private` |
| `IJsonValue` | `schema::IJsonValue` | `private` |
| `OriginTuple` | `schema::OriginTuple` | `private` |
| `ResumePolicy` | `schema::ResumePolicy` | `private` |
| `SeqRange` | `schema::SeqRange` | `private` |
| `Value` | `serde_json::Value` | `private` |
| `json` | `serde_json::json` | `private` |
| `AppendOutcome` | `store::AppendOutcome` | `private` |
| `ConditionalAppendOutcome` | `store::ConditionalAppendOutcome` | `private` |
| `SyncPolicy` | `store::SyncPolicy` | `private` |
| `ThreadStore` | `store::ThreadStore` | `private` |
| `scan_valid_prefix` | `store::scan_valid_prefix` | `private` |
| `Error` | `thiserror::Error` | `private` |
| `FileFingerprint` | `crate::journal::FileFingerprint` | `private` |
| `timestamp_millis` | `crate::projection::timestamp_millis` | `private` |
| `EndpointJournal` | `crate::EndpointJournal` | `private` |
| `HistoryPage` | `crate::HistoryPage` | `private` |
| `JOURNAL_FILE` | `crate::JOURNAL_FILE` | `private` |
| `JournalRecord` | `crate::JournalRecord` | `private` |
| `Projector` | `crate::Projector` | `private` |
| `history_page` | `crate::history_page` | `private` |
| `validate_session_id` | `crate::validate_session_id` | `private` |
| `*` | `super::*` | `private` |

## Module declarations

| Module | Visibility | Attributes |
|---|---|---|
| `endpoint::service::cache_tests` | `private` | #[cfg(test)] |

## Function call graphs

Edges below are syntactically resolved calls only, including private functions. Graphs partition callers into groups of 20; they are not execution order. All unresolved sites are listed below and in the JSON inventory.

<details><summary>Functions 1–20: 26 direct edges</summary>

```mermaid
flowchart TD
  n0["endpoint::projection::timestamp_millis"]
  n1["endpoint::service::genesis_cwd"]
  n2["endpoint::service::genesis_preset_summary"]
  n3["endpoint::service::NativeEndpoint::active_folder"]
  n4["endpoint::service::permission_mode_of"]
  n5["endpoint::service::card_item"]
  n6["endpoint::service::card_updated_ms"]
  n7["endpoint::service::last_record_updated_ms"]
  n8["endpoint::service::card_summary"]
  n9["endpoint::service::SessionProjectionCache::touch_get"]
  n10["endpoint::service::SessionProjectionCache::insert"]
  n11["endpoint::service::SessionProjectionCache::session_lock"]
  n12["endpoint::service::NativeEndpoint::open"]
  n13["endpoint::service::NativeEndpoint::open_with_sync"]
  n14["endpoint::service::NativeEndpoint::capabilities"]
  n15["endpoint::service::NativeEndpoint::list_sessions"]
  n16["endpoint::service::NativeEndpoint::list_sessions_cached"]
  n17["endpoint::service::NativeEndpoint::list_sessions_with"]
  n18["endpoint::service::SessionNoticeSeverity::as_str"]
  n19["endpoint::service::NativeEndpoint::models"]
  n20["endpoint::service::NativeEndpoint::session_config_snapshot"]
  n21["endpoint::service::MutationReceipt::from"]
  n22["endpoint::types::validate_session_id"]
  n23["profile::config::ConfigRepository::open"]
  n24["profile::scope::SessionScope::for_session_folder"]
  n25["schema::ijson::IJsonValue::parse"]
  n26["schema::effective_session_genesis"]
  n27["store::card::read_card"]
  n28["store::card::classify"]
  n29["store::folder::ThreadStore::open"]
  n30["store::folder::ThreadStore::open_with_sync"]
  n31["store::tail::scan_valid_prefix"]
  n32["store::tail::read_genesis"]
  n33["tools::preset::ResolvedPreset::from_genesis"]
  n2 --> n33
  n5 --> n1
  n5 --> n4
  n5 --> n27
  n5 --> n28
  n5 --> n32
  n6 --> n0
  n7 --> n0
  n8 --> n2
  n8 --> n6
  n8 --> n26
  n12 --> n29
  n13 --> n30
  n15 --> n17
  n16 --> n17
  n17 --> n1
  n17 --> n4
  n17 --> n5
  n17 --> n8
  n17 --> n22
  n17 --> n31
  n19 --> n25
  n20 --> n3
  n20 --> n22
  n20 --> n23
  n20 --> n24
```

</details>

<details><summary>Functions 21–40: 42 direct edges</summary>

```mermaid
flowchart TD
  n0["endpoint::service::NativeEndpoint::fork_session"]
  n1["endpoint::service::NativeEndpoint::archive_session"]
  n2["endpoint::service::NativeEndpoint::invalidate_session_cache"]
  n3["endpoint::service::NativeEndpoint::keyed"]
  n4["endpoint::service::NativeEndpoint::validate_origin"]
  n5["endpoint::service::NativeEndpoint::active_folder"]
  n6["endpoint::service::event"]
  n7["endpoint::service::NativeEndpoint::session_config_snapshot"]
  n8["endpoint::service::NativeEndpoint::submission_snapshot"]
  n9["endpoint::service::NativeEndpoint::submission_metadata"]
  n10["endpoint::service::NativeEndpoint::hydrate_historical_submissions"]
  n11["endpoint::service::NativeEndpoint::create_session"]
  n12["endpoint::service::NativeEndpoint::prompt"]
  n13["endpoint::service::NativeEndpoint::prompt_for_endpoint"]
  n14["endpoint::service::NativeEndpoint::prompt_with_operation"]
  n15["endpoint::service::NativeEndpoint::update_queue"]
  n16["endpoint::service::NativeEndpoint::rename_session"]
  n17["endpoint::service::NativeEndpoint::rename_session_for_endpoint"]
  n18["endpoint::service::NativeEndpoint::rename_session_with_operation"]
  n19["endpoint::service::NativeEndpoint::seed_automatic_title_if_missing"]
  n20["endpoint::service::NativeEndpoint::record_session_notice"]
  n21["endpoint::service::NativeEndpoint::refine_automatic_title"]
  n22["endpoint::service::NativeEndpoint::author_keyed_with_ledger"]
  n23["endpoint::service::NativeEndpoint::cancel"]
  n24["endpoint::service::NativeEndpoint::cancel_for_endpoint"]
  n25["endpoint::service::NativeEndpoint::cancel_with_operation"]
  n26["endpoint::types::validate_session_id"]
  n27["profile::config::ConfigSnapshot::decode"]
  n28["profile::config::ConfigRepository::open"]
  n29["schema::ijson::IJsonValue::parse"]
  n30["store::asset::AssetStore::new"]
  n31["store::tail::scan_valid_prefix"]
  n0 --> n2
  n0 --> n26
  n1 --> n2
  n1 --> n26
  n8 --> n5
  n8 --> n7
  n8 --> n9
  n8 --> n30
  n9 --> n29
  n10 --> n5
  n10 --> n9
  n10 --> n27
  n10 --> n29
  n10 --> n30
  n10 --> n31
  n11 --> n2
  n11 --> n6
  n11 --> n26
  n11 --> n28
  n12 --> n14
  n13 --> n14
  n14 --> n4
  n14 --> n6
  n14 --> n8
  n15 --> n3
  n15 --> n6
  n16 --> n18
  n17 --> n18
  n18 --> n3
  n18 --> n6
  n19 --> n4
  n19 --> n6
  n20 --> n4
  n20 --> n6
  n21 --> n4
  n21 --> n6
  n22 --> n26
  n23 --> n25
  n24 --> n25
  n25 --> n4
  n25 --> n6
  n25 --> n26
```

</details>

<details><summary>Functions 41–54: 27 direct edges</summary>

```mermaid
flowchart TD
  n0["endpoint::history::history_page"]
  n1["endpoint::journal::FileFingerprint::from_metadata"]
  n2["endpoint::journal::FileFingerprint::from_path"]
  n3["endpoint::journal::FileFingerprint::from_path_opt"]
  n4["endpoint::journal::EndpointJournal::open"]
  n5["endpoint::journal::EndpointJournal::append_verified_tail"]
  n6["endpoint::service::NativeEndpoint::unarchive_session"]
  n7["endpoint::service::NativeEndpoint::reconcile_projection"]
  n8["endpoint::service::NativeEndpoint::invalidate_session_cache"]
  n9["endpoint::service::NativeEndpoint::reconciled_records"]
  n10["endpoint::service::NativeEndpoint::history"]
  n11["endpoint::service::NativeEndpoint::keyed"]
  n12["endpoint::service::NativeEndpoint::validate_origin"]
  n13["endpoint::service::NativeEndpoint::active_folder"]
  n14["endpoint::service::scan_prefix_lines"]
  n15["endpoint::service::try_incremental_catchup"]
  n16["endpoint::service::reconcile_cold"]
  n17["endpoint::service::event"]
  n18["endpoint::service::store_error"]
  n19["endpoint::service::map_store_error"]
  n20["endpoint::types::validate_session_id"]
  n21["schema::event::Event::decode_canonical"]
  n22["schema::event::Event::from_value"]
  n23["schema::fold::LedgerValidator::new"]
  n24["schema::ijson::IJsonValue::parse"]
  n6 --> n8
  n6 --> n20
  n7 --> n9
  n9 --> n2
  n9 --> n3
  n9 --> n8
  n9 --> n13
  n9 --> n15
  n9 --> n16
  n10 --> n0
  n10 --> n9
  n11 --> n12
  n12 --> n20
  n13 --> n20
  n14 --> n21
  n15 --> n1
  n15 --> n2
  n15 --> n5
  n15 --> n14
  n16 --> n1
  n16 --> n2
  n16 --> n3
  n16 --> n4
  n16 --> n14
  n16 --> n23
  n17 --> n22
  n17 --> n24
```

</details>

## Call sites

Includes test functions (marked in declarations). Receiver-type-required sites need type analysis/manual tracing. Calls in closures are attributed to their enclosing function; their occurrence here does not mean the closure executes immediately.

| Caller | Callee expression | Source lines | Target / classification |
|---|---|---|---|
| `genesis_cwd` | `genesis.string_field("cwd").unwrap_or_default().to_owned` | [108](../../src/service.rs#L108) | receiver-type-required |
| `genesis_cwd` | `genesis.string_field("cwd").unwrap_or_default` | [108](../../src/service.rs#L108) | receiver-type-required |
| `genesis_cwd` | `genesis.string_field` | [108](../../src/service.rs#L108) | receiver-type-required |
| `genesis_preset_summary` | `serde_json::to_value(genesis.raw()).ok` | [117](../../src/service.rs#L117) | receiver-type-required |
| `genesis_preset_summary` | `serde_json::to_value` | [117](../../src/service.rs#L117) | external-constructor-callback-or-unresolved |
| `genesis_preset_summary` | `genesis.raw` | [117](../../src/service.rs#L117) | receiver-type-required |
| `genesis_preset_summary` | `tools::ResolvedPreset::from_genesis(raw.get("preset")?).ok` | [118](../../src/service.rs#L118) | receiver-type-required |
| `genesis_preset_summary` | `tools::ResolvedPreset::from_genesis` | [118](../../src/service.rs#L118) | [tools::preset::ResolvedPreset::from_genesis](../../../tools/src/preset.rs#L855) |
| `genesis_preset_summary` | `raw.get` | [118](../../src/service.rs#L118) | receiver-type-required |
| `genesis_preset_summary` | `Some` | [119](../../src/service.rs#L119) | external-constructor-callback-or-unresolved |
| `genesis_preset_summary` | `preset.summary` | [119](../../src/service.rs#L119) | receiver-type-required |
| `permission_mode_of` | `fs::read` | [123](../../src/service.rs#L123) | external-constructor-callback-or-unresolved |
| `permission_mode_of` | `folder.join` | [123](../../src/service.rs#L123) | receiver-type-required |
| `permission_mode_of` | `DEFAULT_PERMISSION_MODE.to_owned` | [124](../../src/service.rs#L124), [135](../../src/service.rs#L135) | receiver-type-required |
| `permission_mode_of` | `serde_json::from_slice::<serde_json::Value>(&bytes)         .ok()         .and_then(&#124;value&#124; value.get("mode")?.as_str().map(str::to_owned))         .filter(&#124;mode&#124; {             matches!(                 mode.as_str(),                 "read-only" &#124; "workspace-write" &#124; "danger-full-access"             )         })         .unwrap_or_else` | [126](../../src/service.rs#L126) | receiver-type-required |
| `permission_mode_of` | `serde_json::from_slice::<serde_json::Value>(&bytes)         .ok()         .and_then(&#124;value&#124; value.get("mode")?.as_str().map(str::to_owned))         .filter` | [126](../../src/service.rs#L126) | receiver-type-required |
| `permission_mode_of` | `serde_json::from_slice::<serde_json::Value>(&bytes)         .ok()         .and_then` | [126](../../src/service.rs#L126) | receiver-type-required |
| `permission_mode_of` | `serde_json::from_slice::<serde_json::Value>(&bytes)         .ok` | [126](../../src/service.rs#L126) | receiver-type-required |
| `permission_mode_of` | `serde_json::from_slice::<serde_json::Value>` | [126](../../src/service.rs#L126) | external-constructor-callback-or-unresolved |
| `permission_mode_of` | `value.get("mode")?.as_str().map` | [128](../../src/service.rs#L128) | receiver-type-required |
| `permission_mode_of` | `value.get("mode")?.as_str` | [128](../../src/service.rs#L128) | receiver-type-required |
| `permission_mode_of` | `value.get` | [128](../../src/service.rs#L128) | receiver-type-required |
| `card_item` | `store::card::read_card` | [145](../../src/service.rs#L145) | [store::card::read_card](../../../store/src/card.rs#L176) |
| `card_item` | `store::card::classify(folder, &card).ok` | [146](../../src/service.rs#L146) | receiver-type-required |
| `card_item` | `store::card::classify` | [146](../../src/service.rs#L146) | [store::card::classify](../../../store/src/card.rs#L395) |
| `card_item` | `classified.freshness` | [147](../../src/service.rs#L147) | receiver-type-required |
| `card_item` | `card.lines.first` | [150](../../src/service.rs#L150) | receiver-type-required |
| `card_item` | `Some` | [154](../../src/service.rs#L154) | external-constructor-callback-or-unresolved |
| `card_item` | `session_id.to_owned` | [155](../../src/service.rs#L155) | receiver-type-required |
| `card_item` | `card.summary.cwd.clone().unwrap_or_else` | [156](../../src/service.rs#L156) | receiver-type-required |
| `card_item` | `card.summary.cwd.clone` | [156](../../src/service.rs#L156) | receiver-type-required |
| `card_item` | `store::read_genesis(folder.join("main.jsonl"))                 .ok()                 .flatten()                 .map(&#124;g&#124; genesis_cwd(folder, &g))                 .unwrap_or_default` | [157](../../src/service.rs#L157) | receiver-type-required |
| `card_item` | `store::read_genesis(folder.join("main.jsonl"))                 .ok()                 .flatten()                 .map` | [157](../../src/service.rs#L157) | receiver-type-required |
| `card_item` | `store::read_genesis(folder.join("main.jsonl"))                 .ok()                 .flatten` | [157](../../src/service.rs#L157) | receiver-type-required |
| `card_item` | `store::read_genesis(folder.join("main.jsonl"))                 .ok` | [157](../../src/service.rs#L157) | receiver-type-required |
| `card_item` | `store::read_genesis` | [157](../../src/service.rs#L157) | [store::tail::read_genesis](../../../store/src/tail.rs#L86) |
| `card_item` | `folder.join` | [157](../../src/service.rs#L157) | receiver-type-required |
| `card_item` | `genesis_cwd` | [160](../../src/service.rs#L160) | [endpoint::service::genesis_cwd](../../src/service.rs#L107) |
| `card_item` | `card.summary.title.clone` | [163](../../src/service.rs#L163) | receiver-type-required |
| `card_item` | `main.facts.clone` | [169](../../src/service.rs#L169) | receiver-type-required |
| `card_item` | `permission_mode_of` | [170](../../src/service.rs#L170) | [endpoint::service::permission_mode_of](../../src/service.rs#L122) |
| `card_item` | `card.summary.identity_profile.clone` | [171](../../src/service.rs#L171) | receiver-type-required |
| `card_item` | `card.summary.preset.clone` | [172](../../src/service.rs#L172) | receiver-type-required |
| `card_updated_ms` | `Ok` | [179](../../src/service.rs#L179) | external-constructor-callback-or-unresolved |
| `card_updated_ms` | `projection         .events         .last()         .and_then(&#124;event&#124; event.string_field("ts"))         .ok_or(NativeEndpointError::InventoryTimestamp)         .and_then` | [179](../../src/service.rs#L179) | receiver-type-required |
| `card_updated_ms` | `projection         .events         .last()         .and_then(&#124;event&#124; event.string_field("ts"))         .ok_or` | [179](../../src/service.rs#L179) | receiver-type-required |
| `card_updated_ms` | `projection         .events         .last()         .and_then` | [179](../../src/service.rs#L179) | receiver-type-required |
| `card_updated_ms` | `projection         .events         .last` | [179](../../src/service.rs#L179) | receiver-type-required |
| `card_updated_ms` | `event.string_field` | [182](../../src/service.rs#L182) | receiver-type-required |
| `card_updated_ms` | `timestamp_millis(value).map_err` | [184](../../src/service.rs#L184) | receiver-type-required |
| `card_updated_ms` | `timestamp_millis` | [184](../../src/service.rs#L184) | [endpoint::projection::timestamp_millis](../../src/projection.rs#L1163) |
| `last_record_updated_ms` | `fs::File::open(path).ok` | [196](../../src/service.rs#L196) | receiver-type-required |
| `last_record_updated_ms` | `fs::File::open` | [196](../../src/service.rs#L196) | external-constructor-callback-or-unresolved |
| `last_record_updated_ms` | `file.metadata().ok()?.len` | [197](../../src/service.rs#L197) | receiver-type-required |
| `last_record_updated_ms` | `file.metadata().ok` | [197](../../src/service.rs#L197) | receiver-type-required |
| `last_record_updated_ms` | `file.metadata` | [197](../../src/service.rs#L197) | receiver-type-required |
| `last_record_updated_ms` | `length.saturating_sub` | [198](../../src/service.rs#L198) | receiver-type-required |
| `last_record_updated_ms` | `file.seek(SeekFrom::Start(start)).ok` | [199](../../src/service.rs#L199) | receiver-type-required |
| `last_record_updated_ms` | `file.seek` | [199](../../src/service.rs#L199) | receiver-type-required |
| `last_record_updated_ms` | `SeekFrom::Start` | [199](../../src/service.rs#L199) | external-constructor-callback-or-unresolved |
| `last_record_updated_ms` | `Vec::new` | [200](../../src/service.rs#L200) | external-constructor-callback-or-unresolved |
| `last_record_updated_ms` | `file.take(WINDOW).read_to_end(&mut bytes).ok` | [201](../../src/service.rs#L201) | receiver-type-required |
| `last_record_updated_ms` | `file.take(WINDOW).read_to_end` | [201](../../src/service.rs#L201) | receiver-type-required |
| `last_record_updated_ms` | `file.take` | [201](../../src/service.rs#L201) | receiver-type-required |
| `last_record_updated_ms` | `bytes.iter().rposition` | [203](../../src/service.rs#L203) | receiver-type-required |
| `last_record_updated_ms` | `bytes.iter` | [203](../../src/service.rs#L203) | receiver-type-required |
| `last_record_updated_ms` | `bytes[..end]         .iter()         .rposition(&#124;byte&#124; *byte == b'\n')         .map(&#124;index&#124; index + 1)         .or` | [204](../../src/service.rs#L204) | receiver-type-required |
| `last_record_updated_ms` | `bytes[..end]         .iter()         .rposition(&#124;byte&#124; *byte == b'\n')         .map` | [204](../../src/service.rs#L204) | receiver-type-required |
| `last_record_updated_ms` | `bytes[..end]         .iter()         .rposition` | [204](../../src/service.rs#L204) | receiver-type-required |
| `last_record_updated_ms` | `bytes[..end]         .iter` | [204](../../src/service.rs#L204) | receiver-type-required |
| `last_record_updated_ms` | `(start == 0).then_some` | [208](../../src/service.rs#L208) | receiver-type-required |
| `last_record_updated_ms` | `serde_json::from_slice(&bytes[line_start..end]).ok` | [209](../../src/service.rs#L209) | receiver-type-required |
| `last_record_updated_ms` | `serde_json::from_slice` | [209](../../src/service.rs#L209) | external-constructor-callback-or-unresolved |
| `last_record_updated_ms` | `timestamp_millis(record.get("ts")?.as_str()?).ok` | [210](../../src/service.rs#L210) | receiver-type-required |
| `last_record_updated_ms` | `timestamp_millis` | [210](../../src/service.rs#L210) | [endpoint::projection::timestamp_millis](../../src/projection.rs#L1163) |
| `last_record_updated_ms` | `record.get("ts")?.as_str` | [210](../../src/service.rs#L210) | receiver-type-required |
| `last_record_updated_ms` | `record.get` | [210](../../src/service.rs#L210) | receiver-type-required |
| `last_record_updated_ms` | `Some` | [211](../../src/service.rs#L211) | external-constructor-callback-or-unresolved |
| `card_summary` | `projection.events.first().ok_or_else` | [219](../../src/service.rs#L219) | receiver-type-required |
| `card_summary` | `projection.events.first` | [219](../../src/service.rs#L219) | receiver-type-required |
| `card_summary` | `NativeEndpointError::Store` | [220](../../src/service.rs#L220) | external-constructor-callback-or-unresolved |
| `card_summary` | `store::StoreError::Corruption` | [220](../../src/service.rs#L220) | external-constructor-callback-or-unresolved |
| `card_summary` | `"ledger has no genesis".to_owned` | [221](../../src/service.rs#L221) | receiver-type-required |
| `card_summary` | `projection         .events         .iter()         .rev()         .find_map(&#124;event&#124; event.string_field("title"))         .map` | [224](../../src/service.rs#L224) | receiver-type-required |
| `card_summary` | `projection         .events         .iter()         .rev()         .find_map` | [224](../../src/service.rs#L224) | receiver-type-required |
| `card_summary` | `projection         .events         .iter()         .rev` | [224](../../src/service.rs#L224) | receiver-type-required |
| `card_summary` | `projection         .events         .iter` | [224](../../src/service.rs#L224) | receiver-type-required |
| `card_summary` | `event.string_field` | [228](../../src/service.rs#L228), [238](../../src/service.rs#L238) | receiver-type-required |
| `card_summary` | `card_updated_ms` | [230](../../src/service.rs#L230) | [endpoint::service::card_updated_ms](../../src/service.rs#L178) |
| `card_summary` | `genesis_preset_summary` | [231](../../src/service.rs#L231) | [endpoint::service::genesis_preset_summary](../../src/service.rs#L116) |
| `card_summary` | `genesis.string_field` | [232](../../src/service.rs#L232), [235](../../src/service.rs#L235), [254](../../src/service.rs#L254) | receiver-type-required |
| `card_summary` | `preset.is_some` | [233](../../src/service.rs#L233) | receiver-type-required |
| `card_summary` | `Some` | [234](../../src/service.rs#L234), [238](../../src/service.rs#L238) | external-constructor-callback-or-unresolved |
| `card_summary` | `"coding".to_owned` | [234](../../src/service.rs#L234) | receiver-type-required |
| `card_summary` | `genesis.string_field("identity_profile").map` | [235](../../src/service.rs#L235) | receiver-type-required |
| `card_summary` | `projection.events.iter().find_map` | [236](../../src/service.rs#L236) | receiver-type-required |
| `card_summary` | `projection.events.iter` | [236](../../src/service.rs#L236) | receiver-type-required |
| `card_summary` | `event.kind` | [237](../../src/service.rs#L237) | receiver-type-required |
| `card_summary` | `serde_json::to_value(event.raw())                 .ok()?                 .get("payload")?                 .get("profile")?                 .as_str()                 .map` | [242](../../src/service.rs#L242) | receiver-type-required |
| `card_summary` | `serde_json::to_value(event.raw())                 .ok()?                 .get("payload")?                 .get("profile")?                 .as_str` | [242](../../src/service.rs#L242) | receiver-type-required |
| `card_summary` | `serde_json::to_value(event.raw())                 .ok()?                 .get("payload")?                 .get` | [242](../../src/service.rs#L242) | receiver-type-required |
| `card_summary` | `serde_json::to_value(event.raw())                 .ok()?                 .get` | [242](../../src/service.rs#L242) | receiver-type-required |
| `card_summary` | `serde_json::to_value(event.raw())                 .ok` | [242](../../src/service.rs#L242) | receiver-type-required |
| `card_summary` | `serde_json::to_value` | [242](../../src/service.rs#L242) | external-constructor-callback-or-unresolved |
| `card_summary` | `event.raw` | [242](../../src/service.rs#L242) | receiver-type-required |
| `card_summary` | `schema::effective_session_genesis(&projection.events)?.expect` | [251](../../src/service.rs#L251) | receiver-type-required |
| `card_summary` | `schema::effective_session_genesis` | [251](../../src/service.rs#L251) | [schema::effective_session_genesis](../../../schema/src/lib.rs#L57) |
| `card_summary` | `Ok` | [252](../../src/service.rs#L252) | external-constructor-callback-or-unresolved |
| `card_summary` | `scope.get("cwd").and_then(Value::as_str).map` | [253](../../src/service.rs#L253) | receiver-type-required |
| `card_summary` | `scope.get("cwd").and_then` | [253](../../src/service.rs#L253) | receiver-type-required |
| `card_summary` | `scope.get` | [253](../../src/service.rs#L253) | receiver-type-required |
| `card_summary` | `genesis.string_field("ts").unwrap_or_default().to_owned` | [254](../../src/service.rs#L254) | receiver-type-required |
| `card_summary` | `genesis.string_field("ts").unwrap_or_default` | [254](../../src/service.rs#L254) | receiver-type-required |
| `card_summary` | `genesis.is_ephemeral_genesis` | [259](../../src/service.rs#L259) | receiver-type-required |
| `card_summary` | `projection.lifecycle.latest_turn.is_none` | [260](../../src/service.rs#L260) | receiver-type-required |
| `touch_get` | `self.entries.get_mut` | [291](../../src/service.rs#L291) | receiver-type-required |
| `touch_get` | `self.next_tick.saturating_add` | [293](../../src/service.rs#L293) | receiver-type-required |
| `touch_get` | `Some` | [295](../../src/service.rs#L295) | external-constructor-callback-or-unresolved |
| `touch_get` | `entry.records.clone` | [295](../../src/service.rs#L295) | receiver-type-required |
| `insert` | `self.entries.contains_key` | [302](../../src/service.rs#L302) | receiver-type-required |
| `insert` | `self.entries.len` | [303](../../src/service.rs#L303) | receiver-type-required |
| `insert` | `self                 .entries                 .iter()                 .min_by_key(&#124;(_, candidate)&#124; candidate.last_used)                 .map` | [304](../../src/service.rs#L304) | receiver-type-required |
| `insert` | `self                 .entries                 .iter()                 .min_by_key` | [304](../../src/service.rs#L304) | receiver-type-required |
| `insert` | `self                 .entries                 .iter` | [304](../../src/service.rs#L304) | receiver-type-required |
| `insert` | `key.clone` | [308](../../src/service.rs#L308) | receiver-type-required |
| `insert` | `self.entries.remove` | [310](../../src/service.rs#L310) | receiver-type-required |
| `insert` | `self.next_tick.saturating_add` | [312](../../src/service.rs#L312) | receiver-type-required |
| `insert` | `self.entries.insert` | [314](../../src/service.rs#L314) | receiver-type-required |
| `session_lock` | `self.in_flight.retain` | [318](../../src/service.rs#L318) | receiver-type-required |
| `session_lock` | `weak.strong_count` | [318](../../src/service.rs#L318) | receiver-type-required |
| `session_lock` | `self.in_flight.get(session_id).and_then` | [319](../../src/service.rs#L319) | receiver-type-required |
| `session_lock` | `self.in_flight.get` | [319](../../src/service.rs#L319) | receiver-type-required |
| `session_lock` | `Arc::new` | [322](../../src/service.rs#L322) | external-constructor-callback-or-unresolved |
| `session_lock` | `Mutex::new` | [322](../../src/service.rs#L322) | external-constructor-callback-or-unresolved |
| `session_lock` | `self.in_flight             .insert` | [323](../../src/service.rs#L323) | receiver-type-required |
| `session_lock` | `session_id.to_owned` | [324](../../src/service.rs#L324) | receiver-type-required |
| `session_lock` | `Arc::downgrade` | [324](../../src/service.rs#L324) | external-constructor-callback-or-unresolved |
| `open` | `Ok` | [336](../../src/service.rs#L336) | external-constructor-callback-or-unresolved |
| `open` | `ThreadStore::open` | [337](../../src/service.rs#L337) | [store::folder::ThreadStore::open](../../../store/src/folder.rs#L48) |
| `open` | `Mutex::new` | [338](../../src/service.rs#L338) | external-constructor-callback-or-unresolved |
| `open` | `SessionProjectionCache::default` | [338](../../src/service.rs#L338) | external-constructor-callback-or-unresolved |
| `open_with_sync` | `Ok` | [346](../../src/service.rs#L346) | external-constructor-callback-or-unresolved |
| `open_with_sync` | `ThreadStore::open_with_sync` | [347](../../src/service.rs#L347) | [store::folder::ThreadStore::open_with_sync](../../../store/src/folder.rs#L52) |
| `open_with_sync` | `Mutex::new` | [348](../../src/service.rs#L348) | external-constructor-callback-or-unresolved |
| `open_with_sync` | `SessionProjectionCache::default` | [348](../../src/service.rs#L348) | external-constructor-callback-or-unresolved |
| `capabilities` | `[             "session.models",             "session.create",             "session.prompt",             "session.updateQueue",             "session.cancel",             "session.rename",             "session.fork",             "session.discard",             "workspace.archiveSession",             "workspace.unarchiveSession",         ]         .into_iter()         .collect` | [354](../../src/service.rs#L354) | receiver-type-required |
| `capabilities` | `[             "session.models",             "session.create",             "session.prompt",             "session.updateQueue",             "session.cancel",             "session.rename",             "session.fork",             "session.discard",             "workspace.archiveSession",             "workspace.unarchiveSession",         ]         .into_iter` | [354](../../src/service.rs#L354) | receiver-type-required |
| `list_sessions` | `self.list_sessions_with` | [376](../../src/service.rs#L376) | [endpoint::service::NativeEndpoint::list_sessions_with](../../src/service.rs#L389) |
| `list_sessions_cached` | `self.list_sessions_with` | [386](../../src/service.rs#L386) | [endpoint::service::NativeEndpoint::list_sessions_with](../../src/service.rs#L389) |
| `list_sessions_with` | `Vec::new` | [394](../../src/service.rs#L394) | external-constructor-callback-or-unresolved |
| `list_sessions_with` | `fs::read_dir` | [396](../../src/service.rs#L396) | external-constructor-callback-or-unresolved |
| `list_sessions_with` | `self.store.root().join` | [396](../../src/service.rs#L396) | receiver-type-required |
| `list_sessions_with` | `self.store.root` | [396](../../src/service.rs#L396) | receiver-type-required |
| `list_sessions_with` | `entry.file_type()?.is_dir` | [398](../../src/service.rs#L398) | receiver-type-required |
| `list_sessions_with` | `entry.file_type` | [398](../../src/service.rs#L398) | receiver-type-required |
| `list_sessions_with` | `entry.file_name().to_string_lossy().into_owned` | [401](../../src/service.rs#L401) | receiver-type-required |
| `list_sessions_with` | `entry.file_name().to_string_lossy` | [401](../../src/service.rs#L401) | receiver-type-required |
| `list_sessions_with` | `entry.file_name` | [401](../../src/service.rs#L401) | receiver-type-required |
| `list_sessions_with` | `validate_session_id` | [402](../../src/service.rs#L402) | [endpoint::types::validate_session_id](../../src/types.rs#L130) |
| `list_sessions_with` | `running.contains` | [404](../../src/service.rs#L404) | receiver-type-required |
| `list_sessions_with` | `self.store.session_has_live_line_holder` | [405](../../src/service.rs#L405) | receiver-type-required |
| `list_sessions_with` | `card_item` | [407](../../src/service.rs#L407) | [endpoint::service::card_item](../../src/service.rs#L139) |
| `list_sessions_with` | `entry.path` | [407](../../src/service.rs#L407), [412](../../src/service.rs#L412), [428](../../src/service.rs#L428), [434](../../src/service.rs#L434) | receiver-type-required |
| `list_sessions_with` | `items.push` | [409](../../src/service.rs#L409), [427](../../src/service.rs#L427) | receiver-type-required |
| `list_sessions_with` | `fs::read` | [412](../../src/service.rs#L412) | external-constructor-callback-or-unresolved |
| `list_sessions_with` | `entry.path().join` | [412](../../src/service.rs#L412) | receiver-type-required |
| `list_sessions_with` | `scan_valid_prefix` | [413](../../src/service.rs#L413) | [store::tail::scan_valid_prefix](../../../store/src/tail.rs#L37) |
| `list_sessions_with` | `scan.projection.ok_or_else` | [414](../../src/service.rs#L414) | receiver-type-required |
| `list_sessions_with` | `NativeEndpointError::Store` | [415](../../src/service.rs#L415), [421](../../src/service.rs#L421) | external-constructor-callback-or-unresolved |
| `list_sessions_with` | `store::StoreError::Corruption` | [415](../../src/service.rs#L415), [421](../../src/service.rs#L421) | external-constructor-callback-or-unresolved |
| `list_sessions_with` | `card_summary(&projection).map_err` | [419](../../src/service.rs#L419) | receiver-type-required |
| `list_sessions_with` | `card_summary` | [419](../../src/service.rs#L419) | [endpoint::service::card_summary](../../src/service.rs#L216) |
| `list_sessions_with` | `permission_mode_of` | [428](../../src/service.rs#L428) | [endpoint::service::permission_mode_of](../../src/service.rs#L122) |
| `list_sessions_with` | `summary.cwd.unwrap_or_else` | [432](../../src/service.rs#L432) | receiver-type-required |
| `list_sessions_with` | `genesis_cwd` | [433](../../src/service.rs#L433) | [endpoint::service::genesis_cwd](../../src/service.rs#L107) |
| `list_sessions_with` | `projection.events.first().expect` | [435](../../src/service.rs#L435) | receiver-type-required |
| `list_sessions_with` | `projection.events.first` | [435](../../src/service.rs#L435) | receiver-type-required |
| `list_sessions_with` | `items.sort_by` | [449](../../src/service.rs#L449) | receiver-type-required |
| `list_sessions_with` | `left.session_id.as_bytes().cmp` | [449](../../src/service.rs#L449) | receiver-type-required |
| `list_sessions_with` | `left.session_id.as_bytes` | [449](../../src/service.rs#L449) | receiver-type-required |
| `list_sessions_with` | `right.session_id.as_bytes` | [449](../../src/service.rs#L449) | receiver-type-required |
| `list_sessions_with` | `Ok` | [450](../../src/service.rs#L450) | external-constructor-callback-or-unresolved |
| `models` | `snapshot             .session_settings             .as_ref()             .map(&#124;settings&#124; &settings.provider)             .or` | [457](../../src/service.rs#L457) | receiver-type-required |
| `models` | `snapshot             .session_settings             .as_ref()             .map` | [457](../../src/service.rs#L457), [462](../../src/service.rs#L462) | receiver-type-required |
| `models` | `snapshot             .session_settings             .as_ref` | [457](../../src/service.rs#L457), [462](../../src/service.rs#L462), [497](../../src/service.rs#L497) | receiver-type-required |
| `models` | `snapshot.settings.default_provider.as_ref` | [461](../../src/service.rs#L461) | receiver-type-required |
| `models` | `snapshot             .session_settings             .as_ref()             .map(&#124;settings&#124; &settings.model)             .or` | [462](../../src/service.rs#L462) | receiver-type-required |
| `models` | `snapshot.settings.default_model.as_ref` | [466](../../src/service.rs#L466) | receiver-type-required |
| `models` | `snapshot             .providers             .providers             .iter()             .map(&#124;provider&#124; {                 json!({                     "id": provider.id,                     "name": provider.id,                     "models": provider.models.iter().filter(&#124;model&#124; model.enabled).map(&#124;model&#124; {                         json!({"id": model.id, "name": model.id,                             "contextWindow": model.context_window_tokens})                     }).collect::<Vec<_>>()                 })             })             .collect::<Vec<_>>` | [467](../../src/service.rs#L467) | receiver-type-required |
| `models` | `snapshot             .providers             .providers             .iter()             .map` | [467](../../src/service.rs#L467) | receiver-type-required |
| `models` | `snapshot             .providers             .providers             .iter` | [467](../../src/service.rs#L467) | receiver-type-required |
| `models` | `selected_provider             .zip(selected_model)             .is_some_and` | [482](../../src/service.rs#L482) | receiver-type-required |
| `models` | `selected_provider             .zip` | [482](../../src/service.rs#L482) | receiver-type-required |
| `models` | `snapshot.providers.providers.iter().any` | [485](../../src/service.rs#L485) | receiver-type-required |
| `models` | `snapshot.providers.providers.iter` | [485](../../src/service.rs#L485) | receiver-type-required |
| `models` | `candidate                             .models                             .iter()                             .any` | [487](../../src/service.rs#L487) | receiver-type-required |
| `models` | `candidate                             .models                             .iter` | [487](../../src/service.rs#L487) | receiver-type-required |
| `models` | `snapshot             .session_settings             .as_ref()             .and_then` | [497](../../src/service.rs#L497) | receiver-type-required |
| `models` | `settings.reasoning_effort.as_ref` | [500](../../src/service.rs#L500) | receiver-type-required |
| `models` | `Value::String` | [502](../../src/service.rs#L502) | external-constructor-callback-or-unresolved |
| `models` | `effort.clone` | [502](../../src/service.rs#L502) | receiver-type-required |
| `models` | `Ok` | [510](../../src/service.rs#L510) | external-constructor-callback-or-unresolved |
| `models` | `IJsonValue::parse` | [510](../../src/service.rs#L510) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `models` | `serde_json::to_vec` | [510](../../src/service.rs#L510) | external-constructor-callback-or-unresolved |
| `session_config_snapshot` | `validate_session_id` | [521](../../src/service.rs#L521) | [endpoint::types::validate_session_id](../../src/types.rs#L130) |
| `session_config_snapshot` | `profile::SessionScope::for_session_folder` | [522](../../src/service.rs#L522) | [profile::scope::SessionScope::for_session_folder](../../../profile/src/scope.rs#L22) |
| `session_config_snapshot` | `self.active_folder` | [522](../../src/service.rs#L522) | [endpoint::service::NativeEndpoint::active_folder](../../src/service.rs#L1211) |
| `session_config_snapshot` | `profile::ConfigRepository::open` | [523](../../src/service.rs#L523) | [profile::config::ConfigRepository::open](../../../profile/src/config.rs#L568) |
| `session_config_snapshot` | `self.store.root` | [523](../../src/service.rs#L523) | receiver-type-required |
| `session_config_snapshot` | `Ok` | [524](../../src/service.rs#L524) | external-constructor-callback-or-unresolved |
| `session_config_snapshot` | `scope.config` | [524](../../src/service.rs#L524) | receiver-type-required |
| `submission_snapshot` | `self.session_config_snapshot` | [530](../../src/service.rs#L530) | [endpoint::service::NativeEndpoint::session_config_snapshot](../../src/service.rs#L517) |
| `submission_snapshot` | `store::AssetStore::new` | [531](../../src/service.rs#L531) | [store::asset::AssetStore::new](../../../store/src/asset.rs#L27) |
| `submission_snapshot` | `self.active_folder(session_id)?.join` | [531](../../src/service.rs#L531) | receiver-type-required |
| `submission_snapshot` | `self.active_folder` | [531](../../src/service.rs#L531) | [endpoint::service::NativeEndpoint::active_folder](../../src/service.rs#L1211) |
| `submission_snapshot` | `config.publish` | [532](../../src/service.rs#L532) | receiver-type-required |
| `submission_snapshot` | `Self::submission_metadata` | [533](../../src/service.rs#L533) | [endpoint::service::NativeEndpoint::submission_metadata](../../src/service.rs#L536) |
| `submission_metadata` | `config             .session_settings             .as_ref()             .map(&#124;s&#124; s.provider.as_str())             .or` | [540](../../src/service.rs#L540) | receiver-type-required |
| `submission_metadata` | `config             .session_settings             .as_ref()             .map` | [540](../../src/service.rs#L540), [545](../../src/service.rs#L545) | receiver-type-required |
| `submission_metadata` | `config             .session_settings             .as_ref` | [540](../../src/service.rs#L540), [545](../../src/service.rs#L545) | receiver-type-required |
| `submission_metadata` | `s.provider.as_str` | [543](../../src/service.rs#L543) | receiver-type-required |
| `submission_metadata` | `config.settings.default_provider.as_deref` | [544](../../src/service.rs#L544) | receiver-type-required |
| `submission_metadata` | `config             .session_settings             .as_ref()             .map(&#124;s&#124; s.model.as_str())             .or` | [545](../../src/service.rs#L545) | receiver-type-required |
| `submission_metadata` | `s.model.as_str` | [548](../../src/service.rs#L548) | receiver-type-required |
| `submission_metadata` | `config.settings.default_model.as_deref` | [549](../../src/service.rs#L549) | receiver-type-required |
| `submission_metadata` | `Ok` | [550](../../src/service.rs#L550) | external-constructor-callback-or-unresolved |
| `submission_metadata` | `IJsonValue::parse` | [550](../../src/service.rs#L550) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `submission_metadata` | `serde_json::to_vec` | [550](../../src/service.rs#L550) | external-constructor-callback-or-unresolved |
| `hydrate_historical_submissions` | `entries.iter().any` | [567](../../src/service.rs#L567) | receiver-type-required |
| `hydrate_historical_submissions` | `entries.iter` | [567](../../src/service.rs#L567) | receiver-type-required |
| `hydrate_historical_submissions` | `serde_json::to_value(&entry.event.data)                     .is_ok_and` | [569](../../src/service.rs#L569) | receiver-type-required |
| `hydrate_historical_submissions` | `serde_json::to_value` | [569](../../src/service.rs#L569), [591](../../src/service.rs#L591), [642](../../src/service.rs#L642), [655](../../src/service.rs#L655) | external-constructor-callback-or-unresolved |
| `hydrate_historical_submissions` | `data.get("submission").is_none` | [570](../../src/service.rs#L570) | receiver-type-required |
| `hydrate_historical_submissions` | `data.get` | [570](../../src/service.rs#L570), [645](../../src/service.rs#L645) | receiver-type-required |
| `hydrate_historical_submissions` | `self.active_folder` | [575](../../src/service.rs#L575) | [endpoint::service::NativeEndpoint::active_folder](../../src/service.rs#L1211) |
| `hydrate_historical_submissions` | `fs::read` | [578](../../src/service.rs#L578) | external-constructor-callback-or-unresolved |
| `hydrate_historical_submissions` | `folder.join` | [578](../../src/service.rs#L578), [584](../../src/service.rs#L584) | receiver-type-required |
| `hydrate_historical_submissions` | `scan_valid_prefix` | [581](../../src/service.rs#L581) | [store::tail::scan_valid_prefix](../../../store/src/tail.rs#L37) |
| `hydrate_historical_submissions` | `store::AssetStore::new` | [584](../../src/service.rs#L584) | [store::asset::AssetStore::new](../../../store/src/asset.rs#L27) |
| `hydrate_historical_submissions` | `std::collections::BTreeMap::new` | [588](../../src/service.rs#L588), [589](../../src/service.rs#L589) | external-constructor-callback-or-unresolved |
| `hydrate_historical_submissions` | `event.raw` | [591](../../src/service.rs#L591) | receiver-type-required |
| `hydrate_historical_submissions` | `event.kind` | [594](../../src/service.rs#L594) | receiver-type-required |
| `hydrate_historical_submissions` | `value                         .get("config")                         .and_then(&#124;c&#124; c.get("digest"))                         .and_then(Value::as_str)                         .map` | [596](../../src/service.rs#L596) | receiver-type-required |
| `hydrate_historical_submissions` | `value                         .get("config")                         .and_then(&#124;c&#124; c.get("digest"))                         .and_then` | [596](../../src/service.rs#L596) | receiver-type-required |
| `hydrate_historical_submissions` | `value                         .get("config")                         .and_then` | [596](../../src/service.rs#L596) | receiver-type-required |
| `hydrate_historical_submissions` | `value                         .get` | [596](../../src/service.rs#L596), [603](../../src/service.rs#L603), [612](../../src/service.rs#L612) | receiver-type-required |
| `hydrate_historical_submissions` | `c.get` | [598](../../src/service.rs#L598) | receiver-type-required |
| `hydrate_historical_submissions` | `value                         .get("config_digest")                         .and_then(Value::as_str)                         .map` | [603](../../src/service.rs#L603) | receiver-type-required |
| `hydrate_historical_submissions` | `value                         .get("config_digest")                         .and_then` | [603](../../src/service.rs#L603) | receiver-type-required |
| `hydrate_historical_submissions` | `inputs.insert` | [609](../../src/service.rs#L609) | receiver-type-required |
| `hydrate_historical_submissions` | `event.seq` | [609](../../src/service.rs#L609) | receiver-type-required |
| `hydrate_historical_submissions` | `value                         .get("trigger")                         .and_then(&#124;t&#124; t.get("inputs"))                         .and_then` | [612](../../src/service.rs#L612) | receiver-type-required |
| `hydrate_historical_submissions` | `value                         .get("trigger")                         .and_then` | [612](../../src/service.rs#L612) | receiver-type-required |
| `hydrate_historical_submissions` | `t.get` | [614](../../src/service.rs#L614) | receiver-type-required |
| `hydrate_historical_submissions` | `digest.as_deref().and_then` | [619](../../src/service.rs#L619) | receiver-type-required |
| `hydrate_historical_submissions` | `digest.as_deref` | [619](../../src/service.rs#L619) | receiver-type-required |
| `hydrate_historical_submissions` | `assets.read_verified(&format!("sha256-{digest}")).ok` | [620](../../src/service.rs#L620) | receiver-type-required |
| `hydrate_historical_submissions` | `assets.read_verified` | [620](../../src/service.rs#L620) | receiver-type-required |
| `hydrate_historical_submissions` | `profile::ConfigSnapshot::decode(&bytes).ok` | [621](../../src/service.rs#L621) | receiver-type-required |
| `hydrate_historical_submissions` | `profile::ConfigSnapshot::decode` | [621](../../src/service.rs#L621) | [profile::config::ConfigSnapshot::decode](../../../profile/src/config.rs#L219) |
| `hydrate_historical_submissions` | `Self::submission_metadata(&config, digest).ok` | [622](../../src/service.rs#L622) | receiver-type-required |
| `hydrate_historical_submissions` | `Self::submission_metadata` | [622](../../src/service.rs#L622) | [endpoint::service::NativeEndpoint::submission_metadata](../../src/service.rs#L536) |
| `hydrate_historical_submissions` | `seqs.iter().filter_map` | [624](../../src/service.rs#L624) | receiver-type-required |
| `hydrate_historical_submissions` | `seqs.iter` | [624](../../src/service.rs#L624) | receiver-type-required |
| `hydrate_historical_submissions` | `inputs                             .get(&seq)                             .and_then(&#124;input&#124; input.get("submission"))                             .and_then(&#124;s&#124; IJsonValue::parse(&serde_json::to_vec(s).ok()?).ok())                             .or_else` | [625](../../src/service.rs#L625) | receiver-type-required |
| `hydrate_historical_submissions` | `inputs                             .get(&seq)                             .and_then(&#124;input&#124; input.get("submission"))                             .and_then` | [625](../../src/service.rs#L625) | receiver-type-required |
| `hydrate_historical_submissions` | `inputs                             .get(&seq)                             .and_then` | [625](../../src/service.rs#L625) | receiver-type-required |
| `hydrate_historical_submissions` | `inputs                             .get` | [625](../../src/service.rs#L625) | receiver-type-required |
| `hydrate_historical_submissions` | `input.get` | [627](../../src/service.rs#L627) | receiver-type-required |
| `hydrate_historical_submissions` | `IJsonValue::parse(&serde_json::to_vec(s).ok()?).ok` | [628](../../src/service.rs#L628) | receiver-type-required |
| `hydrate_historical_submissions` | `IJsonValue::parse` | [628](../../src/service.rs#L628), [660](../../src/service.rs#L660) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `hydrate_historical_submissions` | `serde_json::to_vec(s).ok` | [628](../../src/service.rs#L628) | receiver-type-required |
| `hydrate_historical_submissions` | `serde_json::to_vec` | [628](../../src/service.rs#L628), [659](../../src/service.rs#L659) | external-constructor-callback-or-unresolved |
| `hydrate_historical_submissions` | `historical.clone` | [629](../../src/service.rs#L629) | receiver-type-required |
| `hydrate_historical_submissions` | `submissions.insert` | [631](../../src/service.rs#L631) | receiver-type-required |
| `hydrate_historical_submissions` | `data.get("submission").is_some` | [645](../../src/service.rs#L645) | receiver-type-required |
| `hydrate_historical_submissions` | `data                 .get("id")                 .and_then(Value::as_str)                 .and_then` | [648](../../src/service.rs#L648) | receiver-type-required |
| `hydrate_historical_submissions` | `data                 .get("id")                 .and_then` | [648](../../src/service.rs#L648) | receiver-type-required |
| `hydrate_historical_submissions` | `data                 .get` | [648](../../src/service.rs#L648) | receiver-type-required |
| `hydrate_historical_submissions` | `submissions.get` | [651](../../src/service.rs#L651) | receiver-type-required |
| `create_session` | `validate_session_id` | [676](../../src/service.rs#L676) | [endpoint::types::validate_session_id](../../src/types.rs#L130) |
| `create_session` | `Err` | [678](../../src/service.rs#L678) | external-constructor-callback-or-unresolved |
| `create_session` | `profile::ConfigRepository::open(self.store.root())?.normalize_execution` | [681](../../src/service.rs#L681) | receiver-type-required |
| `create_session` | `profile::ConfigRepository::open` | [681](../../src/service.rs#L681) | [profile::config::ConfigRepository::open](../../../profile/src/config.rs#L568) |
| `create_session` | `self.store.root` | [681](../../src/service.rs#L681) | receiver-type-required |
| `create_session` | `event` | [682](../../src/service.rs#L682) | [endpoint::service::event](../../src/service.rs#L1342) |
| `create_session` | `self             .store             .create_thread(session_id, genesis)             .map_err` | [685](../../src/service.rs#L685) | receiver-type-required |
| `create_session` | `self             .store             .create_thread` | [685](../../src/service.rs#L685) | receiver-type-required |
| `create_session` | `self.invalidate_session_cache` | [691](../../src/service.rs#L691) | [endpoint::service::NativeEndpoint::invalidate_session_cache](../../src/service.rs#L1059) |
| `create_session` | `Ok` | [693](../../src/service.rs#L693) | external-constructor-callback-or-unresolved |
| `prompt` | `self.prompt_with_operation` | [704](../../src/service.rs#L704) | [endpoint::service::NativeEndpoint::prompt_with_operation](../../src/service.rs#L725) |
| `prompt_for_endpoint` | `self.prompt_with_operation` | [715](../../src/service.rs#L715) | [endpoint::service::NativeEndpoint::prompt_with_operation](../../src/service.rs#L725) |
| `prompt_with_operation` | `self.validate_origin` | [734](../../src/service.rs#L734) | [endpoint::service::NativeEndpoint::validate_origin](../../src/service.rs#L1198) |
| `prompt_with_operation` | `self             .store             .append_keyed_with_projection_if(session_id, origin, &#124;seq, projection&#124; {                 if steer && !projection.lifecycle.steer_window_open() {                     return Ok(None);                 }                 let submission = self.submission_snapshot(session_id).map_err(store_error)?;                 let mut value = json!({                     "v": 1, "seq": seq, "ts": timestamp, "kind": "input",                     "content": content, "origin_key": origin.key, "origin_tuple": origin,                     "submission": submission,                 });                 if steer {                     value["steer"] = Value::Bool(true);                 }                 event(value).map(Some).map_err(store_error)             })             .map_err` | [735](../../src/service.rs#L735) | receiver-type-required |
| `prompt_with_operation` | `self             .store             .append_keyed_with_projection_if` | [735](../../src/service.rs#L735) | receiver-type-required |
| `prompt_with_operation` | `projection.lifecycle.steer_window_open` | [738](../../src/service.rs#L738) | receiver-type-required |
| `prompt_with_operation` | `Ok` | [739](../../src/service.rs#L739), [754](../../src/service.rs#L754) | external-constructor-callback-or-unresolved |
| `prompt_with_operation` | `self.submission_snapshot(session_id).map_err` | [741](../../src/service.rs#L741) | receiver-type-required |
| `prompt_with_operation` | `self.submission_snapshot` | [741](../../src/service.rs#L741) | [endpoint::service::NativeEndpoint::submission_snapshot](../../src/service.rs#L529) |
| `prompt_with_operation` | `Value::Bool` | [748](../../src/service.rs#L748) | external-constructor-callback-or-unresolved |
| `prompt_with_operation` | `event(value).map(Some).map_err` | [750](../../src/service.rs#L750) | receiver-type-required |
| `prompt_with_operation` | `event(value).map` | [750](../../src/service.rs#L750) | receiver-type-required |
| `prompt_with_operation` | `event` | [750](../../src/service.rs#L750) | [endpoint::service::event](../../src/service.rs#L1342) |
| `prompt_with_operation` | `appended.into` | [754](../../src/service.rs#L754) | receiver-type-required |
| `prompt_with_operation` | `Err` | [755](../../src/service.rs#L755) | external-constructor-callback-or-unresolved |
| `update_queue` | `self.keyed` | [766](../../src/service.rs#L766) | [endpoint::service::NativeEndpoint::keyed](../../src/service.rs#L1180) |
| `update_queue` | `event` | [767](../../src/service.rs#L767) | [endpoint::service::event](../../src/service.rs#L1342) |
| `rename_session` | `self.rename_session_with_operation` | [781](../../src/service.rs#L781) | [endpoint::service::NativeEndpoint::rename_session_with_operation](../../src/service.rs#L794) |
| `rename_session_for_endpoint` | `self.rename_session_with_operation` | [791](../../src/service.rs#L791) | [endpoint::service::NativeEndpoint::rename_session_with_operation](../../src/service.rs#L794) |
| `rename_session_with_operation` | `self.keyed` | [802](../../src/service.rs#L802) | [endpoint::service::NativeEndpoint::keyed](../../src/service.rs#L1180) |
| `rename_session_with_operation` | `event` | [803](../../src/service.rs#L803) | [endpoint::service::event](../../src/service.rs#L1342) |
| `seed_automatic_title_if_missing` | `self.validate_origin` | [820](../../src/service.rs#L820) | [endpoint::service::NativeEndpoint::validate_origin](../../src/service.rs#L1198) |
| `seed_automatic_title_if_missing` | `self             .store             .append_keyed_with_projection_if(session_id, origin, &#124;seq, projection&#124; {                 if projection.events.iter().any(&#124;item&#124; {                     *item.kind() == EventKind::Meta && item.string_field("title").is_some()                 }) {                     return Ok(None);                 }                 event(json!({                     "v": 1, "seq": seq, "ts": timestamp, "kind": "meta", "title": title,                     "origin_key": origin.key, "origin_tuple": origin,                 }))                 .map(Some)                 .map_err(store_error)             })             .map_err` | [821](../../src/service.rs#L821) | receiver-type-required |
| `seed_automatic_title_if_missing` | `self             .store             .append_keyed_with_projection_if` | [821](../../src/service.rs#L821) | receiver-type-required |
| `seed_automatic_title_if_missing` | `projection.events.iter().any` | [824](../../src/service.rs#L824) | receiver-type-required |
| `seed_automatic_title_if_missing` | `projection.events.iter` | [824](../../src/service.rs#L824) | receiver-type-required |
| `seed_automatic_title_if_missing` | `item.kind` | [825](../../src/service.rs#L825) | receiver-type-required |
| `seed_automatic_title_if_missing` | `item.string_field("title").is_some` | [825](../../src/service.rs#L825) | receiver-type-required |
| `seed_automatic_title_if_missing` | `item.string_field` | [825](../../src/service.rs#L825) | receiver-type-required |
| `seed_automatic_title_if_missing` | `Ok` | [827](../../src/service.rs#L827), [837](../../src/service.rs#L837) | external-constructor-callback-or-unresolved |
| `seed_automatic_title_if_missing` | `event(json!({                     "v": 1, "seq": seq, "ts": timestamp, "kind": "meta", "title": title,                     "origin_key": origin.key, "origin_tuple": origin,                 }))                 .map(Some)                 .map_err` | [829](../../src/service.rs#L829) | receiver-type-required |
| `seed_automatic_title_if_missing` | `event(json!({                     "v": 1, "seq": seq, "ts": timestamp, "kind": "meta", "title": title,                     "origin_key": origin.key, "origin_tuple": origin,                 }))                 .map` | [829](../../src/service.rs#L829) | receiver-type-required |
| `seed_automatic_title_if_missing` | `event` | [829](../../src/service.rs#L829) | [endpoint::service::event](../../src/service.rs#L1342) |
| `seed_automatic_title_if_missing` | `Some` | [838](../../src/service.rs#L838) | external-constructor-callback-or-unresolved |
| `seed_automatic_title_if_missing` | `outcome.into` | [838](../../src/service.rs#L838) | receiver-type-required |
| `record_session_notice` | `self.validate_origin` | [853](../../src/service.rs#L853) | [endpoint::service::NativeEndpoint::validate_origin](../../src/service.rs#L1198) |
| `record_session_notice` | `self.store                 .append_keyed_with_projection_if(session_id, origin, &#124;seq, projection&#124; {                     // A notice that repeats the newest one, with no input in between,                     // says nothing new (the same degraded launch on every worker                     // restart); fold it. An input after it is a fresh attempt the                     // user made, and its outcome must be shown again.                     let latest_notice = projection.events.iter().rposition(&#124;item&#124; {                         *item.kind() == EventKind::Meta && item.has_field("notice")                     });                     if let Some(index) = latest_notice {                         let repeats = serde_json::to_value(projection.events[index].raw())                             .ok()                             .and_then(&#124;value&#124; value.get("notice").cloned())                             .is_some_and(&#124;previous&#124; previous == payload);                         let input_since = projection.events[index + 1..]                             .iter()                             .any(&#124;item&#124; *item.kind() == EventKind::Input);                         if repeats && !input_since {                             return Ok(None);                         }                     }                     event(json!({                         "v": 1, "seq": seq, "ts": timestamp, "kind": "meta",                         "notice": payload,                         "origin_key": origin.key, "origin_tuple": origin,                     }))                     .map(Some)                     .map_err(store_error)                 })                 .map_err` | [861](../../src/service.rs#L861) | receiver-type-required |
| `record_session_notice` | `self.store                 .append_keyed_with_projection_if` | [861](../../src/service.rs#L861) | receiver-type-required |
| `record_session_notice` | `projection.events.iter().rposition` | [867](../../src/service.rs#L867) | receiver-type-required |
| `record_session_notice` | `projection.events.iter` | [867](../../src/service.rs#L867) | receiver-type-required |
| `record_session_notice` | `item.kind` | [868](../../src/service.rs#L868), [877](../../src/service.rs#L877) | receiver-type-required |
| `record_session_notice` | `item.has_field` | [868](../../src/service.rs#L868) | receiver-type-required |
| `record_session_notice` | `serde_json::to_value(projection.events[index].raw())                             .ok()                             .and_then(&#124;value&#124; value.get("notice").cloned())                             .is_some_and` | [871](../../src/service.rs#L871) | receiver-type-required |
| `record_session_notice` | `serde_json::to_value(projection.events[index].raw())                             .ok()                             .and_then` | [871](../../src/service.rs#L871) | receiver-type-required |
| `record_session_notice` | `serde_json::to_value(projection.events[index].raw())                             .ok` | [871](../../src/service.rs#L871) | receiver-type-required |
| `record_session_notice` | `serde_json::to_value` | [871](../../src/service.rs#L871) | external-constructor-callback-or-unresolved |
| `record_session_notice` | `projection.events[index].raw` | [871](../../src/service.rs#L871) | receiver-type-required |
| `record_session_notice` | `value.get("notice").cloned` | [873](../../src/service.rs#L873) | receiver-type-required |
| `record_session_notice` | `value.get` | [873](../../src/service.rs#L873) | receiver-type-required |
| `record_session_notice` | `projection.events[index + 1..]                             .iter()                             .any` | [875](../../src/service.rs#L875) | receiver-type-required |
| `record_session_notice` | `projection.events[index + 1..]                             .iter` | [875](../../src/service.rs#L875) | receiver-type-required |
| `record_session_notice` | `Ok` | [879](../../src/service.rs#L879), [891](../../src/service.rs#L891) | external-constructor-callback-or-unresolved |
| `record_session_notice` | `event(json!({                         "v": 1, "seq": seq, "ts": timestamp, "kind": "meta",                         "notice": payload,                         "origin_key": origin.key, "origin_tuple": origin,                     }))                     .map(Some)                     .map_err` | [882](../../src/service.rs#L882) | receiver-type-required |
| `record_session_notice` | `event(json!({                         "v": 1, "seq": seq, "ts": timestamp, "kind": "meta",                         "notice": payload,                         "origin_key": origin.key, "origin_tuple": origin,                     }))                     .map` | [882](../../src/service.rs#L882) | receiver-type-required |
| `record_session_notice` | `event` | [882](../../src/service.rs#L882) | [endpoint::service::event](../../src/service.rs#L1342) |
| `record_session_notice` | `Some` | [892](../../src/service.rs#L892) | external-constructor-callback-or-unresolved |
| `record_session_notice` | `outcome.into` | [892](../../src/service.rs#L892) | receiver-type-required |
| `refine_automatic_title` | `self.validate_origin` | [907](../../src/service.rs#L907) | [endpoint::service::NativeEndpoint::validate_origin](../../src/service.rs#L1198) |
| `refine_automatic_title` | `self             .store             .append_keyed_with_projection_if(session_id, origin, &#124;seq, projection&#124; {                 let latest_title = projection.events.iter().rev().find(&#124;item&#124; {                     *item.kind() == EventKind::Meta && item.string_field("title").is_some()                 });                 let remains_automatic_seed = latest_title                     .map(Event::origin_tuple)                     .transpose()                     .map_err(store::StoreError::from)?                     .flatten()                     .is_some_and(&#124;tuple&#124; tuple.op == AUTOMATIC_TITLE_SEED_OPERATION);                 if !remains_automatic_seed {                     return Ok(None);                 }                 event(json!({                     "v": 1, "seq": seq, "ts": timestamp, "kind": "meta", "title": title,                     "origin_key": origin.key, "origin_tuple": origin,                 }))                 .map(Some)                 .map_err(store_error)             })             .map_err` | [908](../../src/service.rs#L908) | receiver-type-required |
| `refine_automatic_title` | `self             .store             .append_keyed_with_projection_if` | [908](../../src/service.rs#L908) | receiver-type-required |
| `refine_automatic_title` | `projection.events.iter().rev().find` | [911](../../src/service.rs#L911) | receiver-type-required |
| `refine_automatic_title` | `projection.events.iter().rev` | [911](../../src/service.rs#L911) | receiver-type-required |
| `refine_automatic_title` | `projection.events.iter` | [911](../../src/service.rs#L911) | receiver-type-required |
| `refine_automatic_title` | `item.kind` | [912](../../src/service.rs#L912) | receiver-type-required |
| `refine_automatic_title` | `item.string_field("title").is_some` | [912](../../src/service.rs#L912) | receiver-type-required |
| `refine_automatic_title` | `item.string_field` | [912](../../src/service.rs#L912) | receiver-type-required |
| `refine_automatic_title` | `latest_title                     .map(Event::origin_tuple)                     .transpose()                     .map_err(store::StoreError::from)?                     .flatten()                     .is_some_and` | [914](../../src/service.rs#L914) | receiver-type-required |
| `refine_automatic_title` | `latest_title                     .map(Event::origin_tuple)                     .transpose()                     .map_err(store::StoreError::from)?                     .flatten` | [914](../../src/service.rs#L914) | receiver-type-required |
| `refine_automatic_title` | `latest_title                     .map(Event::origin_tuple)                     .transpose()                     .map_err` | [914](../../src/service.rs#L914) | receiver-type-required |
| `refine_automatic_title` | `latest_title                     .map(Event::origin_tuple)                     .transpose` | [914](../../src/service.rs#L914) | receiver-type-required |
| `refine_automatic_title` | `latest_title                     .map` | [914](../../src/service.rs#L914) | receiver-type-required |
| `refine_automatic_title` | `Ok` | [921](../../src/service.rs#L921), [931](../../src/service.rs#L931) | external-constructor-callback-or-unresolved |
| `refine_automatic_title` | `event(json!({                     "v": 1, "seq": seq, "ts": timestamp, "kind": "meta", "title": title,                     "origin_key": origin.key, "origin_tuple": origin,                 }))                 .map(Some)                 .map_err` | [923](../../src/service.rs#L923) | receiver-type-required |
| `refine_automatic_title` | `event(json!({                     "v": 1, "seq": seq, "ts": timestamp, "kind": "meta", "title": title,                     "origin_key": origin.key, "origin_tuple": origin,                 }))                 .map` | [923](../../src/service.rs#L923) | receiver-type-required |
| `refine_automatic_title` | `event` | [923](../../src/service.rs#L923) | [endpoint::service::event](../../src/service.rs#L1342) |
| `refine_automatic_title` | `Some` | [932](../../src/service.rs#L932) | external-constructor-callback-or-unresolved |
| `refine_automatic_title` | `outcome.into` | [932](../../src/service.rs#L932) | receiver-type-required |
| `author_keyed_with_ledger` | `validate_session_id` | [950](../../src/service.rs#L950) | [endpoint::types::validate_session_id](../../src/types.rs#L130) |
| `author_keyed_with_ledger` | `Err` | [952](../../src/service.rs#L952) | external-constructor-callback-or-unresolved |
| `author_keyed_with_ledger` | `self             .store             .append_keyed_with_ledger_if(session_id, origin, build)             .map_err` | [954](../../src/service.rs#L954) | receiver-type-required |
| `author_keyed_with_ledger` | `self             .store             .append_keyed_with_ledger_if` | [954](../../src/service.rs#L954) | receiver-type-required |
| `author_keyed_with_ledger` | `Ok` | [958](../../src/service.rs#L958) | external-constructor-callback-or-unresolved |
| `author_keyed_with_ledger` | `Some` | [959](../../src/service.rs#L959) | external-constructor-callback-or-unresolved |
| `author_keyed_with_ledger` | `outcome.into` | [959](../../src/service.rs#L959) | receiver-type-required |
| `cancel` | `self.cancel_with_operation` | [970](../../src/service.rs#L970) | [endpoint::service::NativeEndpoint::cancel_with_operation](../../src/service.rs#L982) |
| `cancel_for_endpoint` | `self.cancel_with_operation` | [979](../../src/service.rs#L979) | [endpoint::service::NativeEndpoint::cancel_with_operation](../../src/service.rs#L982) |
| `cancel_with_operation` | `validate_session_id` | [989](../../src/service.rs#L989) | [endpoint::types::validate_session_id](../../src/types.rs#L130) |
| `cancel_with_operation` | `self.validate_origin` | [990](../../src/service.rs#L990) | [endpoint::service::NativeEndpoint::validate_origin](../../src/service.rs#L1198) |
| `cancel_with_operation` | `self             .store             .append_keyed_with_projection(session_id, origin, &#124;seq, projection&#124; {                 let generation = projection                     .events                     .iter()                     .filter(&#124;item&#124; matches!(item.kind(), schema::EventKind::StopRequested))                     .filter_map(&#124;item&#124; item.integer_field("generation"))                     .max()                     .unwrap_or(0)                     + 1;                 event(json!({                 "v": 1, "seq": seq, "ts": timestamp, "kind": "stop_requested",                 "generation": generation, "origin_key": origin.key, "origin_tuple": origin,                 }))                 .map_err(store_error)             })             .map_err` | [991](../../src/service.rs#L991) | receiver-type-required |
| `cancel_with_operation` | `self             .store             .append_keyed_with_projection` | [991](../../src/service.rs#L991) | receiver-type-required |
| `cancel_with_operation` | `projection                     .events                     .iter()                     .filter(&#124;item&#124; matches!(item.kind(), schema::EventKind::StopRequested))                     .filter_map(&#124;item&#124; item.integer_field("generation"))                     .max()                     .unwrap_or` | [994](../../src/service.rs#L994) | receiver-type-required |
| `cancel_with_operation` | `projection                     .events                     .iter()                     .filter(&#124;item&#124; matches!(item.kind(), schema::EventKind::StopRequested))                     .filter_map(&#124;item&#124; item.integer_field("generation"))                     .max` | [994](../../src/service.rs#L994) | receiver-type-required |
| `cancel_with_operation` | `projection                     .events                     .iter()                     .filter(&#124;item&#124; matches!(item.kind(), schema::EventKind::StopRequested))                     .filter_map` | [994](../../src/service.rs#L994) | receiver-type-required |
| `cancel_with_operation` | `projection                     .events                     .iter()                     .filter` | [994](../../src/service.rs#L994) | receiver-type-required |
| `cancel_with_operation` | `projection                     .events                     .iter` | [994](../../src/service.rs#L994) | receiver-type-required |
| `cancel_with_operation` | `item.integer_field` | [998](../../src/service.rs#L998) | receiver-type-required |
| `cancel_with_operation` | `event(json!({                 "v": 1, "seq": seq, "ts": timestamp, "kind": "stop_requested",                 "generation": generation, "origin_key": origin.key, "origin_tuple": origin,                 }))                 .map_err` | [1002](../../src/service.rs#L1002) | receiver-type-required |
| `cancel_with_operation` | `event` | [1002](../../src/service.rs#L1002) | [endpoint::service::event](../../src/service.rs#L1342) |
| `cancel_with_operation` | `Ok` | [1009](../../src/service.rs#L1009) | external-constructor-callback-or-unresolved |
| `cancel_with_operation` | `outcome.into` | [1009](../../src/service.rs#L1009) | receiver-type-required |
| `fork_session` | `validate_session_id` | [1019](../../src/service.rs#L1019), [1020](../../src/service.rs#L1020) | [endpoint::types::validate_session_id](../../src/types.rs#L130) |
| `fork_session` | `self.store             .begin_fork(operation_id, source, destination, timestamp)             .map_err` | [1021](../../src/service.rs#L1021) | receiver-type-required |
| `fork_session` | `self.store             .begin_fork` | [1021](../../src/service.rs#L1021) | receiver-type-required |
| `fork_session` | `self.store.recover_rewrites().map_err` | [1024](../../src/service.rs#L1024) | receiver-type-required |
| `fork_session` | `self.store.recover_rewrites` | [1024](../../src/service.rs#L1024) | receiver-type-required |
| `fork_session` | `self.invalidate_session_cache` | [1025](../../src/service.rs#L1025), [1026](../../src/service.rs#L1026) | [endpoint::service::NativeEndpoint::invalidate_session_cache](../../src/service.rs#L1059) |
| `fork_session` | `Ok` | [1027](../../src/service.rs#L1027) | external-constructor-callback-or-unresolved |
| `fork_session` | `destination.to_owned` | [1027](../../src/service.rs#L1027) | receiver-type-required |
| `archive_session` | `validate_session_id` | [1031](../../src/service.rs#L1031) | [endpoint::types::validate_session_id](../../src/types.rs#L130) |
| `archive_session` | `self.store.archive(session_id).map_err` | [1032](../../src/service.rs#L1032) | receiver-type-required |
| `archive_session` | `self.store.archive` | [1032](../../src/service.rs#L1032) | receiver-type-required |
| `archive_session` | `self.invalidate_session_cache` | [1033](../../src/service.rs#L1033) | [endpoint::service::NativeEndpoint::invalidate_session_cache](../../src/service.rs#L1059) |
| `archive_session` | `Ok` | [1034](../../src/service.rs#L1034) | external-constructor-callback-or-unresolved |
| `unarchive_session` | `validate_session_id` | [1043](../../src/service.rs#L1043) | [endpoint::types::validate_session_id](../../src/types.rs#L130) |
| `unarchive_session` | `self.store.unarchive(session_id).map_err` | [1044](../../src/service.rs#L1044) | receiver-type-required |
| `unarchive_session` | `self.store.unarchive` | [1044](../../src/service.rs#L1044) | receiver-type-required |
| `unarchive_session` | `self.invalidate_session_cache` | [1045](../../src/service.rs#L1045) | [endpoint::service::NativeEndpoint::invalidate_session_cache](../../src/service.rs#L1059) |
| `unarchive_session` | `Ok` | [1046](../../src/service.rs#L1046) | external-constructor-callback-or-unresolved |
| `unarchive_session` | `session_id.to_owned` | [1047](../../src/service.rs#L1047) | receiver-type-required |
| `reconcile_projection` | `self.reconciled_records` | [1052](../../src/service.rs#L1052) | [endpoint::service::NativeEndpoint::reconciled_records](../../src/service.rs#L1067) |
| `reconcile_projection` | `records.last().map` | [1053](../../src/service.rs#L1053) | receiver-type-required |
| `reconcile_projection` | `records.last` | [1053](../../src/service.rs#L1053) | receiver-type-required |
| `reconcile_projection` | `i64::try_from(seq).map_err` | [1054](../../src/service.rs#L1054) | receiver-type-required |
| `reconcile_projection` | `i64::try_from` | [1054](../../src/service.rs#L1054) | external-constructor-callback-or-unresolved |
| `reconcile_projection` | `NativeEndpointError::SequenceOverflow` | [1054](../../src/service.rs#L1054) | external-constructor-callback-or-unresolved |
| `reconcile_projection` | `Ok` | [1055](../../src/service.rs#L1055) | external-constructor-callback-or-unresolved |
| `invalidate_session_cache` | `self.projection_cache             .lock()             .unwrap_or_else(std::sync::PoisonError::into_inner)             .entries             .remove` | [1060](../../src/service.rs#L1060) | receiver-type-required |
| `invalidate_session_cache` | `self.projection_cache             .lock()             .unwrap_or_else` | [1060](../../src/service.rs#L1060) | receiver-type-required |
| `invalidate_session_cache` | `self.projection_cache             .lock` | [1060](../../src/service.rs#L1060) | receiver-type-required |
| `reconciled_records` | `self.active_folder` | [1071](../../src/service.rs#L1071) | [endpoint::service::NativeEndpoint::active_folder](../../src/service.rs#L1211) |
| `reconciled_records` | `self.invalidate_session_cache` | [1074](../../src/service.rs#L1074), [1083](../../src/service.rs#L1083), [1090](../../src/service.rs#L1090), [1113](../../src/service.rs#L1113), [1120](../../src/service.rs#L1120) | [endpoint::service::NativeEndpoint::invalidate_session_cache](../../src/service.rs#L1059) |
| `reconciled_records` | `Err` | [1075](../../src/service.rs#L1075), [1084](../../src/service.rs#L1084), [1091](../../src/service.rs#L1091), [1114](../../src/service.rs#L1114), [1121](../../src/service.rs#L1121) | external-constructor-callback-or-unresolved |
| `reconciled_records` | `folder.join` | [1078](../../src/service.rs#L1078), [1079](../../src/service.rs#L1079) | receiver-type-required |
| `reconciled_records` | `FileFingerprint::from_path` | [1080](../../src/service.rs#L1080), [1110](../../src/service.rs#L1110) | [endpoint::journal::FileFingerprint::from_path](../../src/journal.rs#L163) |
| `reconciled_records` | `error.into` | [1084](../../src/service.rs#L1084), [1091](../../src/service.rs#L1091), [1114](../../src/service.rs#L1114), [1121](../../src/service.rs#L1121) | receiver-type-required |
| `reconciled_records` | `FileFingerprint::from_path_opt` | [1087](../../src/service.rs#L1087), [1117](../../src/service.rs#L1117) | [endpoint::journal::FileFingerprint::from_path_opt](../../src/journal.rs#L167) |
| `reconciled_records` | `self                 .projection_cache                 .lock()                 .unwrap_or_else` | [1096](../../src/service.rs#L1096), [1126](../../src/service.rs#L1126) | receiver-type-required |
| `reconciled_records` | `self                 .projection_cache                 .lock` | [1096](../../src/service.rs#L1096), [1126](../../src/service.rs#L1126) | receiver-type-required |
| `reconciled_records` | `cache.touch_get` | [1100](../../src/service.rs#L1100), [1130](../../src/service.rs#L1130) | receiver-type-required |
| `reconciled_records` | `endpoint_fp.as_ref` | [1100](../../src/service.rs#L1100), [1130](../../src/service.rs#L1130), [1134](../../src/service.rs#L1134) | receiver-type-required |
| `reconciled_records` | `Ok` | [1101](../../src/service.rs#L1101), [1131](../../src/service.rs#L1131), [1157](../../src/service.rs#L1157), [1167](../../src/service.rs#L1167) | external-constructor-callback-or-unresolved |
| `reconciled_records` | `cache.session_lock` | [1103](../../src/service.rs#L1103) | receiver-type-required |
| `reconciled_records` | `session_lock             .lock()             .unwrap_or_else` | [1106](../../src/service.rs#L1106) | receiver-type-required |
| `reconciled_records` | `session_lock             .lock` | [1106](../../src/service.rs#L1106) | receiver-type-required |
| `reconciled_records` | `cache.entries.get(session_id).is_some_and` | [1133](../../src/service.rs#L1133) | receiver-type-required |
| `reconciled_records` | `cache.entries.get` | [1133](../../src/service.rs#L1133) | receiver-type-required |
| `reconciled_records` | `Some` | [1134](../../src/service.rs#L1134) | external-constructor-callback-or-unresolved |
| `reconciled_records` | `main_fp.same_identity` | [1135](../../src/service.rs#L1135) | receiver-type-required |
| `reconciled_records` | `cache.entries.remove` | [1140](../../src/service.rs#L1140), [1142](../../src/service.rs#L1142) | receiver-type-required |
| `reconciled_records` | `try_incremental_catchup` | [1148](../../src/service.rs#L1148) | [endpoint::service::try_incremental_catchup](../../src/service.rs#L1250) |
| `reconciled_records` | `updated.records.clone` | [1150](../../src/service.rs#L1150) | receiver-type-required |
| `reconciled_records` | `self.projection_cache                     .lock()                     .unwrap_or_else(std::sync::PoisonError::into_inner)                     .insert` | [1152](../../src/service.rs#L1152) | receiver-type-required |
| `reconciled_records` | `self.projection_cache                     .lock()                     .unwrap_or_else` | [1152](../../src/service.rs#L1152) | receiver-type-required |
| `reconciled_records` | `self.projection_cache                     .lock` | [1152](../../src/service.rs#L1152) | receiver-type-required |
| `reconciled_records` | `session_id.to_owned` | [1155](../../src/service.rs#L1155), [1165](../../src/service.rs#L1165) | receiver-type-required |
| `reconciled_records` | `reconcile_cold` | [1160](../../src/service.rs#L1160) | [endpoint::service::reconcile_cold](../../src/service.rs#L1299) |
| `reconciled_records` | `self.projection_cache                 .lock()                 .unwrap_or_else(std::sync::PoisonError::into_inner)                 .insert` | [1162](../../src/service.rs#L1162) | receiver-type-required |
| `reconciled_records` | `self.projection_cache                 .lock()                 .unwrap_or_else` | [1162](../../src/service.rs#L1162) | receiver-type-required |
| `reconciled_records` | `self.projection_cache                 .lock` | [1162](../../src/service.rs#L1162) | receiver-type-required |
| `history` | `self.reconciled_records` | [1176](../../src/service.rs#L1176) | [endpoint::service::NativeEndpoint::reconciled_records](../../src/service.rs#L1067) |
| `history` | `Ok` | [1177](../../src/service.rs#L1177) | external-constructor-callback-or-unresolved |
| `history` | `history_page` | [1177](../../src/service.rs#L1177) | [endpoint::history::history_page](../../src/history.rs#L13) |
| `keyed` | `self.validate_origin` | [1190](../../src/service.rs#L1190) | [endpoint::service::NativeEndpoint::validate_origin](../../src/service.rs#L1198) |
| `keyed` | `self             .store             .append_keyed(session_id, origin, &#124;seq&#124; build(seq).map_err(store_error))             .map_err` | [1191](../../src/service.rs#L1191) | receiver-type-required |
| `keyed` | `self             .store             .append_keyed` | [1191](../../src/service.rs#L1191) | receiver-type-required |
| `keyed` | `build(seq).map_err` | [1193](../../src/service.rs#L1193) | receiver-type-required |
| `keyed` | `build` | [1193](../../src/service.rs#L1193) | external-constructor-callback-or-unresolved |
| `keyed` | `Ok` | [1195](../../src/service.rs#L1195) | external-constructor-callback-or-unresolved |
| `keyed` | `outcome.into` | [1195](../../src/service.rs#L1195) | receiver-type-required |
| `validate_origin` | `validate_session_id` | [1204](../../src/service.rs#L1204) | [endpoint::types::validate_session_id](../../src/types.rs#L130) |
| `validate_origin` | `Err` | [1206](../../src/service.rs#L1206) | external-constructor-callback-or-unresolved |
| `validate_origin` | `Ok` | [1208](../../src/service.rs#L1208) | external-constructor-callback-or-unresolved |
| `active_folder` | `validate_session_id` | [1212](../../src/service.rs#L1212) | [endpoint::types::validate_session_id](../../src/types.rs#L130) |
| `active_folder` | `self.store.root().join("archive").join(session_id).is_dir` | [1213](../../src/service.rs#L1213) | receiver-type-required |
| `active_folder` | `self.store.root().join("archive").join` | [1213](../../src/service.rs#L1213) | receiver-type-required |
| `active_folder` | `self.store.root().join` | [1213](../../src/service.rs#L1213), [1216](../../src/service.rs#L1216) | receiver-type-required |
| `active_folder` | `self.store.root` | [1213](../../src/service.rs#L1213), [1216](../../src/service.rs#L1216) | receiver-type-required |
| `active_folder` | `Err` | [1214](../../src/service.rs#L1214), [1218](../../src/service.rs#L1218) | external-constructor-callback-or-unresolved |
| `active_folder` | `self.store.root().join("threads").join` | [1216](../../src/service.rs#L1216) | receiver-type-required |
| `active_folder` | `folder.is_dir` | [1217](../../src/service.rs#L1217) | receiver-type-required |
| `active_folder` | `Ok` | [1220](../../src/service.rs#L1220) | external-constructor-callback-or-unresolved |
| `scan_prefix_lines` | `Vec::new` | [1225](../../src/service.rs#L1225) | external-constructor-callback-or-unresolved |
| `scan_prefix_lines` | `bytes.len` | [1227](../../src/service.rs#L1227) | receiver-type-required |
| `scan_prefix_lines` | `rest.iter().position` | [1229](../../src/service.rs#L1229) | receiver-type-required |
| `scan_prefix_lines` | `rest.iter` | [1229](../../src/service.rs#L1229) | receiver-type-required |
| `scan_prefix_lines` | `Event::decode_canonical(&bytes[cursor..line_end]).and_then` | [1236](../../src/service.rs#L1236) | receiver-type-required |
| `scan_prefix_lines` | `Event::decode_canonical` | [1236](../../src/service.rs#L1236) | [schema::event::Event::decode_canonical](../../../schema/src/event.rs#L171) |
| `scan_prefix_lines` | `validator.push` | [1237](../../src/service.rs#L1237) | receiver-type-required |
| `scan_prefix_lines` | `event.clone` | [1237](../../src/service.rs#L1237) | receiver-type-required |
| `scan_prefix_lines` | `Ok` | [1238](../../src/service.rs#L1238) | external-constructor-callback-or-unresolved |
| `scan_prefix_lines` | `events.push` | [1241](../../src/service.rs#L1241) | receiver-type-required |
| `try_incremental_catchup` | `fs::File::open` | [1255](../../src/service.rs#L1255) | external-constructor-callback-or-unresolved |
| `try_incremental_catchup` | `FileFingerprint::from_metadata` | [1256](../../src/service.rs#L1256), [1266](../../src/service.rs#L1266) | [endpoint::journal::FileFingerprint::from_metadata](../../src/journal.rs#L146) |
| `try_incremental_catchup` | `file.metadata` | [1256](../../src/service.rs#L1256), [1266](../../src/service.rs#L1266) | receiver-type-required |
| `try_incremental_catchup` | `fd_before.same_identity` | [1257](../../src/service.rs#L1257) | receiver-type-required |
| `try_incremental_catchup` | `Ok` | [1261](../../src/service.rs#L1261), [1269](../../src/service.rs#L1269), [1281](../../src/service.rs#L1281), [1291](../../src/service.rs#L1291), [1296](../../src/service.rs#L1296) | external-constructor-callback-or-unresolved |
| `try_incremental_catchup` | `file.seek` | [1263](../../src/service.rs#L1263) | receiver-type-required |
| `try_incremental_catchup` | `SeekFrom::Start` | [1263](../../src/service.rs#L1263) | external-constructor-callback-or-unresolved |
| `try_incremental_catchup` | `Vec::new` | [1264](../../src/service.rs#L1264) | external-constructor-callback-or-unresolved |
| `try_incremental_catchup` | `file.read_to_end` | [1265](../../src/service.rs#L1265) | receiver-type-required |
| `try_incremental_catchup` | `FileFingerprint::from_path` | [1267](../../src/service.rs#L1267) | [endpoint::journal::FileFingerprint::from_path](../../src/journal.rs#L163) |
| `try_incremental_catchup` | `fd_after.same_identity` | [1268](../../src/service.rs#L1268) | receiver-type-required |
| `try_incremental_catchup` | `entry             .valid_byte_offset             .saturating_add` | [1272](../../src/service.rs#L1272) | receiver-type-required |
| `try_incremental_catchup` | `tail_bytes.len` | [1274](../../src/service.rs#L1274) | receiver-type-required |
| `try_incremental_catchup` | `scan_prefix_lines` | [1277](../../src/service.rs#L1277) | [endpoint::service::scan_prefix_lines](../../src/service.rs#L1224) |
| `try_incremental_catchup` | `entry.valid_byte_offset.saturating_add` | [1278](../../src/service.rs#L1278) | receiver-type-required |
| `try_incremental_catchup` | `new_events.is_empty` | [1279](../../src/service.rs#L1279) | receiver-type-required |
| `try_incremental_catchup` | `Some` | [1281](../../src/service.rs#L1281), [1296](../../src/service.rs#L1296) | external-constructor-callback-or-unresolved |
| `try_incremental_catchup` | `entry             .projector             .project_incremental_records` | [1285](../../src/service.rs#L1285) | receiver-type-required |
| `try_incremental_catchup` | `EndpointJournal::append_verified_tail` | [1289](../../src/service.rs#L1289) | [endpoint::journal::EndpointJournal::append_verified_tail](../../src/journal.rs#L640) |
| `try_incremental_catchup` | `Arc::make_mut(&mut entry.records).extend` | [1293](../../src/service.rs#L1293) | receiver-type-required |
| `try_incremental_catchup` | `Arc::make_mut` | [1293](../../src/service.rs#L1293) | external-constructor-callback-or-unresolved |
| `reconcile_cold` | `fs::File::open` | [1304](../../src/service.rs#L1304) | external-constructor-callback-or-unresolved |
| `reconcile_cold` | `FileFingerprint::from_metadata` | [1305](../../src/service.rs#L1305), [1308](../../src/service.rs#L1308) | [endpoint::journal::FileFingerprint::from_metadata](../../src/journal.rs#L146) |
| `reconcile_cold` | `file.metadata` | [1305](../../src/service.rs#L1305), [1308](../../src/service.rs#L1308) | receiver-type-required |
| `reconcile_cold` | `Vec::with_capacity` | [1306](../../src/service.rs#L1306) | external-constructor-callback-or-unresolved |
| `reconcile_cold` | `usize::try_from(fd_before.len).unwrap_or` | [1306](../../src/service.rs#L1306) | receiver-type-required |
| `reconcile_cold` | `usize::try_from` | [1306](../../src/service.rs#L1306) | external-constructor-callback-or-unresolved |
| `reconcile_cold` | `file.read_to_end` | [1307](../../src/service.rs#L1307) | receiver-type-required |
| `reconcile_cold` | `FileFingerprint::from_path` | [1309](../../src/service.rs#L1309) | [endpoint::journal::FileFingerprint::from_path](../../src/journal.rs#L163) |
| `reconcile_cold` | `bytes.len` | [1311](../../src/service.rs#L1311) | receiver-type-required |
| `reconcile_cold` | `schema::LedgerValidator::new` | [1313](../../src/service.rs#L1313) | [schema::fold::LedgerValidator::new](../../../schema/src/fold.rs#L152) |
| `reconcile_cold` | `scan_prefix_lines` | [1314](../../src/service.rs#L1314) | [endpoint::service::scan_prefix_lines](../../src/service.rs#L1224) |
| `reconcile_cold` | `events.is_empty` | [1315](../../src/service.rs#L1315) | receiver-type-required |
| `reconcile_cold` | `Err` | [1316](../../src/service.rs#L1316) | external-constructor-callback-or-unresolved |
| `reconcile_cold` | `NativeEndpointError::Store` | [1316](../../src/service.rs#L1316) | external-constructor-callback-or-unresolved |
| `reconcile_cold` | `store::StoreError::Corruption` | [1316](../../src/service.rs#L1316) | external-constructor-callback-or-unresolved |
| `reconcile_cold` | `"thread ledger has no valid genesis prefix".to_owned` | [1317](../../src/service.rs#L1317) | receiver-type-required |
| `reconcile_cold` | `EndpointJournal::open` | [1320](../../src/service.rs#L1320) | [endpoint::journal::EndpointJournal::open](../../src/journal.rs#L291) |
| `reconcile_cold` | `Projector::default` | [1321](../../src/service.rs#L1321) | external-constructor-callback-or-unresolved |
| `reconcile_cold` | `projector.reconcile` | [1322](../../src/service.rs#L1322) | receiver-type-required |
| `reconcile_cold` | `Arc::new` | [1323](../../src/service.rs#L1323) | external-constructor-callback-or-unresolved |
| `reconcile_cold` | `journal.records` | [1323](../../src/service.rs#L1323) | receiver-type-required |
| `reconcile_cold` | `drop` | [1324](../../src/service.rs#L1324) | external-constructor-callback-or-unresolved |
| `reconcile_cold` | `FileFingerprint::from_path_opt` | [1326](../../src/service.rs#L1326) | [endpoint::journal::FileFingerprint::from_path_opt](../../src/journal.rs#L167) |
| `reconcile_cold` | `Some` | [1327](../../src/service.rs#L1327) | external-constructor-callback-or-unresolved |
| `reconcile_cold` | `records.clone` | [1333](../../src/service.rs#L1333) | receiver-type-required |
| `reconcile_cold` | `Ok` | [1339](../../src/service.rs#L1339) | external-constructor-callback-or-unresolved |
| `event` | `serde_json::to_vec` | [1343](../../src/service.rs#L1343) | external-constructor-callback-or-unresolved |
| `event` | `Ok` | [1344](../../src/service.rs#L1344) | external-constructor-callback-or-unresolved |
| `event` | `Event::from_value` | [1344](../../src/service.rs#L1344) | [schema::event::Event::from_value](../../../schema/src/event.rs#L182) |
| `event` | `IJsonValue::parse` | [1344](../../src/service.rs#L1344) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `store_error` | `store::StoreError::Corruption` | [1348](../../src/service.rs#L1348) | external-constructor-callback-or-unresolved |
| `store_error` | `error.to_string` | [1348](../../src/service.rs#L1348) | receiver-type-required |
| `map_store_error` | `NativeEndpointError::Store` | [1355](../../src/service.rs#L1355) | external-constructor-callback-or-unresolved |
| `test_origin` | `"p".to_owned` | [1401](../../src/service.rs#L1401) | receiver-type-required |
| `test_origin` | `"c".to_owned` | [1402](../../src/service.rs#L1402) | receiver-type-required |
| `test_origin` | `session_id.to_owned` | [1403](../../src/service.rs#L1403) | receiver-type-required |
| `test_origin` | `op.to_owned` | [1404](../../src/service.rs#L1404) | receiver-type-required |
| `test_origin` | `key.to_owned` | [1405](../../src/service.rs#L1405) | receiver-type-required |
| `test_execution` | `serde_json::from_value(json!({ "cwd": cwd.canonicalize().expect("canonical cwd") }))             .expect` | [1414](../../src/service.rs#L1414) | receiver-type-required |
| `test_execution` | `serde_json::from_value` | [1414](../../src/service.rs#L1414) | external-constructor-callback-or-unresolved |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `tempfile::tempdir().expect` | [1420](../../src/service.rs#L1420), [1421](../../src/service.rs#L1421) | receiver-type-required |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `tempfile::tempdir` | [1420](../../src/service.rs#L1420), [1421](../../src/service.rs#L1421) | external-constructor-callback-or-unresolved |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `NativeEndpoint::open(root.path()).expect` | [1422](../../src/service.rs#L1422) | receiver-type-required |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `NativeEndpoint::open` | [1422](../../src/service.rs#L1422) | external-constructor-callback-or-unresolved |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `root.path` | [1422](../../src/service.rs#L1422) | receiver-type-required |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `test_execution` | [1423](../../src/service.rs#L1423) | [endpoint::service::cache_tests::test_execution](../../src/service.rs#L1413) |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `project.path` | [1423](../../src/service.rs#L1423) | receiver-type-required |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `session_id_for` | [1426](../../src/service.rs#L1426), [1458](../../src/service.rs#L1458), [1470](../../src/service.rs#L1470) | [endpoint::service::cache_tests::session_id_for](../../src/service.rs#L1409) |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `endpoint                 .create_session(                     &sid,                     &execution,                     "cfg",                     ResumePolicy::Never,                     "2026-08-26T09:00:00.000Z",                     &test_origin(&sid, "session.create", &format!("create-{index}")),                 )                 .expect` | [1427](../../src/service.rs#L1427) | receiver-type-required |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `endpoint                 .create_session` | [1427](../../src/service.rs#L1427) | receiver-type-required |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `test_origin` | [1434](../../src/service.rs#L1434), [1441](../../src/service.rs#L1441) | [endpoint::service::cache_tests::test_origin](../../src/service.rs#L1399) |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `endpoint                 .prompt_for_endpoint(                     &sid,                     "2026-08-26T09:00:01.000Z",                     &test_origin(&sid, "session.prompt", &format!("prompt-{index}")),                     IJsonValue::parse_str(r#"[{"type":"text","text":"hi"}]"#).expect("content"),                     false,                 )                 .expect` | [1437](../../src/service.rs#L1437) | receiver-type-required |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `endpoint                 .prompt_for_endpoint` | [1437](../../src/service.rs#L1437) | receiver-type-required |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `IJsonValue::parse_str(r#"[{"type":"text","text":"hi"}]"#).expect` | [1442](../../src/service.rs#L1442) | receiver-type-required |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `IJsonValue::parse_str` | [1442](../../src/service.rs#L1442) | external-constructor-callback-or-unresolved |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `endpoint.reconcile_projection(&sid).expect` | [1446](../../src/service.rs#L1446) | receiver-type-required |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `endpoint.reconcile_projection` | [1446](../../src/service.rs#L1446), [1469](../../src/service.rs#L1469) | receiver-type-required |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `endpoint                 .projection_cache                 .lock()                 .unwrap_or_else` | [1449](../../src/service.rs#L1449) | receiver-type-required |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `endpoint                 .projection_cache                 .lock` | [1449](../../src/service.rs#L1449) | receiver-type-required |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `endpoint.archive_session(&target).expect` | [1459](../../src/service.rs#L1459) | receiver-type-required |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `endpoint.archive_session` | [1459](../../src/service.rs#L1459) | receiver-type-required |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `endpoint.unarchive_session(&target).expect` | [1468](../../src/service.rs#L1468) | receiver-type-required |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `endpoint.unarchive_session` | [1468](../../src/service.rs#L1468) | receiver-type-required |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `endpoint.reconcile_projection(&target).expect` | [1469](../../src/service.rs#L1469) | receiver-type-required |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `endpoint             .fork_session("fork-1", &target, &forked, "2026-08-26T09:00:02.000Z")             .expect` | [1471](../../src/service.rs#L1471) | receiver-type-required |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `endpoint             .fork_session` | [1471](../../src/service.rs#L1471) | receiver-type-required |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `endpoint             .projection_cache             .lock()             .unwrap_or_else` | [1474](../../src/service.rs#L1474) | receiver-type-required |
| `bounded_cache_evicts_lru_and_mutations_invalidate` | `endpoint             .projection_cache             .lock` | [1474](../../src/service.rs#L1474) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `tempfile::tempdir().expect` | [1486](../../src/service.rs#L1486), [1487](../../src/service.rs#L1487) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `tempfile::tempdir` | [1486](../../src/service.rs#L1486), [1487](../../src/service.rs#L1487) | external-constructor-callback-or-unresolved |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `NativeEndpoint::open(root.path()).expect` | [1488](../../src/service.rs#L1488) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `NativeEndpoint::open` | [1488](../../src/service.rs#L1488) | external-constructor-callback-or-unresolved |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `root.path` | [1488](../../src/service.rs#L1488), [1512](../../src/service.rs#L1512) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `session_id_for` | [1489](../../src/service.rs#L1489) | [endpoint::service::cache_tests::session_id_for](../../src/service.rs#L1409) |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `test_execution` | [1490](../../src/service.rs#L1490) | [endpoint::service::cache_tests::test_execution](../../src/service.rs#L1413) |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `project.path` | [1490](../../src/service.rs#L1490) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `endpoint             .create_session(                 &sid,                 &execution,                 "cfg",                 ResumePolicy::Never,                 "2026-08-26T09:00:00.000Z",                 &test_origin(&sid, "session.create", "create-1"),             )             .expect` | [1491](../../src/service.rs#L1491) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `endpoint             .create_session` | [1491](../../src/service.rs#L1491) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `test_origin` | [1498](../../src/service.rs#L1498), [1505](../../src/service.rs#L1505) | [endpoint::service::cache_tests::test_origin](../../src/service.rs#L1399) |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `endpoint             .prompt_for_endpoint(                 &sid,                 "2026-08-26T09:00:01.000Z",                 &test_origin(&sid, "session.prompt", "prompt-1"),                 IJsonValue::parse_str(r#"[{"type":"text","text":"hello"}]"#).expect("content"),                 false,             )             .expect` | [1501](../../src/service.rs#L1501) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `endpoint             .prompt_for_endpoint` | [1501](../../src/service.rs#L1501) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `IJsonValue::parse_str(r#"[{"type":"text","text":"hello"}]"#).expect` | [1506](../../src/service.rs#L1506) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `IJsonValue::parse_str` | [1506](../../src/service.rs#L1506) | external-constructor-callback-or-unresolved |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `endpoint.history(&sid, None, None).expect` | [1510](../../src/service.rs#L1510), [1541](../../src/service.rs#L1541) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `endpoint.history` | [1510](../../src/service.rs#L1510), [1541](../../src/service.rs#L1541) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `root.path().join("threads").join(&sid).join` | [1512](../../src/service.rs#L1512) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `root.path().join("threads").join` | [1512](../../src/service.rs#L1512) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `root.path().join` | [1512](../../src/service.rs#L1512) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `fs::metadata(&main_path).expect("meta").len` | [1513](../../src/service.rs#L1513) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `fs::metadata(&main_path).expect` | [1513](../../src/service.rs#L1513) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `fs::metadata` | [1513](../../src/service.rs#L1513) | external-constructor-callback-or-unresolved |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `Event::decode(             &serde_json::to_vec(&json!({                 "v": 1,                 "seq": 3,                 "ts": "2026-08-26T09:00:02.000Z",                 "kind": "meta",                 "title": "Partial Test",                 "origin_key": "m1",                 "origin_tuple": test_origin(&sid, "rename", "m1"),             }))             .expect("json"),         )         .expect` | [1515](../../src/service.rs#L1515) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `Event::decode` | [1515](../../src/service.rs#L1515) | external-constructor-callback-or-unresolved |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `serde_json::to_vec(&json!({                 "v": 1,                 "seq": 3,                 "ts": "2026-08-26T09:00:02.000Z",                 "kind": "meta",                 "title": "Partial Test",                 "origin_key": "m1",                 "origin_tuple": test_origin(&sid, "rename", "m1"),             }))             .expect` | [1516](../../src/service.rs#L1516) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `serde_json::to_vec` | [1516](../../src/service.rs#L1516) | external-constructor-callback-or-unresolved |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `serde_json_canonicalizer::to_vec(third_event.raw()).expect` | [1528](../../src/service.rs#L1528) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `serde_json_canonicalizer::to_vec` | [1528](../../src/service.rs#L1528) | external-constructor-callback-or-unresolved |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `third_event.raw` | [1528](../../src/service.rs#L1528) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `encoded.push` | [1529](../../src/service.rs#L1529) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `encoded.len` | [1530](../../src/service.rs#L1530) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `fs::OpenOptions::new()             .append(true)             .open(&main_path)             .expect` | [1533](../../src/service.rs#L1533), [1554](../../src/service.rs#L1554) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `fs::OpenOptions::new()             .append(true)             .open` | [1533](../../src/service.rs#L1533), [1554](../../src/service.rs#L1554) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `fs::OpenOptions::new()             .append` | [1533](../../src/service.rs#L1533), [1554](../../src/service.rs#L1554) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `fs::OpenOptions::new` | [1533](../../src/service.rs#L1533), [1554](../../src/service.rs#L1554) | external-constructor-callback-or-unresolved |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `file.write_all(&encoded[..split]).expect` | [1537](../../src/service.rs#L1537) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `file.write_all` | [1537](../../src/service.rs#L1537), [1558](../../src/service.rs#L1558) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `file.sync_all().expect` | [1538](../../src/service.rs#L1538), [1559](../../src/service.rs#L1559) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `file.sync_all` | [1538](../../src/service.rs#L1538), [1559](../../src/service.rs#L1559) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `drop` | [1539](../../src/service.rs#L1539), [1560](../../src/service.rs#L1560) | external-constructor-callback-or-unresolved |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `endpoint                 .projection_cache                 .lock()                 .unwrap_or_else` | [1544](../../src/service.rs#L1544), [1568](../../src/service.rs#L1568) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `endpoint                 .projection_cache                 .lock` | [1544](../../src/service.rs#L1544), [1568](../../src/service.rs#L1568) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `cache.entries.get(&sid).expect` | [1548](../../src/service.rs#L1548), [1572](../../src/service.rs#L1572) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `cache.entries.get` | [1548](../../src/service.rs#L1548), [1572](../../src/service.rs#L1572) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `file.write_all(&encoded[split..]).expect` | [1558](../../src/service.rs#L1558) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `endpoint             .history(&sid, None, None)             .expect` | [1562](../../src/service.rs#L1562) | receiver-type-required |
| `partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines` | `endpoint             .history` | [1562](../../src/service.rs#L1562) | receiver-type-required |
