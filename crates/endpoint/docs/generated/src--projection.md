# endpoint::projection

[Package atlas](index.md) · [Source](../../src/projection.rs)

## Declarations

Visibility is the declaration spelling; trait members and reexports require their enclosing interface. `cfg` is not evaluated.

| Symbol | Kind | Visibility | Test / cfg |
|---|---|---|---|
| [endpoint::projection::ProjectionRead](../../src/projection.rs#L14) | trait_item | `private` |  |
| [endpoint::projection::ProjectionRead::records](../../src/projection.rs#L15) | function_signature_item | `private` |  |
| [endpoint::projection::ProjectionRead::thread_folder](../../src/projection.rs#L16) | function_signature_item | `private` |  |
| [endpoint::projection::EndpointJournal::records](../../src/projection.rs#L19) | function_item | `private` |  |
| [endpoint::projection::EndpointJournal::thread_folder](../../src/projection.rs#L22) | function_item | `private` |  |
| [endpoint::projection::IncrementalJournal](../../src/projection.rs#L26) | struct_item | `private` |  |
| [endpoint::projection::IncrementalJournal::records](../../src/projection.rs#L32) | function_item | `private` |  |
| [endpoint::projection::IncrementalJournal::thread_folder](../../src/projection.rs#L42) | function_item | `private` |  |
| [endpoint::projection::AttemptInfo](../../src/projection.rs#L48) | struct_item | `private` |  |
| [endpoint::projection::EpochInfo](../../src/projection.rs#L56) | struct_item | `private` |  |
| [endpoint::projection::Projector](../../src/projection.rs#L62) | struct_item | `pub` |  |
| [endpoint::projection::AcceptedStreamFrame](../../src/projection.rs#L88) | struct_item | `pub` |  |
| [endpoint::projection::Projector::processed_through](../../src/projection.rs#L105) | function_item | `pub` |  |
| [endpoint::projection::Projector::telemetry_counts](../../src/projection.rs#L111) | function_item | `pub` |  |
| [endpoint::projection::Projector::reconcile](../../src/projection.rs#L115) | function_item | `pub` |  |
| [endpoint::projection::Projector::reconcile_incremental](../../src/projection.rs#L127) | function_item | `pub` |  |
| [endpoint::projection::Projector::reconcile_range](../../src/projection.rs#L139) | function_item | `private` |  |
| [endpoint::projection::Projector::read_only_history](../../src/projection.rs#L176) | function_item | `pub` |  |
| [endpoint::projection::Projector::project_verified_records](../../src/projection.rs#L186) | function_item | `pub` |  |
| [endpoint::projection::Projector::project_incremental_records](../../src/projection.rs#L199) | function_item | `pub(crate)` |  |
| [endpoint::projection::Projector::project_records_inner](../../src/projection.rs#L217) | function_item | `private` |  |
| [endpoint::projection::Projector::project_records_with](../../src/projection.rs#L232) | function_item | `private` |  |
| [endpoint::projection::Projector::read_only_legacy_history](../../src/projection.rs#L294) | function_item | `pub` |  |
| [endpoint::projection::Projector::stream_event](../../src/projection.rs#L304) | function_item | `pub` |  |
| [endpoint::projection::Projector::project](../../src/projection.rs#L365) | function_item | `private` |  |
| [endpoint::projection::Projector::attempt](../../src/projection.rs#L766) | function_item | `private` |  |
| [endpoint::projection::Projector::validate_existing_kernel_slots](../../src/projection.rs#L772) | function_item | `private` |  |
| [endpoint::projection::Projected](../../src/projection.rs#L797) | type_item | `private` |  |
| [endpoint::projection::user_message](../../src/projection.rs#L799) | function_item | `private` |  |
| [endpoint::projection::apply_surface_supersedes](../../src/projection.rs#L823) | function_item | `private` |  |
| [endpoint::projection::session_event](../../src/projection.rs#L875) | function_item | `private` |  |
| [endpoint::projection::event_value](../../src/projection.rs#L897) | function_item | `private` |  |
| [endpoint::projection::ijson](../../src/projection.rs#L901) | function_item | `private` |  |
| [endpoint::projection::text](../../src/projection.rs#L906) | function_item | `private` |  |
| [endpoint::projection::turn](../../src/projection.rs#L913) | function_item | `private` |  |
| [endpoint::projection::wire_usage](../../src/projection.rs#L917) | function_item | `private` |  |
| [endpoint::projection::reasoning_usage_projection_tests::reasoning_usage_preserves_zero_missing_and_wire_integer_boundary](../../src/projection.rs#L944) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tool_result_wire](../../src/projection.rs#L958) | function_item | `private` |  |
| [endpoint::projection::failure_object](../../src/projection.rs#L1053) | function_item | `private` |  |
| [endpoint::projection::failure_error_name](../../src/projection.rs#L1084) | function_item | `private` |  |
| [endpoint::projection::tool_error](../../src/projection.rs#L1097) | function_item | `private` |  |
| [endpoint::projection::text_content](../../src/projection.rs#L1101) | function_item | `private` |  |
| [endpoint::projection::response_error_message](../../src/projection.rs#L1105) | function_item | `private` |  |
| [endpoint::projection::resolve_spill](../../src/projection.rs#L1124) | function_item | `private` |  |
| [endpoint::projection::settle_reason](../../src/projection.rs#L1149) | function_item | `private` |  |
| [endpoint::projection::timestamp_millis](../../src/projection.rs#L1163) | function_item | `pub(crate)` |  |
| [endpoint::projection::days_from_civil](../../src/projection.rs#L1199) | function_item | `private` |  |
| [endpoint::projection::ProjectionError](../../src/projection.rs#L1210) | enum_item | `pub` |  |
| [endpoint::projection::tests::stream_usage_keeps_partial_reports_in_the_transient_lane](../../src/projection.rs#L1264) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection](../../src/projection.rs#L1296) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::legacy_history_projection_attaches_separate_usage_to_the_assistant_message](../../src/projection.rs#L1331) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::user_message_projects_file_blocks_and_keeps_images_verbatim](../../src/projection.rs#L1386) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::durable_reasoning_folds_into_its_attempts_assistant_message](../../src/projection.rs#L1409) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::worker_final_and_validation_feedback_do_not_end_the_client_turn](../../src/projection.rs#L1468) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::direct_final_settlement_promotes_the_exact_output_without_a_review_outcome](../../src/projection.rs#L1505) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::session_notice_meta_projects_as_a_turn_independent_surface_event](../../src/projection.rs#L1548) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::trim_of_closed_prior_turn_tool_result_keeps_original_surface_step](../../src/projection.rs#L1587) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::kernel_producer_rejects_dsh_private_state_events](../../src/projection.rs#L1622) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::user_stop_replays_a_prior_v5_projection_cache_after_upgrade](../../src/projection.rs#L1637) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::known_user_stop_projects_cancellation_without_leaking_transport_details](../../src/projection.rs#L1692) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::provider_error_projects_as_turn_scoped_transcript_surface](../../src/projection.rs#L1757) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::a_failed_effect_reports_its_message_and_its_own_code](../../src/projection.rs#L1787) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::non_success_tool_results_have_closed_wire_shapes_and_spills_resolve](../../src/projection.rs#L1842) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::supervisor_lost_projects_distinct_local_loss_message](../../src/projection.rs#L1896) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::supervisor_lost_retires_prior_v6_projection_cache_after_upgrade](../../src/projection.rs#L1928) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks](../../src/projection.rs#L1978) | function_item | `private` | test; #[cfg(test)] |

## Imports / reexports

| Local name | Source path | Visibility |
|---|---|---|
| `Cow` | `std::borrow::Cow` | `private` |
| `BTreeMap` | `std::collections::BTreeMap` | `private` |
| `BTreeSet` | `std::collections::BTreeSet` | `private` |
| `HashMap` | `std::collections::HashMap` | `private` |
| `HashSet` | `std::collections::HashSet` | `private` |
| `Event` | `schema::Event` | `private` |
| `EventKind` | `schema::EventKind` | `private` |
| `IJsonValue` | `schema::IJsonValue` | `private` |
| `Map` | `serde_json::Map` | `private` |
| `Value` | `serde_json::Value` | `private` |
| `json` | `serde_json::json` | `private` |
| `Error` | `thiserror::Error` | `private` |
| `kernel_may_emit_event_type` | `crate::session_event_registry_generated::kernel_may_emit_event_type` | `private` |
| `EndpointJournal` | `crate::EndpointJournal` | `private` |
| `JournalError` | `crate::JournalError` | `private` |
| `SessionEvent` | `crate::SessionEvent` | `private` |
| `SurfaceOperation` | `crate::SurfaceOperation` | `private` |
| `AssetStore` | `store::AssetStore` | `private` |
| `*` | `super::*` | `private` |
| `AssetStore` | `store::AssetStore` | `private` |
| `*` | `super::*` | `private` |

## Module declarations

| Module | Visibility | Attributes |
|---|---|---|
| `endpoint::projection::reasoning_usage_projection_tests` | `private` | #[cfg(test)] |
| `endpoint::projection::tests` | `private` | #[cfg(test)] |

## Function call graphs

Edges below are syntactically resolved calls only, including private functions. Graphs partition callers into groups of 20; they are not execution order. All unresolved sites are listed below and in the JSON inventory.

<details><summary>Functions 1–20: 24 direct edges</summary>

```mermaid
flowchart TD
  n0["endpoint::projection::Projector::processed_through"]
  n1["endpoint::projection::Projector::telemetry_counts"]
  n2["endpoint::projection::resolve_spill"]
  n3["endpoint::projection::Projector::reconcile"]
  n4["endpoint::projection::timestamp_millis"]
  n5["endpoint::projection::Projector::reconcile_incremental"]
  n6["endpoint::projection::Projector::reconcile_range"]
  n7["endpoint::projection::Projector::read_only_history"]
  n8["endpoint::projection::Projector::project_verified_records"]
  n9["endpoint::projection::Projector::project_incremental_records"]
  n10["endpoint::projection::EndpointJournal::records"]
  n11["endpoint::projection::Projector::project_records_inner"]
  n12["endpoint::projection::EndpointJournal::thread_folder"]
  n13["endpoint::projection::Projector::project_records_with"]
  n14["endpoint::projection::Projector::read_only_legacy_history"]
  n15["endpoint::projection::Projector::stream_event"]
  n16["endpoint::projection::IncrementalJournal::records"]
  n17["endpoint::projection::Projector::project"]
  n18["endpoint::projection::IncrementalJournal::thread_folder"]
  n19["endpoint::projection::Projector::attempt"]
  n20["endpoint::projection::Projector::validate_existing_kernel_slots"]
  n21["endpoint::projection::user_message"]
  n22["endpoint::projection::apply_surface_supersedes"]
  n23["endpoint::projection::session_event"]
  n24["endpoint::projection::event_value"]
  n25["endpoint::projection::text"]
  n26["endpoint::projection::wire_usage"]
  n27["endpoint::projection::tool_result_wire"]
  n3 --> n6
  n3 --> n20
  n5 --> n6
  n6 --> n17
  n6 --> n22
  n8 --> n11
  n9 --> n13
  n11 --> n13
  n11 --> n20
  n13 --> n17
  n13 --> n22
  n14 --> n7
  n15 --> n23
  n15 --> n26
  n17 --> n2
  n17 --> n4
  n17 --> n19
  n17 --> n21
  n17 --> n23
  n17 --> n24
  n17 --> n25
  n17 --> n26
  n17 --> n27
  n21 --> n23
```

</details>

<details><summary>Functions 21–37: 13 direct edges</summary>

```mermaid
flowchart TD
  n0["endpoint::projection::failure_object"]
  n1["endpoint::projection::failure_error_name"]
  n2["endpoint::projection::tool_error"]
  n3["endpoint::projection::text_content"]
  n4["endpoint::projection::response_error_message"]
  n5["endpoint::projection::resolve_spill"]
  n6["endpoint::projection::settle_reason"]
  n7["endpoint::projection::timestamp_millis"]
  n8["endpoint::projection::days_from_civil"]
  n9["endpoint::projection::apply_surface_supersedes"]
  n10["endpoint::projection::session_event"]
  n11["endpoint::projection::event_value"]
  n12["endpoint::projection::ijson"]
  n13["endpoint::projection::text"]
  n14["endpoint::projection::turn"]
  n15["endpoint::projection::wire_usage"]
  n16["endpoint::projection::tool_result_wire"]
  n17["endpoint::session_event_registry_generated::kernel_may_emit_event_type"]
  n18["schema::ijson::IJsonValue::parse"]
  n19["store::asset::AssetStore::open_read_only"]
  n5 --> n18
  n5 --> n19
  n6 --> n13
  n7 --> n8
  n9 --> n11
  n10 --> n12
  n10 --> n17
  n12 --> n18
  n16 --> n0
  n16 --> n1
  n16 --> n2
  n16 --> n3
  n16 --> n5
```

</details>

## Call sites

Includes test functions (marked in declarations). Receiver-type-required sites need type analysis/manual tracing. Calls in closures are attributed to their enclosing function; their occurrence here does not mean the closure executes immediately.

| Caller | Callee expression | Source lines | Target / classification |
|---|---|---|---|
| `records` | `self.records().map` | [20](../../src/projection.rs#L20) | receiver-type-required |
| `records` | `self.records` | [20](../../src/projection.rs#L20) | receiver-type-required |
| `thread_folder` | `self.thread_folder` | [23](../../src/projection.rs#L23) | receiver-type-required |
| `records` | `self.appended.is_empty` | [33](../../src/projection.rs#L33) | receiver-type-required |
| `records` | `Ok` | [34](../../src/projection.rs#L34), [39](../../src/projection.rs#L39) | external-constructor-callback-or-unresolved |
| `records` | `Cow::Borrowed` | [34](../../src/projection.rs#L34) | external-constructor-callback-or-unresolved |
| `records` | `Vec::with_capacity` | [36](../../src/projection.rs#L36) | external-constructor-callback-or-unresolved |
| `records` | `self.existing.len` | [36](../../src/projection.rs#L36) | receiver-type-required |
| `records` | `self.appended.len` | [36](../../src/projection.rs#L36) | receiver-type-required |
| `records` | `combined.extend_from_slice` | [37](../../src/projection.rs#L37), [38](../../src/projection.rs#L38) | receiver-type-required |
| `records` | `Cow::Owned` | [39](../../src/projection.rs#L39) | external-constructor-callback-or-unresolved |
| `reconcile` | `self.reconcile_range` | [120](../../src/projection.rs#L120) | [endpoint::projection::Projector::reconcile_range](../../src/projection.rs#L139) |
| `reconcile` | `self.validate_existing_kernel_slots` | [121](../../src/projection.rs#L121) | [endpoint::projection::Projector::validate_existing_kernel_slots](../../src/projection.rs#L772) |
| `reconcile` | `Ok` | [122](../../src/projection.rs#L122) | external-constructor-callback-or-unresolved |
| `reconcile_incremental` | `events.get` | [133](../../src/projection.rs#L133) | receiver-type-required |
| `reconcile_incremental` | `Err` | [134](../../src/projection.rs#L134) | external-constructor-callback-or-unresolved |
| `reconcile_incremental` | `ProjectionError::InvalidField` | [134](../../src/projection.rs#L134) | external-constructor-callback-or-unresolved |
| `reconcile_incremental` | `self.reconcile_range` | [136](../../src/projection.rs#L136) | [endpoint::projection::Projector::reconcile_range](../../src/projection.rs#L139) |
| `reconcile_range` | `events.iter().find` | [144](../../src/projection.rs#L144) | receiver-type-required |
| `reconcile_range` | `events.iter` | [144](../../src/projection.rs#L144) | receiver-type-required |
| `reconcile_range` | `event.is_historical_only` | [144](../../src/projection.rs#L144) | receiver-type-required |
| `reconcile_range` | `Err` | [145](../../src/projection.rs#L145) | external-constructor-callback-or-unresolved |
| `reconcile_range` | `ProjectionError::HistoricalOnlyEvent` | [145](../../src/projection.rs#L145) | external-constructor-callback-or-unresolved |
| `reconcile_range` | `event.seq` | [145](../../src/projection.rs#L145), [168](../../src/projection.rs#L168) | receiver-type-required |
| `reconcile_range` | `Vec::new` | [147](../../src/projection.rs#L147) | external-constructor-callback-or-unresolved |
| `reconcile_range` | `self.project` | [149](../../src/projection.rs#L149) | [endpoint::projection::Projector::project](../../src/projection.rs#L365) |
| `reconcile_range` | `apply_surface_supersedes` | [151](../../src/projection.rs#L151) | [endpoint::projection::apply_surface_supersedes](../../src/projection.rs#L823) |
| `reconcile_range` | `kernel_seqs                     .last()                     .ok_or` | [152](../../src/projection.rs#L152) | receiver-type-required |
| `reconcile_range` | `kernel_seqs                     .last` | [152](../../src/projection.rs#L152) | receiver-type-required |
| `reconcile_range` | `ProjectionError::InvalidField` | [154](../../src/projection.rs#L154) | external-constructor-callback-or-unresolved |
| `reconcile_range` | `self.expected_kernel_slots.insert` | [155](../../src/projection.rs#L155) | receiver-type-required |
| `reconcile_range` | `slot.clone` | [155](../../src/projection.rs#L155) | receiver-type-required |
| `reconcile_range` | `appended.extend` | [157](../../src/projection.rs#L157) | receiver-type-required |
| `reconcile_range` | `journal.append_kernel_batch` | [157](../../src/projection.rs#L157) | receiver-type-required |
| `reconcile_range` | `event.has_field` | [159](../../src/projection.rs#L159) | receiver-type-required |
| `reconcile_range` | `event                     .string_field("attempt")                     .ok_or` | [161](../../src/projection.rs#L161) | receiver-type-required |
| `reconcile_range` | `event                     .string_field` | [161](../../src/projection.rs#L161) | receiver-type-required |
| `reconcile_range` | `ProjectionError::MissingField` | [163](../../src/projection.rs#L163) | external-constructor-callback-or-unresolved |
| `reconcile_range` | `self.terminal_attempts.insert` | [164](../../src/projection.rs#L164) | receiver-type-required |
| `reconcile_range` | `attempt.to_owned` | [164](../../src/projection.rs#L164) | receiver-type-required |
| `reconcile_range` | `Some` | [166](../../src/projection.rs#L166) | external-constructor-callback-or-unresolved |
| `reconcile_range` | `self.processed_through                     .map_or` | [167](../../src/projection.rs#L167) | receiver-type-required |
| `reconcile_range` | `seq.max` | [168](../../src/projection.rs#L168) | receiver-type-required |
| `reconcile_range` | `Ok` | [171](../../src/projection.rs#L171) | external-constructor-callback-or-unresolved |
| `read_only_history` | `Self::default` | [180](../../src/projection.rs#L180) | external-constructor-callback-or-unresolved |
| `read_only_history` | `projector.project_records_inner` | [181](../../src/projection.rs#L181) | receiver-type-required |
| `project_verified_records` | `events.iter().find` | [191](../../src/projection.rs#L191) | receiver-type-required |
| `project_verified_records` | `events.iter` | [191](../../src/projection.rs#L191) | receiver-type-required |
| `project_verified_records` | `event.is_historical_only` | [191](../../src/projection.rs#L191) | receiver-type-required |
| `project_verified_records` | `Err` | [192](../../src/projection.rs#L192) | external-constructor-callback-or-unresolved |
| `project_verified_records` | `ProjectionError::HistoricalOnlyEvent` | [192](../../src/projection.rs#L192) | external-constructor-callback-or-unresolved |
| `project_verified_records` | `event.seq` | [192](../../src/projection.rs#L192) | receiver-type-required |
| `project_verified_records` | `self.project_records_inner` | [194](../../src/projection.rs#L194) | [endpoint::projection::Projector::project_records_inner](../../src/projection.rs#L217) |
| `project_incremental_records` | `tail_events.iter().find` | [205](../../src/projection.rs#L205) | receiver-type-required |
| `project_incremental_records` | `tail_events.iter` | [205](../../src/projection.rs#L205) | receiver-type-required |
| `project_incremental_records` | `event.is_historical_only` | [205](../../src/projection.rs#L205) | receiver-type-required |
| `project_incremental_records` | `Err` | [206](../../src/projection.rs#L206) | external-constructor-callback-or-unresolved |
| `project_incremental_records` | `ProjectionError::HistoricalOnlyEvent` | [206](../../src/projection.rs#L206) | external-constructor-callback-or-unresolved |
| `project_incremental_records` | `event.seq` | [206](../../src/projection.rs#L206) | receiver-type-required |
| `project_incremental_records` | `Vec::new` | [211](../../src/projection.rs#L211) | external-constructor-callback-or-unresolved |
| `project_incremental_records` | `self.project_records_with` | [213](../../src/projection.rs#L213) | [endpoint::projection::Projector::project_records_with](../../src/projection.rs#L232) |
| `project_incremental_records` | `Ok` | [214](../../src/projection.rs#L214) | external-constructor-callback-or-unresolved |
| `project_records_inner` | `Vec::new` | [225](../../src/projection.rs#L225) | external-constructor-callback-or-unresolved |
| `project_records_inner` | `self.project_records_with` | [227](../../src/projection.rs#L227) | [endpoint::projection::Projector::project_records_with](../../src/projection.rs#L232) |
| `project_records_inner` | `self.validate_existing_kernel_slots` | [228](../../src/projection.rs#L228) | [endpoint::projection::Projector::validate_existing_kernel_slots](../../src/projection.rs#L772) |
| `project_records_inner` | `Ok` | [229](../../src/projection.rs#L229) | external-constructor-callback-or-unresolved |
| `project_records_with` | `self.project` | [238](../../src/projection.rs#L238) | [endpoint::projection::Projector::project](../../src/projection.rs#L365) |
| `project_records_with` | `projected.is_empty` | [239](../../src/projection.rs#L239) | receiver-type-required |
| `project_records_with` | `projected                     .iter()                     .map` | [240](../../src/projection.rs#L240) | receiver-type-required |
| `project_records_with` | `projected                     .iter` | [240](../../src/projection.rs#L240) | receiver-type-required |
| `project_records_with` | `kernel_seqs.last().copied` | [242](../../src/projection.rs#L242) | receiver-type-required |
| `project_records_with` | `kernel_seqs.last` | [242](../../src/projection.rs#L242) | receiver-type-required |
| `project_records_with` | `anchors.next().flatten` | [243](../../src/projection.rs#L243) | receiver-type-required |
| `project_records_with` | `anchors.next` | [243](../../src/projection.rs#L243) | receiver-type-required |
| `project_records_with` | `anchor.is_none` | [244](../../src/projection.rs#L244) | receiver-type-required |
| `project_records_with` | `anchors.any` | [244](../../src/projection.rs#L244) | receiver-type-required |
| `project_records_with` | `Err` | [245](../../src/projection.rs#L245) | external-constructor-callback-or-unresolved |
| `project_records_with` | `JournalError::Corruption(                         "kernel projection batch must share one causal anchor".to_owned(),                     )                     .into` | [245](../../src/projection.rs#L245) | receiver-type-required |
| `project_records_with` | `JournalError::Corruption` | [245](../../src/projection.rs#L245), [261](../../src/projection.rs#L261) | external-constructor-callback-or-unresolved |
| `project_records_with` | `"kernel projection batch must share one causal anchor".to_owned` | [246](../../src/projection.rs#L246) | receiver-type-required |
| `project_records_with` | `Vec::with_capacity` | [251](../../src/projection.rs#L251) | external-constructor-callback-or-unresolved |
| `project_records_with` | `projected.len` | [251](../../src/projection.rs#L251) | receiver-type-required |
| `project_records_with` | `apply_surface_supersedes` | [253](../../src/projection.rs#L253) | [endpoint::projection::apply_surface_supersedes](../../src/projection.rs#L823) |
| `project_records_with` | `kernel_seqs                     .last()                     .ok_or` | [254](../../src/projection.rs#L254) | receiver-type-required |
| `project_records_with` | `kernel_seqs                     .last` | [254](../../src/projection.rs#L254) | receiver-type-required |
| `project_records_with` | `ProjectionError::InvalidField` | [256](../../src/projection.rs#L256) | external-constructor-callback-or-unresolved |
| `project_records_with` | `self.expected_kernel_slots.insert` | [257](../../src/projection.rs#L257) | receiver-type-required |
| `project_records_with` | `slot.clone` | [257](../../src/projection.rs#L257) | receiver-type-required |
| `project_records_with` | `u64::try_from(journal.existing.len() + journal.appended.len() + rows.len())                         .map_err` | [259](../../src/projection.rs#L259) | receiver-type-required |
| `project_records_with` | `u64::try_from` | [259](../../src/projection.rs#L259) | external-constructor-callback-or-unresolved |
| `project_records_with` | `journal.existing.len` | [259](../../src/projection.rs#L259) | receiver-type-required |
| `project_records_with` | `journal.appended.len` | [259](../../src/projection.rs#L259) | receiver-type-required |
| `project_records_with` | `rows.len` | [259](../../src/projection.rs#L259) | receiver-type-required |
| `project_records_with` | `"journal length overflow".to_owned` | [261](../../src/projection.rs#L261) | receiver-type-required |
| `project_records_with` | `row.validate` | [269](../../src/projection.rs#L269) | receiver-type-required |
| `project_records_with` | `rows.push` | [270](../../src/projection.rs#L270) | receiver-type-required |
| `project_records_with` | `journal.appended.extend` | [272](../../src/projection.rs#L272) | receiver-type-required |
| `project_records_with` | `event.has_field` | [274](../../src/projection.rs#L274) | receiver-type-required |
| `project_records_with` | `self.terminal_attempts.insert` | [276](../../src/projection.rs#L276) | receiver-type-required |
| `project_records_with` | `event                         .string_field("attempt")                         .ok_or(ProjectionError::MissingField("attempt"))?                         .to_owned` | [277](../../src/projection.rs#L277) | receiver-type-required |
| `project_records_with` | `event                         .string_field("attempt")                         .ok_or` | [277](../../src/projection.rs#L277) | receiver-type-required |
| `project_records_with` | `event                         .string_field` | [277](../../src/projection.rs#L277) | receiver-type-required |
| `project_records_with` | `ProjectionError::MissingField` | [279](../../src/projection.rs#L279) | external-constructor-callback-or-unresolved |
| `project_records_with` | `Some` | [283](../../src/projection.rs#L283) | external-constructor-callback-or-unresolved |
| `project_records_with` | `self.processed_through                     .map_or` | [284](../../src/projection.rs#L284) | receiver-type-required |
| `project_records_with` | `event.seq` | [285](../../src/projection.rs#L285) | receiver-type-required |
| `project_records_with` | `seq.max` | [285](../../src/projection.rs#L285) | receiver-type-required |
| `project_records_with` | `Ok` | [288](../../src/projection.rs#L288) | external-constructor-callback-or-unresolved |
| `read_only_legacy_history` | `Self::read_only_history` | [298](../../src/projection.rs#L298) | [endpoint::projection::Projector::read_only_history](../../src/projection.rs#L176) |
| `read_only_legacy_history` | `ledger.events` | [298](../../src/projection.rs#L298) | receiver-type-required |
| `stream_event` | `self.terminal_attempts.contains` | [308](../../src/projection.rs#L308) | receiver-type-required |
| `stream_event` | `Err` | [309](../../src/projection.rs#L309), [320](../../src/projection.rs#L320), [325](../../src/projection.rs#L325), [352](../../src/projection.rs#L352) | external-constructor-callback-or-unresolved |
| `stream_event` | `ProjectionError::TerminalAttempt` | [309](../../src/projection.rs#L309) | external-constructor-callback-or-unresolved |
| `stream_event` | `frame.attempt.clone` | [309](../../src/projection.rs#L309), [314](../../src/projection.rs#L314) | receiver-type-required |
| `stream_event` | `self             .attempts             .get(&frame.attempt)             .ok_or_else` | [311](../../src/projection.rs#L311) | receiver-type-required |
| `stream_event` | `self             .attempts             .get` | [311](../../src/projection.rs#L311) | receiver-type-required |
| `stream_event` | `ProjectionError::UnknownAttempt` | [314](../../src/projection.rs#L314) | external-constructor-callback-or-unresolved |
| `stream_event` | `frame.channel.as_str` | [315](../../src/projection.rs#L315) | receiver-type-required |
| `stream_event` | `ProjectionError::StreamChannel` | [320](../../src/projection.rs#L320) | external-constructor-callback-or-unresolved |
| `stream_event` | `other.to_owned` | [320](../../src/projection.rs#L320) | receiver-type-required |
| `stream_event` | `frame.call_id.is_some` | [323](../../src/projection.rs#L323), [350](../../src/projection.rs#L350) | receiver-type-required |
| `stream_event` | `frame.name.is_some` | [323](../../src/projection.rs#L323), [350](../../src/projection.rs#L350) | receiver-type-required |
| `stream_event` | `frame.arguments_complete.is_some` | [323](../../src/projection.rs#L323), [350](../../src/projection.rs#L350) | receiver-type-required |
| `stream_event` | `ProjectionError::InvalidField` | [325](../../src/projection.rs#L325), [328](../../src/projection.rs#L328), [352](../../src/projection.rs#L352) | external-constructor-callback-or-unresolved |
| `stream_event` | `serde_json::from_str(&frame.delta)                 .map_err` | [327](../../src/projection.rs#L327) | receiver-type-required |
| `stream_event` | `serde_json::from_str` | [327](../../src/projection.rs#L327) | external-constructor-callback-or-unresolved |
| `stream_event` | `wire_usage` | [329](../../src/projection.rs#L329) | [endpoint::projection::wire_usage](../../src/projection.rs#L917) |
| `stream_event` | `frame                 .call_id                 .as_deref()                 .ok_or` | [332](../../src/projection.rs#L332) | receiver-type-required |
| `stream_event` | `frame                 .call_id                 .as_deref` | [332](../../src/projection.rs#L332) | receiver-type-required |
| `stream_event` | `ProjectionError::MissingField` | [335](../../src/projection.rs#L335) | external-constructor-callback-or-unresolved |
| `stream_event` | `Map::new` | [336](../../src/projection.rs#L336) | external-constructor-callback-or-unresolved |
| `stream_event` | `chunk.insert` | [337](../../src/projection.rs#L337), [338](../../src/projection.rs#L338), [339](../../src/projection.rs#L339), [340](../../src/projection.rs#L340), [341](../../src/projection.rs#L341), [343](../../src/projection.rs#L343), [346](../../src/projection.rs#L346) | receiver-type-required |
| `stream_event` | `"type".to_owned` | [337](../../src/projection.rs#L337) | receiver-type-required |
| `stream_event` | `"index".to_owned` | [338](../../src/projection.rs#L338) | receiver-type-required |
| `stream_event` | `"id".to_owned` | [339](../../src/projection.rs#L339) | receiver-type-required |
| `stream_event` | `"argumentsDelta".to_owned` | [340](../../src/projection.rs#L340) | receiver-type-required |
| `stream_event` | `"assistantFrameId".to_owned` | [341](../../src/projection.rs#L341) | receiver-type-required |
| `stream_event` | `"argumentsComplete".to_owned` | [343](../../src/projection.rs#L343) | receiver-type-required |
| `stream_event` | `"name".to_owned` | [346](../../src/projection.rs#L346) | receiver-type-required |
| `stream_event` | `session_event` | [360](../../src/projection.rs#L360) | [endpoint::projection::session_event](../../src/projection.rs#L875) |
| `stream_event` | `Ok` | [362](../../src/projection.rs#L362) | external-constructor-callback-or-unresolved |
| `project` | `event_value` | [371](../../src/projection.rs#L371) | [endpoint::projection::event_value](../../src/projection.rs#L897) |
| `project` | `timestamp_millis` | [372](../../src/projection.rs#L372) | [endpoint::projection::timestamp_millis](../../src/projection.rs#L1163) |
| `project` | `value                 .get("ts")                 .and_then(Value::as_str)                 .ok_or` | [373](../../src/projection.rs#L373) | receiver-type-required |
| `project` | `value                 .get("ts")                 .and_then` | [373](../../src/projection.rs#L373) | receiver-type-required |
| `project` | `value                 .get` | [373](../../src/projection.rs#L373) | receiver-type-required |
| `project` | `ProjectionError::MissingField` | [376](../../src/projection.rs#L376), [502](../../src/projection.rs#L502), [574](../../src/projection.rs#L574), [727](../../src/projection.rs#L727) | external-constructor-callback-or-unresolved |
| `project` | `Vec::new` | [378](../../src/projection.rs#L378) | external-constructor-callback-or-unresolved |
| `project` | `event.kind` | [379](../../src/projection.rs#L379) | receiver-type-required |
| `project` | `event.is_historical_only` | [381](../../src/projection.rs#L381) | receiver-type-required |
| `project` | `Err` | [382](../../src/projection.rs#L382), [687](../../src/projection.rs#L687), [699](../../src/projection.rs#L699), [731](../../src/projection.rs#L731) | external-constructor-callback-or-unresolved |
| `project` | `ProjectionError::StandaloneUsageEvent` | [382](../../src/projection.rs#L382) | external-constructor-callback-or-unresolved |
| `project` | `event.seq` | [382](../../src/projection.rs#L382), [388](../../src/projection.rs#L388), [452](../../src/projection.rs#L452), [527](../../src/projection.rs#L527), [616](../../src/projection.rs#L616) | receiver-type-required |
| `project` | `self.historical_usage                     .insert` | [384](../../src/projection.rs#L384) | receiver-type-required |
| `project` | `text(&value, "attempt")?.to_owned` | [385](../../src/projection.rs#L385), [431](../../src/projection.rs#L431) | receiver-type-required |
| `project` | `text` | [385](../../src/projection.rs#L385), [391](../../src/projection.rs#L391), [395](../../src/projection.rs#L395), [396](../../src/projection.rs#L396), [431](../../src/projection.rs#L431), [451](../../src/projection.rs#L451), [498](../../src/projection.rs#L498), [513](../../src/projection.rs#L513), [569](../../src/projection.rs#L569), [595](../../src/projection.rs#L595), [643](../../src/projection.rs#L643) | [endpoint::projection::text](../../src/projection.rs#L906) |
| `project` | `self.inputs.insert` | [388](../../src/projection.rs#L388) | receiver-type-required |
| `project` | `text(&value, "id")?.to_owned` | [391](../../src/projection.rs#L391) | receiver-type-required |
| `project` | `self.epochs.insert` | [392](../../src/projection.rs#L392) | receiver-type-required |
| `project` | `text(&value, "adapter")?.to_owned` | [395](../../src/projection.rs#L395) | receiver-type-required |
| `project` | `text(&value, "model")?.to_owned` | [396](../../src/projection.rs#L396) | receiver-type-required |
| `project` | `turn` | [401](../../src/projection.rs#L401), [430](../../src/projection.rs#L430), [596](../../src/projection.rs#L596), [642](../../src/projection.rs#L642), [663](../../src/projection.rs#L663) | external-constructor-callback-or-unresolved |
| `project` | `output.push` | [402](../../src/projection.rs#L402), [422](../../src/projection.rs#L422), [433](../../src/projection.rs#L433), [456](../../src/projection.rs#L456), [488](../../src/projection.rs#L488), [562](../../src/projection.rs#L562), [577](../../src/projection.rs#L577), [635](../../src/projection.rs#L635), [645](../../src/projection.rs#L645), [665](../../src/projection.rs#L665), [712](../../src/projection.rs#L712), [733](../../src/projection.rs#L733), [750](../../src/projection.rs#L750) | receiver-type-required |
| `project` | `"turn-start".to_owned` | [404](../../src/projection.rs#L404) | receiver-type-required |
| `project` | `session_event` | [405](../../src/projection.rs#L405), [436](../../src/projection.rs#L436), [459](../../src/projection.rs#L459), [565](../../src/projection.rs#L565), [580](../../src/projection.rs#L580), [638](../../src/projection.rs#L638), [648](../../src/projection.rs#L648), [668](../../src/projection.rs#L668), [715](../../src/projection.rs#L715), [736](../../src/projection.rs#L736), [753](../../src/projection.rs#L753) | [endpoint::projection::session_event](../../src/projection.rs#L875) |
| `project` | `value                     .get("trigger")                     .and_then(Value::as_object)                     .and_then(&#124;trigger&#124; trigger.get("inputs"))                     .and_then(Value::as_array)                     .cloned()                     .unwrap_or_default` | [407](../../src/projection.rs#L407) | receiver-type-required |
| `project` | `value                     .get("trigger")                     .and_then(Value::as_object)                     .and_then(&#124;trigger&#124; trigger.get("inputs"))                     .and_then(Value::as_array)                     .cloned` | [407](../../src/projection.rs#L407) | receiver-type-required |
| `project` | `value                     .get("trigger")                     .and_then(Value::as_object)                     .and_then(&#124;trigger&#124; trigger.get("inputs"))                     .and_then` | [407](../../src/projection.rs#L407) | receiver-type-required |
| `project` | `value                     .get("trigger")                     .and_then(Value::as_object)                     .and_then` | [407](../../src/projection.rs#L407) | receiver-type-required |
| `project` | `value                     .get("trigger")                     .and_then` | [407](../../src/projection.rs#L407) | receiver-type-required |
| `project` | `value                     .get` | [407](../../src/projection.rs#L407), [467](../../src/projection.rs#L467), [555](../../src/projection.rs#L555), [719](../../src/projection.rs#L719) | receiver-type-required |
| `project` | `trigger.get` | [410](../../src/projection.rs#L410) | receiver-type-required |
| `project` | `input_seqs.into_iter().enumerate` | [414](../../src/projection.rs#L414) | receiver-type-required |
| `project` | `input_seqs.into_iter` | [414](../../src/projection.rs#L414) | receiver-type-required |
| `project` | `input_seq                         .as_u64()                         .ok_or` | [415](../../src/projection.rs#L415) | receiver-type-required |
| `project` | `input_seq                         .as_u64` | [415](../../src/projection.rs#L415) | receiver-type-required |
| `project` | `ProjectionError::InvalidField` | [417](../../src/projection.rs#L417), [476](../../src/projection.rs#L476), [480](../../src/projection.rs#L480), [681](../../src/projection.rs#L681), [685](../../src/projection.rs#L685), [687](../../src/projection.rs#L687), [697](../../src/projection.rs#L697), [699](../../src/projection.rs#L699), [708](../../src/projection.rs#L708), [722](../../src/projection.rs#L722), [731](../../src/projection.rs#L731) | external-constructor-callback-or-unresolved |
| `project` | `self                         .inputs                         .get(&input_seq)                         .ok_or` | [418](../../src/projection.rs#L418) | receiver-type-required |
| `project` | `self                         .inputs                         .get` | [418](../../src/projection.rs#L418) | receiver-type-required |
| `project` | `ProjectionError::UnknownInput` | [421](../../src/projection.rs#L421) | external-constructor-callback-or-unresolved |
| `project` | `user_message` | [425](../../src/projection.rs#L425), [491](../../src/projection.rs#L491) | [endpoint::projection::user_message](../../src/projection.rs#L799) |
| `project` | `self.open_steps.remove` | [432](../../src/projection.rs#L432), [664](../../src/projection.rs#L664) | receiver-type-required |
| `project` | `self.turn_attempt_counts.entry(turn).or_insert` | [445](../../src/projection.rs#L445) | receiver-type-required |
| `project` | `self.turn_attempt_counts.entry` | [445](../../src/projection.rs#L445) | receiver-type-required |
| `project` | `text(&value, "epoch")?.to_owned` | [451](../../src/projection.rs#L451) | receiver-type-required |
| `project` | `self.attempts.insert` | [454](../../src/projection.rs#L454) | receiver-type-required |
| `project` | `attempt.clone` | [454](../../src/projection.rs#L454) | receiver-type-required |
| `project` | `info.clone` | [454](../../src/projection.rs#L454) | receiver-type-required |
| `project` | `self.open_steps.insert` | [455](../../src/projection.rs#L455) | receiver-type-required |
| `project` | `"step-start".to_owned` | [458](../../src/projection.rs#L458) | receiver-type-required |
| `project` | `value                     .get("admits")                     .and_then(Value::as_array)                     .into_iter()                     .flatten` | [467](../../src/projection.rs#L467) | receiver-type-required |
| `project` | `value                     .get("admits")                     .and_then(Value::as_array)                     .into_iter` | [467](../../src/projection.rs#L467) | receiver-type-required |
| `project` | `value                     .get("admits")                     .and_then` | [467](../../src/projection.rs#L467) | receiver-type-required |
| `project` | `range                         .get("from")                         .and_then(Value::as_u64)                         .ok_or` | [473](../../src/projection.rs#L473) | receiver-type-required |
| `project` | `range                         .get("from")                         .and_then` | [473](../../src/projection.rs#L473) | receiver-type-required |
| `project` | `range                         .get` | [473](../../src/projection.rs#L473), [477](../../src/projection.rs#L477) | receiver-type-required |
| `project` | `range                         .get("to")                         .and_then(Value::as_u64)                         .ok_or` | [477](../../src/projection.rs#L477) | receiver-type-required |
| `project` | `range                         .get("to")                         .and_then` | [477](../../src/projection.rs#L477) | receiver-type-required |
| `project` | `self.inputs.get` | [482](../../src/projection.rs#L482) | receiver-type-required |
| `project` | `input.get("steer").and_then` | [485](../../src/projection.rs#L485) | receiver-type-required |
| `project` | `input.get` | [485](../../src/projection.rs#L485) | receiver-type-required |
| `project` | `Some` | [485](../../src/projection.rs#L485), [525](../../src/projection.rs#L525), [703](../../src/projection.rs#L703) | external-constructor-callback-or-unresolved |
| `project` | `self.seen_steers.insert` | [486](../../src/projection.rs#L486) | receiver-type-required |
| `project` | `resolve_spill` | [499](../../src/projection.rs#L499), [571](../../src/projection.rs#L571) | [endpoint::projection::resolve_spill](../../src/projection.rs#L1124) |
| `project` | `value                         .get("content")                         .ok_or` | [500](../../src/projection.rs#L500) | receiver-type-required |
| `project` | `value                         .get` | [500](../../src/projection.rs#L500), [572](../../src/projection.rs#L572), [598](../../src/projection.rs#L598) | receiver-type-required |
| `project` | `content.as_str().filter` | [505](../../src/projection.rs#L505) | receiver-type-required |
| `project` | `content.as_str` | [505](../../src/projection.rs#L505) | receiver-type-required |
| `project` | `text.is_empty` | [505](../../src/projection.rs#L505) | receiver-type-required |
| `project` | `self.reasoning                         .entry(attempt.to_owned())                         .or_default()                         .push` | [506](../../src/projection.rs#L506) | receiver-type-required |
| `project` | `self.reasoning                         .entry(attempt.to_owned())                         .or_default` | [506](../../src/projection.rs#L506) | receiver-type-required |
| `project` | `self.reasoning                         .entry` | [506](../../src/projection.rs#L506) | receiver-type-required |
| `project` | `attempt.to_owned` | [507](../../src/projection.rs#L507) | receiver-type-required |
| `project` | `text.to_owned` | [509](../../src/projection.rs#L509) | receiver-type-required |
| `project` | `self.attempt(attempt)?.clone` | [514](../../src/projection.rs#L514) | receiver-type-required |
| `project` | `self.attempt` | [514](../../src/projection.rs#L514), [570](../../src/projection.rs#L570) | [endpoint::projection::Projector::attempt](../../src/projection.rs#L766) |
| `project` | `self                     .epochs                     .get(&info.epoch)                     .ok_or_else` | [515](../../src/projection.rs#L515) | receiver-type-required |
| `project` | `self                     .epochs                     .get` | [515](../../src/projection.rs#L515) | receiver-type-required |
| `project` | `ProjectionError::UnknownEpoch` | [518](../../src/projection.rs#L518) | external-constructor-callback-or-unresolved |
| `project` | `info.epoch.clone` | [518](../../src/projection.rs#L518) | receiver-type-required |
| `project` | `Map::new` | [519](../../src/projection.rs#L519), [529](../../src/projection.rs#L529) | external-constructor-callback-or-unresolved |
| `project` | `data.insert` | [520](../../src/projection.rs#L520), [521](../../src/projection.rs#L521), [523](../../src/projection.rs#L523), [546](../../src/projection.rs#L546), [560](../../src/projection.rs#L560) | receiver-type-required |
| `project` | `"turn".to_owned` | [520](../../src/projection.rs#L520) | receiver-type-required |
| `project` | `"step".to_owned` | [521](../../src/projection.rs#L521) | receiver-type-required |
| `project` | `value.get` | [522](../../src/projection.rs#L522), [525](../../src/projection.rs#L525), [533](../../src/projection.rs#L533), [543](../../src/projection.rs#L543), [644](../../src/projection.rs#L644), [677](../../src/projection.rs#L677), [692](../../src/projection.rs#L692), [703](../../src/projection.rs#L703), [718](../../src/projection.rs#L718), [749](../../src/projection.rs#L749) | receiver-type-required |
| `project` | `"sessionFinal".to_owned` | [523](../../src/projection.rs#L523) | receiver-type-required |
| `project` | `final_answer.clone` | [523](../../src/projection.rs#L523) | receiver-type-required |
| `project` | `value.get("final_answer").and_then` | [525](../../src/projection.rs#L525) | receiver-type-required |
| `project` | `self.outputs                         .insert` | [526](../../src/projection.rs#L526) | receiver-type-required |
| `project` | `source.insert` | [530](../../src/projection.rs#L530), [531](../../src/projection.rs#L531), [532](../../src/projection.rs#L532), [534](../../src/projection.rs#L534) | receiver-type-required |
| `project` | `"kind".to_owned` | [530](../../src/projection.rs#L530) | receiver-type-required |
| `project` | `"provider".to_owned` | [531](../../src/projection.rs#L531) | receiver-type-required |
| `project` | `"model".to_owned` | [532](../../src/projection.rs#L532) | receiver-type-required |
| `project` | `"replayState".to_owned` | [534](../../src/projection.rs#L534) | receiver-type-required |
| `project` | `continuation.clone` | [534](../../src/projection.rs#L534) | receiver-type-required |
| `project` | `self                     .reasoning                     .remove(attempt)                     .unwrap_or_default()                     .into_iter()                     .map(&#124;text&#124; json!({"type": "reasoning", "text": text}))                     .collect::<Vec<_>>` | [536](../../src/projection.rs#L536) | receiver-type-required |
| `project` | `self                     .reasoning                     .remove(attempt)                     .unwrap_or_default()                     .into_iter()                     .map` | [536](../../src/projection.rs#L536) | receiver-type-required |
| `project` | `self                     .reasoning                     .remove(attempt)                     .unwrap_or_default()                     .into_iter` | [536](../../src/projection.rs#L536) | receiver-type-required |
| `project` | `self                     .reasoning                     .remove(attempt)                     .unwrap_or_default` | [536](../../src/projection.rs#L536) | receiver-type-required |
| `project` | `self                     .reasoning                     .remove` | [536](../../src/projection.rs#L536) | receiver-type-required |
| `project` | `value.get("content").and_then` | [543](../../src/projection.rs#L543) | receiver-type-required |
| `project` | `content.extend` | [544](../../src/projection.rs#L544) | receiver-type-required |
| `project` | `blocks.iter().cloned` | [544](../../src/projection.rs#L544) | receiver-type-required |
| `project` | `blocks.iter` | [544](../../src/projection.rs#L544) | receiver-type-required |
| `project` | `"message".to_owned` | [547](../../src/projection.rs#L547) | receiver-type-required |
| `project` | `value                     .get("usage")                     .cloned()                     .or_else` | [555](../../src/projection.rs#L555) | receiver-type-required |
| `project` | `value                     .get("usage")                     .cloned` | [555](../../src/projection.rs#L555) | receiver-type-required |
| `project` | `self.historical_usage.remove` | [558](../../src/projection.rs#L558) | receiver-type-required |
| `project` | `usage.as_ref` | [559](../../src/projection.rs#L559) | receiver-type-required |
| `project` | `"usage".to_owned` | [560](../../src/projection.rs#L560) | receiver-type-required |
| `project` | `wire_usage` | [560](../../src/projection.rs#L560) | [endpoint::projection::wire_usage](../../src/projection.rs#L917) |
| `project` | `"assistant-message".to_owned` | [564](../../src/projection.rs#L564) | receiver-type-required |
| `project` | `Value::Object` | [565](../../src/projection.rs#L565) | external-constructor-callback-or-unresolved |
| `project` | `value                         .get("args")                         .ok_or` | [572](../../src/projection.rs#L572) | receiver-type-required |
| `project` | `"tool-call".to_owned` | [579](../../src/projection.rs#L579) | receiver-type-required |
| `project` | `value                         .get("supersedes")                         .and_then(Value::as_array)                         .and_then` | [598](../../src/projection.rs#L598) | receiver-type-required |
| `project` | `value                         .get("supersedes")                         .and_then` | [598](../../src/projection.rs#L598) | receiver-type-required |
| `project` | `ranges.iter().find_map` | [602](../../src/projection.rs#L602) | receiver-type-required |
| `project` | `ranges.iter` | [602](../../src/projection.rs#L602) | receiver-type-required |
| `project` | `range.get("from")?.as_u64` | [603](../../src/projection.rs#L603) | receiver-type-required |
| `project` | `range.get` | [603](../../src/projection.rs#L603), [604](../../src/projection.rs#L604) | receiver-type-required |
| `project` | `range.get("to")?.as_u64` | [604](../../src/projection.rs#L604) | receiver-type-required |
| `project` | `self.tool_result_steps                                     .range(from..=to)                                     .next()                                     .map` | [605](../../src/projection.rs#L605) | receiver-type-required |
| `project` | `self.tool_result_steps                                     .range(from..=to)                                     .next` | [605](../../src/projection.rs#L605) | receiver-type-required |
| `project` | `self.tool_result_steps                                     .range` | [605](../../src/projection.rs#L605) | receiver-type-required |
| `project` | `replaced_step                     .or_else(&#124;&#124; self.open_steps.get(&turn).map(&#124;info&#124; (turn, info.step)))                     .ok_or` | [611](../../src/projection.rs#L611) | receiver-type-required |
| `project` | `replaced_step                     .or_else` | [611](../../src/projection.rs#L611) | receiver-type-required |
| `project` | `self.open_steps.get(&turn).map` | [612](../../src/projection.rs#L612) | receiver-type-required |
| `project` | `self.open_steps.get` | [612](../../src/projection.rs#L612) | receiver-type-required |
| `project` | `ProjectionError::NoOpenStep` | [613](../../src/projection.rs#L613) | external-constructor-callback-or-unresolved |
| `project` | `tool_result_wire` | [614](../../src/projection.rs#L614) | [endpoint::projection::tool_result_wire](../../src/projection.rs#L958) |
| `project` | `self.tool_result_steps                     .insert` | [615](../../src/projection.rs#L615) | receiver-type-required |
| `project` | `"tool-result".to_owned` | [637](../../src/projection.rs#L637) | receiver-type-required |
| `project` | `value.get("detail").and_then` | [644](../../src/projection.rs#L644) | receiver-type-required |
| `project` | `"response-error".to_owned` | [647](../../src/projection.rs#L647) | receiver-type-required |
| `project` | `"step-end-at-settle".to_owned` | [667](../../src/projection.rs#L667) | receiver-type-required |
| `project` | `validation                         .get("promoted_output_seq")                         .and_then(Value::as_u64)                         .ok_or` | [678](../../src/projection.rs#L678) | receiver-type-required |
| `project` | `validation                         .get("promoted_output_seq")                         .and_then` | [678](../../src/projection.rs#L678) | receiver-type-required |
| `project` | `validation                         .get` | [678](../../src/projection.rs#L678) | receiver-type-required |
| `project` | `self                         .outputs                         .get(&output_seq)                         .ok_or` | [682](../../src/projection.rs#L682), [694](../../src/projection.rs#L694) | receiver-type-required |
| `project` | `self                         .outputs                         .get` | [682](../../src/projection.rs#L682), [694](../../src/projection.rs#L694) | receiver-type-required |
| `project` | `validation["outcome"].clone` | [690](../../src/projection.rs#L690) | receiver-type-required |
| `project` | `value.get("promoted_output_seq").and_then` | [692](../../src/projection.rs#L692) | receiver-type-required |
| `project` | `value.get("outcome").and_then` | [703](../../src/projection.rs#L703) | receiver-type-required |
| `project` | `Value::String` | [704](../../src/projection.rs#L704) | external-constructor-callback-or-unresolved |
| `project` | `value                             .get("classification")                             .and_then(Value::as_str)                             .ok_or(ProjectionError::InvalidField("classification"))?                             .to_owned` | [705](../../src/projection.rs#L705) | receiver-type-required |
| `project` | `value                             .get("classification")                             .and_then(Value::as_str)                             .ok_or` | [705](../../src/projection.rs#L705) | receiver-type-required |
| `project` | `value                             .get("classification")                             .and_then` | [705](../../src/projection.rs#L705) | receiver-type-required |
| `project` | `value                             .get` | [705](../../src/projection.rs#L705) | receiver-type-required |
| `project` | `"turn-end".to_owned` | [714](../../src/projection.rs#L714) | receiver-type-required |
| `project` | `value.get("notice").is_some` | [718](../../src/projection.rs#L718) | receiver-type-required |
| `project` | `value                     .get("notice")                     .and_then(Value::as_object)                     .ok_or` | [719](../../src/projection.rs#L719) | receiver-type-required |
| `project` | `value                     .get("notice")                     .and_then` | [719](../../src/projection.rs#L719) | receiver-type-required |
| `project` | `notice                         .get(name)                         .and_then(Value::as_str)                         .ok_or` | [724](../../src/projection.rs#L724) | receiver-type-required |
| `project` | `notice                         .get(name)                         .and_then` | [724](../../src/projection.rs#L724) | receiver-type-required |
| `project` | `notice                         .get` | [724](../../src/projection.rs#L724) | receiver-type-required |
| `project` | `field` | [729](../../src/projection.rs#L729) | external-constructor-callback-or-unresolved |
| `project` | `"session-notice".to_owned` | [735](../../src/projection.rs#L735) | receiver-type-required |
| `project` | `value.get("title").is_some` | [749](../../src/projection.rs#L749) | receiver-type-required |
| `project` | `"session-title".to_owned` | [752](../../src/projection.rs#L752) | receiver-type-required |
| `project` | `Ok` | [763](../../src/projection.rs#L763) | external-constructor-callback-or-unresolved |
| `attempt` | `self.attempts             .get(attempt)             .ok_or_else` | [767](../../src/projection.rs#L767) | receiver-type-required |
| `attempt` | `self.attempts             .get` | [767](../../src/projection.rs#L767) | receiver-type-required |
| `attempt` | `ProjectionError::UnknownAttempt` | [769](../../src/projection.rs#L769) | external-constructor-callback-or-unresolved |
| `attempt` | `attempt.to_owned` | [769](../../src/projection.rs#L769) | receiver-type-required |
| `validate_existing_kernel_slots` | `Ok` | [777](../../src/projection.rs#L777), [793](../../src/projection.rs#L793) | external-constructor-callback-or-unresolved |
| `validate_existing_kernel_slots` | `journal.records()?.iter` | [779](../../src/projection.rs#L779) | receiver-type-required |
| `validate_existing_kernel_slots` | `journal.records` | [779](../../src/projection.rs#L779) | receiver-type-required |
| `validate_existing_kernel_slots` | `record.kernel_seqs.last().copied` | [781](../../src/projection.rs#L781) | receiver-type-required |
| `validate_existing_kernel_slots` | `record.kernel_seqs.last` | [781](../../src/projection.rs#L781) | receiver-type-required |
| `validate_existing_kernel_slots` | `self.expected_kernel_slots.contains` | [785](../../src/projection.rs#L785) | receiver-type-required |
| `validate_existing_kernel_slots` | `slot.clone` | [785](../../src/projection.rs#L785), [789](../../src/projection.rs#L789) | receiver-type-required |
| `validate_existing_kernel_slots` | `Err` | [787](../../src/projection.rs#L787) | external-constructor-callback-or-unresolved |
| `user_message` | `input         .get("origin_key")         .and_then(Value::as_str)         .unwrap_or` | [805](../../src/projection.rs#L805) | receiver-type-required |
| `user_message` | `input         .get("origin_key")         .and_then` | [805](../../src/projection.rs#L805) | receiver-type-required |
| `user_message` | `input         .get` | [805](../../src/projection.rs#L805) | receiver-type-required |
| `user_message` | `input.get` | [817](../../src/projection.rs#L817) | receiver-type-required |
| `user_message` | `submission.clone` | [818](../../src/projection.rs#L818) | receiver-type-required |
| `user_message` | `session_event` | [820](../../src/projection.rs#L820) | [endpoint::projection::session_event](../../src/projection.rs#L875) |
| `apply_surface_supersedes` | `wire.surface_op.is_none` | [828](../../src/projection.rs#L828) | receiver-type-required |
| `apply_surface_supersedes` | `Ok` | [829](../../src/projection.rs#L829), [833](../../src/projection.rs#L833), [872](../../src/projection.rs#L872) | external-constructor-callback-or-unresolved |
| `apply_surface_supersedes` | `event_value` | [831](../../src/projection.rs#L831) | [endpoint::projection::event_value](../../src/projection.rs#L897) |
| `apply_surface_supersedes` | `value.get("supersedes").and_then` | [832](../../src/projection.rs#L832) | receiver-type-required |
| `apply_surface_supersedes` | `value.get` | [832](../../src/projection.rs#L832) | receiver-type-required |
| `apply_surface_supersedes` | `wire         .source_event_seqs         .take()         .unwrap_or_default()         .into_iter()         .collect::<BTreeSet<_>>` | [835](../../src/projection.rs#L835) | receiver-type-required |
| `apply_surface_supersedes` | `wire         .source_event_seqs         .take()         .unwrap_or_default()         .into_iter` | [835](../../src/projection.rs#L835) | receiver-type-required |
| `apply_surface_supersedes` | `wire         .source_event_seqs         .take()         .unwrap_or_default` | [835](../../src/projection.rs#L835) | receiver-type-required |
| `apply_surface_supersedes` | `wire         .source_event_seqs         .take` | [835](../../src/projection.rs#L835) | receiver-type-required |
| `apply_surface_supersedes` | `journal.records` | [841](../../src/projection.rs#L841) | receiver-type-required |
| `apply_surface_supersedes` | `Vec::new` | [842](../../src/projection.rs#L842) | external-constructor-callback-or-unresolved |
| `apply_surface_supersedes` | `records.iter` | [843](../../src/projection.rs#L843) | receiver-type-required |
| `apply_surface_supersedes` | `record.kernel_seqs.iter().any` | [849](../../src/projection.rs#L849) | receiver-type-required |
| `apply_surface_supersedes` | `record.kernel_seqs.iter` | [849](../../src/projection.rs#L849) | receiver-type-required |
| `apply_surface_supersedes` | `ranges.iter().any` | [850](../../src/projection.rs#L850) | receiver-type-required |
| `apply_surface_supersedes` | `ranges.iter` | [850](../../src/projection.rs#L850) | receiver-type-required |
| `apply_surface_supersedes` | `range.get("from").and_then` | [851](../../src/projection.rs#L851) | receiver-type-required |
| `apply_surface_supersedes` | `range.get` | [851](../../src/projection.rs#L851), [852](../../src/projection.rs#L852) | receiver-type-required |
| `apply_surface_supersedes` | `range.get("to").and_then` | [852](../../src/projection.rs#L852) | receiver-type-required |
| `apply_surface_supersedes` | `from.zip(to)                         .is_some_and` | [853](../../src/projection.rs#L853) | receiver-type-required |
| `apply_surface_supersedes` | `from.zip` | [853](../../src/projection.rs#L853) | receiver-type-required |
| `apply_surface_supersedes` | `replaced.push` | [858](../../src/projection.rs#L858) | receiver-type-required |
| `apply_surface_supersedes` | `replaced.first().copied` | [861](../../src/projection.rs#L861) | receiver-type-required |
| `apply_surface_supersedes` | `replaced.first` | [861](../../src/projection.rs#L861) | receiver-type-required |
| `apply_surface_supersedes` | `replaced.last().copied` | [861](../../src/projection.rs#L861) | receiver-type-required |
| `apply_surface_supersedes` | `replaced.last` | [861](../../src/projection.rs#L861) | receiver-type-required |
| `apply_surface_supersedes` | `endpoint_sources.extend` | [862](../../src/projection.rs#L862) | receiver-type-required |
| `apply_surface_supersedes` | `Some` | [863](../../src/projection.rs#L863), [864](../../src/projection.rs#L864), [870](../../src/projection.rs#L870) | external-constructor-callback-or-unresolved |
| `apply_surface_supersedes` | `endpoint_sources.into_iter().collect` | [863](../../src/projection.rs#L863), [870](../../src/projection.rs#L870) | receiver-type-required |
| `apply_surface_supersedes` | `endpoint_sources.into_iter` | [863](../../src/projection.rs#L863), [870](../../src/projection.rs#L870) | receiver-type-required |
| `apply_surface_supersedes` | `"replace".to_owned` | [865](../../src/projection.rs#L865) | receiver-type-required |
| `apply_surface_supersedes` | `endpoint_sources.is_empty` | [869](../../src/projection.rs#L869) | receiver-type-required |
| `session_event` | `kernel_may_emit_event_type` | [881](../../src/projection.rs#L881) | [endpoint::session_event_registry_generated::kernel_may_emit_event_type](../../src/session_event_registry_generated.rs#L435) |
| `session_event` | `Err` | [882](../../src/projection.rs#L882) | external-constructor-callback-or-unresolved |
| `session_event` | `ProjectionError::UnregisteredKernelEvent` | [882](../../src/projection.rs#L882) | external-constructor-callback-or-unresolved |
| `session_event` | `event_type.to_owned` | [883](../../src/projection.rs#L883), [887](../../src/projection.rs#L887) | receiver-type-required |
| `session_event` | `Ok` | [886](../../src/projection.rs#L886) | external-constructor-callback-or-unresolved |
| `session_event` | `ijson` | [890](../../src/projection.rs#L890) | [endpoint::projection::ijson](../../src/projection.rs#L901) |
| `session_event` | `surface.then` | [893](../../src/projection.rs#L893) | receiver-type-required |
| `session_event` | `SurfaceOperation::Append` | [893](../../src/projection.rs#L893) | external-constructor-callback-or-unresolved |
| `session_event` | `"append".to_owned` | [893](../../src/projection.rs#L893) | receiver-type-required |
| `event_value` | `serde_json::to_value(event.raw()).map_err` | [898](../../src/projection.rs#L898) | receiver-type-required |
| `event_value` | `serde_json::to_value` | [898](../../src/projection.rs#L898) | external-constructor-callback-or-unresolved |
| `event_value` | `event.raw` | [898](../../src/projection.rs#L898) | receiver-type-required |
| `ijson` | `serde_json::to_vec(&value).map_err` | [902](../../src/projection.rs#L902) | receiver-type-required |
| `ijson` | `serde_json::to_vec` | [902](../../src/projection.rs#L902) | external-constructor-callback-or-unresolved |
| `ijson` | `IJsonValue::parse(&bytes).map_err` | [903](../../src/projection.rs#L903) | receiver-type-required |
| `ijson` | `IJsonValue::parse` | [903](../../src/projection.rs#L903) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `text` | `value         .get(field)         .and_then(Value::as_str)         .ok_or` | [907](../../src/projection.rs#L907) | receiver-type-required |
| `text` | `value         .get(field)         .and_then` | [907](../../src/projection.rs#L907) | receiver-type-required |
| `text` | `value         .get` | [907](../../src/projection.rs#L907) | receiver-type-required |
| `text` | `ProjectionError::MissingField` | [910](../../src/projection.rs#L910) | external-constructor-callback-or-unresolved |
| `turn` | `event.turn().ok_or` | [914](../../src/projection.rs#L914) | receiver-type-required |
| `turn` | `event.turn` | [914](../../src/projection.rs#L914) | receiver-type-required |
| `turn` | `ProjectionError::MissingField` | [914](../../src/projection.rs#L914) | external-constructor-callback-or-unresolved |
| `wire_usage` | `Map::new` | [918](../../src/projection.rs#L918) | external-constructor-callback-or-unresolved |
| `wire_usage` | `value.get(source).and_then` | [926](../../src/projection.rs#L926) | receiver-type-required |
| `wire_usage` | `value.get` | [926](../../src/projection.rs#L926) | receiver-type-required |
| `wire_usage` | `raw                 .parse::<u64>()                 .map_err` | [927](../../src/projection.rs#L927) | receiver-type-required |
| `wire_usage` | `raw                 .parse::<u64>` | [927](../../src/projection.rs#L927) | receiver-type-required |
| `wire_usage` | `ProjectionError::Usage` | [929](../../src/projection.rs#L929), [931](../../src/projection.rs#L931) | external-constructor-callback-or-unresolved |
| `wire_usage` | `raw.to_owned` | [929](../../src/projection.rs#L929), [931](../../src/projection.rs#L931) | receiver-type-required |
| `wire_usage` | `Err` | [931](../../src/projection.rs#L931) | external-constructor-callback-or-unresolved |
| `wire_usage` | `usage.insert` | [933](../../src/projection.rs#L933) | receiver-type-required |
| `wire_usage` | `destination.to_owned` | [933](../../src/projection.rs#L933) | receiver-type-required |
| `wire_usage` | `Ok` | [936](../../src/projection.rs#L936) | external-constructor-callback-or-unresolved |
| `wire_usage` | `Value::Object` | [936](../../src/projection.rs#L936) | external-constructor-callback-or-unresolved |
| `tool_result_wire` | `value         .get("outcome")         .ok_or` | [962](../../src/projection.rs#L962) | receiver-type-required |
| `tool_result_wire` | `value         .get` | [962](../../src/projection.rs#L962) | receiver-type-required |
| `tool_result_wire` | `ProjectionError::MissingField` | [964](../../src/projection.rs#L964) | external-constructor-callback-or-unresolved |
| `tool_result_wire` | `value.get` | [965](../../src/projection.rs#L965), [969](../../src/projection.rs#L969) | receiver-type-required |
| `tool_result_wire` | `resolve_spill` | [966](../../src/projection.rs#L966) | [endpoint::projection::resolve_spill](../../src/projection.rs#L1124) |
| `tool_result_wire` | `value.get("meta").cloned` | [969](../../src/projection.rs#L969) | receiver-type-required |
| `tool_result_wire` | `failure_object` | [979](../../src/projection.rs#L979) | [endpoint::projection::failure_object](../../src/projection.rs#L1053) |
| `tool_result_wire` | `text_content` | [981](../../src/projection.rs#L981), [996](../../src/projection.rs#L996), [1006](../../src/projection.rs#L1006), [1018](../../src/projection.rs#L1018), [1030](../../src/projection.rs#L1030) | [endpoint::projection::text_content](../../src/projection.rs#L1101) |
| `tool_result_wire` | `Some` | [982](../../src/projection.rs#L982), [988](../../src/projection.rs#L988), [994](../../src/projection.rs#L994), [997](../../src/projection.rs#L997), [999](../../src/projection.rs#L999), [1003](../../src/projection.rs#L1003), [1007](../../src/projection.rs#L1007), [1009](../../src/projection.rs#L1009), [1019](../../src/projection.rs#L1019), [1021](../../src/projection.rs#L1021), [1031](../../src/projection.rs#L1031), [1033](../../src/projection.rs#L1033) | external-constructor-callback-or-unresolved |
| `tool_result_wire` | `tool_error` | [982](../../src/projection.rs#L982), [988](../../src/projection.rs#L988), [997](../../src/projection.rs#L997), [1007](../../src/projection.rs#L1007), [1019](../../src/projection.rs#L1019), [1031](../../src/projection.rs#L1031) | [endpoint::projection::tool_error](../../src/projection.rs#L1097) |
| `tool_result_wire` | `failure_error_name` | [982](../../src/projection.rs#L982) | [endpoint::projection::failure_error_name](../../src/projection.rs#L1084) |
| `tool_result_wire` | `object.get("aborted").and_then` | [994](../../src/projection.rs#L994), [1003](../../src/projection.rs#L1003) | receiver-type-required |
| `tool_result_wire` | `object.get` | [994](../../src/projection.rs#L994), [1003](../../src/projection.rs#L1003), [1012](../../src/projection.rs#L1012), [1024](../../src/projection.rs#L1024) | receiver-type-required |
| `tool_result_wire` | `object.get("denied").and_then(Value::as_str).is_some` | [1012](../../src/projection.rs#L1012) | receiver-type-required |
| `tool_result_wire` | `object.get("denied").and_then` | [1012](../../src/projection.rs#L1012) | receiver-type-required |
| `tool_result_wire` | `object                 .get("denied")                 .and_then(Value::as_str)                 .expect` | [1013](../../src/projection.rs#L1013) | receiver-type-required |
| `tool_result_wire` | `object                 .get("denied")                 .and_then` | [1013](../../src/projection.rs#L1013) | receiver-type-required |
| `tool_result_wire` | `object                 .get` | [1013](../../src/projection.rs#L1013), [1025](../../src/projection.rs#L1025) | receiver-type-required |
| `tool_result_wire` | `object.get("withheld").and_then(Value::as_str).is_some` | [1024](../../src/projection.rs#L1024) | receiver-type-required |
| `tool_result_wire` | `object.get("withheld").and_then` | [1024](../../src/projection.rs#L1024) | receiver-type-required |
| `tool_result_wire` | `object                 .get("withheld")                 .and_then(Value::as_str)                 .expect` | [1025](../../src/projection.rs#L1025) | receiver-type-required |
| `tool_result_wire` | `object                 .get("withheld")                 .and_then` | [1025](../../src/projection.rs#L1025) | receiver-type-required |
| `tool_result_wire` | `Err` | [1036](../../src/projection.rs#L1036) | external-constructor-callback-or-unresolved |
| `tool_result_wire` | `ProjectionError::InvalidField` | [1036](../../src/projection.rs#L1036) | external-constructor-callback-or-unresolved |
| `tool_result_wire` | `Map::new` | [1038](../../src/projection.rs#L1038) | external-constructor-callback-or-unresolved |
| `tool_result_wire` | `meta.insert` | [1039](../../src/projection.rs#L1039), [1041](../../src/projection.rs#L1041), [1044](../../src/projection.rs#L1044) | receiver-type-required |
| `tool_result_wire` | `"kernel_outcome".to_owned` | [1039](../../src/projection.rs#L1039) | receiver-type-required |
| `tool_result_wire` | `"reason".to_owned` | [1041](../../src/projection.rs#L1041) | receiver-type-required |
| `tool_result_wire` | `"source".to_owned` | [1044](../../src/projection.rs#L1044) | receiver-type-required |
| `tool_result_wire` | `Ok` | [1046](../../src/projection.rs#L1046) | external-constructor-callback-or-unresolved |
| `tool_result_wire` | `Value::Object` | [1046](../../src/projection.rs#L1046) | external-constructor-callback-or-unresolved |
| `failure_object` | `content.clone` | [1055](../../src/projection.rs#L1055) | receiver-type-required |
| `failure_object` | `blocks.as_slice` | [1057](../../src/projection.rs#L1057) | receiver-type-required |
| `failure_object` | `block.get("type").and_then` | [1060](../../src/projection.rs#L1060) | receiver-type-required |
| `failure_object` | `block.get` | [1060](../../src/projection.rs#L1060), [1063](../../src/projection.rs#L1063) | receiver-type-required |
| `failure_object` | `Some` | [1060](../../src/projection.rs#L1060), [1078](../../src/projection.rs#L1078) | external-constructor-callback-or-unresolved |
| `failure_object` | `serde_json::from_str::<Value>(block.get("text")?.as_str()?).ok` | [1063](../../src/projection.rs#L1063) | receiver-type-required |
| `failure_object` | `serde_json::from_str::<Value>` | [1063](../../src/projection.rs#L1063) | external-constructor-callback-or-unresolved |
| `failure_object` | `block.get("text")?.as_str` | [1063](../../src/projection.rs#L1063) | receiver-type-required |
| `failure_object` | `object.as_object` | [1067](../../src/projection.rs#L1067) | receiver-type-required |
| `failure_object` | `object.contains_key` | [1070](../../src/projection.rs#L1070) | receiver-type-required |
| `failure_object` | `object.get("code")?.as_str` | [1073](../../src/projection.rs#L1073) | receiver-type-required |
| `failure_object` | `object.get` | [1073](../../src/projection.rs#L1073), [1074](../../src/projection.rs#L1074) | receiver-type-required |
| `failure_object` | `object.get("message")?.as_str` | [1074](../../src/projection.rs#L1074) | receiver-type-required |
| `failure_object` | `code.is_empty` | [1075](../../src/projection.rs#L1075) | receiver-type-required |
| `failure_object` | `message.is_empty` | [1075](../../src/projection.rs#L1075) | receiver-type-required |
| `failure_object` | `code.to_owned` | [1078](../../src/projection.rs#L1078) | receiver-type-required |
| `failure_object` | `message.to_owned` | [1078](../../src/projection.rs#L1078) | receiver-type-required |
| `failure_error_name` | `code.split(['_', '-', '.'])         .filter(&#124;segment&#124; !segment.is_empty())         .map(&#124;segment&#124; {             let mut characters = segment.chars();             match characters.next() {                 None => String::new(),                 Some(first) => first.to_uppercase().chain(characters).collect(),             }         })         .collect` | [1085](../../src/projection.rs#L1085) | receiver-type-required |
| `failure_error_name` | `code.split(['_', '-', '.'])         .filter(&#124;segment&#124; !segment.is_empty())         .map` | [1085](../../src/projection.rs#L1085) | receiver-type-required |
| `failure_error_name` | `code.split(['_', '-', '.'])         .filter` | [1085](../../src/projection.rs#L1085) | receiver-type-required |
| `failure_error_name` | `code.split` | [1085](../../src/projection.rs#L1085) | receiver-type-required |
| `failure_error_name` | `segment.is_empty` | [1086](../../src/projection.rs#L1086) | receiver-type-required |
| `failure_error_name` | `segment.chars` | [1088](../../src/projection.rs#L1088) | receiver-type-required |
| `failure_error_name` | `characters.next` | [1089](../../src/projection.rs#L1089) | receiver-type-required |
| `failure_error_name` | `String::new` | [1090](../../src/projection.rs#L1090) | external-constructor-callback-or-unresolved |
| `failure_error_name` | `first.to_uppercase().chain(characters).collect` | [1091](../../src/projection.rs#L1091) | receiver-type-required |
| `failure_error_name` | `first.to_uppercase().chain` | [1091](../../src/projection.rs#L1091) | receiver-type-required |
| `failure_error_name` | `first.to_uppercase` | [1091](../../src/projection.rs#L1091) | receiver-type-required |
| `resolve_spill` | `value.get("$spill").and_then` | [1125](../../src/projection.rs#L1125) | receiver-type-required |
| `resolve_spill` | `value.get` | [1125](../../src/projection.rs#L1125) | receiver-type-required |
| `resolve_spill` | `Ok` | [1126](../../src/projection.rs#L1126) | external-constructor-callback-or-unresolved |
| `resolve_spill` | `value.clone` | [1126](../../src/projection.rs#L1126) | receiver-type-required |
| `resolve_spill` | `spill         .get("asset")         .and_then(Value::as_str)         .ok_or` | [1128](../../src/projection.rs#L1128) | receiver-type-required |
| `resolve_spill` | `spill         .get("asset")         .and_then` | [1128](../../src/projection.rs#L1128) | receiver-type-required |
| `resolve_spill` | `spill         .get` | [1128](../../src/projection.rs#L1128), [1132](../../src/projection.rs#L1132) | receiver-type-required |
| `resolve_spill` | `ProjectionError::InvalidField` | [1131](../../src/projection.rs#L1131), [1135](../../src/projection.rs#L1135) | external-constructor-callback-or-unresolved |
| `resolve_spill` | `spill         .get("bytes")         .and_then(Value::as_u64)         .ok_or` | [1132](../../src/projection.rs#L1132) | receiver-type-required |
| `resolve_spill` | `spill         .get("bytes")         .and_then` | [1132](../../src/projection.rs#L1132) | receiver-type-required |
| `resolve_spill` | `AssetStore::open_read_only` | [1136](../../src/projection.rs#L1136) | [store::asset::AssetStore::open_read_only](../../../store/src/asset.rs#L35) |
| `resolve_spill` | `journal.thread_folder().join` | [1136](../../src/projection.rs#L1136) | receiver-type-required |
| `resolve_spill` | `journal.thread_folder` | [1136](../../src/projection.rs#L1136) | receiver-type-required |
| `resolve_spill` | `assets.read_verified` | [1137](../../src/projection.rs#L1137) | receiver-type-required |
| `resolve_spill` | `bytes.len` | [1138](../../src/projection.rs#L1138), [1142](../../src/projection.rs#L1142) | receiver-type-required |
| `resolve_spill` | `Err` | [1139](../../src/projection.rs#L1139) | external-constructor-callback-or-unresolved |
| `resolve_spill` | `asset.to_owned` | [1140](../../src/projection.rs#L1140) | receiver-type-required |
| `resolve_spill` | `IJsonValue::parse` | [1145](../../src/projection.rs#L1145) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `resolve_spill` | `serde_json::to_value(parsed).map_err` | [1146](../../src/projection.rs#L1146) | receiver-type-required |
| `resolve_spill` | `serde_json::to_value` | [1146](../../src/projection.rs#L1146) | external-constructor-callback-or-unresolved |
| `settle_reason` | `text` | [1150](../../src/projection.rs#L1150) | [endpoint::projection::text](../../src/projection.rs#L906) |
| `settle_reason` | `Ok` | [1151](../../src/projection.rs#L1151), [1152](../../src/projection.rs#L1152), [1154](../../src/projection.rs#L1154), [1155](../../src/projection.rs#L1155), [1156](../../src/projection.rs#L1156), [1157](../../src/projection.rs#L1157) | external-constructor-callback-or-unresolved |
| `settle_reason` | `value.get("reason").and_then` | [1153](../../src/projection.rs#L1153) | receiver-type-required |
| `settle_reason` | `value.get` | [1153](../../src/projection.rs#L1153) | receiver-type-required |
| `settle_reason` | `Err` | [1159](../../src/projection.rs#L1159) | external-constructor-callback-or-unresolved |
| `settle_reason` | `ProjectionError::SettleOutcome` | [1159](../../src/projection.rs#L1159) | external-constructor-callback-or-unresolved |
| `settle_reason` | `other.to_owned` | [1159](../../src/projection.rs#L1159) | receiver-type-required |
| `timestamp_millis` | `value.len` | [1164](../../src/projection.rs#L1164) | receiver-type-required |
| `timestamp_millis` | `Err` | [1173](../../src/projection.rs#L1173), [1193](../../src/projection.rs#L1193) | external-constructor-callback-or-unresolved |
| `timestamp_millis` | `ProjectionError::Timestamp` | [1173](../../src/projection.rs#L1173), [1178](../../src/projection.rs#L1178), [1193](../../src/projection.rs#L1193) | external-constructor-callback-or-unresolved |
| `timestamp_millis` | `value.to_owned` | [1173](../../src/projection.rs#L1173), [1178](../../src/projection.rs#L1178), [1193](../../src/projection.rs#L1193) | receiver-type-required |
| `timestamp_millis` | `value[range]             .parse::<i64>()             .map_err` | [1176](../../src/projection.rs#L1176) | receiver-type-required |
| `timestamp_millis` | `value[range]             .parse::<i64>` | [1176](../../src/projection.rs#L1176) | receiver-type-required |
| `timestamp_millis` | `parse` | [1180](../../src/projection.rs#L1180), [1181](../../src/projection.rs#L1181), [1182](../../src/projection.rs#L1182), [1183](../../src/projection.rs#L1183), [1184](../../src/projection.rs#L1184), [1185](../../src/projection.rs#L1185), [1186](../../src/projection.rs#L1186) | external-constructor-callback-or-unresolved |
| `timestamp_millis` | `(1..=12).contains` | [1187](../../src/projection.rs#L1187) | receiver-type-required |
| `timestamp_millis` | `(1..=31).contains` | [1188](../../src/projection.rs#L1188) | receiver-type-required |
| `timestamp_millis` | `(0..=23).contains` | [1189](../../src/projection.rs#L1189) | receiver-type-required |
| `timestamp_millis` | `(0..=59).contains` | [1190](../../src/projection.rs#L1190), [1191](../../src/projection.rs#L1191) | receiver-type-required |
| `timestamp_millis` | `days_from_civil` | [1195](../../src/projection.rs#L1195) | [endpoint::projection::days_from_civil](../../src/projection.rs#L1199) |
| `timestamp_millis` | `Ok` | [1196](../../src/projection.rs#L1196) | external-constructor-callback-or-unresolved |
| `days_from_civil` | `i64::from` | [1200](../../src/projection.rs#L1200) | external-constructor-callback-or-unresolved |
| `stream_usage_keeps_partial_reports_in_the_transient_lane` | `Projector::default` | [1265](../../src/projection.rs#L1265) | external-constructor-callback-or-unresolved |
| `stream_usage_keeps_partial_reports_in_the_transient_lane` | `projector.attempts.insert` | [1266](../../src/projection.rs#L1266) | receiver-type-required |
| `stream_usage_keeps_partial_reports_in_the_transient_lane` | `"a".to_owned` | [1267](../../src/projection.rs#L1267), [1277](../../src/projection.rs#L1277), [1291](../../src/projection.rs#L1291) | receiver-type-required |
| `stream_usage_keeps_partial_reports_in_the_transient_lane` | `"e".to_owned` | [1271](../../src/projection.rs#L1271) | receiver-type-required |
| `stream_usage_keeps_partial_reports_in_the_transient_lane` | `"usage".to_owned` | [1279](../../src/projection.rs#L1279) | receiver-type-required |
| `stream_usage_keeps_partial_reports_in_the_transient_lane` | `r#"{"availability":"reported","output_tokens":"12"}"#.to_owned` | [1281](../../src/projection.rs#L1281) | receiver-type-required |
| `stream_usage_keeps_partial_reports_in_the_transient_lane` | `projector.stream_event(&frame).unwrap` | [1286](../../src/projection.rs#L1286) | receiver-type-required |
| `stream_usage_keeps_partial_reports_in_the_transient_lane` | `projector.stream_event` | [1286](../../src/projection.rs#L1286) | receiver-type-required |
| `stream_usage_keeps_partial_reports_in_the_transient_lane` | `serde_json::to_value(event.data).unwrap` | [1287](../../src/projection.rs#L1287) | receiver-type-required |
| `stream_usage_keeps_partial_reports_in_the_transient_lane` | `serde_json::to_value` | [1287](../../src/projection.rs#L1287) | external-constructor-callback-or-unresolved |
| `stream_usage_keeps_partial_reports_in_the_transient_lane` | `projector.terminal_attempts.insert` | [1291](../../src/projection.rs#L1291) | receiver-type-required |
| `ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection` | `tempfile::tempdir().unwrap` | [1297](../../src/projection.rs#L1297) | receiver-type-required |
| `ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection` | `tempfile::tempdir` | [1297](../../src/projection.rs#L1297) | external-constructor-callback-or-unresolved |
| `ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection` | `Projector::default` | [1298](../../src/projection.rs#L1298) | external-constructor-callback-or-unresolved |
| `ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection` | `projector.attempts.insert` | [1299](../../src/projection.rs#L1299) | receiver-type-required |
| `ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection` | `"attempt-1".to_owned` | [1300](../../src/projection.rs#L1300) | receiver-type-required |
| `ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection` | `"epoch-1".to_owned` | [1304](../../src/projection.rs#L1304) | receiver-type-required |
| `ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection` | `Event::decode(&serde_json::to_vec(&raw).unwrap()).unwrap` | [1318](../../src/projection.rs#L1318) | receiver-type-required |
| `ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection` | `Event::decode` | [1318](../../src/projection.rs#L1318) | external-constructor-callback-or-unresolved |
| `ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection` | `serde_json::to_vec(&raw).unwrap` | [1318](../../src/projection.rs#L1318) | receiver-type-required |
| `ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection` | `serde_json::to_vec` | [1318](../../src/projection.rs#L1318) | external-constructor-callback-or-unresolved |
| `ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection` | `folder.path` | [1320](../../src/projection.rs#L1320) | receiver-type-required |
| `ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection` | `Vec::new` | [1322](../../src/projection.rs#L1322) | external-constructor-callback-or-unresolved |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `Vec::new` | [1332](../../src/projection.rs#L1332) | external-constructor-callback-or-unresolved |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `source.lines` | [1334](../../src/projection.rs#L1334) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `serde_json::from_str(line).unwrap` | [1335](../../src/projection.rs#L1335) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `serde_json::from_str` | [1335](../../src/projection.rs#L1335) | external-constructor-callback-or-unresolved |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `value["kind"].as_str().unwrap` | [1336](../../src/projection.rs#L1336) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `value["kind"].as_str` | [1336](../../src/projection.rs#L1336) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `value.as_object_mut().unwrap().remove` | [1341](../../src/projection.rs#L1341), [1345](../../src/projection.rs#L1345) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `value.as_object_mut().unwrap` | [1341](../../src/projection.rs#L1341), [1345](../../src/projection.rs#L1345) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `value.as_object_mut` | [1341](../../src/projection.rs#L1341), [1345](../../src/projection.rs#L1345) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `bytes.extend` | [1351](../../src/projection.rs#L1351), [1358](../../src/projection.rs#L1358) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `serde_json_canonicalizer::to_vec(&value).unwrap` | [1351](../../src/projection.rs#L1351) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `serde_json_canonicalizer::to_vec` | [1351](../../src/projection.rs#L1351), [1358](../../src/projection.rs#L1358) | external-constructor-callback-or-unresolved |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `bytes.push` | [1352](../../src/projection.rs#L1352), [1359](../../src/projection.rs#L1359) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `serde_json_canonicalizer::to_vec(&event).unwrap` | [1358](../../src/projection.rs#L1358) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `schema::validate_historical_ledger(&bytes, schema::READER_VERSION)             .expect` | [1364](../../src/projection.rs#L1364) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `schema::validate_historical_ledger` | [1364](../../src/projection.rs#L1364) | [schema::fold::validate_historical_ledger](../../../schema/src/fold.rs#L1208) |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `tempfile::tempdir().unwrap` | [1366](../../src/projection.rs#L1366) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `tempfile::tempdir` | [1366](../../src/projection.rs#L1366) | external-constructor-callback-or-unresolved |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `Projector::read_only_legacy_history(&ledger, folder.path()).unwrap` | [1367](../../src/projection.rs#L1367) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `Projector::read_only_legacy_history` | [1367](../../src/projection.rs#L1367) | external-constructor-callback-or-unresolved |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `folder.path` | [1367](../../src/projection.rs#L1367) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `records             .iter()             .find(&#124;record&#124; record.event.event_type == "assistant/message")             .expect` | [1368](../../src/projection.rs#L1368) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `records             .iter()             .find` | [1368](../../src/projection.rs#L1368) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `records             .iter` | [1368](../../src/projection.rs#L1368) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `serde_json::to_value(&assistant.event.data).unwrap` | [1372](../../src/projection.rs#L1372) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `serde_json::to_value` | [1372](../../src/projection.rs#L1372) | external-constructor-callback-or-unresolved |
| `user_message_projects_file_blocks_and_keeps_images_verbatim` | `"b".repeat` | [1387](../../src/projection.rs#L1387) | receiver-type-required |
| `user_message_projects_file_blocks_and_keeps_images_verbatim` | `user_message(&input, 2, 1, 1.0).expect` | [1395](../../src/projection.rs#L1395) | receiver-type-required |
| `user_message_projects_file_blocks_and_keeps_images_verbatim` | `user_message` | [1395](../../src/projection.rs#L1395) | external-constructor-callback-or-unresolved |
| `user_message_projects_file_blocks_and_keeps_images_verbatim` | `serde_json::from_slice(&serde_json::to_vec(&event.data).unwrap()).unwrap` | [1397](../../src/projection.rs#L1397) | receiver-type-required |
| `user_message_projects_file_blocks_and_keeps_images_verbatim` | `serde_json::from_slice` | [1397](../../src/projection.rs#L1397) | external-constructor-callback-or-unresolved |
| `user_message_projects_file_blocks_and_keeps_images_verbatim` | `serde_json::to_vec(&event.data).unwrap` | [1397](../../src/projection.rs#L1397) | receiver-type-required |
| `user_message_projects_file_blocks_and_keeps_images_verbatim` | `serde_json::to_vec` | [1397](../../src/projection.rs#L1397) | external-constructor-callback-or-unresolved |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `tempfile::tempdir().unwrap` | [1410](../../src/projection.rs#L1410) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `tempfile::tempdir` | [1410](../../src/projection.rs#L1410) | external-constructor-callback-or-unresolved |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `EndpointJournal::open(folder.path()).unwrap` | [1411](../../src/projection.rs#L1411) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `EndpointJournal::open` | [1411](../../src/projection.rs#L1411) | external-constructor-callback-or-unresolved |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `folder.path` | [1411](../../src/projection.rs#L1411) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `Projector::default` | [1412](../../src/projection.rs#L1412) | external-constructor-callback-or-unresolved |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `projector.epochs.insert` | [1413](../../src/projection.rs#L1413) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `"epoch".into` | [1414](../../src/projection.rs#L1414), [1426](../../src/projection.rs#L1426) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `"deepseek_responses_v1".into` | [1416](../../src/projection.rs#L1416) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `"deepseek-flash".into` | [1417](../../src/projection.rs#L1417) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `projector.attempts.insert` | [1421](../../src/projection.rs#L1421) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `attempt.into` | [1422](../../src/projection.rs#L1422) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `Vec::new` | [1431](../../src/projection.rs#L1431) | external-constructor-callback-or-unresolved |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `[             json!({"kind":"reasoning","turn":1,"attempt":"a1","content":"think first"}),             json!({"kind":"reasoning","turn":1,"attempt":"a1","content":"then decide"}),             json!({"kind":"output","turn":1,"attempt":"a1","final_answer":true,"usage":{"availability":"unavailable"},"content":[{"type":"text","text":"answer"}],"sealed":{"version":1,"adapter":"deepseek_responses_v1","fragments":"[]"}}),             json!({"kind":"output","turn":1,"attempt":"a2","final_answer":true,"usage":{"availability":"unavailable"},"content":[{"type":"text","text":"plain"}],"sealed":{"version":1,"adapter":"deepseek_responses_v1","fragments":"[]"}}),         ].into_iter().enumerate` | [1432](../../src/projection.rs#L1432) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `[             json!({"kind":"reasoning","turn":1,"attempt":"a1","content":"think first"}),             json!({"kind":"reasoning","turn":1,"attempt":"a1","content":"then decide"}),             json!({"kind":"output","turn":1,"attempt":"a1","final_answer":true,"usage":{"availability":"unavailable"},"content":[{"type":"text","text":"answer"}],"sealed":{"version":1,"adapter":"deepseek_responses_v1","fragments":"[]"}}),             json!({"kind":"output","turn":1,"attempt":"a2","final_answer":true,"usage":{"availability":"unavailable"},"content":[{"type":"text","text":"plain"}],"sealed":{"version":1,"adapter":"deepseek_responses_v1","fragments":"[]"}}),         ].into_iter` | [1432](../../src/projection.rs#L1432) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `Event::decode(&serde_json::to_vec(&raw).unwrap()).unwrap` | [1440](../../src/projection.rs#L1440) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `Event::decode` | [1440](../../src/projection.rs#L1440) | external-constructor-callback-or-unresolved |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `serde_json::to_vec(&raw).unwrap` | [1440](../../src/projection.rs#L1440) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `serde_json::to_vec` | [1440](../../src/projection.rs#L1440), [1446](../../src/projection.rs#L1446), [1456](../../src/projection.rs#L1456) | external-constructor-callback-or-unresolved |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `projector.project(&event, &journal).unwrap` | [1441](../../src/projection.rs#L1441) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `projector.project` | [1441](../../src/projection.rs#L1441) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `messages.extend` | [1442](../../src/projection.rs#L1442) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `wire.into_iter().filter(&#124;(_, _, e)&#124; e.event_type == "assistant/message").map` | [1442](../../src/projection.rs#L1442) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `wire.into_iter().filter` | [1442](../../src/projection.rs#L1442) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `wire.into_iter` | [1442](../../src/projection.rs#L1442) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `serde_json::from_slice(&serde_json::to_vec(&messages[0].data).unwrap()).unwrap` | [1446](../../src/projection.rs#L1446) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `serde_json::from_slice` | [1446](../../src/projection.rs#L1446), [1456](../../src/projection.rs#L1456) | external-constructor-callback-or-unresolved |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `serde_json::to_vec(&messages[0].data).unwrap` | [1446](../../src/projection.rs#L1446) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `serde_json::from_slice(&serde_json::to_vec(&messages[1].data).unwrap()).unwrap` | [1456](../../src/projection.rs#L1456) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `serde_json::to_vec(&messages[1].data).unwrap` | [1456](../../src/projection.rs#L1456) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `tempfile::tempdir().unwrap` | [1469](../../src/projection.rs#L1469) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `tempfile::tempdir` | [1469](../../src/projection.rs#L1469) | external-constructor-callback-or-unresolved |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `EndpointJournal::open(folder.path()).unwrap` | [1470](../../src/projection.rs#L1470) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `EndpointJournal::open` | [1470](../../src/projection.rs#L1470) | external-constructor-callback-or-unresolved |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `folder.path` | [1470](../../src/projection.rs#L1470) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `Projector::default` | [1471](../../src/projection.rs#L1471) | external-constructor-callback-or-unresolved |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `projector.epochs.insert` | [1472](../../src/projection.rs#L1472) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `"epoch".into` | [1473](../../src/projection.rs#L1473), [1489](../../src/projection.rs#L1489) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `"responses".into` | [1475](../../src/projection.rs#L1475) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `"test".into` | [1476](../../src/projection.rs#L1476) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `Vec::new` | [1479](../../src/projection.rs#L1479) | external-constructor-callback-or-unresolved |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `[             json!({"kind":"output","turn":1,"attempt":"first","final_answer":true,"usage":{"availability":"unavailable"},"content":[{"type":"text","text":"draft"}],"sealed":{"version":1,"adapter":"responses","fragments":"[]"}}),             json!({"kind":"state","turn":1,"subkind":"validation.feedback","visibility":"model","payload":{"instruction":"repair"}}),             json!({"kind":"output","turn":1,"attempt":"repair","final_answer":true,"usage":{"availability":"unavailable"},"content":[{"type":"text","text":"repaired answer"}],"sealed":{"version":1,"adapter":"responses","fragments":"[]"}}),             json!({"kind":"settle","turn":1,"outcome":"completed","validation":{"outcome":"pass","candidate_seq":10,"decision_seq":11,"promoted_output_seq":5}}),         ].into_iter().enumerate` | [1480](../../src/projection.rs#L1480) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `[             json!({"kind":"output","turn":1,"attempt":"first","final_answer":true,"usage":{"availability":"unavailable"},"content":[{"type":"text","text":"draft"}],"sealed":{"version":1,"adapter":"responses","fragments":"[]"}}),             json!({"kind":"state","turn":1,"subkind":"validation.feedback","visibility":"model","payload":{"instruction":"repair"}}),             json!({"kind":"output","turn":1,"attempt":"repair","final_answer":true,"usage":{"availability":"unavailable"},"content":[{"type":"text","text":"repaired answer"}],"sealed":{"version":1,"adapter":"responses","fragments":"[]"}}),             json!({"kind":"settle","turn":1,"outcome":"completed","validation":{"outcome":"pass","candidate_seq":10,"decision_seq":11,"promoted_output_seq":5}}),         ].into_iter` | [1480](../../src/projection.rs#L1480) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `raw["attempt"].as_str` | [1488](../../src/projection.rs#L1488) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `projector.attempts.insert` | [1489](../../src/projection.rs#L1489) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `attempt.into` | [1489](../../src/projection.rs#L1489) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `Event::decode(&serde_json::to_vec(&raw).unwrap()).unwrap` | [1491](../../src/projection.rs#L1491) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `Event::decode` | [1491](../../src/projection.rs#L1491) | external-constructor-callback-or-unresolved |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `serde_json::to_vec(&raw).unwrap` | [1491](../../src/projection.rs#L1491) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `serde_json::to_vec` | [1491](../../src/projection.rs#L1491) | external-constructor-callback-or-unresolved |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `projector.project(&event, &journal).unwrap` | [1492](../../src/projection.rs#L1492) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `projector.project` | [1492](../../src/projection.rs#L1492) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `wire.iter().filter(&#124;(_, _, e)&#124; e.event_type == "turn/end").count` | [1493](../../src/projection.rs#L1493) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `wire.iter().filter` | [1493](../../src/projection.rs#L1493) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `wire.iter` | [1493](../../src/projection.rs#L1493) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `ends.extend` | [1495](../../src/projection.rs#L1495) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `wire.into_iter().filter` | [1495](../../src/projection.rs#L1495) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `wire.into_iter` | [1495](../../src/projection.rs#L1495) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `serde_json::to_value(&ends[0].2.data).unwrap` | [1499](../../src/projection.rs#L1499) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `serde_json::to_value` | [1499](../../src/projection.rs#L1499) | external-constructor-callback-or-unresolved |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `tempfile::tempdir().unwrap` | [1506](../../src/projection.rs#L1506) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `tempfile::tempdir` | [1506](../../src/projection.rs#L1506) | external-constructor-callback-or-unresolved |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `EndpointJournal::open(folder.path()).unwrap` | [1507](../../src/projection.rs#L1507) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `EndpointJournal::open` | [1507](../../src/projection.rs#L1507) | external-constructor-callback-or-unresolved |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `folder.path` | [1507](../../src/projection.rs#L1507) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `Projector::default` | [1508](../../src/projection.rs#L1508) | external-constructor-callback-or-unresolved |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `projector.epochs.insert` | [1509](../../src/projection.rs#L1509) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `"epoch".into` | [1510](../../src/projection.rs#L1510), [1521](../../src/projection.rs#L1521) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `"responses".into` | [1512](../../src/projection.rs#L1512) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `"test".into` | [1513](../../src/projection.rs#L1513) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `projector.attempts.insert` | [1516](../../src/projection.rs#L1516) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `"answer".into` | [1517](../../src/projection.rs#L1517) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `Vec::new` | [1525](../../src/projection.rs#L1525) | external-constructor-callback-or-unresolved |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `Event::decode(&serde_json::to_vec(&raw).unwrap()).unwrap` | [1535](../../src/projection.rs#L1535) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `Event::decode` | [1535](../../src/projection.rs#L1535) | external-constructor-callback-or-unresolved |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `serde_json::to_vec(&raw).unwrap` | [1535](../../src/projection.rs#L1535) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `serde_json::to_vec` | [1535](../../src/projection.rs#L1535) | external-constructor-callback-or-unresolved |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `events.extend` | [1536](../../src/projection.rs#L1536) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `projector.project(&event, &journal).unwrap` | [1536](../../src/projection.rs#L1536) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `projector.project` | [1536](../../src/projection.rs#L1536) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `events             .iter()             .find(&#124;(_, _, event)&#124; event.event_type == "turn/end")             .unwrap` | [1538](../../src/projection.rs#L1538) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `events             .iter()             .find` | [1538](../../src/projection.rs#L1538) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `events             .iter` | [1538](../../src/projection.rs#L1538) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `serde_json::to_value(&end.2.data).unwrap` | [1542](../../src/projection.rs#L1542) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `serde_json::to_value` | [1542](../../src/projection.rs#L1542) | external-constructor-callback-or-unresolved |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `tempfile::tempdir().unwrap` | [1549](../../src/projection.rs#L1549) | receiver-type-required |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `tempfile::tempdir` | [1549](../../src/projection.rs#L1549) | external-constructor-callback-or-unresolved |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `EndpointJournal::open(folder.path()).unwrap` | [1550](../../src/projection.rs#L1550) | receiver-type-required |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `EndpointJournal::open` | [1550](../../src/projection.rs#L1550) | external-constructor-callback-or-unresolved |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `folder.path` | [1550](../../src/projection.rs#L1550) | receiver-type-required |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `Projector::default` | [1551](../../src/projection.rs#L1551) | external-constructor-callback-or-unresolved |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `Event::decode(&serde_json::to_vec(&raw).unwrap()).unwrap` | [1560](../../src/projection.rs#L1560) | receiver-type-required |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `Event::decode` | [1560](../../src/projection.rs#L1560) | external-constructor-callback-or-unresolved |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `serde_json::to_vec(&raw).unwrap` | [1560](../../src/projection.rs#L1560) | receiver-type-required |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `serde_json::to_vec` | [1560](../../src/projection.rs#L1560) | external-constructor-callback-or-unresolved |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `projector.project(&event, &journal).unwrap` | [1561](../../src/projection.rs#L1561) | receiver-type-required |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `projector.project` | [1561](../../src/projection.rs#L1561) | receiver-type-required |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `serde_json::to_value(&projected.data).unwrap` | [1571](../../src/projection.rs#L1571) | receiver-type-required |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `serde_json::to_value` | [1571](../../src/projection.rs#L1571) | external-constructor-callback-or-unresolved |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `raw.clone` | [1581](../../src/projection.rs#L1581) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `tempfile::tempdir().unwrap` | [1588](../../src/projection.rs#L1588) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `tempfile::tempdir` | [1588](../../src/projection.rs#L1588) | external-constructor-callback-or-unresolved |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `EndpointJournal::open(folder.path()).unwrap` | [1589](../../src/projection.rs#L1589) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `EndpointJournal::open` | [1589](../../src/projection.rs#L1589) | external-constructor-callback-or-unresolved |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `folder.path` | [1589](../../src/projection.rs#L1589) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `Projector::default` | [1590](../../src/projection.rs#L1590) | external-constructor-callback-or-unresolved |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `projector.open_steps.insert` | [1591](../../src/projection.rs#L1591) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `"epoch".into` | [1596](../../src/projection.rs#L1596) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `Event::decode(&serde_json::to_vec(&raw).unwrap()).unwrap` | [1600](../../src/projection.rs#L1600) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `Event::decode` | [1600](../../src/projection.rs#L1600) | external-constructor-callback-or-unresolved |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `serde_json::to_vec(&raw).unwrap` | [1600](../../src/projection.rs#L1600) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `serde_json::to_vec` | [1600](../../src/projection.rs#L1600) | external-constructor-callback-or-unresolved |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `event` | [1601](../../src/projection.rs#L1601), [1608](../../src/projection.rs#L1608) | external-constructor-callback-or-unresolved |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `projector.project(&original, &journal).unwrap` | [1606](../../src/projection.rs#L1606) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `projector.project` | [1606](../../src/projection.rs#L1606), [1614](../../src/projection.rs#L1614) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `projector.open_steps.remove` | [1607](../../src/projection.rs#L1607) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `projector.project(&trimmed, &journal).unwrap` | [1614](../../src/projection.rs#L1614) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `serde_json::to_value(&wire[0].2.data).unwrap` | [1615](../../src/projection.rs#L1615) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `serde_json::to_value` | [1615](../../src/projection.rs#L1615) | external-constructor-callback-or-unresolved |
| `kernel_producer_rejects_dsh_private_state_events` | `session_event("turn/start", 1.0, json!({"turn": 0}), false).expect` | [1633](../../src/projection.rs#L1633) | receiver-type-required |
| `kernel_producer_rejects_dsh_private_state_events` | `session_event` | [1633](../../src/projection.rs#L1633) | external-constructor-callback-or-unresolved |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `tempfile::tempdir().expect` | [1638](../../src/projection.rs#L1638) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `tempfile::tempdir` | [1638](../../src/projection.rs#L1638) | external-constructor-callback-or-unresolved |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `EndpointJournal::open(folder.path()).expect` | [1639](../../src/projection.rs#L1639), [1669](../../src/projection.rs#L1669) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `EndpointJournal::open` | [1639](../../src/projection.rs#L1639), [1669](../../src/projection.rs#L1669) | external-constructor-callback-or-unresolved |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `folder.path` | [1639](../../src/projection.rs#L1639), [1665](../../src/projection.rs#L1665), [1667](../../src/projection.rs#L1667), [1669](../../src/projection.rs#L1669) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `Event::decode(             br#"{"classification":"transport","detail":"user_stop","kind":"error","recoverable":false,"seq":5,"ts":"2026-10-28T00:00:00.000Z","turn":1,"v":1}"#,         ).expect` | [1640](../../src/projection.rs#L1640) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `Event::decode` | [1640](../../src/projection.rs#L1640) | external-constructor-callback-or-unresolved |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `Projector::default()             .project(&event, &journal)             .expect` | [1643](../../src/projection.rs#L1643) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `Projector::default()             .project` | [1643](../../src/projection.rs#L1643) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `Projector::default` | [1643](../../src/projection.rs#L1643), [1670](../../src/projection.rs#L1670) | external-constructor-callback-or-unresolved |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `projected[0].2.clone` | [1646](../../src/projection.rs#L1646) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `schema::IJsonValue::parse(             &serde_json::to_vec(&json!({                 "turn":1,"classification":"transport","recoverable":false,                 "message":"The provider request failed."             }))             .unwrap(),         )         .unwrap` | [1648](../../src/projection.rs#L1648) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `schema::IJsonValue::parse` | [1648](../../src/projection.rs#L1648) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `serde_json::to_vec(&json!({                 "turn":1,"classification":"transport","recoverable":false,                 "message":"The provider request failed."             }))             .unwrap` | [1649](../../src/projection.rs#L1649) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `serde_json::to_vec` | [1649](../../src/projection.rs#L1649) | external-constructor-callback-or-unresolved |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `"response-error".to_owned` | [1660](../../src/projection.rs#L1660) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `old_record.canonical_bytes().expect` | [1662](../../src/projection.rs#L1662) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `old_record.canonical_bytes` | [1662](../../src/projection.rs#L1662) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `old_bytes.push` | [1663](../../src/projection.rs#L1663) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `drop` | [1664](../../src/projection.rs#L1664) | external-constructor-callback-or-unresolved |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `std::fs::write(folder.path().join(crate::journal::JOURNAL_FILE), &old_bytes).unwrap` | [1665](../../src/projection.rs#L1665) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `std::fs::write` | [1665](../../src/projection.rs#L1665), [1667](../../src/projection.rs#L1667) | external-constructor-callback-or-unresolved |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `folder.path().join` | [1665](../../src/projection.rs#L1665), [1667](../../src/projection.rs#L1667) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `event.raw().canonical_bytes().unwrap` | [1666](../../src/projection.rs#L1666) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `event.raw().canonical_bytes` | [1666](../../src/projection.rs#L1666) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `event.raw` | [1666](../../src/projection.rs#L1666) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `std::fs::write(folder.path().join("main.jsonl"), &original_semantic).unwrap` | [1667](../../src/projection.rs#L1667) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `Projector::default()             .reconcile(&[event], &reopened)             .expect` | [1670](../../src/projection.rs#L1670) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `Projector::default()             .reconcile` | [1670](../../src/projection.rs#L1670) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `reopened.records().unwrap` | [1678](../../src/projection.rs#L1678) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `reopened.records` | [1678](../../src/projection.rs#L1678) | receiver-type-required |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `tempfile::tempdir().expect` | [1693](../../src/projection.rs#L1693) | receiver-type-required |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `tempfile::tempdir` | [1693](../../src/projection.rs#L1693) | external-constructor-callback-or-unresolved |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `EndpointJournal::open(folder.path()).expect` | [1694](../../src/projection.rs#L1694) | receiver-type-required |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `EndpointJournal::open` | [1694](../../src/projection.rs#L1694) | external-constructor-callback-or-unresolved |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `folder.path` | [1694](../../src/projection.rs#L1694) | receiver-type-required |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `Some` | [1698](../../src/projection.rs#L1698), [1704](../../src/projection.rs#L1704), [1709](../../src/projection.rs#L1709), [1714](../../src/projection.rs#L1714), [1719](../../src/projection.rs#L1719), [1724](../../src/projection.rs#L1724) | external-constructor-callback-or-unresolved |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `Event::decode(&serde_json::to_vec(&raw).expect("raw")).expect` | [1735](../../src/projection.rs#L1735) | receiver-type-required |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `Event::decode` | [1735](../../src/projection.rs#L1735) | external-constructor-callback-or-unresolved |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `serde_json::to_vec(&raw).expect` | [1735](../../src/projection.rs#L1735) | receiver-type-required |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `serde_json::to_vec` | [1735](../../src/projection.rs#L1735) | external-constructor-callback-or-unresolved |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `Projector::default()                 .project(&event, &journal)                 .expect` | [1736](../../src/projection.rs#L1736) | receiver-type-required |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `Projector::default()                 .project` | [1736](../../src/projection.rs#L1736) | receiver-type-required |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `Projector::default` | [1736](../../src/projection.rs#L1736) | external-constructor-callback-or-unresolved |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `serde_json::to_value(&wire.data).expect` | [1742](../../src/projection.rs#L1742) | receiver-type-required |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `serde_json::to_value` | [1742](../../src/projection.rs#L1742) | external-constructor-callback-or-unresolved |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `tempfile::tempdir().expect` | [1758](../../src/projection.rs#L1758) | receiver-type-required |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `tempfile::tempdir` | [1758](../../src/projection.rs#L1758) | external-constructor-callback-or-unresolved |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `EndpointJournal::open(folder.path()).expect` | [1759](../../src/projection.rs#L1759) | receiver-type-required |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `EndpointJournal::open` | [1759](../../src/projection.rs#L1759) | external-constructor-callback-or-unresolved |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `folder.path` | [1759](../../src/projection.rs#L1759) | receiver-type-required |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `Event::decode(             br#"{"classification":"provider_terminal","detail":"network_disabled","kind":"error","recoverable":false,"seq":5,"ts":"2026-09-02T14:12:34.029Z","turn":1,"v":1}"#,         )         .expect` | [1760](../../src/projection.rs#L1760) | receiver-type-required |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `Event::decode` | [1760](../../src/projection.rs#L1760) | external-constructor-callback-or-unresolved |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `Projector::default()             .project(&event, &journal)             .expect` | [1765](../../src/projection.rs#L1765) | receiver-type-required |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `Projector::default()             .project` | [1765](../../src/projection.rs#L1765) | receiver-type-required |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `Projector::default` | [1765](../../src/projection.rs#L1765) | external-constructor-callback-or-unresolved |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `projected.first().expect` | [1768](../../src/projection.rs#L1768) | receiver-type-required |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `projected.first` | [1768](../../src/projection.rs#L1768) | receiver-type-required |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `serde_json::to_value(&wire.data).expect` | [1769](../../src/projection.rs#L1769) | receiver-type-required |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `serde_json::to_value` | [1769](../../src/projection.rs#L1769) | external-constructor-callback-or-unresolved |
| `a_failed_effect_reports_its_message_and_its_own_code` | `tempfile::tempdir().expect` | [1788](../../src/projection.rs#L1788) | receiver-type-required |
| `a_failed_effect_reports_its_message_and_its_own_code` | `tempfile::tempdir` | [1788](../../src/projection.rs#L1788) | external-constructor-callback-or-unresolved |
| `a_failed_effect_reports_its_message_and_its_own_code` | `EndpointJournal::open(folder.path()).expect` | [1789](../../src/projection.rs#L1789) | receiver-type-required |
| `a_failed_effect_reports_its_message_and_its_own_code` | `EndpointJournal::open` | [1789](../../src/projection.rs#L1789) | external-constructor-callback-or-unresolved |
| `a_failed_effect_reports_its_message_and_its_own_code` | `folder.path` | [1789](../../src/projection.rs#L1789) | receiver-type-required |
| `a_failed_effect_reports_its_message_and_its_own_code` | `tool_result_wire(&value, &journal).expect` | [1800](../../src/projection.rs#L1800), [1817](../../src/projection.rs#L1817), [1835](../../src/projection.rs#L1835) | receiver-type-required |
| `a_failed_effect_reports_its_message_and_its_own_code` | `tool_result_wire` | [1800](../../src/projection.rs#L1800), [1817](../../src/projection.rs#L1817), [1835](../../src/projection.rs#L1835) | external-constructor-callback-or-unresolved |
| `a_failed_effect_reports_its_message_and_its_own_code` | `error.expect` | [1801](../../src/projection.rs#L1801) | receiver-type-required |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `tempfile::tempdir().expect` | [1843](../../src/projection.rs#L1843) | receiver-type-required |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `tempfile::tempdir` | [1843](../../src/projection.rs#L1843) | external-constructor-callback-or-unresolved |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `EndpointJournal::open(folder.path()).expect` | [1844](../../src/projection.rs#L1844) | receiver-type-required |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `EndpointJournal::open` | [1844](../../src/projection.rs#L1844) | external-constructor-callback-or-unresolved |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `folder.path` | [1844](../../src/projection.rs#L1844), [1882](../../src/projection.rs#L1882) | receiver-type-required |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `tool_result_wire(&value, &journal).expect` | [1872](../../src/projection.rs#L1872), [1890](../../src/projection.rs#L1890) | receiver-type-required |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `tool_result_wire` | [1872](../../src/projection.rs#L1872), [1890](../../src/projection.rs#L1890) | external-constructor-callback-or-unresolved |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `error.expect` | [1873](../../src/projection.rs#L1873) | receiver-type-required |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `AssetStore::new(folder.path().join("assets"))             .expect("assets")             .publish(bytes)             .expect` | [1882](../../src/projection.rs#L1882) | receiver-type-required |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `AssetStore::new(folder.path().join("assets"))             .expect("assets")             .publish` | [1882](../../src/projection.rs#L1882) | receiver-type-required |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `AssetStore::new(folder.path().join("assets"))             .expect` | [1882](../../src/projection.rs#L1882) | receiver-type-required |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `AssetStore::new` | [1882](../../src/projection.rs#L1882) | [store::asset::AssetStore::new](../../../store/src/asset.rs#L27) |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `folder.path().join` | [1882](../../src/projection.rs#L1882) | receiver-type-required |
| `supervisor_lost_projects_distinct_local_loss_message` | `tempfile::tempdir().expect` | [1897](../../src/projection.rs#L1897) | receiver-type-required |
| `supervisor_lost_projects_distinct_local_loss_message` | `tempfile::tempdir` | [1897](../../src/projection.rs#L1897) | external-constructor-callback-or-unresolved |
| `supervisor_lost_projects_distinct_local_loss_message` | `EndpointJournal::open(folder.path()).expect` | [1898](../../src/projection.rs#L1898) | receiver-type-required |
| `supervisor_lost_projects_distinct_local_loss_message` | `EndpointJournal::open` | [1898](../../src/projection.rs#L1898) | external-constructor-callback-or-unresolved |
| `supervisor_lost_projects_distinct_local_loss_message` | `folder.path` | [1898](../../src/projection.rs#L1898) | receiver-type-required |
| `supervisor_lost_projects_distinct_local_loss_message` | `Projector::default` | [1899](../../src/projection.rs#L1899) | external-constructor-callback-or-unresolved |
| `supervisor_lost_projects_distinct_local_loss_message` | `Event::decode(             br#"{"classification":"transport","detail":"supervisor_lost","kind":"error","recoverable":false,"seq":1,"ts":"2026-10-28T00:00:00.000Z","turn":1,"v":1}"#,         )         .expect` | [1900](../../src/projection.rs#L1900) | receiver-type-required |
| `supervisor_lost_projects_distinct_local_loss_message` | `Event::decode` | [1900](../../src/projection.rs#L1900) | external-constructor-callback-or-unresolved |
| `supervisor_lost_projects_distinct_local_loss_message` | `projector.project(&error, &journal).expect` | [1904](../../src/projection.rs#L1904) | receiver-type-required |
| `supervisor_lost_projects_distinct_local_loss_message` | `projector.project` | [1904](../../src/projection.rs#L1904) | receiver-type-required |
| `supervisor_lost_projects_distinct_local_loss_message` | `serde_json::to_value(&wire[0].2.data).expect` | [1905](../../src/projection.rs#L1905) | receiver-type-required |
| `supervisor_lost_projects_distinct_local_loss_message` | `serde_json::to_value` | [1905](../../src/projection.rs#L1905) | external-constructor-callback-or-unresolved |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `tempfile::tempdir().expect` | [1931](../../src/projection.rs#L1931) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `tempfile::tempdir` | [1931](../../src/projection.rs#L1931) | external-constructor-callback-or-unresolved |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `EndpointJournal::open(folder.path()).expect` | [1932](../../src/projection.rs#L1932), [1962](../../src/projection.rs#L1962) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `EndpointJournal::open` | [1932](../../src/projection.rs#L1932), [1962](../../src/projection.rs#L1962) | external-constructor-callback-or-unresolved |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `folder.path` | [1932](../../src/projection.rs#L1932), [1960](../../src/projection.rs#L1960), [1962](../../src/projection.rs#L1962) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `Event::decode(             br#"{"classification":"transport","detail":"supervisor_lost","kind":"error","recoverable":false,"seq":5,"ts":"2026-10-28T00:00:00.000Z","turn":1,"v":1}"#,         )         .expect` | [1933](../../src/projection.rs#L1933) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `Event::decode` | [1933](../../src/projection.rs#L1933) | external-constructor-callback-or-unresolved |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `Projector::default` | [1937](../../src/projection.rs#L1937), [1963](../../src/projection.rs#L1963) | external-constructor-callback-or-unresolved |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `projector.project(&event, &journal).expect` | [1938](../../src/projection.rs#L1938) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `projector.project` | [1938](../../src/projection.rs#L1938) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `projected[0].2.clone` | [1939](../../src/projection.rs#L1939) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `schema::IJsonValue::parse(             &serde_json::to_vec(&json!({                 "turn": 1,                 "classification": "transport",                 "recoverable": false,                 "message": "The provider request failed."             }))             .expect("stale data JSON"),         )         .expect` | [1940](../../src/projection.rs#L1940) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `schema::IJsonValue::parse` | [1940](../../src/projection.rs#L1940) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `serde_json::to_vec(&json!({                 "turn": 1,                 "classification": "transport",                 "recoverable": false,                 "message": "The provider request failed."             }))             .expect` | [1941](../../src/projection.rs#L1941) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `serde_json::to_vec` | [1941](../../src/projection.rs#L1941) | external-constructor-callback-or-unresolved |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `"response-error".to_owned` | [1954](../../src/projection.rs#L1954) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `drop` | [1956](../../src/projection.rs#L1956) | external-constructor-callback-or-unresolved |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `serde_json_canonicalizer::to_vec(&stale_record).expect` | [1958](../../src/projection.rs#L1958) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `serde_json_canonicalizer::to_vec` | [1958](../../src/projection.rs#L1958) | external-constructor-callback-or-unresolved |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `line.push` | [1959](../../src/projection.rs#L1959) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `fs::write(folder.path().join("endpoint.jsonl"), line).expect` | [1960](../../src/projection.rs#L1960) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `fs::write` | [1960](../../src/projection.rs#L1960) | external-constructor-callback-or-unresolved |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `folder.path().join` | [1960](../../src/projection.rs#L1960) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `upgraded_projector             .reconcile(&[event], &upgraded)             .expect` | [1964](../../src/projection.rs#L1964) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `upgraded_projector             .reconcile` | [1964](../../src/projection.rs#L1964) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `upgraded.records().expect` | [1967](../../src/projection.rs#L1967) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `upgraded.records` | [1967](../../src/projection.rs#L1967) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `serde_json::to_value(&records[0].event.data).expect` | [1970](../../src/projection.rs#L1970) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `serde_json::to_value` | [1970](../../src/projection.rs#L1970) | external-constructor-callback-or-unresolved |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `Event::decode(&serde_json::to_vec(&value).expect("json")).expect` | [1982](../../src/projection.rs#L1982) | receiver-type-required |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `Event::decode` | [1982](../../src/projection.rs#L1982) | external-constructor-callback-or-unresolved |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `serde_json::to_vec(&value).expect` | [1982](../../src/projection.rs#L1982) | receiver-type-required |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `serde_json::to_vec` | [1982](../../src/projection.rs#L1982) | external-constructor-callback-or-unresolved |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `tempfile::tempdir().expect` | [2047](../../src/projection.rs#L2047), [2053](../../src/projection.rs#L2053) | receiver-type-required |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `tempfile::tempdir` | [2047](../../src/projection.rs#L2047), [2053](../../src/projection.rs#L2053) | external-constructor-callback-or-unresolved |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `EndpointJournal::open(full_dir.path()).expect` | [2048](../../src/projection.rs#L2048) | receiver-type-required |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `EndpointJournal::open` | [2048](../../src/projection.rs#L2048), [2054](../../src/projection.rs#L2054) | external-constructor-callback-or-unresolved |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `full_dir.path` | [2048](../../src/projection.rs#L2048) | receiver-type-required |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `Projector::default` | [2049](../../src/projection.rs#L2049), [2055](../../src/projection.rs#L2055) | external-constructor-callback-or-unresolved |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `full.reconcile(&events, &full_journal)             .expect` | [2050](../../src/projection.rs#L2050) | receiver-type-required |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `full.reconcile` | [2050](../../src/projection.rs#L2050) | receiver-type-required |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `EndpointJournal::open(inc_dir.path()).expect` | [2054](../../src/projection.rs#L2054) | receiver-type-required |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `inc_dir.path` | [2054](../../src/projection.rs#L2054) | receiver-type-required |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `inc.reconcile_incremental(&events[..split], count, &inc_journal)                 .expect` | [2058](../../src/projection.rs#L2058) | receiver-type-required |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `inc.reconcile_incremental` | [2058](../../src/projection.rs#L2058) | receiver-type-required |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `inc.validate_existing_kernel_slots(&inc_journal)             .expect` | [2062](../../src/projection.rs#L2062) | receiver-type-required |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `inc.validate_existing_kernel_slots` | [2062](../../src/projection.rs#L2062) | receiver-type-required |
