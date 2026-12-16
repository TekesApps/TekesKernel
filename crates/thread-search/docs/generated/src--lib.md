# thread-search

[Package atlas](index.md) · [Source](../../src/lib.rs)

## Declarations

Visibility is the declaration spelling; trait members and reexports require their enclosing interface. `cfg` is not evaluated.

| Symbol | Kind | Visibility | Test / cfg |
|---|---|---|---|
| [thread-search::FORMAT](../../src/lib.rs#L25) | const_item | `private` |  |
| [thread-search::INDEX_NAME](../../src/lib.rs#L26) | const_item | `private` |  |
| [thread-search::LEGACY_INDEX_NAME](../../src/lib.rs#L28) | const_item | `private` |  |
| [thread-search::MAX_QUERY_BYTES](../../src/lib.rs#L29) | const_item | `private` |  |
| [thread-search::MAX_SESSION_FILTER_BYTES](../../src/lib.rs#L30) | const_item | `private` |  |
| [thread-search::MAX_PAGE_SIZE](../../src/lib.rs#L31) | const_item | `pub` |  |
| [thread-search::ArchiveVisibility](../../src/lib.rs#L35) | enum_item | `pub` |  |
| [thread-search::SearchRequest](../../src/lib.rs#L42) | struct_item | `pub` |  |
| [thread-search::ListThreadsRequest](../../src/lib.rs#L51) | struct_item | `pub` |  |
| [thread-search::ThreadSummary](../../src/lib.rs#L60) | struct_item | `pub` |  |
| [thread-search::ListThreadsPage](../../src/lib.rs#L71) | struct_item | `pub` |  |
| [thread-search::list_threads](../../src/lib.rs#L78) | function_item | `pub` |  |
| [thread-search::MatchClass](../../src/lib.rs#L87) | enum_item | `pub` |  |
| [thread-search::SearchResult](../../src/lib.rs#L95) | struct_item | `pub` |  |
| [thread-search::IndexUse](../../src/lib.rs#L107) | struct_item | `pub` |  |
| [thread-search::SearchPage](../../src/lib.rs#L117) | struct_item | `pub` |  |
| [thread-search::SearchMetrics](../../src/lib.rs#L127) | struct_item | `pub` |  |
| [thread-search::CachedSessionScan](../../src/lib.rs#L135) | struct_item | `private` |  |
| [thread-search::ScannedSession](../../src/lib.rs#L142) | struct_item | `private` |  |
| [thread-search::ThreadSearchAuthority](../../src/lib.rs#L148) | struct_item | `pub` |  |
| [thread-search::ThreadSearchAuthority::open](../../src/lib.rs#L155) | function_item | `pub` |  |
| [thread-search::ThreadSearchAuthority::reset_metrics](../../src/lib.rs#L164) | function_item | `pub` |  |
| [thread-search::ThreadSearchAuthority::metrics](../../src/lib.rs#L173) | function_item | `pub` |  |
| [thread-search::ThreadSearchAuthority::search](../../src/lib.rs#L185) | function_item | `pub` |  |
| [thread-search::ThreadSearchAuthority::list_threads](../../src/lib.rs#L256) | function_item | `pub` |  |
| [thread-search::ThreadSearchAuthority::rebuild_index](../../src/lib.rs#L336) | function_item | `pub` |  |
| [thread-search::ThreadSearchAuthority::scan_and_repair_indices](../../src/lib.rs#L348) | function_item | `private` |  |
| [thread-search::ThreadSearchAuthority::scan_sources_cached](../../src/lib.rs#L387) | function_item | `private` |  |
| [thread-search::ThreadSearchAuthority::scan_session_cached](../../src/lib.rs#L430) | function_item | `private` |  |
| [thread-search::IndexFile](../../src/lib.rs#L496) | struct_item | `private` |  |
| [thread-search::IndexEntry](../../src/lib.rs#L504) | struct_item | `private` |  |
| [thread-search::CursorBody](../../src/lib.rs#L517) | struct_item | `private` |  |
| [thread-search::ListCursorBody](../../src/lib.rs#L529) | struct_item | `private` |  |
| [thread-search::validate_filter_and_limit](../../src/lib.rs#L538) | function_item | `private` |  |
| [thread-search::validate_request](../../src/lib.rs#L551) | function_item | `private` |  |
| [thread-search::valid_session_filter](../../src/lib.rs#L565) | function_item | `private` |  |
| [thread-search::visibility_includes](../../src/lib.rs#L574) | function_item | `private` |  |
| [thread-search::rank](../../src/lib.rs#L579) | function_item | `private` |  |
| [thread-search::SKIPPED_SESSIONS](../../src/lib.rs#L604) | static_item | `private` |  |
| [thread-search::skipped_sessions](../../src/lib.rs#L608) | function_item | `pub` |  |
| [thread-search::note_skipped](../../src/lib.rs#L612) | function_item | `private` |  |
| [thread-search::note_skipped::LOGGED](../../src/lib.rs#L613) | static_item | `private` |  |
| [thread-search::decode_session_ledger](../../src/lib.rs#L626) | function_item | `private` |  |
| [thread-search::superseded_sequences](../../src/lib.rs#L722) | function_item | `private` |  |
| [thread-search::validate_session_id](../../src/lib.rs#L734) | function_item | `private` |  |
| [thread-search::publish_index](../../src/lib.rs#L742) | function_item | `private` |  |
| [thread-search::same_projection](../../src/lib.rs#L756) | function_item | `private` |  |
| [thread-search::decode_index](../../src/lib.rs#L765) | function_item | `private` |  |
| [thread-search::digest_entries](../../src/lib.rs#L800) | function_item | `private` |  |
| [thread-search::encode_cursor](../../src/lib.rs#L806) | function_item | `private` |  |
| [thread-search::decode_signed_cursor](../../src/lib.rs#L816) | function_item | `private` |  |
| [thread-search::decode_cursor](../../src/lib.rs#L845) | function_item | `private` |  |
| [thread-search::decode_list_cursor](../../src/lib.rs#L863) | function_item | `private` |  |
| [thread-search::valid_sha256_label](../../src/lib.rs#L879) | function_item | `private` |  |
| [thread-search::validate_cursor_scope](../../src/lib.rs#L887) | function_item | `private` |  |
| [thread-search::hex_digest](../../src/lib.rs#L905) | function_item | `private` |  |
| [thread-search::normalize](../../src/lib.rs#L909) | function_item | `private` |  |
| [thread-search::is_search_whitespace](../../src/lib.rs#L930) | function_item | `private` |  |
| [thread-search::SearchError](../../src/lib.rs#L948) | enum_item | `pub` |  |

## Imports / reexports

| Local name | Source path | Visibility |
|---|---|---|
| `SessionSearchHit` | `host::SessionSearchHit` | `pub` |
| `SessionSearchResults` | `host::SessionSearchResults` | `pub` |
| `BTreeSet` | `std::collections::BTreeSet` | `private` |
| `HashMap` | `std::collections::HashMap` | `private` |
| `HashSet` | `std::collections::HashSet` | `private` |
| `fs` | `std::fs` | `private` |
| `Path` | `std::path::Path` | `private` |
| `PathBuf` | `std::path::PathBuf` | `private` |
| `AtomicU64` | `std::sync::atomic::AtomicU64` | `private` |
| `Ordering` | `std::sync::atomic::Ordering` | `private` |
| `Arc` | `std::sync::Arc` | `private` |
| `Mutex` | `std::sync::Mutex` | `private` |
| `_` | `base64::Engine` | `private` |
| `URL_SAFE_NO_PAD` | `base64::engine::general_purpose::URL_SAFE_NO_PAD` | `private` |
| `EventKind` | `schema::EventKind` | `private` |
| `Deserialize` | `serde::Deserialize` | `private` |
| `Serialize` | `serde::Serialize` | `private` |
| `Digest` | `sha2::Digest` | `private` |
| `Sha256` | `sha2::Sha256` | `private` |
| `AtomicPublisher` | `store::AtomicPublisher` | `private` |
| `NamedLock` | `store::NamedLock` | `private` |
| `ThreadStore` | `store::ThreadStore` | `private` |
| `scan_valid_prefix` | `store::scan_valid_prefix` | `private` |
| `Error` | `thiserror::Error` | `private` |
| `UnicodeNormalization` | `unicode_normalization::UnicodeNormalization` | `private` |
| `Uuid` | `uuid::Uuid` | `private` |

## Module declarations

| Module | Visibility | Attributes |
|---|---|---|
| `thread-search::host` | `private` |  |

## Function call graphs

Edges below are syntactically resolved calls only, including private functions. Graphs partition callers into groups of 20; they are not execution order. All unresolved sites are listed below and in the JSON inventory.

<details><summary>Functions 1–20: 40 direct edges</summary>

```mermaid
flowchart TD
  n0["store::folder::ThreadStore::open"]
  n1["store::platform::NamedLock::exclusive"]
  n2["store::platform::NamedLock::shared"]
  n3["store::tail::scan_valid_prefix"]
  n4["thread-search::ThreadSearchAuthority::open"]
  n5["thread-search::ThreadSearchAuthority::reset_metrics"]
  n6["thread-search::ThreadSearchAuthority::metrics"]
  n7["thread-search::ThreadSearchAuthority::search"]
  n8["thread-search::ThreadSearchAuthority::list_threads"]
  n9["thread-search::ThreadSearchAuthority::rebuild_index"]
  n10["thread-search::ThreadSearchAuthority::scan_and_repair_indices"]
  n11["thread-search::ThreadSearchAuthority::scan_sources_cached"]
  n12["thread-search::ThreadSearchAuthority::scan_session_cached"]
  n13["thread-search::validate_filter_and_limit"]
  n14["thread-search::validate_request"]
  n15["thread-search::valid_session_filter"]
  n16["thread-search::visibility_includes"]
  n17["thread-search::rank"]
  n18["thread-search::skipped_sessions"]
  n19["thread-search::note_skipped"]
  n20["thread-search::decode_session_ledger"]
  n21["thread-search::superseded_sequences"]
  n22["thread-search::validate_session_id"]
  n23["thread-search::publish_index"]
  n24["thread-search::same_projection"]
  n25["thread-search::decode_index"]
  n26["thread-search::list_threads"]
  n27["thread-search::digest_entries"]
  n28["thread-search::encode_cursor"]
  n29["thread-search::decode_cursor"]
  n30["thread-search::decode_list_cursor"]
  n31["thread-search::validate_cursor_scope"]
  n32["thread-search::normalize"]
  n33["thread-search::is_search_whitespace"]
  n4 --> n0
  n7 --> n1
  n7 --> n2
  n7 --> n10
  n7 --> n14
  n7 --> n16
  n7 --> n17
  n7 --> n27
  n7 --> n28
  n7 --> n29
  n7 --> n31
  n7 --> n32
  n8 --> n1
  n8 --> n2
  n8 --> n10
  n8 --> n13
  n8 --> n16
  n8 --> n27
  n8 --> n28
  n8 --> n30
  n9 --> n1
  n9 --> n2
  n9 --> n11
  n9 --> n23
  n9 --> n27
  n10 --> n11
  n10 --> n23
  n10 --> n24
  n10 --> n25
  n11 --> n12
  n11 --> n19
  n11 --> n22
  n12 --> n20
  n13 --> n15
  n14 --> n13
  n14 --> n32
  n14 --> n33
  n20 --> n3
  n20 --> n21
  n26 --> n4
```

</details>

<details><summary>Functions 21–33: 15 direct edges</summary>

```mermaid
flowchart TD
  n0["store::atomic::AtomicPublisher::replace"]
  n1["thread-search::valid_session_filter"]
  n2["thread-search::validate_session_id"]
  n3["thread-search::publish_index"]
  n4["thread-search::same_projection"]
  n5["thread-search::decode_index"]
  n6["thread-search::digest_entries"]
  n7["thread-search::encode_cursor"]
  n8["thread-search::decode_signed_cursor"]
  n9["thread-search::decode_cursor"]
  n10["thread-search::decode_list_cursor"]
  n11["thread-search::valid_sha256_label"]
  n12["thread-search::validate_cursor_scope"]
  n13["thread-search::hex_digest"]
  n14["thread-search::normalize"]
  n15["thread-search::is_search_whitespace"]
  n3 --> n0
  n3 --> n6
  n5 --> n2
  n5 --> n6
  n8 --> n13
  n9 --> n1
  n9 --> n2
  n9 --> n8
  n9 --> n11
  n9 --> n14
  n10 --> n1
  n10 --> n2
  n10 --> n8
  n10 --> n11
  n14 --> n15
```

</details>

## Call sites

Includes test functions (marked in declarations). Receiver-type-required sites need type analysis/manual tracing. Calls in closures are attributed to their enclosing function; their occurrence here does not mean the closure executes immediately.

| Caller | Callee expression | Source lines | Target / classification |
|---|---|---|---|
| `list_threads` | `ThreadSearchAuthority::open(root)?.list_threads` | [82](../../src/lib.rs#L82) | receiver-type-required |
| `list_threads` | `ThreadSearchAuthority::open` | [82](../../src/lib.rs#L82) | [thread-search::ThreadSearchAuthority::open](../../src/lib.rs#L155) |
| `open` | `Ok` | [156](../../src/lib.rs#L156) | external-constructor-callback-or-unresolved |
| `open` | `ThreadStore::open` | [157](../../src/lib.rs#L157) | [store::folder::ThreadStore::open](../../../store/src/folder.rs#L48) |
| `open` | `Arc::new` | [158](../../src/lib.rs#L158), [159](../../src/lib.rs#L159) | external-constructor-callback-or-unresolved |
| `open` | `SearchMetrics::default` | [158](../../src/lib.rs#L158) | external-constructor-callback-or-unresolved |
| `open` | `Mutex::new` | [159](../../src/lib.rs#L159) | external-constructor-callback-or-unresolved |
| `open` | `HashMap::new` | [159](../../src/lib.rs#L159) | external-constructor-callback-or-unresolved |
| `reset_metrics` | `self.metrics.ledger_reads.store` | [165](../../src/lib.rs#L165) | receiver-type-required |
| `reset_metrics` | `self.metrics.events_decoded.store` | [166](../../src/lib.rs#L166) | receiver-type-required |
| `reset_metrics` | `self.metrics.body_fallbacks.store` | [167](../../src/lib.rs#L167) | receiver-type-required |
| `reset_metrics` | `self.metrics.index_repairs.store` | [168](../../src/lib.rs#L168) | receiver-type-required |
| `metrics` | `self.metrics.ledger_reads.load` | [175](../../src/lib.rs#L175) | receiver-type-required |
| `metrics` | `self.metrics.events_decoded.load` | [176](../../src/lib.rs#L176) | receiver-type-required |
| `metrics` | `self.metrics.body_fallbacks.load` | [177](../../src/lib.rs#L177) | receiver-type-required |
| `metrics` | `self.metrics.index_repairs.load` | [178](../../src/lib.rs#L178) | receiver-type-required |
| `search` | `validate_request` | [186](../../src/lib.rs#L186) | [thread-search::validate_request](../../src/lib.rs#L551) |
| `search` | `normalize` | [187](../../src/lib.rs#L187) | [thread-search::normalize](../../src/lib.rs#L909) |
| `search` | `NamedLock::exclusive` | [188](../../src/lib.rs#L188) | [store::platform::NamedLock::exclusive](../../../store/src/platform.rs#L103) |
| `search` | `self.store.root().join` | [188](../../src/lib.rs#L188), [189](../../src/lib.rs#L189), [190](../../src/lib.rs#L190) | receiver-type-required |
| `search` | `self.store.root` | [188](../../src/lib.rs#L188), [189](../../src/lib.rs#L189), [190](../../src/lib.rs#L190) | receiver-type-required |
| `search` | `NamedLock::shared` | [189](../../src/lib.rs#L189), [190](../../src/lib.rs#L190) | [store::platform::NamedLock::shared](../../../store/src/platform.rs#L99) |
| `search` | `self.scan_and_repair_indices` | [191](../../src/lib.rs#L191) | [thread-search::ThreadSearchAuthority::scan_and_repair_indices](../../src/lib.rs#L348) |
| `search` | `entries             .into_iter()             .filter(&#124;entry&#124; {                 request                     .session_filter                     .as_ref()                     .is_none_or(&#124;filter&#124; &entry.session_id == filter)             })             .filter(&#124;entry&#124; visibility_includes(request.visibility, entry.archived))             .collect::<Vec<_>>` | [192](../../src/lib.rs#L192) | receiver-type-required |
| `search` | `entries             .into_iter()             .filter(&#124;entry&#124; {                 request                     .session_filter                     .as_ref()                     .is_none_or(&#124;filter&#124; &entry.session_id == filter)             })             .filter` | [192](../../src/lib.rs#L192) | receiver-type-required |
| `search` | `entries             .into_iter()             .filter` | [192](../../src/lib.rs#L192) | receiver-type-required |
| `search` | `entries             .into_iter` | [192](../../src/lib.rs#L192) | receiver-type-required |
| `search` | `request                     .session_filter                     .as_ref()                     .is_none_or` | [195](../../src/lib.rs#L195) | receiver-type-required |
| `search` | `request                     .session_filter                     .as_ref` | [195](../../src/lib.rs#L195) | receiver-type-required |
| `search` | `visibility_includes` | [200](../../src/lib.rs#L200) | [thread-search::visibility_includes](../../src/lib.rs#L574) |
| `search` | `digest_entries` | [202](../../src/lib.rs#L202) | [thread-search::digest_entries](../../src/lib.rs#L800) |
| `search` | `scoped             .into_iter()             .filter_map(&#124;entry&#124; rank(entry, &normalized_query))             .collect::<Vec<_>>` | [204](../../src/lib.rs#L204) | receiver-type-required |
| `search` | `scoped             .into_iter()             .filter_map` | [204](../../src/lib.rs#L204) | receiver-type-required |
| `search` | `scoped             .into_iter` | [204](../../src/lib.rs#L204) | receiver-type-required |
| `search` | `rank` | [206](../../src/lib.rs#L206) | [thread-search::rank](../../src/lib.rs#L579) |
| `search` | `ranked.sort_by` | [208](../../src/lib.rs#L208) | receiver-type-required |
| `search` | `right                 .score                 .cmp(&left.score)                 .then_with` | [209](../../src/lib.rs#L209) | receiver-type-required |
| `search` | `right                 .score                 .cmp` | [209](../../src/lib.rs#L209) | receiver-type-required |
| `search` | `left.session_id.as_bytes().cmp` | [212](../../src/lib.rs#L212) | receiver-type-required |
| `search` | `left.session_id.as_bytes` | [212](../../src/lib.rs#L212) | receiver-type-required |
| `search` | `right.session_id.as_bytes` | [212](../../src/lib.rs#L212) | receiver-type-required |
| `search` | `decode_cursor` | [216](../../src/lib.rs#L216) | [thread-search::decode_cursor](../../src/lib.rs#L845) |
| `search` | `validate_cursor_scope` | [217](../../src/lib.rs#L217) | [thread-search::validate_cursor_scope](../../src/lib.rs#L887) |
| `search` | `ranked                 .iter()                 .position(&#124;candidate&#124; {                     candidate.session_id == cursor.session_id && candidate.score == cursor.score                 })                 .ok_or` | [218](../../src/lib.rs#L218) | receiver-type-required |
| `search` | `ranked                 .iter()                 .position` | [218](../../src/lib.rs#L218) | receiver-type-required |
| `search` | `ranked                 .iter` | [218](../../src/lib.rs#L218) | receiver-type-required |
| `search` | `start.saturating_add(request.limit).min` | [228](../../src/lib.rs#L228) | receiver-type-required |
| `search` | `start.saturating_add` | [228](../../src/lib.rs#L228) | receiver-type-required |
| `search` | `ranked.len` | [228](../../src/lib.rs#L228), [230](../../src/lib.rs#L230) | receiver-type-required |
| `search` | `ranked[start..end].to_vec` | [229](../../src/lib.rs#L229) | receiver-type-required |
| `search` | `(!reached_end)             .then(&#124;&#124; {                 let last = results.last().ok_or(SearchError::CursorPosition)?;                 encode_cursor(&CursorBody {                     v: FORMAT,                     session_filter: request.session_filter.clone(),                     visibility: request.visibility,                     normalized_query: normalized_query.clone(),                     catalog_digest: catalog_digest.clone(),                     score: last.score,                     session_id: last.session_id.clone(),                 })             })             .transpose` | [231](../../src/lib.rs#L231) | receiver-type-required |
| `search` | `(!reached_end)             .then` | [231](../../src/lib.rs#L231) | receiver-type-required |
| `search` | `results.last().ok_or` | [233](../../src/lib.rs#L233) | receiver-type-required |
| `search` | `results.last` | [233](../../src/lib.rs#L233) | receiver-type-required |
| `search` | `encode_cursor` | [234](../../src/lib.rs#L234) | [thread-search::encode_cursor](../../src/lib.rs#L806) |
| `search` | `request.session_filter.clone` | [236](../../src/lib.rs#L236) | receiver-type-required |
| `search` | `normalized_query.clone` | [238](../../src/lib.rs#L238) | receiver-type-required |
| `search` | `catalog_digest.clone` | [239](../../src/lib.rs#L239) | receiver-type-required |
| `search` | `last.session_id.clone` | [241](../../src/lib.rs#L241) | receiver-type-required |
| `search` | `Ok` | [245](../../src/lib.rs#L245) | external-constructor-callback-or-unresolved |
| `list_threads` | `validate_filter_and_limit` | [260](../../src/lib.rs#L260) | [thread-search::validate_filter_and_limit](../../src/lib.rs#L538) |
| `list_threads` | `request.session_filter.as_deref` | [260](../../src/lib.rs#L260) | receiver-type-required |
| `list_threads` | `NamedLock::exclusive` | [261](../../src/lib.rs#L261) | [store::platform::NamedLock::exclusive](../../../store/src/platform.rs#L103) |
| `list_threads` | `self.store.root().join` | [261](../../src/lib.rs#L261), [262](../../src/lib.rs#L262), [263](../../src/lib.rs#L263) | receiver-type-required |
| `list_threads` | `self.store.root` | [261](../../src/lib.rs#L261), [262](../../src/lib.rs#L262), [263](../../src/lib.rs#L263) | receiver-type-required |
| `list_threads` | `NamedLock::shared` | [262](../../src/lib.rs#L262), [263](../../src/lib.rs#L263) | [store::platform::NamedLock::shared](../../../store/src/platform.rs#L99) |
| `list_threads` | `self.scan_and_repair_indices` | [264](../../src/lib.rs#L264) | [thread-search::ThreadSearchAuthority::scan_and_repair_indices](../../src/lib.rs#L348) |
| `list_threads` | `entries             .into_iter()             .filter(&#124;entry&#124; {                 request                     .session_filter                     .as_ref()                     .is_none_or(&#124;filter&#124; &entry.session_id == filter)             })             .filter(&#124;entry&#124; visibility_includes(request.visibility, entry.archived))             .collect::<Vec<_>>` | [265](../../src/lib.rs#L265) | receiver-type-required |
| `list_threads` | `entries             .into_iter()             .filter(&#124;entry&#124; {                 request                     .session_filter                     .as_ref()                     .is_none_or(&#124;filter&#124; &entry.session_id == filter)             })             .filter` | [265](../../src/lib.rs#L265) | receiver-type-required |
| `list_threads` | `entries             .into_iter()             .filter` | [265](../../src/lib.rs#L265) | receiver-type-required |
| `list_threads` | `entries             .into_iter` | [265](../../src/lib.rs#L265) | receiver-type-required |
| `list_threads` | `request                     .session_filter                     .as_ref()                     .is_none_or` | [268](../../src/lib.rs#L268) | receiver-type-required |
| `list_threads` | `request                     .session_filter                     .as_ref` | [268](../../src/lib.rs#L268) | receiver-type-required |
| `list_threads` | `visibility_includes` | [273](../../src/lib.rs#L273) | [thread-search::visibility_includes](../../src/lib.rs#L574) |
| `list_threads` | `digest_entries` | [275](../../src/lib.rs#L275) | [thread-search::digest_entries](../../src/lib.rs#L800) |
| `list_threads` | `scoped.sort_by` | [277](../../src/lib.rs#L277) | receiver-type-required |
| `list_threads` | `right                 .updated_at                 .cmp(&left.updated_at)                 .then_with` | [278](../../src/lib.rs#L278) | receiver-type-required |
| `list_threads` | `right                 .updated_at                 .cmp` | [278](../../src/lib.rs#L278) | receiver-type-required |
| `list_threads` | `left.session_id.as_bytes().cmp` | [281](../../src/lib.rs#L281) | receiver-type-required |
| `list_threads` | `left.session_id.as_bytes` | [281](../../src/lib.rs#L281) | receiver-type-required |
| `list_threads` | `right.session_id.as_bytes` | [281](../../src/lib.rs#L281) | receiver-type-required |
| `list_threads` | `decode_list_cursor` | [285](../../src/lib.rs#L285) | [thread-search::decode_list_cursor](../../src/lib.rs#L863) |
| `list_threads` | `Err` | [289](../../src/lib.rs#L289), [292](../../src/lib.rs#L292) | external-constructor-callback-or-unresolved |
| `list_threads` | `scoped                 .iter()                 .position(&#124;candidate&#124; {                     candidate.session_id == cursor.session_id                         && candidate.updated_at == cursor.updated_at                 })                 .ok_or` | [294](../../src/lib.rs#L294) | receiver-type-required |
| `list_threads` | `scoped                 .iter()                 .position` | [294](../../src/lib.rs#L294) | receiver-type-required |
| `list_threads` | `scoped                 .iter` | [294](../../src/lib.rs#L294) | receiver-type-required |
| `list_threads` | `start.saturating_add(request.limit).min` | [306](../../src/lib.rs#L306) | receiver-type-required |
| `list_threads` | `start.saturating_add` | [306](../../src/lib.rs#L306) | receiver-type-required |
| `list_threads` | `scoped.len` | [306](../../src/lib.rs#L306), [317](../../src/lib.rs#L317) | receiver-type-required |
| `list_threads` | `scoped[start..end]             .iter()             .map(&#124;entry&#124; ThreadSummary {                 session_id: entry.session_id.clone(),                 title: entry.title.clone(),                 updated_at: entry.updated_at.clone(),                 archived: entry.archived,                 as_of_seq: entry.as_of_seq,             })             .collect::<Vec<_>>` | [307](../../src/lib.rs#L307) | receiver-type-required |
| `list_threads` | `scoped[start..end]             .iter()             .map` | [307](../../src/lib.rs#L307) | receiver-type-required |
| `list_threads` | `scoped[start..end]             .iter` | [307](../../src/lib.rs#L307) | receiver-type-required |
| `list_threads` | `entry.session_id.clone` | [310](../../src/lib.rs#L310) | receiver-type-required |
| `list_threads` | `entry.title.clone` | [311](../../src/lib.rs#L311) | receiver-type-required |
| `list_threads` | `entry.updated_at.clone` | [312](../../src/lib.rs#L312) | receiver-type-required |
| `list_threads` | `(end < scoped.len())             .then(&#124;&#124; {                 let last = items.last().ok_or(SearchError::CursorPosition)?;                 encode_cursor(&ListCursorBody {                     v: FORMAT,                     session_filter: request.session_filter.clone(),                     visibility: request.visibility,                     catalog_digest: catalog_digest.clone(),                     updated_at: last.updated_at.clone(),                     session_id: last.session_id.clone(),                 })             })             .transpose` | [317](../../src/lib.rs#L317) | receiver-type-required |
| `list_threads` | `(end < scoped.len())             .then` | [317](../../src/lib.rs#L317) | receiver-type-required |
| `list_threads` | `items.last().ok_or` | [319](../../src/lib.rs#L319) | receiver-type-required |
| `list_threads` | `items.last` | [319](../../src/lib.rs#L319) | receiver-type-required |
| `list_threads` | `encode_cursor` | [320](../../src/lib.rs#L320) | [thread-search::encode_cursor](../../src/lib.rs#L806) |
| `list_threads` | `request.session_filter.clone` | [322](../../src/lib.rs#L322) | receiver-type-required |
| `list_threads` | `catalog_digest.clone` | [324](../../src/lib.rs#L324) | receiver-type-required |
| `list_threads` | `last.updated_at.clone` | [325](../../src/lib.rs#L325) | receiver-type-required |
| `list_threads` | `last.session_id.clone` | [326](../../src/lib.rs#L326) | receiver-type-required |
| `list_threads` | `Ok` | [330](../../src/lib.rs#L330) | external-constructor-callback-or-unresolved |
| `rebuild_index` | `NamedLock::exclusive` | [337](../../src/lib.rs#L337) | [store::platform::NamedLock::exclusive](../../../store/src/platform.rs#L103) |
| `rebuild_index` | `self.store.root().join` | [337](../../src/lib.rs#L337), [338](../../src/lib.rs#L338), [339](../../src/lib.rs#L339) | receiver-type-required |
| `rebuild_index` | `self.store.root` | [337](../../src/lib.rs#L337), [338](../../src/lib.rs#L338), [339](../../src/lib.rs#L339) | receiver-type-required |
| `rebuild_index` | `NamedLock::shared` | [338](../../src/lib.rs#L338), [339](../../src/lib.rs#L339) | [store::platform::NamedLock::shared](../../../store/src/platform.rs#L99) |
| `rebuild_index` | `self.scan_sources_cached` | [340](../../src/lib.rs#L340) | [thread-search::ThreadSearchAuthority::scan_sources_cached](../../src/lib.rs#L387) |
| `rebuild_index` | `scanned.into_iter().map(&#124;s&#124; s.entry).collect` | [341](../../src/lib.rs#L341) | receiver-type-required |
| `rebuild_index` | `scanned.into_iter().map` | [341](../../src/lib.rs#L341) | receiver-type-required |
| `rebuild_index` | `scanned.into_iter` | [341](../../src/lib.rs#L341) | receiver-type-required |
| `rebuild_index` | `publish_index` | [343](../../src/lib.rs#L343) | [thread-search::publish_index](../../src/lib.rs#L742) |
| `rebuild_index` | `digest_entries` | [345](../../src/lib.rs#L345) | [thread-search::digest_entries](../../src/lib.rs#L800) |
| `scan_and_repair_indices` | `self.scan_sources_cached` | [349](../../src/lib.rs#L349) | [thread-search::ThreadSearchAuthority::scan_sources_cached](../../src/lib.rs#L387) |
| `scan_and_repair_indices` | `IndexUse::default` | [350](../../src/lib.rs#L350) | external-constructor-callback-or-unresolved |
| `scan_and_repair_indices` | `Vec::with_capacity` | [351](../../src/lib.rs#L351) | external-constructor-callback-or-unresolved |
| `scan_and_repair_indices` | `sources.len` | [351](../../src/lib.rs#L351) | receiver-type-required |
| `scan_and_repair_indices` | `std::fs::remove_file` | [354](../../src/lib.rs#L354) | external-constructor-callback-or-unresolved |
| `scan_and_repair_indices` | `source.folder.join` | [354](../../src/lib.rs#L354), [355](../../src/lib.rs#L355) | receiver-type-required |
| `scan_and_repair_indices` | `fs::read` | [356](../../src/lib.rs#L356) | external-constructor-callback-or-unresolved |
| `scan_and_repair_indices` | `decode_index` | [357](../../src/lib.rs#L357) | [thread-search::decode_index](../../src/lib.rs#L765) |
| `scan_and_repair_indices` | `same_projection` | [358](../../src/lib.rs#L358) | [thread-search::same_projection](../../src/lib.rs#L756) |
| `scan_and_repair_indices` | `usable.push` | [361](../../src/lib.rs#L361), [382](../../src/lib.rs#L382) | receiver-type-required |
| `scan_and_repair_indices` | `error.kind` | [371](../../src/lib.rs#L371) | receiver-type-required |
| `scan_and_repair_indices` | `self.metrics.index_repairs.fetch_add` | [378](../../src/lib.rs#L378) | receiver-type-required |
| `scan_and_repair_indices` | `publish_index(&source).is_err` | [379](../../src/lib.rs#L379) | receiver-type-required |
| `scan_and_repair_indices` | `publish_index` | [379](../../src/lib.rs#L379) | [thread-search::publish_index](../../src/lib.rs#L742) |
| `scan_and_repair_indices` | `Ok` | [384](../../src/lib.rs#L384) | external-constructor-callback-or-unresolved |
| `scan_sources_cached` | `self.store.root` | [388](../../src/lib.rs#L388) | receiver-type-required |
| `scan_sources_cached` | `Vec::new` | [389](../../src/lib.rs#L389) | external-constructor-callback-or-unresolved |
| `scan_sources_cached` | `HashSet::new` | [390](../../src/lib.rs#L390), [391](../../src/lib.rs#L391) | external-constructor-callback-or-unresolved |
| `scan_sources_cached` | `fs::read_dir(root.join(area))?.collect::<Result<Vec<_>, _>>` | [393](../../src/lib.rs#L393) | receiver-type-required |
| `scan_sources_cached` | `fs::read_dir` | [393](../../src/lib.rs#L393) | external-constructor-callback-or-unresolved |
| `scan_sources_cached` | `root.join` | [393](../../src/lib.rs#L393) | receiver-type-required |
| `scan_sources_cached` | `folders.sort_by_key` | [394](../../src/lib.rs#L394) | receiver-type-required |
| `scan_sources_cached` | `folder.file_type()?.is_dir` | [396](../../src/lib.rs#L396) | receiver-type-required |
| `scan_sources_cached` | `folder.file_type` | [396](../../src/lib.rs#L396) | receiver-type-required |
| `scan_sources_cached` | `folder.file_name().to_string_lossy().into_owned` | [399](../../src/lib.rs#L399) | receiver-type-required |
| `scan_sources_cached` | `folder.file_name().to_string_lossy` | [399](../../src/lib.rs#L399) | receiver-type-required |
| `scan_sources_cached` | `folder.file_name` | [399](../../src/lib.rs#L399) | receiver-type-required |
| `scan_sources_cached` | `validate_session_id` | [400](../../src/lib.rs#L400) | [thread-search::validate_session_id](../../src/lib.rs#L734) |
| `scan_sources_cached` | `identities.insert` | [401](../../src/lib.rs#L401) | receiver-type-required |
| `scan_sources_cached` | `session_id.clone` | [401](../../src/lib.rs#L401), [406](../../src/lib.rs#L406), [407](../../src/lib.rs#L407) | receiver-type-required |
| `scan_sources_cached` | `Err` | [402](../../src/lib.rs#L402), [413](../../src/lib.rs#L413) | external-constructor-callback-or-unresolved |
| `scan_sources_cached` | `SearchError::SourceCorrupt` | [402](../../src/lib.rs#L402) | external-constructor-callback-or-unresolved |
| `scan_sources_cached` | `seen_keys.insert` | [406](../../src/lib.rs#L406) | receiver-type-required |
| `scan_sources_cached` | `self.scan_session_cached` | [407](../../src/lib.rs#L407) | [thread-search::ThreadSearchAuthority::scan_session_cached](../../src/lib.rs#L430) |
| `scan_sources_cached` | `folder.path` | [407](../../src/lib.rs#L407) | receiver-type-required |
| `scan_sources_cached` | `scanned_list.push` | [408](../../src/lib.rs#L408) | receiver-type-required |
| `scan_sources_cached` | `note_skipped` | [409](../../src/lib.rs#L409), [411](../../src/lib.rs#L411) | [thread-search::note_skipped](../../src/lib.rs#L612) |
| `scan_sources_cached` | `error.kind` | [410](../../src/lib.rs#L410) | receiver-type-required |
| `scan_sources_cached` | `self.scan_cache             .lock()             .unwrap_or_else(std::sync::PoisonError::into_inner)             .retain` | [417](../../src/lib.rs#L417) | receiver-type-required |
| `scan_sources_cached` | `self.scan_cache             .lock()             .unwrap_or_else` | [417](../../src/lib.rs#L417) | receiver-type-required |
| `scan_sources_cached` | `self.scan_cache             .lock` | [417](../../src/lib.rs#L417) | receiver-type-required |
| `scan_sources_cached` | `seen_keys.contains` | [420](../../src/lib.rs#L420) | receiver-type-required |
| `scan_sources_cached` | `scanned_list.sort_by` | [421](../../src/lib.rs#L421) | receiver-type-required |
| `scan_sources_cached` | `left.entry                 .session_id                 .as_bytes()                 .cmp` | [422](../../src/lib.rs#L422) | receiver-type-required |
| `scan_sources_cached` | `left.entry                 .session_id                 .as_bytes` | [422](../../src/lib.rs#L422) | receiver-type-required |
| `scan_sources_cached` | `right.entry.session_id.as_bytes` | [425](../../src/lib.rs#L425) | receiver-type-required |
| `scan_sources_cached` | `Ok` | [427](../../src/lib.rs#L427) | external-constructor-callback-or-unresolved |
| `scan_session_cached` | `self.metrics.ledger_reads.fetch_add` | [436](../../src/lib.rs#L436) | receiver-type-required |
| `scan_session_cached` | `fs::read` | [437](../../src/lib.rs#L437) | external-constructor-callback-or-unresolved |
| `scan_session_cached` | `folder.join` | [437](../../src/lib.rs#L437) | receiver-type-required |
| `scan_session_cached` | `self.scan_cache                     .lock()                     .unwrap_or_else(std::sync::PoisonError::into_inner)                     .remove` | [440](../../src/lib.rs#L440), [484](../../src/lib.rs#L484) | receiver-type-required |
| `scan_session_cached` | `self.scan_cache                     .lock()                     .unwrap_or_else` | [440](../../src/lib.rs#L440), [470](../../src/lib.rs#L470), [484](../../src/lib.rs#L484) | receiver-type-required |
| `scan_session_cached` | `self.scan_cache                     .lock` | [440](../../src/lib.rs#L440), [470](../../src/lib.rs#L470), [484](../../src/lib.rs#L484) | receiver-type-required |
| `scan_session_cached` | `Err` | [444](../../src/lib.rs#L444), [488](../../src/lib.rs#L488) | external-constructor-callback-or-unresolved |
| `scan_session_cached` | `error.into` | [444](../../src/lib.rs#L444) | receiver-type-required |
| `scan_session_cached` | `Sha256::digest(&bytes).into` | [447](../../src/lib.rs#L447) | receiver-type-required |
| `scan_session_cached` | `Sha256::digest` | [447](../../src/lib.rs#L447) | external-constructor-callback-or-unresolved |
| `scan_session_cached` | `session_id.clone` | [448](../../src/lib.rs#L448) | receiver-type-required |
| `scan_session_cached` | `self                 .scan_cache                 .lock()                 .unwrap_or_else` | [450](../../src/lib.rs#L450) | receiver-type-required |
| `scan_session_cached` | `self                 .scan_cache                 .lock` | [450](../../src/lib.rs#L450) | receiver-type-required |
| `scan_session_cached` | `cache.get` | [454](../../src/lib.rs#L454) | receiver-type-required |
| `scan_session_cached` | `hit.entry.clone` | [457](../../src/lib.rs#L457) | receiver-type-required |
| `scan_session_cached` | `folder.to_path_buf` | [458](../../src/lib.rs#L458) | receiver-type-required |
| `scan_session_cached` | `Ok` | [459](../../src/lib.rs#L459), [481](../../src/lib.rs#L481) | external-constructor-callback-or-unresolved |
| `scan_session_cached` | `hit.visible_texts_rev.clone` | [461](../../src/lib.rs#L461) | receiver-type-required |
| `scan_session_cached` | `decode_session_ledger` | [467](../../src/lib.rs#L467) | [thread-search::decode_session_ledger](../../src/lib.rs#L626) |
| `scan_session_cached` | `self.scan_cache                     .lock()                     .unwrap_or_else(std::sync::PoisonError::into_inner)                     .insert` | [470](../../src/lib.rs#L470) | receiver-type-required |
| `scan_session_cached` | `scanned.entry.clone` | [477](../../src/lib.rs#L477) | receiver-type-required |
| `scan_session_cached` | `scanned.visible_texts_rev.clone` | [478](../../src/lib.rs#L478) | receiver-type-required |
| `validate_filter_and_limit` | `session_filter.is_some_and` | [542](../../src/lib.rs#L542) | receiver-type-required |
| `validate_filter_and_limit` | `valid_session_filter` | [542](../../src/lib.rs#L542) | [thread-search::valid_session_filter](../../src/lib.rs#L565) |
| `validate_filter_and_limit` | `Err` | [543](../../src/lib.rs#L543), [546](../../src/lib.rs#L546) | external-constructor-callback-or-unresolved |
| `validate_filter_and_limit` | `(1..=MAX_PAGE_SIZE).contains` | [545](../../src/lib.rs#L545) | receiver-type-required |
| `validate_filter_and_limit` | `Ok` | [548](../../src/lib.rs#L548) | external-constructor-callback-or-unresolved |
| `validate_request` | `validate_filter_and_limit` | [552](../../src/lib.rs#L552) | [thread-search::validate_filter_and_limit](../../src/lib.rs#L538) |
| `validate_request` | `request.session_filter.as_deref` | [552](../../src/lib.rs#L552) | receiver-type-required |
| `validate_request` | `request.query.len` | [553](../../src/lib.rs#L553) | receiver-type-required |
| `validate_request` | `request             .query             .chars()             .any` | [554](../../src/lib.rs#L554) | receiver-type-required |
| `validate_request` | `request             .query             .chars` | [554](../../src/lib.rs#L554) | receiver-type-required |
| `validate_request` | `value.is_control` | [557](../../src/lib.rs#L557) | receiver-type-required |
| `validate_request` | `is_search_whitespace` | [557](../../src/lib.rs#L557) | [thread-search::is_search_whitespace](../../src/lib.rs#L930) |
| `validate_request` | `normalize(&request.query).is_empty` | [558](../../src/lib.rs#L558) | receiver-type-required |
| `validate_request` | `normalize` | [558](../../src/lib.rs#L558) | [thread-search::normalize](../../src/lib.rs#L909) |
| `validate_request` | `Err` | [560](../../src/lib.rs#L560) | external-constructor-callback-or-unresolved |
| `validate_request` | `Ok` | [562](../../src/lib.rs#L562) | external-constructor-callback-or-unresolved |
| `valid_session_filter` | `value.is_empty` | [566](../../src/lib.rs#L566) | receiver-type-required |
| `valid_session_filter` | `value.len` | [567](../../src/lib.rs#L567) | receiver-type-required |
| `valid_session_filter` | `value.starts_with` | [568](../../src/lib.rs#L568) | receiver-type-required |
| `valid_session_filter` | `value             .bytes()             .all` | [569](../../src/lib.rs#L569) | receiver-type-required |
| `valid_session_filter` | `value             .bytes` | [569](../../src/lib.rs#L569) | receiver-type-required |
| `valid_session_filter` | `byte.is_ascii_alphanumeric` | [571](../../src/lib.rs#L571) | receiver-type-required |
| `rank` | `entry.normalized_title.as_deref` | [580](../../src/lib.rs#L580) | receiver-type-required |
| `rank` | `normalized.starts_with` | [583](../../src/lib.rs#L583) | receiver-type-required |
| `rank` | `query.split(' ').all` | [585](../../src/lib.rs#L585) | receiver-type-required |
| `rank` | `query.split` | [585](../../src/lib.rs#L585) | receiver-type-required |
| `rank` | `normalized.contains` | [585](../../src/lib.rs#L585) | receiver-type-required |
| `rank` | `Some` | [590](../../src/lib.rs#L590) | external-constructor-callback-or-unresolved |
| `rank` | `entry.title.expect` | [592](../../src/lib.rs#L592) | receiver-type-required |
| `SKIPPED_SESSIONS` | `std::sync::atomic::AtomicU64::new` | [604](../../src/lib.rs#L604) | external-constructor-callback-or-unresolved |
| `skipped_sessions` | `SKIPPED_SESSIONS.load` | [609](../../src/lib.rs#L609) | receiver-type-required |
| `note_skipped` | `SKIPPED_SESSIONS.fetch_add` | [615](../../src/lib.rs#L615) | receiver-type-required |
| `note_skipped` | `LOGGED         .get_or_init(Default::default)         .lock()         .unwrap_or_else(std::sync::PoisonError::into_inner)         .insert` | [616](../../src/lib.rs#L616) | receiver-type-required |
| `note_skipped` | `LOGGED         .get_or_init(Default::default)         .lock()         .unwrap_or_else` | [616](../../src/lib.rs#L616) | receiver-type-required |
| `note_skipped` | `LOGGED         .get_or_init(Default::default)         .lock` | [616](../../src/lib.rs#L616) | receiver-type-required |
| `note_skipped` | `LOGGED         .get_or_init` | [616](../../src/lib.rs#L616) | receiver-type-required |
| `note_skipped` | `session_id.to_owned` | [620](../../src/lib.rs#L620) | receiver-type-required |
| `LOGGED` | `std::sync::OnceLock::new` | [614](../../src/lib.rs#L614) | external-constructor-callback-or-unresolved |
| `decode_session_ledger` | `scan_valid_prefix` | [633](../../src/lib.rs#L633) | [store::tail::scan_valid_prefix](../../../store/src/tail.rs#L37) |
| `decode_session_ledger` | `scan.projection.as_ref` | [634](../../src/lib.rs#L634) | receiver-type-required |
| `decode_session_ledger` | `metrics             .events_decoded             .fetch_add` | [635](../../src/lib.rs#L635) | receiver-type-required |
| `decode_session_ledger` | `projection.events.len` | [637](../../src/lib.rs#L637) | receiver-type-required |
| `decode_session_ledger` | `usize::try_from(scan.valid_bytes)         .map_err` | [639](../../src/lib.rs#L639) | receiver-type-required |
| `decode_session_ledger` | `usize::try_from` | [639](../../src/lib.rs#L639) | external-constructor-callback-or-unresolved |
| `decode_session_ledger` | `SearchError::SourceCorrupt` | [640](../../src/lib.rs#L640), [645](../../src/lib.rs#L645), [650](../../src/lib.rs#L650), [653](../../src/lib.rs#L653), [658](../../src/lib.rs#L658), [679](../../src/lib.rs#L679), [693](../../src/lib.rs#L693), [695](../../src/lib.rs#L695) | external-constructor-callback-or-unresolved |
| `decode_session_ledger` | `"valid prefix is too large".to_owned` | [640](../../src/lib.rs#L640) | receiver-type-required |
| `decode_session_ledger` | `bytes         .get(valid_len..)         .is_some_and` | [641](../../src/lib.rs#L641) | receiver-type-required |
| `decode_session_ledger` | `bytes         .get` | [641](../../src/lib.rs#L641) | receiver-type-required |
| `decode_session_ledger` | `tail.contains` | [643](../../src/lib.rs#L643) | receiver-type-required |
| `decode_session_ledger` | `Err` | [645](../../src/lib.rs#L645), [658](../../src/lib.rs#L658) | external-constructor-callback-or-unresolved |
| `decode_session_ledger` | `scan.projection.ok_or_else` | [649](../../src/lib.rs#L649) | receiver-type-required |
| `decode_session_ledger` | `projection.events.first().ok_or_else` | [652](../../src/lib.rs#L652) | receiver-type-required |
| `decode_session_ledger` | `projection.events.first` | [652](../../src/lib.rs#L652) | receiver-type-required |
| `decode_session_ledger` | `genesis.string_field` | [656](../../src/lib.rs#L656) | receiver-type-required |
| `decode_session_ledger` | `Some` | [656](../../src/lib.rs#L656), [700](../../src/lib.rs#L700) | external-constructor-callback-or-unresolved |
| `decode_session_ledger` | `session_id.as_str` | [656](../../src/lib.rs#L656) | receiver-type-required |
| `decode_session_ledger` | `superseded_sequences` | [662](../../src/lib.rs#L662) | [thread-search::superseded_sequences](../../src/lib.rs#L722) |
| `decode_session_ledger` | `projection         .events         .iter()         .rev()         .find(&#124;event&#124; {             matches!(event.kind(), EventKind::Meta)                 && event.string_field("title").is_some()                 && !superseded.contains(&event.seq())         })         .and_then(&#124;event&#124; event.string_field("title"))         .map` | [663](../../src/lib.rs#L663) | receiver-type-required |
| `decode_session_ledger` | `projection         .events         .iter()         .rev()         .find(&#124;event&#124; {             matches!(event.kind(), EventKind::Meta)                 && event.string_field("title").is_some()                 && !superseded.contains(&event.seq())         })         .and_then` | [663](../../src/lib.rs#L663) | receiver-type-required |
| `decode_session_ledger` | `projection         .events         .iter()         .rev()         .find` | [663](../../src/lib.rs#L663) | receiver-type-required |
| `decode_session_ledger` | `projection         .events         .iter()         .rev` | [663](../../src/lib.rs#L663) | receiver-type-required |
| `decode_session_ledger` | `projection         .events         .iter` | [663](../../src/lib.rs#L663) | receiver-type-required |
| `decode_session_ledger` | `event.string_field("title").is_some` | [669](../../src/lib.rs#L669) | receiver-type-required |
| `decode_session_ledger` | `event.string_field` | [669](../../src/lib.rs#L669), [672](../../src/lib.rs#L672), [677](../../src/lib.rs#L677) | receiver-type-required |
| `decode_session_ledger` | `superseded.contains` | [670](../../src/lib.rs#L670), [684](../../src/lib.rs#L684) | receiver-type-required |
| `decode_session_ledger` | `event.seq` | [670](../../src/lib.rs#L670), [684](../../src/lib.rs#L684) | receiver-type-required |
| `decode_session_ledger` | `projection         .events         .last()         .and_then(&#124;event&#124; event.string_field("ts"))         .ok_or_else(&#124;&#124; {             SearchError::SourceCorrupt(format!("session {session_id} tail lacks timestamp"))         })?         .to_owned` | [674](../../src/lib.rs#L674) | receiver-type-required |
| `decode_session_ledger` | `projection         .events         .last()         .and_then(&#124;event&#124; event.string_field("ts"))         .ok_or_else` | [674](../../src/lib.rs#L674) | receiver-type-required |
| `decode_session_ledger` | `projection         .events         .last()         .and_then` | [674](../../src/lib.rs#L674) | receiver-type-required |
| `decode_session_ledger` | `projection         .events         .last` | [674](../../src/lib.rs#L674) | receiver-type-required |
| `decode_session_ledger` | `Vec::new` | [682](../../src/lib.rs#L682) | external-constructor-callback-or-unresolved |
| `decode_session_ledger` | `projection.events.iter().rev` | [683](../../src/lib.rs#L683) | receiver-type-required |
| `decode_session_ledger` | `projection.events.iter` | [683](../../src/lib.rs#L683) | receiver-type-required |
| `decode_session_ledger` | `serde_json::from_slice(             &event                 .raw()                 .canonical_bytes()                 .map_err(&#124;error&#124; SearchError::SourceCorrupt(error.to_string()))?,         )         .map_err` | [689](../../src/lib.rs#L689) | receiver-type-required |
| `decode_session_ledger` | `serde_json::from_slice` | [689](../../src/lib.rs#L689) | external-constructor-callback-or-unresolved |
| `decode_session_ledger` | `event                 .raw()                 .canonical_bytes()                 .map_err` | [690](../../src/lib.rs#L690) | receiver-type-required |
| `decode_session_ledger` | `event                 .raw()                 .canonical_bytes` | [690](../../src/lib.rs#L690) | receiver-type-required |
| `decode_session_ledger` | `event                 .raw` | [690](../../src/lib.rs#L690) | receiver-type-required |
| `decode_session_ledger` | `error.to_string` | [693](../../src/lib.rs#L693), [695](../../src/lib.rs#L695) | receiver-type-required |
| `decode_session_ledger` | `raw.get("content").and_then` | [696](../../src/lib.rs#L696) | receiver-type-required |
| `decode_session_ledger` | `raw.get` | [696](../../src/lib.rs#L696) | receiver-type-required |
| `decode_session_ledger` | `block.get("type").and_then` | [700](../../src/lib.rs#L700) | receiver-type-required |
| `decode_session_ledger` | `block.get` | [700](../../src/lib.rs#L700), [703](../../src/lib.rs#L703) | receiver-type-required |
| `decode_session_ledger` | `block.get("text").and_then` | [703](../../src/lib.rs#L703) | receiver-type-required |
| `decode_session_ledger` | `visible_texts_rev.push` | [704](../../src/lib.rs#L704) | receiver-type-required |
| `decode_session_ledger` | `text.to_owned` | [704](../../src/lib.rs#L704) | receiver-type-required |
| `decode_session_ledger` | `Ok` | [708](../../src/lib.rs#L708) | external-constructor-callback-or-unresolved |
| `decode_session_ledger` | `title.as_deref().map` | [711](../../src/lib.rs#L711) | receiver-type-required |
| `decode_session_ledger` | `title.as_deref` | [711](../../src/lib.rs#L711) | receiver-type-required |
| `decode_session_ledger` | `folder.to_path_buf` | [716](../../src/lib.rs#L716) | receiver-type-required |
| `superseded_sequences` | `BTreeSet::new` | [723](../../src/lib.rs#L723) | external-constructor-callback-or-unresolved |
| `superseded_sequences` | `event.supersedes().map_err` | [725](../../src/lib.rs#L725) | receiver-type-required |
| `superseded_sequences` | `event.supersedes` | [725](../../src/lib.rs#L725) | receiver-type-required |
| `superseded_sequences` | `SearchError::SourceCorrupt` | [726](../../src/lib.rs#L726) | external-constructor-callback-or-unresolved |
| `superseded_sequences` | `superseded.extend` | [728](../../src/lib.rs#L728) | receiver-type-required |
| `superseded_sequences` | `Ok` | [731](../../src/lib.rs#L731) | external-constructor-callback-or-unresolved |
| `validate_session_id` | `Uuid::parse_str(value).map_err` | [735](../../src/lib.rs#L735) | receiver-type-required |
| `validate_session_id` | `Uuid::parse_str` | [735](../../src/lib.rs#L735) | external-constructor-callback-or-unresolved |
| `validate_session_id` | `parsed.hyphenated().to_string` | [736](../../src/lib.rs#L736) | receiver-type-required |
| `validate_session_id` | `parsed.hyphenated` | [736](../../src/lib.rs#L736) | receiver-type-required |
| `validate_session_id` | `value.to_ascii_lowercase` | [736](../../src/lib.rs#L736) | receiver-type-required |
| `validate_session_id` | `Err` | [737](../../src/lib.rs#L737) | external-constructor-callback-or-unresolved |
| `validate_session_id` | `Ok` | [739](../../src/lib.rs#L739) | external-constructor-callback-or-unresolved |
| `publish_index` | `digest_entries` | [745](../../src/lib.rs#L745) | [thread-search::digest_entries](../../src/lib.rs#L800) |
| `publish_index` | `std::slice::from_ref` | [745](../../src/lib.rs#L745) | external-constructor-callback-or-unresolved |
| `publish_index` | `entry.clone` | [746](../../src/lib.rs#L746) | receiver-type-required |
| `publish_index` | `serde_json_canonicalizer::to_vec(&value)         .map_err` | [748](../../src/lib.rs#L748) | receiver-type-required |
| `publish_index` | `serde_json_canonicalizer::to_vec` | [748](../../src/lib.rs#L748) | external-constructor-callback-or-unresolved |
| `publish_index` | `SearchError::Canonical` | [749](../../src/lib.rs#L749) | external-constructor-callback-or-unresolved |
| `publish_index` | `error.to_string` | [749](../../src/lib.rs#L749) | receiver-type-required |
| `publish_index` | `bytes.push` | [750](../../src/lib.rs#L750) | receiver-type-required |
| `publish_index` | `AtomicPublisher::replace` | [751](../../src/lib.rs#L751) | [store::atomic::AtomicPublisher::replace](../../../store/src/atomic.rs#L16) |
| `publish_index` | `entry.folder.join` | [751](../../src/lib.rs#L751), [752](../../src/lib.rs#L752) | receiver-type-required |
| `publish_index` | `std::fs::remove_file` | [752](../../src/lib.rs#L752) | external-constructor-callback-or-unresolved |
| `publish_index` | `Ok` | [753](../../src/lib.rs#L753) | external-constructor-callback-or-unresolved |
| `decode_index` | `bytes         .strip_suffix(b"\n")         .ok_or_else` | [766](../../src/lib.rs#L766) | receiver-type-required |
| `decode_index` | `bytes         .strip_suffix` | [766](../../src/lib.rs#L766) | receiver-type-required |
| `decode_index` | `SearchError::IndexCorrupt` | [768](../../src/lib.rs#L768), [770](../../src/lib.rs#L770), [775](../../src/lib.rs#L775), [777](../../src/lib.rs#L777), [786](../../src/lib.rs#L786), [793](../../src/lib.rs#L793) | external-constructor-callback-or-unresolved |
| `decode_index` | `"index lacks final LF".to_owned` | [768](../../src/lib.rs#L768) | receiver-type-required |
| `decode_index` | `line.contains` | [769](../../src/lib.rs#L769) | receiver-type-required |
| `decode_index` | `Err` | [770](../../src/lib.rs#L770), [777](../../src/lib.rs#L777), [786](../../src/lib.rs#L786), [793](../../src/lib.rs#L793) | external-constructor-callback-or-unresolved |
| `decode_index` | `"index contains multiple lines".to_owned` | [771](../../src/lib.rs#L771) | receiver-type-required |
| `decode_index` | `serde_json::from_slice(line)         .map_err` | [774](../../src/lib.rs#L774) | receiver-type-required |
| `decode_index` | `serde_json::from_slice` | [774](../../src/lib.rs#L774) | external-constructor-callback-or-unresolved |
| `decode_index` | `error.to_string` | [775](../../src/lib.rs#L775), [791](../../src/lib.rs#L791) | receiver-type-required |
| `decode_index` | `"unsupported index format".to_owned` | [778](../../src/lib.rs#L778) | receiver-type-required |
| `decode_index` | `validate_session_id` | [781](../../src/lib.rs#L781) | [thread-search::validate_session_id](../../src/lib.rs#L734) |
| `decode_index` | `index.entry.title.as_deref().map` | [783](../../src/lib.rs#L783) | receiver-type-required |
| `decode_index` | `index.entry.title.as_deref` | [783](../../src/lib.rs#L783) | receiver-type-required |
| `decode_index` | `digest_entries` | [784](../../src/lib.rs#L784) | [thread-search::digest_entries](../../src/lib.rs#L800) |
| `decode_index` | `std::slice::from_ref` | [784](../../src/lib.rs#L784) | external-constructor-callback-or-unresolved |
| `decode_index` | `"index source projection mismatch".to_owned` | [787](../../src/lib.rs#L787) | receiver-type-required |
| `decode_index` | `serde_json_canonicalizer::to_vec(&index)         .map_err` | [790](../../src/lib.rs#L790) | receiver-type-required |
| `decode_index` | `serde_json_canonicalizer::to_vec` | [790](../../src/lib.rs#L790) | external-constructor-callback-or-unresolved |
| `decode_index` | `SearchError::Canonical` | [791](../../src/lib.rs#L791) | external-constructor-callback-or-unresolved |
| `decode_index` | `"index is not canonical JSON".to_owned` | [794](../../src/lib.rs#L794) | receiver-type-required |
| `decode_index` | `Ok` | [797](../../src/lib.rs#L797) | external-constructor-callback-or-unresolved |
| `digest_entries` | `serde_json_canonicalizer::to_vec(&entries)         .map_err` | [801](../../src/lib.rs#L801) | receiver-type-required |
| `digest_entries` | `serde_json_canonicalizer::to_vec` | [801](../../src/lib.rs#L801) | external-constructor-callback-or-unresolved |
| `digest_entries` | `SearchError::Canonical` | [802](../../src/lib.rs#L802) | external-constructor-callback-or-unresolved |
| `digest_entries` | `error.to_string` | [802](../../src/lib.rs#L802) | receiver-type-required |
| `digest_entries` | `Ok` | [803](../../src/lib.rs#L803) | external-constructor-callback-or-unresolved |
| `encode_cursor` | `serde_json_canonicalizer::to_vec(cursor)         .map_err` | [807](../../src/lib.rs#L807) | receiver-type-required |
| `encode_cursor` | `serde_json_canonicalizer::to_vec` | [807](../../src/lib.rs#L807) | external-constructor-callback-or-unresolved |
| `encode_cursor` | `SearchError::Canonical` | [808](../../src/lib.rs#L808) | external-constructor-callback-or-unresolved |
| `encode_cursor` | `error.to_string` | [808](../../src/lib.rs#L808) | receiver-type-required |
| `encode_cursor` | `Ok` | [809](../../src/lib.rs#L809) | external-constructor-callback-or-unresolved |
| `decode_signed_cursor` | `value.split` | [819](../../src/lib.rs#L819) | receiver-type-required |
| `decode_signed_cursor` | `fields.next().ok_or` | [820](../../src/lib.rs#L820), [821](../../src/lib.rs#L821) | receiver-type-required |
| `decode_signed_cursor` | `fields.next` | [820](../../src/lib.rs#L820), [821](../../src/lib.rs#L821), [822](../../src/lib.rs#L822) | receiver-type-required |
| `decode_signed_cursor` | `fields.next().is_some` | [822](../../src/lib.rs#L822) | receiver-type-required |
| `decode_signed_cursor` | `digest.len` | [823](../../src/lib.rs#L823) | receiver-type-required |
| `decode_signed_cursor` | `digest             .bytes()             .all` | [824](../../src/lib.rs#L824) | receiver-type-required |
| `decode_signed_cursor` | `digest             .bytes` | [824](../../src/lib.rs#L824) | receiver-type-required |
| `decode_signed_cursor` | `byte.is_ascii_digit` | [826](../../src/lib.rs#L826) | receiver-type-required |
| `decode_signed_cursor` | `(b'a'..=b'f').contains` | [826](../../src/lib.rs#L826) | receiver-type-required |
| `decode_signed_cursor` | `Err` | [828](../../src/lib.rs#L828), [834](../../src/lib.rs#L834), [840](../../src/lib.rs#L840) | external-constructor-callback-or-unresolved |
| `decode_signed_cursor` | `URL_SAFE_NO_PAD         .decode(encoded)         .map_err` | [830](../../src/lib.rs#L830) | receiver-type-required |
| `decode_signed_cursor` | `URL_SAFE_NO_PAD         .decode` | [830](../../src/lib.rs#L830) | receiver-type-required |
| `decode_signed_cursor` | `URL_SAFE_NO_PAD.encode` | [833](../../src/lib.rs#L833) | receiver-type-required |
| `decode_signed_cursor` | `hex_digest` | [833](../../src/lib.rs#L833) | [thread-search::hex_digest](../../src/lib.rs#L905) |
| `decode_signed_cursor` | `serde_json::from_slice(&bytes).map_err` | [836](../../src/lib.rs#L836) | receiver-type-required |
| `decode_signed_cursor` | `serde_json::from_slice` | [836](../../src/lib.rs#L836) | external-constructor-callback-or-unresolved |
| `decode_signed_cursor` | `serde_json_canonicalizer::to_vec(&cursor).map_err` | [838](../../src/lib.rs#L838) | receiver-type-required |
| `decode_signed_cursor` | `serde_json_canonicalizer::to_vec` | [838](../../src/lib.rs#L838) | external-constructor-callback-or-unresolved |
| `decode_signed_cursor` | `Ok` | [842](../../src/lib.rs#L842) | external-constructor-callback-or-unresolved |
| `decode_cursor` | `decode_signed_cursor` | [846](../../src/lib.rs#L846) | [thread-search::decode_signed_cursor](../../src/lib.rs#L816) |
| `decode_cursor` | `validate_session_id(&cursor.session_id).is_err` | [849](../../src/lib.rs#L849) | receiver-type-required |
| `decode_cursor` | `validate_session_id` | [849](../../src/lib.rs#L849) | [thread-search::validate_session_id](../../src/lib.rs#L734) |
| `decode_cursor` | `cursor             .session_filter             .as_deref()             .is_some_and` | [850](../../src/lib.rs#L850) | receiver-type-required |
| `decode_cursor` | `cursor             .session_filter             .as_deref` | [850](../../src/lib.rs#L850) | receiver-type-required |
| `decode_cursor` | `valid_session_filter` | [853](../../src/lib.rs#L853) | [thread-search::valid_session_filter](../../src/lib.rs#L565) |
| `decode_cursor` | `cursor.normalized_query.is_empty` | [854](../../src/lib.rs#L854) | receiver-type-required |
| `decode_cursor` | `normalize` | [855](../../src/lib.rs#L855) | [thread-search::normalize](../../src/lib.rs#L909) |
| `decode_cursor` | `valid_sha256_label` | [856](../../src/lib.rs#L856) | [thread-search::valid_sha256_label](../../src/lib.rs#L879) |
| `decode_cursor` | `Err` | [858](../../src/lib.rs#L858) | external-constructor-callback-or-unresolved |
| `decode_cursor` | `Ok` | [860](../../src/lib.rs#L860) | external-constructor-callback-or-unresolved |
| `decode_list_cursor` | `decode_signed_cursor` | [864](../../src/lib.rs#L864) | [thread-search::decode_signed_cursor](../../src/lib.rs#L816) |
| `decode_list_cursor` | `validate_session_id(&cursor.session_id).is_err` | [866](../../src/lib.rs#L866) | receiver-type-required |
| `decode_list_cursor` | `validate_session_id` | [866](../../src/lib.rs#L866) | [thread-search::validate_session_id](../../src/lib.rs#L734) |
| `decode_list_cursor` | `cursor             .session_filter             .as_deref()             .is_some_and` | [867](../../src/lib.rs#L867) | receiver-type-required |
| `decode_list_cursor` | `cursor             .session_filter             .as_deref` | [867](../../src/lib.rs#L867) | receiver-type-required |
| `decode_list_cursor` | `valid_session_filter` | [870](../../src/lib.rs#L870) | [thread-search::valid_session_filter](../../src/lib.rs#L565) |
| `decode_list_cursor` | `cursor.updated_at.is_empty` | [871](../../src/lib.rs#L871) | receiver-type-required |
| `decode_list_cursor` | `valid_sha256_label` | [872](../../src/lib.rs#L872) | [thread-search::valid_sha256_label](../../src/lib.rs#L879) |
| `decode_list_cursor` | `Err` | [874](../../src/lib.rs#L874) | external-constructor-callback-or-unresolved |
| `decode_list_cursor` | `Ok` | [876](../../src/lib.rs#L876) | external-constructor-callback-or-unresolved |
| `valid_sha256_label` | `value.len` | [880](../../src/lib.rs#L880) | receiver-type-required |
| `valid_sha256_label` | `value.starts_with` | [881](../../src/lib.rs#L881) | receiver-type-required |
| `valid_sha256_label` | `value[7..]             .bytes()             .all` | [882](../../src/lib.rs#L882) | receiver-type-required |
| `valid_sha256_label` | `value[7..]             .bytes` | [882](../../src/lib.rs#L882) | receiver-type-required |
| `valid_sha256_label` | `byte.is_ascii_digit` | [884](../../src/lib.rs#L884) | receiver-type-required |
| `valid_sha256_label` | `(b'a'..=b'f').contains` | [884](../../src/lib.rs#L884) | receiver-type-required |
| `validate_cursor_scope` | `Err` | [897](../../src/lib.rs#L897), [900](../../src/lib.rs#L900) | external-constructor-callback-or-unresolved |
| `validate_cursor_scope` | `Ok` | [902](../../src/lib.rs#L902) | external-constructor-callback-or-unresolved |
| `normalize` | `String::new` | [910](../../src/lib.rs#L910) | external-constructor-callback-or-unresolved |
| `normalize` | `value.nfkc` | [912](../../src/lib.rs#L912) | receiver-type-required |
| `normalize` | `is_search_whitespace` | [913](../../src/lib.rs#L913) | [thread-search::is_search_whitespace](../../src/lib.rs#L930) |
| `normalize` | `output.is_empty` | [914](../../src/lib.rs#L914) | receiver-type-required |
| `normalize` | `output.push` | [918](../../src/lib.rs#L918), [921](../../src/lib.rs#L921) | receiver-type-required |
| `normalize` | `scalar.is_ascii_uppercase` | [921](../../src/lib.rs#L921) | receiver-type-required |
| `normalize` | `scalar.to_ascii_lowercase` | [922](../../src/lib.rs#L922) | receiver-type-required |
