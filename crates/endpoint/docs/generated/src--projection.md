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
| [endpoint::projection::Projector::attempt](../../src/projection.rs#L777) | function_item | `private` |  |
| [endpoint::projection::Projector::validate_existing_kernel_slots](../../src/projection.rs#L783) | function_item | `private` |  |
| [endpoint::projection::Projected](../../src/projection.rs#L808) | type_item | `private` |  |
| [endpoint::projection::user_message](../../src/projection.rs#L810) | function_item | `private` |  |
| [endpoint::projection::apply_surface_supersedes](../../src/projection.rs#L834) | function_item | `private` |  |
| [endpoint::projection::session_event](../../src/projection.rs#L886) | function_item | `private` |  |
| [endpoint::projection::event_value](../../src/projection.rs#L908) | function_item | `private` |  |
| [endpoint::projection::ijson](../../src/projection.rs#L912) | function_item | `private` |  |
| [endpoint::projection::text](../../src/projection.rs#L917) | function_item | `private` |  |
| [endpoint::projection::turn](../../src/projection.rs#L924) | function_item | `private` |  |
| [endpoint::projection::wire_usage](../../src/projection.rs#L928) | function_item | `private` |  |
| [endpoint::projection::reasoning_usage_projection_tests::reasoning_usage_preserves_zero_missing_and_wire_integer_boundary](../../src/projection.rs#L955) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tool_result_wire](../../src/projection.rs#L969) | function_item | `private` |  |
| [endpoint::projection::failure_object](../../src/projection.rs#L1064) | function_item | `private` |  |
| [endpoint::projection::failure_error_name](../../src/projection.rs#L1095) | function_item | `private` |  |
| [endpoint::projection::tool_error](../../src/projection.rs#L1108) | function_item | `private` |  |
| [endpoint::projection::text_content](../../src/projection.rs#L1112) | function_item | `private` |  |
| [endpoint::projection::PROVIDER_AUTH_FAILED_CODE](../../src/projection.rs#L1116) | const_item | `private` |  |
| [endpoint::projection::PROVIDER_AUTH_FAILED_MESSAGE](../../src/projection.rs#L1117) | const_item | `private` |  |
| [endpoint::projection::is_provider_http_401_error](../../src/projection.rs#L1120) | function_item | `private` |  |
| [endpoint::projection::response_error_message](../../src/projection.rs#L1137) | function_item | `private` |  |
| [endpoint::projection::resolve_spill](../../src/projection.rs#L1156) | function_item | `private` |  |
| [endpoint::projection::settle_reason](../../src/projection.rs#L1181) | function_item | `private` |  |
| [endpoint::projection::timestamp_millis](../../src/projection.rs#L1195) | function_item | `pub(crate)` |  |
| [endpoint::projection::days_from_civil](../../src/projection.rs#L1231) | function_item | `private` |  |
| [endpoint::projection::ProjectionError](../../src/projection.rs#L1242) | enum_item | `pub` |  |
| [endpoint::projection::tests::stream_usage_keeps_partial_reports_in_the_transient_lane](../../src/projection.rs#L1296) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection](../../src/projection.rs#L1328) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::legacy_history_projection_attaches_separate_usage_to_the_assistant_message](../../src/projection.rs#L1363) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::user_message_projects_file_blocks_and_keeps_images_verbatim](../../src/projection.rs#L1418) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::durable_reasoning_folds_into_its_attempts_assistant_message](../../src/projection.rs#L1441) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::worker_final_and_validation_feedback_do_not_end_the_client_turn](../../src/projection.rs#L1500) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::direct_final_settlement_promotes_the_exact_output_without_a_review_outcome](../../src/projection.rs#L1537) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::session_notice_meta_projects_as_a_turn_independent_surface_event](../../src/projection.rs#L1580) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::trim_of_closed_prior_turn_tool_result_keeps_original_surface_step](../../src/projection.rs#L1619) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::kernel_producer_rejects_dsh_private_state_events](../../src/projection.rs#L1654) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::user_stop_replays_a_prior_v5_projection_cache_after_upgrade](../../src/projection.rs#L1669) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::known_user_stop_projects_cancellation_without_leaking_transport_details](../../src/projection.rs#L1724) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::provider_error_projects_as_turn_scoped_transcript_surface](../../src/projection.rs#L1789) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::a_failed_effect_reports_its_message_and_its_own_code](../../src/projection.rs#L1819) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::non_success_tool_results_have_closed_wire_shapes_and_spills_resolve](../../src/projection.rs#L1874) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::supervisor_lost_projects_distinct_local_loss_message](../../src/projection.rs#L1928) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::supervisor_lost_retires_prior_v6_projection_cache_after_upgrade](../../src/projection.rs#L1960) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks](../../src/projection.rs#L2010) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::provider_http_401_projects_structured_safe_message_and_legacy_forms](../../src/projection.rs#L2107) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::non_401_and_forged_details_never_generalize_to_provider_http_401](../../src/projection.rs#L2161) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::projection::tests::provider_http_401_retires_prior_v7_projection_cache_after_upgrade](../../src/projection.rs#L2314) | function_item | `private` | test; #[cfg(test)] |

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

<details><summary>Functions 1–20: 25 direct edges</summary>

```mermaid
flowchart TD
  n0["endpoint::projection::Projector::processed_through"]
  n1["endpoint::projection::Projector::telemetry_counts"]
  n2["endpoint::projection::is_provider_http_401_error"]
  n3["endpoint::projection::resolve_spill"]
  n4["endpoint::projection::Projector::reconcile"]
  n5["endpoint::projection::timestamp_millis"]
  n6["endpoint::projection::Projector::reconcile_incremental"]
  n7["endpoint::projection::Projector::reconcile_range"]
  n8["endpoint::projection::Projector::read_only_history"]
  n9["endpoint::projection::Projector::project_verified_records"]
  n10["endpoint::projection::Projector::project_incremental_records"]
  n11["endpoint::projection::EndpointJournal::records"]
  n12["endpoint::projection::Projector::project_records_inner"]
  n13["endpoint::projection::EndpointJournal::thread_folder"]
  n14["endpoint::projection::Projector::project_records_with"]
  n15["endpoint::projection::Projector::read_only_legacy_history"]
  n16["endpoint::projection::Projector::stream_event"]
  n17["endpoint::projection::IncrementalJournal::records"]
  n18["endpoint::projection::Projector::project"]
  n19["endpoint::projection::IncrementalJournal::thread_folder"]
  n20["endpoint::projection::Projector::attempt"]
  n21["endpoint::projection::Projector::validate_existing_kernel_slots"]
  n22["endpoint::projection::user_message"]
  n23["endpoint::projection::apply_surface_supersedes"]
  n24["endpoint::projection::session_event"]
  n25["endpoint::projection::event_value"]
  n26["endpoint::projection::text"]
  n27["endpoint::projection::wire_usage"]
  n28["endpoint::projection::tool_result_wire"]
  n4 --> n7
  n4 --> n21
  n6 --> n7
  n7 --> n18
  n7 --> n23
  n9 --> n12
  n10 --> n14
  n12 --> n14
  n12 --> n21
  n14 --> n18
  n14 --> n23
  n15 --> n8
  n16 --> n24
  n16 --> n27
  n18 --> n2
  n18 --> n3
  n18 --> n5
  n18 --> n20
  n18 --> n22
  n18 --> n24
  n18 --> n25
  n18 --> n26
  n18 --> n27
  n18 --> n28
  n22 --> n24
```

</details>

<details><summary>Functions 21–38: 13 direct edges</summary>

```mermaid
flowchart TD
  n0["endpoint::projection::failure_object"]
  n1["endpoint::projection::failure_error_name"]
  n2["endpoint::projection::tool_error"]
  n3["endpoint::projection::text_content"]
  n4["endpoint::projection::is_provider_http_401_error"]
  n5["endpoint::projection::response_error_message"]
  n6["endpoint::projection::resolve_spill"]
  n7["endpoint::projection::settle_reason"]
  n8["endpoint::projection::timestamp_millis"]
  n9["endpoint::projection::days_from_civil"]
  n10["endpoint::projection::apply_surface_supersedes"]
  n11["endpoint::projection::session_event"]
  n12["endpoint::projection::event_value"]
  n13["endpoint::projection::ijson"]
  n14["endpoint::projection::text"]
  n15["endpoint::projection::turn"]
  n16["endpoint::projection::wire_usage"]
  n17["endpoint::projection::tool_result_wire"]
  n18["endpoint::session_event_registry_generated::kernel_may_emit_event_type"]
  n19["schema::ijson::IJsonValue::parse"]
  n20["store::asset::AssetStore::open_read_only"]
  n6 --> n19
  n6 --> n20
  n7 --> n14
  n8 --> n9
  n10 --> n12
  n11 --> n13
  n11 --> n18
  n13 --> n19
  n17 --> n0
  n17 --> n1
  n17 --> n2
  n17 --> n3
  n17 --> n6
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
| `reconcile` | `self.validate_existing_kernel_slots` | [121](../../src/projection.rs#L121) | [endpoint::projection::Projector::validate_existing_kernel_slots](../../src/projection.rs#L783) |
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
| `reconcile_range` | `apply_surface_supersedes` | [151](../../src/projection.rs#L151) | [endpoint::projection::apply_surface_supersedes](../../src/projection.rs#L834) |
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
| `project_records_inner` | `self.validate_existing_kernel_slots` | [228](../../src/projection.rs#L228) | [endpoint::projection::Projector::validate_existing_kernel_slots](../../src/projection.rs#L783) |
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
| `project_records_with` | `apply_surface_supersedes` | [253](../../src/projection.rs#L253) | [endpoint::projection::apply_surface_supersedes](../../src/projection.rs#L834) |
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
| `stream_event` | `wire_usage` | [329](../../src/projection.rs#L329) | [endpoint::projection::wire_usage](../../src/projection.rs#L928) |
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
| `stream_event` | `session_event` | [360](../../src/projection.rs#L360) | [endpoint::projection::session_event](../../src/projection.rs#L886) |
| `stream_event` | `Ok` | [362](../../src/projection.rs#L362) | external-constructor-callback-or-unresolved |
| `project` | `event_value` | [371](../../src/projection.rs#L371) | [endpoint::projection::event_value](../../src/projection.rs#L908) |
| `project` | `timestamp_millis` | [372](../../src/projection.rs#L372) | [endpoint::projection::timestamp_millis](../../src/projection.rs#L1195) |
| `project` | `value                 .get("ts")                 .and_then(Value::as_str)                 .ok_or` | [373](../../src/projection.rs#L373) | receiver-type-required |
| `project` | `value                 .get("ts")                 .and_then` | [373](../../src/projection.rs#L373) | receiver-type-required |
| `project` | `value                 .get` | [373](../../src/projection.rs#L373) | receiver-type-required |
| `project` | `ProjectionError::MissingField` | [376](../../src/projection.rs#L376), [502](../../src/projection.rs#L502), [574](../../src/projection.rs#L574), [738](../../src/projection.rs#L738) | external-constructor-callback-or-unresolved |
| `project` | `Vec::new` | [378](../../src/projection.rs#L378) | external-constructor-callback-or-unresolved |
| `project` | `event.kind` | [379](../../src/projection.rs#L379) | receiver-type-required |
| `project` | `event.is_historical_only` | [381](../../src/projection.rs#L381) | receiver-type-required |
| `project` | `Err` | [382](../../src/projection.rs#L382), [698](../../src/projection.rs#L698), [710](../../src/projection.rs#L710), [742](../../src/projection.rs#L742) | external-constructor-callback-or-unresolved |
| `project` | `ProjectionError::StandaloneUsageEvent` | [382](../../src/projection.rs#L382) | external-constructor-callback-or-unresolved |
| `project` | `event.seq` | [382](../../src/projection.rs#L382), [388](../../src/projection.rs#L388), [452](../../src/projection.rs#L452), [527](../../src/projection.rs#L527), [616](../../src/projection.rs#L616) | receiver-type-required |
| `project` | `self.historical_usage                     .insert` | [384](../../src/projection.rs#L384) | receiver-type-required |
| `project` | `text(&value, "attempt")?.to_owned` | [385](../../src/projection.rs#L385), [431](../../src/projection.rs#L431) | receiver-type-required |
| `project` | `text` | [385](../../src/projection.rs#L385), [391](../../src/projection.rs#L391), [395](../../src/projection.rs#L395), [396](../../src/projection.rs#L396), [431](../../src/projection.rs#L431), [451](../../src/projection.rs#L451), [498](../../src/projection.rs#L498), [513](../../src/projection.rs#L513), [569](../../src/projection.rs#L569), [595](../../src/projection.rs#L595), [643](../../src/projection.rs#L643) | [endpoint::projection::text](../../src/projection.rs#L917) |
| `project` | `self.inputs.insert` | [388](../../src/projection.rs#L388) | receiver-type-required |
| `project` | `text(&value, "id")?.to_owned` | [391](../../src/projection.rs#L391) | receiver-type-required |
| `project` | `self.epochs.insert` | [392](../../src/projection.rs#L392) | receiver-type-required |
| `project` | `text(&value, "adapter")?.to_owned` | [395](../../src/projection.rs#L395) | receiver-type-required |
| `project` | `text(&value, "model")?.to_owned` | [396](../../src/projection.rs#L396) | receiver-type-required |
| `project` | `turn` | [401](../../src/projection.rs#L401), [430](../../src/projection.rs#L430), [596](../../src/projection.rs#L596), [642](../../src/projection.rs#L642), [674](../../src/projection.rs#L674) | external-constructor-callback-or-unresolved |
| `project` | `output.push` | [402](../../src/projection.rs#L402), [422](../../src/projection.rs#L422), [433](../../src/projection.rs#L433), [456](../../src/projection.rs#L456), [488](../../src/projection.rs#L488), [562](../../src/projection.rs#L562), [577](../../src/projection.rs#L577), [635](../../src/projection.rs#L635), [667](../../src/projection.rs#L667), [676](../../src/projection.rs#L676), [723](../../src/projection.rs#L723), [744](../../src/projection.rs#L744), [761](../../src/projection.rs#L761) | receiver-type-required |
| `project` | `"turn-start".to_owned` | [404](../../src/projection.rs#L404) | receiver-type-required |
| `project` | `session_event` | [405](../../src/projection.rs#L405), [436](../../src/projection.rs#L436), [459](../../src/projection.rs#L459), [565](../../src/projection.rs#L565), [580](../../src/projection.rs#L580), [638](../../src/projection.rs#L638), [670](../../src/projection.rs#L670), [679](../../src/projection.rs#L679), [726](../../src/projection.rs#L726), [747](../../src/projection.rs#L747), [764](../../src/projection.rs#L764) | [endpoint::projection::session_event](../../src/projection.rs#L886) |
| `project` | `value                     .get("trigger")                     .and_then(Value::as_object)                     .and_then(&#124;trigger&#124; trigger.get("inputs"))                     .and_then(Value::as_array)                     .cloned()                     .unwrap_or_default` | [407](../../src/projection.rs#L407) | receiver-type-required |
| `project` | `value                     .get("trigger")                     .and_then(Value::as_object)                     .and_then(&#124;trigger&#124; trigger.get("inputs"))                     .and_then(Value::as_array)                     .cloned` | [407](../../src/projection.rs#L407) | receiver-type-required |
| `project` | `value                     .get("trigger")                     .and_then(Value::as_object)                     .and_then(&#124;trigger&#124; trigger.get("inputs"))                     .and_then` | [407](../../src/projection.rs#L407) | receiver-type-required |
| `project` | `value                     .get("trigger")                     .and_then(Value::as_object)                     .and_then` | [407](../../src/projection.rs#L407) | receiver-type-required |
| `project` | `value                     .get("trigger")                     .and_then` | [407](../../src/projection.rs#L407) | receiver-type-required |
| `project` | `value                     .get` | [407](../../src/projection.rs#L407), [467](../../src/projection.rs#L467), [555](../../src/projection.rs#L555), [646](../../src/projection.rs#L646), [730](../../src/projection.rs#L730) | receiver-type-required |
| `project` | `trigger.get` | [410](../../src/projection.rs#L410) | receiver-type-required |
| `project` | `input_seqs.into_iter().enumerate` | [414](../../src/projection.rs#L414) | receiver-type-required |
| `project` | `input_seqs.into_iter` | [414](../../src/projection.rs#L414) | receiver-type-required |
| `project` | `input_seq                         .as_u64()                         .ok_or` | [415](../../src/projection.rs#L415) | receiver-type-required |
| `project` | `input_seq                         .as_u64` | [415](../../src/projection.rs#L415) | receiver-type-required |
| `project` | `ProjectionError::InvalidField` | [417](../../src/projection.rs#L417), [476](../../src/projection.rs#L476), [480](../../src/projection.rs#L480), [692](../../src/projection.rs#L692), [696](../../src/projection.rs#L696), [698](../../src/projection.rs#L698), [708](../../src/projection.rs#L708), [710](../../src/projection.rs#L710), [719](../../src/projection.rs#L719), [733](../../src/projection.rs#L733), [742](../../src/projection.rs#L742) | external-constructor-callback-or-unresolved |
| `project` | `self                         .inputs                         .get(&input_seq)                         .ok_or` | [418](../../src/projection.rs#L418) | receiver-type-required |
| `project` | `self                         .inputs                         .get` | [418](../../src/projection.rs#L418) | receiver-type-required |
| `project` | `ProjectionError::UnknownInput` | [421](../../src/projection.rs#L421) | external-constructor-callback-or-unresolved |
| `project` | `user_message` | [425](../../src/projection.rs#L425), [491](../../src/projection.rs#L491) | [endpoint::projection::user_message](../../src/projection.rs#L810) |
| `project` | `self.open_steps.remove` | [432](../../src/projection.rs#L432), [675](../../src/projection.rs#L675) | receiver-type-required |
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
| `project` | `Some` | [485](../../src/projection.rs#L485), [525](../../src/projection.rs#L525), [714](../../src/projection.rs#L714) | external-constructor-callback-or-unresolved |
| `project` | `self.seen_steers.insert` | [486](../../src/projection.rs#L486) | receiver-type-required |
| `project` | `resolve_spill` | [499](../../src/projection.rs#L499), [571](../../src/projection.rs#L571) | [endpoint::projection::resolve_spill](../../src/projection.rs#L1156) |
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
| `project` | `self.attempt` | [514](../../src/projection.rs#L514), [570](../../src/projection.rs#L570) | [endpoint::projection::Projector::attempt](../../src/projection.rs#L777) |
| `project` | `self                     .epochs                     .get(&info.epoch)                     .ok_or_else` | [515](../../src/projection.rs#L515) | receiver-type-required |
| `project` | `self                     .epochs                     .get` | [515](../../src/projection.rs#L515) | receiver-type-required |
| `project` | `ProjectionError::UnknownEpoch` | [518](../../src/projection.rs#L518) | external-constructor-callback-or-unresolved |
| `project` | `info.epoch.clone` | [518](../../src/projection.rs#L518) | receiver-type-required |
| `project` | `Map::new` | [519](../../src/projection.rs#L519), [529](../../src/projection.rs#L529) | external-constructor-callback-or-unresolved |
| `project` | `data.insert` | [520](../../src/projection.rs#L520), [521](../../src/projection.rs#L521), [523](../../src/projection.rs#L523), [546](../../src/projection.rs#L546), [560](../../src/projection.rs#L560) | receiver-type-required |
| `project` | `"turn".to_owned` | [520](../../src/projection.rs#L520) | receiver-type-required |
| `project` | `"step".to_owned` | [521](../../src/projection.rs#L521) | receiver-type-required |
| `project` | `value.get` | [522](../../src/projection.rs#L522), [525](../../src/projection.rs#L525), [533](../../src/projection.rs#L533), [543](../../src/projection.rs#L543), [644](../../src/projection.rs#L644), [645](../../src/projection.rs#L645), [688](../../src/projection.rs#L688), [703](../../src/projection.rs#L703), [714](../../src/projection.rs#L714), [729](../../src/projection.rs#L729), [760](../../src/projection.rs#L760) | receiver-type-required |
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
| `project` | `wire_usage` | [560](../../src/projection.rs#L560) | [endpoint::projection::wire_usage](../../src/projection.rs#L928) |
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
| `project` | `tool_result_wire` | [614](../../src/projection.rs#L614) | [endpoint::projection::tool_result_wire](../../src/projection.rs#L969) |
| `project` | `self.tool_result_steps                     .insert` | [615](../../src/projection.rs#L615) | receiver-type-required |
| `project` | `"tool-result".to_owned` | [637](../../src/projection.rs#L637) | receiver-type-required |
| `project` | `value.get("code").and_then` | [644](../../src/projection.rs#L644) | receiver-type-required |
| `project` | `value.get("detail").and_then` | [645](../../src/projection.rs#L645) | receiver-type-required |
| `project` | `value                     .get("recoverable")                     .and_then(Value::as_bool)                     .unwrap_or` | [646](../../src/projection.rs#L646) | receiver-type-required |
| `project` | `value                     .get("recoverable")                     .and_then` | [646](../../src/projection.rs#L646) | receiver-type-required |
| `project` | `is_provider_http_401_error` | [650](../../src/projection.rs#L650) | [endpoint::projection::is_provider_http_401_error](../../src/projection.rs#L1120) |
| `project` | `"response-error".to_owned` | [669](../../src/projection.rs#L669) | receiver-type-required |
| `project` | `"step-end-at-settle".to_owned` | [678](../../src/projection.rs#L678) | receiver-type-required |
| `project` | `validation                         .get("promoted_output_seq")                         .and_then(Value::as_u64)                         .ok_or` | [689](../../src/projection.rs#L689) | receiver-type-required |
| `project` | `validation                         .get("promoted_output_seq")                         .and_then` | [689](../../src/projection.rs#L689) | receiver-type-required |
| `project` | `validation                         .get` | [689](../../src/projection.rs#L689) | receiver-type-required |
| `project` | `self                         .outputs                         .get(&output_seq)                         .ok_or` | [693](../../src/projection.rs#L693), [705](../../src/projection.rs#L705) | receiver-type-required |
| `project` | `self                         .outputs                         .get` | [693](../../src/projection.rs#L693), [705](../../src/projection.rs#L705) | receiver-type-required |
| `project` | `validation["outcome"].clone` | [701](../../src/projection.rs#L701) | receiver-type-required |
| `project` | `value.get("promoted_output_seq").and_then` | [703](../../src/projection.rs#L703) | receiver-type-required |
| `project` | `value.get("outcome").and_then` | [714](../../src/projection.rs#L714) | receiver-type-required |
| `project` | `Value::String` | [715](../../src/projection.rs#L715) | external-constructor-callback-or-unresolved |
| `project` | `value                             .get("classification")                             .and_then(Value::as_str)                             .ok_or(ProjectionError::InvalidField("classification"))?                             .to_owned` | [716](../../src/projection.rs#L716) | receiver-type-required |
| `project` | `value                             .get("classification")                             .and_then(Value::as_str)                             .ok_or` | [716](../../src/projection.rs#L716) | receiver-type-required |
| `project` | `value                             .get("classification")                             .and_then` | [716](../../src/projection.rs#L716) | receiver-type-required |
| `project` | `value                             .get` | [716](../../src/projection.rs#L716) | receiver-type-required |
| `project` | `"turn-end".to_owned` | [725](../../src/projection.rs#L725) | receiver-type-required |
| `project` | `value.get("notice").is_some` | [729](../../src/projection.rs#L729) | receiver-type-required |
| `project` | `value                     .get("notice")                     .and_then(Value::as_object)                     .ok_or` | [730](../../src/projection.rs#L730) | receiver-type-required |
| `project` | `value                     .get("notice")                     .and_then` | [730](../../src/projection.rs#L730) | receiver-type-required |
| `project` | `notice                         .get(name)                         .and_then(Value::as_str)                         .ok_or` | [735](../../src/projection.rs#L735) | receiver-type-required |
| `project` | `notice                         .get(name)                         .and_then` | [735](../../src/projection.rs#L735) | receiver-type-required |
| `project` | `notice                         .get` | [735](../../src/projection.rs#L735) | receiver-type-required |
| `project` | `field` | [740](../../src/projection.rs#L740) | external-constructor-callback-or-unresolved |
| `project` | `"session-notice".to_owned` | [746](../../src/projection.rs#L746) | receiver-type-required |
| `project` | `value.get("title").is_some` | [760](../../src/projection.rs#L760) | receiver-type-required |
| `project` | `"session-title".to_owned` | [763](../../src/projection.rs#L763) | receiver-type-required |
| `project` | `Ok` | [774](../../src/projection.rs#L774) | external-constructor-callback-or-unresolved |
| `attempt` | `self.attempts             .get(attempt)             .ok_or_else` | [778](../../src/projection.rs#L778) | receiver-type-required |
| `attempt` | `self.attempts             .get` | [778](../../src/projection.rs#L778) | receiver-type-required |
| `attempt` | `ProjectionError::UnknownAttempt` | [780](../../src/projection.rs#L780) | external-constructor-callback-or-unresolved |
| `attempt` | `attempt.to_owned` | [780](../../src/projection.rs#L780) | receiver-type-required |
| `validate_existing_kernel_slots` | `Ok` | [788](../../src/projection.rs#L788), [804](../../src/projection.rs#L804) | external-constructor-callback-or-unresolved |
| `validate_existing_kernel_slots` | `journal.records()?.iter` | [790](../../src/projection.rs#L790) | receiver-type-required |
| `validate_existing_kernel_slots` | `journal.records` | [790](../../src/projection.rs#L790) | receiver-type-required |
| `validate_existing_kernel_slots` | `record.kernel_seqs.last().copied` | [792](../../src/projection.rs#L792) | receiver-type-required |
| `validate_existing_kernel_slots` | `record.kernel_seqs.last` | [792](../../src/projection.rs#L792) | receiver-type-required |
| `validate_existing_kernel_slots` | `self.expected_kernel_slots.contains` | [796](../../src/projection.rs#L796) | receiver-type-required |
| `validate_existing_kernel_slots` | `slot.clone` | [796](../../src/projection.rs#L796), [800](../../src/projection.rs#L800) | receiver-type-required |
| `validate_existing_kernel_slots` | `Err` | [798](../../src/projection.rs#L798) | external-constructor-callback-or-unresolved |
| `user_message` | `input         .get("origin_key")         .and_then(Value::as_str)         .unwrap_or` | [816](../../src/projection.rs#L816) | receiver-type-required |
| `user_message` | `input         .get("origin_key")         .and_then` | [816](../../src/projection.rs#L816) | receiver-type-required |
| `user_message` | `input         .get` | [816](../../src/projection.rs#L816) | receiver-type-required |
| `user_message` | `input.get` | [828](../../src/projection.rs#L828) | receiver-type-required |
| `user_message` | `submission.clone` | [829](../../src/projection.rs#L829) | receiver-type-required |
| `user_message` | `session_event` | [831](../../src/projection.rs#L831) | [endpoint::projection::session_event](../../src/projection.rs#L886) |
| `apply_surface_supersedes` | `wire.surface_op.is_none` | [839](../../src/projection.rs#L839) | receiver-type-required |
| `apply_surface_supersedes` | `Ok` | [840](../../src/projection.rs#L840), [844](../../src/projection.rs#L844), [883](../../src/projection.rs#L883) | external-constructor-callback-or-unresolved |
| `apply_surface_supersedes` | `event_value` | [842](../../src/projection.rs#L842) | [endpoint::projection::event_value](../../src/projection.rs#L908) |
| `apply_surface_supersedes` | `value.get("supersedes").and_then` | [843](../../src/projection.rs#L843) | receiver-type-required |
| `apply_surface_supersedes` | `value.get` | [843](../../src/projection.rs#L843) | receiver-type-required |
| `apply_surface_supersedes` | `wire         .source_event_seqs         .take()         .unwrap_or_default()         .into_iter()         .collect::<BTreeSet<_>>` | [846](../../src/projection.rs#L846) | receiver-type-required |
| `apply_surface_supersedes` | `wire         .source_event_seqs         .take()         .unwrap_or_default()         .into_iter` | [846](../../src/projection.rs#L846) | receiver-type-required |
| `apply_surface_supersedes` | `wire         .source_event_seqs         .take()         .unwrap_or_default` | [846](../../src/projection.rs#L846) | receiver-type-required |
| `apply_surface_supersedes` | `wire         .source_event_seqs         .take` | [846](../../src/projection.rs#L846) | receiver-type-required |
| `apply_surface_supersedes` | `journal.records` | [852](../../src/projection.rs#L852) | receiver-type-required |
| `apply_surface_supersedes` | `Vec::new` | [853](../../src/projection.rs#L853) | external-constructor-callback-or-unresolved |
| `apply_surface_supersedes` | `records.iter` | [854](../../src/projection.rs#L854) | receiver-type-required |
| `apply_surface_supersedes` | `record.kernel_seqs.iter().any` | [860](../../src/projection.rs#L860) | receiver-type-required |
| `apply_surface_supersedes` | `record.kernel_seqs.iter` | [860](../../src/projection.rs#L860) | receiver-type-required |
| `apply_surface_supersedes` | `ranges.iter().any` | [861](../../src/projection.rs#L861) | receiver-type-required |
| `apply_surface_supersedes` | `ranges.iter` | [861](../../src/projection.rs#L861) | receiver-type-required |
| `apply_surface_supersedes` | `range.get("from").and_then` | [862](../../src/projection.rs#L862) | receiver-type-required |
| `apply_surface_supersedes` | `range.get` | [862](../../src/projection.rs#L862), [863](../../src/projection.rs#L863) | receiver-type-required |
| `apply_surface_supersedes` | `range.get("to").and_then` | [863](../../src/projection.rs#L863) | receiver-type-required |
| `apply_surface_supersedes` | `from.zip(to)                         .is_some_and` | [864](../../src/projection.rs#L864) | receiver-type-required |
| `apply_surface_supersedes` | `from.zip` | [864](../../src/projection.rs#L864) | receiver-type-required |
| `apply_surface_supersedes` | `replaced.push` | [869](../../src/projection.rs#L869) | receiver-type-required |
| `apply_surface_supersedes` | `replaced.first().copied` | [872](../../src/projection.rs#L872) | receiver-type-required |
| `apply_surface_supersedes` | `replaced.first` | [872](../../src/projection.rs#L872) | receiver-type-required |
| `apply_surface_supersedes` | `replaced.last().copied` | [872](../../src/projection.rs#L872) | receiver-type-required |
| `apply_surface_supersedes` | `replaced.last` | [872](../../src/projection.rs#L872) | receiver-type-required |
| `apply_surface_supersedes` | `endpoint_sources.extend` | [873](../../src/projection.rs#L873) | receiver-type-required |
| `apply_surface_supersedes` | `Some` | [874](../../src/projection.rs#L874), [875](../../src/projection.rs#L875), [881](../../src/projection.rs#L881) | external-constructor-callback-or-unresolved |
| `apply_surface_supersedes` | `endpoint_sources.into_iter().collect` | [874](../../src/projection.rs#L874), [881](../../src/projection.rs#L881) | receiver-type-required |
| `apply_surface_supersedes` | `endpoint_sources.into_iter` | [874](../../src/projection.rs#L874), [881](../../src/projection.rs#L881) | receiver-type-required |
| `apply_surface_supersedes` | `"replace".to_owned` | [876](../../src/projection.rs#L876) | receiver-type-required |
| `apply_surface_supersedes` | `endpoint_sources.is_empty` | [880](../../src/projection.rs#L880) | receiver-type-required |
| `session_event` | `kernel_may_emit_event_type` | [892](../../src/projection.rs#L892) | [endpoint::session_event_registry_generated::kernel_may_emit_event_type](../../src/session_event_registry_generated.rs#L435) |
| `session_event` | `Err` | [893](../../src/projection.rs#L893) | external-constructor-callback-or-unresolved |
| `session_event` | `ProjectionError::UnregisteredKernelEvent` | [893](../../src/projection.rs#L893) | external-constructor-callback-or-unresolved |
| `session_event` | `event_type.to_owned` | [894](../../src/projection.rs#L894), [898](../../src/projection.rs#L898) | receiver-type-required |
| `session_event` | `Ok` | [897](../../src/projection.rs#L897) | external-constructor-callback-or-unresolved |
| `session_event` | `ijson` | [901](../../src/projection.rs#L901) | [endpoint::projection::ijson](../../src/projection.rs#L912) |
| `session_event` | `surface.then` | [904](../../src/projection.rs#L904) | receiver-type-required |
| `session_event` | `SurfaceOperation::Append` | [904](../../src/projection.rs#L904) | external-constructor-callback-or-unresolved |
| `session_event` | `"append".to_owned` | [904](../../src/projection.rs#L904) | receiver-type-required |
| `event_value` | `serde_json::to_value(event.raw()).map_err` | [909](../../src/projection.rs#L909) | receiver-type-required |
| `event_value` | `serde_json::to_value` | [909](../../src/projection.rs#L909) | external-constructor-callback-or-unresolved |
| `event_value` | `event.raw` | [909](../../src/projection.rs#L909) | receiver-type-required |
| `ijson` | `serde_json::to_vec(&value).map_err` | [913](../../src/projection.rs#L913) | receiver-type-required |
| `ijson` | `serde_json::to_vec` | [913](../../src/projection.rs#L913) | external-constructor-callback-or-unresolved |
| `ijson` | `IJsonValue::parse(&bytes).map_err` | [914](../../src/projection.rs#L914) | receiver-type-required |
| `ijson` | `IJsonValue::parse` | [914](../../src/projection.rs#L914) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `text` | `value         .get(field)         .and_then(Value::as_str)         .ok_or` | [918](../../src/projection.rs#L918) | receiver-type-required |
| `text` | `value         .get(field)         .and_then` | [918](../../src/projection.rs#L918) | receiver-type-required |
| `text` | `value         .get` | [918](../../src/projection.rs#L918) | receiver-type-required |
| `text` | `ProjectionError::MissingField` | [921](../../src/projection.rs#L921) | external-constructor-callback-or-unresolved |
| `turn` | `event.turn().ok_or` | [925](../../src/projection.rs#L925) | receiver-type-required |
| `turn` | `event.turn` | [925](../../src/projection.rs#L925) | receiver-type-required |
| `turn` | `ProjectionError::MissingField` | [925](../../src/projection.rs#L925) | external-constructor-callback-or-unresolved |
| `wire_usage` | `Map::new` | [929](../../src/projection.rs#L929) | external-constructor-callback-or-unresolved |
| `wire_usage` | `value.get(source).and_then` | [937](../../src/projection.rs#L937) | receiver-type-required |
| `wire_usage` | `value.get` | [937](../../src/projection.rs#L937) | receiver-type-required |
| `wire_usage` | `raw                 .parse::<u64>()                 .map_err` | [938](../../src/projection.rs#L938) | receiver-type-required |
| `wire_usage` | `raw                 .parse::<u64>` | [938](../../src/projection.rs#L938) | receiver-type-required |
| `wire_usage` | `ProjectionError::Usage` | [940](../../src/projection.rs#L940), [942](../../src/projection.rs#L942) | external-constructor-callback-or-unresolved |
| `wire_usage` | `raw.to_owned` | [940](../../src/projection.rs#L940), [942](../../src/projection.rs#L942) | receiver-type-required |
| `wire_usage` | `Err` | [942](../../src/projection.rs#L942) | external-constructor-callback-or-unresolved |
| `wire_usage` | `usage.insert` | [944](../../src/projection.rs#L944) | receiver-type-required |
| `wire_usage` | `destination.to_owned` | [944](../../src/projection.rs#L944) | receiver-type-required |
| `wire_usage` | `Ok` | [947](../../src/projection.rs#L947) | external-constructor-callback-or-unresolved |
| `wire_usage` | `Value::Object` | [947](../../src/projection.rs#L947) | external-constructor-callback-or-unresolved |
| `tool_result_wire` | `value         .get("outcome")         .ok_or` | [973](../../src/projection.rs#L973) | receiver-type-required |
| `tool_result_wire` | `value         .get` | [973](../../src/projection.rs#L973) | receiver-type-required |
| `tool_result_wire` | `ProjectionError::MissingField` | [975](../../src/projection.rs#L975) | external-constructor-callback-or-unresolved |
| `tool_result_wire` | `value.get` | [976](../../src/projection.rs#L976), [980](../../src/projection.rs#L980) | receiver-type-required |
| `tool_result_wire` | `resolve_spill` | [977](../../src/projection.rs#L977) | [endpoint::projection::resolve_spill](../../src/projection.rs#L1156) |
| `tool_result_wire` | `value.get("meta").cloned` | [980](../../src/projection.rs#L980) | receiver-type-required |
| `tool_result_wire` | `failure_object` | [990](../../src/projection.rs#L990) | [endpoint::projection::failure_object](../../src/projection.rs#L1064) |
| `tool_result_wire` | `text_content` | [992](../../src/projection.rs#L992), [1007](../../src/projection.rs#L1007), [1017](../../src/projection.rs#L1017), [1029](../../src/projection.rs#L1029), [1041](../../src/projection.rs#L1041) | [endpoint::projection::text_content](../../src/projection.rs#L1112) |
| `tool_result_wire` | `Some` | [993](../../src/projection.rs#L993), [999](../../src/projection.rs#L999), [1005](../../src/projection.rs#L1005), [1008](../../src/projection.rs#L1008), [1010](../../src/projection.rs#L1010), [1014](../../src/projection.rs#L1014), [1018](../../src/projection.rs#L1018), [1020](../../src/projection.rs#L1020), [1030](../../src/projection.rs#L1030), [1032](../../src/projection.rs#L1032), [1042](../../src/projection.rs#L1042), [1044](../../src/projection.rs#L1044) | external-constructor-callback-or-unresolved |
| `tool_result_wire` | `tool_error` | [993](../../src/projection.rs#L993), [999](../../src/projection.rs#L999), [1008](../../src/projection.rs#L1008), [1018](../../src/projection.rs#L1018), [1030](../../src/projection.rs#L1030), [1042](../../src/projection.rs#L1042) | [endpoint::projection::tool_error](../../src/projection.rs#L1108) |
| `tool_result_wire` | `failure_error_name` | [993](../../src/projection.rs#L993) | [endpoint::projection::failure_error_name](../../src/projection.rs#L1095) |
| `tool_result_wire` | `object.get("aborted").and_then` | [1005](../../src/projection.rs#L1005), [1014](../../src/projection.rs#L1014) | receiver-type-required |
| `tool_result_wire` | `object.get` | [1005](../../src/projection.rs#L1005), [1014](../../src/projection.rs#L1014), [1023](../../src/projection.rs#L1023), [1035](../../src/projection.rs#L1035) | receiver-type-required |
| `tool_result_wire` | `object.get("denied").and_then(Value::as_str).is_some` | [1023](../../src/projection.rs#L1023) | receiver-type-required |
| `tool_result_wire` | `object.get("denied").and_then` | [1023](../../src/projection.rs#L1023) | receiver-type-required |
| `tool_result_wire` | `object                 .get("denied")                 .and_then(Value::as_str)                 .expect` | [1024](../../src/projection.rs#L1024) | receiver-type-required |
| `tool_result_wire` | `object                 .get("denied")                 .and_then` | [1024](../../src/projection.rs#L1024) | receiver-type-required |
| `tool_result_wire` | `object                 .get` | [1024](../../src/projection.rs#L1024), [1036](../../src/projection.rs#L1036) | receiver-type-required |
| `tool_result_wire` | `object.get("withheld").and_then(Value::as_str).is_some` | [1035](../../src/projection.rs#L1035) | receiver-type-required |
| `tool_result_wire` | `object.get("withheld").and_then` | [1035](../../src/projection.rs#L1035) | receiver-type-required |
| `tool_result_wire` | `object                 .get("withheld")                 .and_then(Value::as_str)                 .expect` | [1036](../../src/projection.rs#L1036) | receiver-type-required |
| `tool_result_wire` | `object                 .get("withheld")                 .and_then` | [1036](../../src/projection.rs#L1036) | receiver-type-required |
| `tool_result_wire` | `Err` | [1047](../../src/projection.rs#L1047) | external-constructor-callback-or-unresolved |
| `tool_result_wire` | `ProjectionError::InvalidField` | [1047](../../src/projection.rs#L1047) | external-constructor-callback-or-unresolved |
| `tool_result_wire` | `Map::new` | [1049](../../src/projection.rs#L1049) | external-constructor-callback-or-unresolved |
| `tool_result_wire` | `meta.insert` | [1050](../../src/projection.rs#L1050), [1052](../../src/projection.rs#L1052), [1055](../../src/projection.rs#L1055) | receiver-type-required |
| `tool_result_wire` | `"kernel_outcome".to_owned` | [1050](../../src/projection.rs#L1050) | receiver-type-required |
| `tool_result_wire` | `"reason".to_owned` | [1052](../../src/projection.rs#L1052) | receiver-type-required |
| `tool_result_wire` | `"source".to_owned` | [1055](../../src/projection.rs#L1055) | receiver-type-required |
| `tool_result_wire` | `Ok` | [1057](../../src/projection.rs#L1057) | external-constructor-callback-or-unresolved |
| `tool_result_wire` | `Value::Object` | [1057](../../src/projection.rs#L1057) | external-constructor-callback-or-unresolved |
| `failure_object` | `content.clone` | [1066](../../src/projection.rs#L1066) | receiver-type-required |
| `failure_object` | `blocks.as_slice` | [1068](../../src/projection.rs#L1068) | receiver-type-required |
| `failure_object` | `block.get("type").and_then` | [1071](../../src/projection.rs#L1071) | receiver-type-required |
| `failure_object` | `block.get` | [1071](../../src/projection.rs#L1071), [1074](../../src/projection.rs#L1074) | receiver-type-required |
| `failure_object` | `Some` | [1071](../../src/projection.rs#L1071), [1089](../../src/projection.rs#L1089) | external-constructor-callback-or-unresolved |
| `failure_object` | `serde_json::from_str::<Value>(block.get("text")?.as_str()?).ok` | [1074](../../src/projection.rs#L1074) | receiver-type-required |
| `failure_object` | `serde_json::from_str::<Value>` | [1074](../../src/projection.rs#L1074) | external-constructor-callback-or-unresolved |
| `failure_object` | `block.get("text")?.as_str` | [1074](../../src/projection.rs#L1074) | receiver-type-required |
| `failure_object` | `object.as_object` | [1078](../../src/projection.rs#L1078) | receiver-type-required |
| `failure_object` | `object.contains_key` | [1081](../../src/projection.rs#L1081) | receiver-type-required |
| `failure_object` | `object.get("code")?.as_str` | [1084](../../src/projection.rs#L1084) | receiver-type-required |
| `failure_object` | `object.get` | [1084](../../src/projection.rs#L1084), [1085](../../src/projection.rs#L1085) | receiver-type-required |
| `failure_object` | `object.get("message")?.as_str` | [1085](../../src/projection.rs#L1085) | receiver-type-required |
| `failure_object` | `code.is_empty` | [1086](../../src/projection.rs#L1086) | receiver-type-required |
| `failure_object` | `message.is_empty` | [1086](../../src/projection.rs#L1086) | receiver-type-required |
| `failure_object` | `code.to_owned` | [1089](../../src/projection.rs#L1089) | receiver-type-required |
| `failure_object` | `message.to_owned` | [1089](../../src/projection.rs#L1089) | receiver-type-required |
| `failure_error_name` | `code.split(['_', '-', '.'])         .filter(&#124;segment&#124; !segment.is_empty())         .map(&#124;segment&#124; {             let mut characters = segment.chars();             match characters.next() {                 None => String::new(),                 Some(first) => first.to_uppercase().chain(characters).collect(),             }         })         .collect` | [1096](../../src/projection.rs#L1096) | receiver-type-required |
| `failure_error_name` | `code.split(['_', '-', '.'])         .filter(&#124;segment&#124; !segment.is_empty())         .map` | [1096](../../src/projection.rs#L1096) | receiver-type-required |
| `failure_error_name` | `code.split(['_', '-', '.'])         .filter` | [1096](../../src/projection.rs#L1096) | receiver-type-required |
| `failure_error_name` | `code.split` | [1096](../../src/projection.rs#L1096) | receiver-type-required |
| `failure_error_name` | `segment.is_empty` | [1097](../../src/projection.rs#L1097) | receiver-type-required |
| `failure_error_name` | `segment.chars` | [1099](../../src/projection.rs#L1099) | receiver-type-required |
| `failure_error_name` | `characters.next` | [1100](../../src/projection.rs#L1100) | receiver-type-required |
| `failure_error_name` | `String::new` | [1101](../../src/projection.rs#L1101) | external-constructor-callback-or-unresolved |
| `failure_error_name` | `first.to_uppercase().chain(characters).collect` | [1102](../../src/projection.rs#L1102) | receiver-type-required |
| `failure_error_name` | `first.to_uppercase().chain` | [1102](../../src/projection.rs#L1102) | receiver-type-required |
| `failure_error_name` | `first.to_uppercase` | [1102](../../src/projection.rs#L1102) | receiver-type-required |
| `is_provider_http_401_error` | `Some` | [1128](../../src/projection.rs#L1128) | external-constructor-callback-or-unresolved |
| `is_provider_http_401_error` | `code.is_some` | [1131](../../src/projection.rs#L1131) | receiver-type-required |
| `is_provider_http_401_error` | `detail.is_some_and` | [1134](../../src/projection.rs#L1134) | receiver-type-required |
| `is_provider_http_401_error` | `d.starts_with` | [1134](../../src/projection.rs#L1134) | receiver-type-required |
| `resolve_spill` | `value.get("$spill").and_then` | [1157](../../src/projection.rs#L1157) | receiver-type-required |
| `resolve_spill` | `value.get` | [1157](../../src/projection.rs#L1157) | receiver-type-required |
| `resolve_spill` | `Ok` | [1158](../../src/projection.rs#L1158) | external-constructor-callback-or-unresolved |
| `resolve_spill` | `value.clone` | [1158](../../src/projection.rs#L1158) | receiver-type-required |
| `resolve_spill` | `spill         .get("asset")         .and_then(Value::as_str)         .ok_or` | [1160](../../src/projection.rs#L1160) | receiver-type-required |
| `resolve_spill` | `spill         .get("asset")         .and_then` | [1160](../../src/projection.rs#L1160) | receiver-type-required |
| `resolve_spill` | `spill         .get` | [1160](../../src/projection.rs#L1160), [1164](../../src/projection.rs#L1164) | receiver-type-required |
| `resolve_spill` | `ProjectionError::InvalidField` | [1163](../../src/projection.rs#L1163), [1167](../../src/projection.rs#L1167) | external-constructor-callback-or-unresolved |
| `resolve_spill` | `spill         .get("bytes")         .and_then(Value::as_u64)         .ok_or` | [1164](../../src/projection.rs#L1164) | receiver-type-required |
| `resolve_spill` | `spill         .get("bytes")         .and_then` | [1164](../../src/projection.rs#L1164) | receiver-type-required |
| `resolve_spill` | `AssetStore::open_read_only` | [1168](../../src/projection.rs#L1168) | [store::asset::AssetStore::open_read_only](../../../store/src/asset.rs#L35) |
| `resolve_spill` | `journal.thread_folder().join` | [1168](../../src/projection.rs#L1168) | receiver-type-required |
| `resolve_spill` | `journal.thread_folder` | [1168](../../src/projection.rs#L1168) | receiver-type-required |
| `resolve_spill` | `assets.read_verified` | [1169](../../src/projection.rs#L1169) | receiver-type-required |
| `resolve_spill` | `bytes.len` | [1170](../../src/projection.rs#L1170), [1174](../../src/projection.rs#L1174) | receiver-type-required |
| `resolve_spill` | `Err` | [1171](../../src/projection.rs#L1171) | external-constructor-callback-or-unresolved |
| `resolve_spill` | `asset.to_owned` | [1172](../../src/projection.rs#L1172) | receiver-type-required |
| `resolve_spill` | `IJsonValue::parse` | [1177](../../src/projection.rs#L1177) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `resolve_spill` | `serde_json::to_value(parsed).map_err` | [1178](../../src/projection.rs#L1178) | receiver-type-required |
| `resolve_spill` | `serde_json::to_value` | [1178](../../src/projection.rs#L1178) | external-constructor-callback-or-unresolved |
| `settle_reason` | `text` | [1182](../../src/projection.rs#L1182) | [endpoint::projection::text](../../src/projection.rs#L917) |
| `settle_reason` | `Ok` | [1183](../../src/projection.rs#L1183), [1184](../../src/projection.rs#L1184), [1186](../../src/projection.rs#L1186), [1187](../../src/projection.rs#L1187), [1188](../../src/projection.rs#L1188), [1189](../../src/projection.rs#L1189) | external-constructor-callback-or-unresolved |
| `settle_reason` | `value.get("reason").and_then` | [1185](../../src/projection.rs#L1185) | receiver-type-required |
| `settle_reason` | `value.get` | [1185](../../src/projection.rs#L1185) | receiver-type-required |
| `settle_reason` | `Err` | [1191](../../src/projection.rs#L1191) | external-constructor-callback-or-unresolved |
| `settle_reason` | `ProjectionError::SettleOutcome` | [1191](../../src/projection.rs#L1191) | external-constructor-callback-or-unresolved |
| `settle_reason` | `other.to_owned` | [1191](../../src/projection.rs#L1191) | receiver-type-required |
| `timestamp_millis` | `value.len` | [1196](../../src/projection.rs#L1196) | receiver-type-required |
| `timestamp_millis` | `Err` | [1205](../../src/projection.rs#L1205), [1225](../../src/projection.rs#L1225) | external-constructor-callback-or-unresolved |
| `timestamp_millis` | `ProjectionError::Timestamp` | [1205](../../src/projection.rs#L1205), [1210](../../src/projection.rs#L1210), [1225](../../src/projection.rs#L1225) | external-constructor-callback-or-unresolved |
| `timestamp_millis` | `value.to_owned` | [1205](../../src/projection.rs#L1205), [1210](../../src/projection.rs#L1210), [1225](../../src/projection.rs#L1225) | receiver-type-required |
| `timestamp_millis` | `value[range]             .parse::<i64>()             .map_err` | [1208](../../src/projection.rs#L1208) | receiver-type-required |
| `timestamp_millis` | `value[range]             .parse::<i64>` | [1208](../../src/projection.rs#L1208) | receiver-type-required |
| `timestamp_millis` | `parse` | [1212](../../src/projection.rs#L1212), [1213](../../src/projection.rs#L1213), [1214](../../src/projection.rs#L1214), [1215](../../src/projection.rs#L1215), [1216](../../src/projection.rs#L1216), [1217](../../src/projection.rs#L1217), [1218](../../src/projection.rs#L1218) | external-constructor-callback-or-unresolved |
| `timestamp_millis` | `(1..=12).contains` | [1219](../../src/projection.rs#L1219) | receiver-type-required |
| `timestamp_millis` | `(1..=31).contains` | [1220](../../src/projection.rs#L1220) | receiver-type-required |
| `timestamp_millis` | `(0..=23).contains` | [1221](../../src/projection.rs#L1221) | receiver-type-required |
| `timestamp_millis` | `(0..=59).contains` | [1222](../../src/projection.rs#L1222), [1223](../../src/projection.rs#L1223) | receiver-type-required |
| `timestamp_millis` | `days_from_civil` | [1227](../../src/projection.rs#L1227) | [endpoint::projection::days_from_civil](../../src/projection.rs#L1231) |
| `timestamp_millis` | `Ok` | [1228](../../src/projection.rs#L1228) | external-constructor-callback-or-unresolved |
| `days_from_civil` | `i64::from` | [1232](../../src/projection.rs#L1232) | external-constructor-callback-or-unresolved |
| `stream_usage_keeps_partial_reports_in_the_transient_lane` | `Projector::default` | [1297](../../src/projection.rs#L1297) | external-constructor-callback-or-unresolved |
| `stream_usage_keeps_partial_reports_in_the_transient_lane` | `projector.attempts.insert` | [1298](../../src/projection.rs#L1298) | receiver-type-required |
| `stream_usage_keeps_partial_reports_in_the_transient_lane` | `"a".to_owned` | [1299](../../src/projection.rs#L1299), [1309](../../src/projection.rs#L1309), [1323](../../src/projection.rs#L1323) | receiver-type-required |
| `stream_usage_keeps_partial_reports_in_the_transient_lane` | `"e".to_owned` | [1303](../../src/projection.rs#L1303) | receiver-type-required |
| `stream_usage_keeps_partial_reports_in_the_transient_lane` | `"usage".to_owned` | [1311](../../src/projection.rs#L1311) | receiver-type-required |
| `stream_usage_keeps_partial_reports_in_the_transient_lane` | `r#"{"availability":"reported","output_tokens":"12"}"#.to_owned` | [1313](../../src/projection.rs#L1313) | receiver-type-required |
| `stream_usage_keeps_partial_reports_in_the_transient_lane` | `projector.stream_event(&frame).unwrap` | [1318](../../src/projection.rs#L1318) | receiver-type-required |
| `stream_usage_keeps_partial_reports_in_the_transient_lane` | `projector.stream_event` | [1318](../../src/projection.rs#L1318) | receiver-type-required |
| `stream_usage_keeps_partial_reports_in_the_transient_lane` | `serde_json::to_value(event.data).unwrap` | [1319](../../src/projection.rs#L1319) | receiver-type-required |
| `stream_usage_keeps_partial_reports_in_the_transient_lane` | `serde_json::to_value` | [1319](../../src/projection.rs#L1319) | external-constructor-callback-or-unresolved |
| `stream_usage_keeps_partial_reports_in_the_transient_lane` | `projector.terminal_attempts.insert` | [1323](../../src/projection.rs#L1323) | receiver-type-required |
| `ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection` | `tempfile::tempdir().unwrap` | [1329](../../src/projection.rs#L1329) | receiver-type-required |
| `ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection` | `tempfile::tempdir` | [1329](../../src/projection.rs#L1329) | external-constructor-callback-or-unresolved |
| `ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection` | `Projector::default` | [1330](../../src/projection.rs#L1330) | external-constructor-callback-or-unresolved |
| `ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection` | `projector.attempts.insert` | [1331](../../src/projection.rs#L1331) | receiver-type-required |
| `ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection` | `"attempt-1".to_owned` | [1332](../../src/projection.rs#L1332) | receiver-type-required |
| `ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection` | `"epoch-1".to_owned` | [1336](../../src/projection.rs#L1336) | receiver-type-required |
| `ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection` | `Event::decode(&serde_json::to_vec(&raw).unwrap()).unwrap` | [1350](../../src/projection.rs#L1350) | receiver-type-required |
| `ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection` | `Event::decode` | [1350](../../src/projection.rs#L1350) | external-constructor-callback-or-unresolved |
| `ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection` | `serde_json::to_vec(&raw).unwrap` | [1350](../../src/projection.rs#L1350) | receiver-type-required |
| `ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection` | `serde_json::to_vec` | [1350](../../src/projection.rs#L1350) | external-constructor-callback-or-unresolved |
| `ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection` | `folder.path` | [1352](../../src/projection.rs#L1352) | receiver-type-required |
| `ordinary_extension_cannot_smuggle_a_legacy_usage_record_into_projection` | `Vec::new` | [1354](../../src/projection.rs#L1354) | external-constructor-callback-or-unresolved |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `Vec::new` | [1364](../../src/projection.rs#L1364) | external-constructor-callback-or-unresolved |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `source.lines` | [1366](../../src/projection.rs#L1366) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `serde_json::from_str(line).unwrap` | [1367](../../src/projection.rs#L1367) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `serde_json::from_str` | [1367](../../src/projection.rs#L1367) | external-constructor-callback-or-unresolved |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `value["kind"].as_str().unwrap` | [1368](../../src/projection.rs#L1368) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `value["kind"].as_str` | [1368](../../src/projection.rs#L1368) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `value.as_object_mut().unwrap().remove` | [1373](../../src/projection.rs#L1373), [1377](../../src/projection.rs#L1377) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `value.as_object_mut().unwrap` | [1373](../../src/projection.rs#L1373), [1377](../../src/projection.rs#L1377) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `value.as_object_mut` | [1373](../../src/projection.rs#L1373), [1377](../../src/projection.rs#L1377) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `bytes.extend` | [1383](../../src/projection.rs#L1383), [1390](../../src/projection.rs#L1390) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `serde_json_canonicalizer::to_vec(&value).unwrap` | [1383](../../src/projection.rs#L1383) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `serde_json_canonicalizer::to_vec` | [1383](../../src/projection.rs#L1383), [1390](../../src/projection.rs#L1390) | external-constructor-callback-or-unresolved |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `bytes.push` | [1384](../../src/projection.rs#L1384), [1391](../../src/projection.rs#L1391) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `serde_json_canonicalizer::to_vec(&event).unwrap` | [1390](../../src/projection.rs#L1390) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `schema::validate_historical_ledger(&bytes, schema::READER_VERSION)             .expect` | [1396](../../src/projection.rs#L1396) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `schema::validate_historical_ledger` | [1396](../../src/projection.rs#L1396) | [schema::fold::validate_historical_ledger](../../../schema/src/fold.rs#L1208) |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `tempfile::tempdir().unwrap` | [1398](../../src/projection.rs#L1398) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `tempfile::tempdir` | [1398](../../src/projection.rs#L1398) | external-constructor-callback-or-unresolved |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `Projector::read_only_legacy_history(&ledger, folder.path()).unwrap` | [1399](../../src/projection.rs#L1399) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `Projector::read_only_legacy_history` | [1399](../../src/projection.rs#L1399) | external-constructor-callback-or-unresolved |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `folder.path` | [1399](../../src/projection.rs#L1399) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `records             .iter()             .find(&#124;record&#124; record.event.event_type == "assistant/message")             .expect` | [1400](../../src/projection.rs#L1400) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `records             .iter()             .find` | [1400](../../src/projection.rs#L1400) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `records             .iter` | [1400](../../src/projection.rs#L1400) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `serde_json::to_value(&assistant.event.data).unwrap` | [1404](../../src/projection.rs#L1404) | receiver-type-required |
| `legacy_history_projection_attaches_separate_usage_to_the_assistant_message` | `serde_json::to_value` | [1404](../../src/projection.rs#L1404) | external-constructor-callback-or-unresolved |
| `user_message_projects_file_blocks_and_keeps_images_verbatim` | `"b".repeat` | [1419](../../src/projection.rs#L1419) | receiver-type-required |
| `user_message_projects_file_blocks_and_keeps_images_verbatim` | `user_message(&input, 2, 1, 1.0).expect` | [1427](../../src/projection.rs#L1427) | receiver-type-required |
| `user_message_projects_file_blocks_and_keeps_images_verbatim` | `user_message` | [1427](../../src/projection.rs#L1427) | external-constructor-callback-or-unresolved |
| `user_message_projects_file_blocks_and_keeps_images_verbatim` | `serde_json::from_slice(&serde_json::to_vec(&event.data).unwrap()).unwrap` | [1429](../../src/projection.rs#L1429) | receiver-type-required |
| `user_message_projects_file_blocks_and_keeps_images_verbatim` | `serde_json::from_slice` | [1429](../../src/projection.rs#L1429) | external-constructor-callback-or-unresolved |
| `user_message_projects_file_blocks_and_keeps_images_verbatim` | `serde_json::to_vec(&event.data).unwrap` | [1429](../../src/projection.rs#L1429) | receiver-type-required |
| `user_message_projects_file_blocks_and_keeps_images_verbatim` | `serde_json::to_vec` | [1429](../../src/projection.rs#L1429) | external-constructor-callback-or-unresolved |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `tempfile::tempdir().unwrap` | [1442](../../src/projection.rs#L1442) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `tempfile::tempdir` | [1442](../../src/projection.rs#L1442) | external-constructor-callback-or-unresolved |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `EndpointJournal::open(folder.path()).unwrap` | [1443](../../src/projection.rs#L1443) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `EndpointJournal::open` | [1443](../../src/projection.rs#L1443) | external-constructor-callback-or-unresolved |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `folder.path` | [1443](../../src/projection.rs#L1443) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `Projector::default` | [1444](../../src/projection.rs#L1444) | external-constructor-callback-or-unresolved |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `projector.epochs.insert` | [1445](../../src/projection.rs#L1445) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `"epoch".into` | [1446](../../src/projection.rs#L1446), [1458](../../src/projection.rs#L1458) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `"deepseek_responses_v1".into` | [1448](../../src/projection.rs#L1448) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `"deepseek-flash".into` | [1449](../../src/projection.rs#L1449) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `projector.attempts.insert` | [1453](../../src/projection.rs#L1453) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `attempt.into` | [1454](../../src/projection.rs#L1454) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `Vec::new` | [1463](../../src/projection.rs#L1463) | external-constructor-callback-or-unresolved |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `[             json!({"kind":"reasoning","turn":1,"attempt":"a1","content":"think first"}),             json!({"kind":"reasoning","turn":1,"attempt":"a1","content":"then decide"}),             json!({"kind":"output","turn":1,"attempt":"a1","final_answer":true,"usage":{"availability":"unavailable"},"content":[{"type":"text","text":"answer"}],"sealed":{"version":1,"adapter":"deepseek_responses_v1","fragments":"[]"}}),             json!({"kind":"output","turn":1,"attempt":"a2","final_answer":true,"usage":{"availability":"unavailable"},"content":[{"type":"text","text":"plain"}],"sealed":{"version":1,"adapter":"deepseek_responses_v1","fragments":"[]"}}),         ].into_iter().enumerate` | [1464](../../src/projection.rs#L1464) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `[             json!({"kind":"reasoning","turn":1,"attempt":"a1","content":"think first"}),             json!({"kind":"reasoning","turn":1,"attempt":"a1","content":"then decide"}),             json!({"kind":"output","turn":1,"attempt":"a1","final_answer":true,"usage":{"availability":"unavailable"},"content":[{"type":"text","text":"answer"}],"sealed":{"version":1,"adapter":"deepseek_responses_v1","fragments":"[]"}}),             json!({"kind":"output","turn":1,"attempt":"a2","final_answer":true,"usage":{"availability":"unavailable"},"content":[{"type":"text","text":"plain"}],"sealed":{"version":1,"adapter":"deepseek_responses_v1","fragments":"[]"}}),         ].into_iter` | [1464](../../src/projection.rs#L1464) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `Event::decode(&serde_json::to_vec(&raw).unwrap()).unwrap` | [1472](../../src/projection.rs#L1472) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `Event::decode` | [1472](../../src/projection.rs#L1472) | external-constructor-callback-or-unresolved |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `serde_json::to_vec(&raw).unwrap` | [1472](../../src/projection.rs#L1472) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `serde_json::to_vec` | [1472](../../src/projection.rs#L1472), [1478](../../src/projection.rs#L1478), [1488](../../src/projection.rs#L1488) | external-constructor-callback-or-unresolved |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `projector.project(&event, &journal).unwrap` | [1473](../../src/projection.rs#L1473) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `projector.project` | [1473](../../src/projection.rs#L1473) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `messages.extend` | [1474](../../src/projection.rs#L1474) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `wire.into_iter().filter(&#124;(_, _, e)&#124; e.event_type == "assistant/message").map` | [1474](../../src/projection.rs#L1474) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `wire.into_iter().filter` | [1474](../../src/projection.rs#L1474) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `wire.into_iter` | [1474](../../src/projection.rs#L1474) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `serde_json::from_slice(&serde_json::to_vec(&messages[0].data).unwrap()).unwrap` | [1478](../../src/projection.rs#L1478) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `serde_json::from_slice` | [1478](../../src/projection.rs#L1478), [1488](../../src/projection.rs#L1488) | external-constructor-callback-or-unresolved |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `serde_json::to_vec(&messages[0].data).unwrap` | [1478](../../src/projection.rs#L1478) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `serde_json::from_slice(&serde_json::to_vec(&messages[1].data).unwrap()).unwrap` | [1488](../../src/projection.rs#L1488) | receiver-type-required |
| `durable_reasoning_folds_into_its_attempts_assistant_message` | `serde_json::to_vec(&messages[1].data).unwrap` | [1488](../../src/projection.rs#L1488) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `tempfile::tempdir().unwrap` | [1501](../../src/projection.rs#L1501) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `tempfile::tempdir` | [1501](../../src/projection.rs#L1501) | external-constructor-callback-or-unresolved |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `EndpointJournal::open(folder.path()).unwrap` | [1502](../../src/projection.rs#L1502) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `EndpointJournal::open` | [1502](../../src/projection.rs#L1502) | external-constructor-callback-or-unresolved |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `folder.path` | [1502](../../src/projection.rs#L1502) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `Projector::default` | [1503](../../src/projection.rs#L1503) | external-constructor-callback-or-unresolved |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `projector.epochs.insert` | [1504](../../src/projection.rs#L1504) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `"epoch".into` | [1505](../../src/projection.rs#L1505), [1521](../../src/projection.rs#L1521) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `"responses".into` | [1507](../../src/projection.rs#L1507) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `"test".into` | [1508](../../src/projection.rs#L1508) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `Vec::new` | [1511](../../src/projection.rs#L1511) | external-constructor-callback-or-unresolved |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `[             json!({"kind":"output","turn":1,"attempt":"first","final_answer":true,"usage":{"availability":"unavailable"},"content":[{"type":"text","text":"draft"}],"sealed":{"version":1,"adapter":"responses","fragments":"[]"}}),             json!({"kind":"state","turn":1,"subkind":"validation.feedback","visibility":"model","payload":{"instruction":"repair"}}),             json!({"kind":"output","turn":1,"attempt":"repair","final_answer":true,"usage":{"availability":"unavailable"},"content":[{"type":"text","text":"repaired answer"}],"sealed":{"version":1,"adapter":"responses","fragments":"[]"}}),             json!({"kind":"settle","turn":1,"outcome":"completed","validation":{"outcome":"pass","candidate_seq":10,"decision_seq":11,"promoted_output_seq":5}}),         ].into_iter().enumerate` | [1512](../../src/projection.rs#L1512) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `[             json!({"kind":"output","turn":1,"attempt":"first","final_answer":true,"usage":{"availability":"unavailable"},"content":[{"type":"text","text":"draft"}],"sealed":{"version":1,"adapter":"responses","fragments":"[]"}}),             json!({"kind":"state","turn":1,"subkind":"validation.feedback","visibility":"model","payload":{"instruction":"repair"}}),             json!({"kind":"output","turn":1,"attempt":"repair","final_answer":true,"usage":{"availability":"unavailable"},"content":[{"type":"text","text":"repaired answer"}],"sealed":{"version":1,"adapter":"responses","fragments":"[]"}}),             json!({"kind":"settle","turn":1,"outcome":"completed","validation":{"outcome":"pass","candidate_seq":10,"decision_seq":11,"promoted_output_seq":5}}),         ].into_iter` | [1512](../../src/projection.rs#L1512) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `raw["attempt"].as_str` | [1520](../../src/projection.rs#L1520) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `projector.attempts.insert` | [1521](../../src/projection.rs#L1521) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `attempt.into` | [1521](../../src/projection.rs#L1521) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `Event::decode(&serde_json::to_vec(&raw).unwrap()).unwrap` | [1523](../../src/projection.rs#L1523) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `Event::decode` | [1523](../../src/projection.rs#L1523) | external-constructor-callback-or-unresolved |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `serde_json::to_vec(&raw).unwrap` | [1523](../../src/projection.rs#L1523) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `serde_json::to_vec` | [1523](../../src/projection.rs#L1523) | external-constructor-callback-or-unresolved |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `projector.project(&event, &journal).unwrap` | [1524](../../src/projection.rs#L1524) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `projector.project` | [1524](../../src/projection.rs#L1524) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `wire.iter().filter(&#124;(_, _, e)&#124; e.event_type == "turn/end").count` | [1525](../../src/projection.rs#L1525) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `wire.iter().filter` | [1525](../../src/projection.rs#L1525) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `wire.iter` | [1525](../../src/projection.rs#L1525) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `ends.extend` | [1527](../../src/projection.rs#L1527) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `wire.into_iter().filter` | [1527](../../src/projection.rs#L1527) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `wire.into_iter` | [1527](../../src/projection.rs#L1527) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `serde_json::to_value(&ends[0].2.data).unwrap` | [1531](../../src/projection.rs#L1531) | receiver-type-required |
| `worker_final_and_validation_feedback_do_not_end_the_client_turn` | `serde_json::to_value` | [1531](../../src/projection.rs#L1531) | external-constructor-callback-or-unresolved |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `tempfile::tempdir().unwrap` | [1538](../../src/projection.rs#L1538) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `tempfile::tempdir` | [1538](../../src/projection.rs#L1538) | external-constructor-callback-or-unresolved |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `EndpointJournal::open(folder.path()).unwrap` | [1539](../../src/projection.rs#L1539) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `EndpointJournal::open` | [1539](../../src/projection.rs#L1539) | external-constructor-callback-or-unresolved |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `folder.path` | [1539](../../src/projection.rs#L1539) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `Projector::default` | [1540](../../src/projection.rs#L1540) | external-constructor-callback-or-unresolved |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `projector.epochs.insert` | [1541](../../src/projection.rs#L1541) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `"epoch".into` | [1542](../../src/projection.rs#L1542), [1553](../../src/projection.rs#L1553) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `"responses".into` | [1544](../../src/projection.rs#L1544) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `"test".into` | [1545](../../src/projection.rs#L1545) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `projector.attempts.insert` | [1548](../../src/projection.rs#L1548) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `"answer".into` | [1549](../../src/projection.rs#L1549) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `Vec::new` | [1557](../../src/projection.rs#L1557) | external-constructor-callback-or-unresolved |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `Event::decode(&serde_json::to_vec(&raw).unwrap()).unwrap` | [1567](../../src/projection.rs#L1567) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `Event::decode` | [1567](../../src/projection.rs#L1567) | external-constructor-callback-or-unresolved |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `serde_json::to_vec(&raw).unwrap` | [1567](../../src/projection.rs#L1567) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `serde_json::to_vec` | [1567](../../src/projection.rs#L1567) | external-constructor-callback-or-unresolved |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `events.extend` | [1568](../../src/projection.rs#L1568) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `projector.project(&event, &journal).unwrap` | [1568](../../src/projection.rs#L1568) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `projector.project` | [1568](../../src/projection.rs#L1568) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `events             .iter()             .find(&#124;(_, _, event)&#124; event.event_type == "turn/end")             .unwrap` | [1570](../../src/projection.rs#L1570) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `events             .iter()             .find` | [1570](../../src/projection.rs#L1570) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `events             .iter` | [1570](../../src/projection.rs#L1570) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `serde_json::to_value(&end.2.data).unwrap` | [1574](../../src/projection.rs#L1574) | receiver-type-required |
| `direct_final_settlement_promotes_the_exact_output_without_a_review_outcome` | `serde_json::to_value` | [1574](../../src/projection.rs#L1574) | external-constructor-callback-or-unresolved |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `tempfile::tempdir().unwrap` | [1581](../../src/projection.rs#L1581) | receiver-type-required |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `tempfile::tempdir` | [1581](../../src/projection.rs#L1581) | external-constructor-callback-or-unresolved |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `EndpointJournal::open(folder.path()).unwrap` | [1582](../../src/projection.rs#L1582) | receiver-type-required |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `EndpointJournal::open` | [1582](../../src/projection.rs#L1582) | external-constructor-callback-or-unresolved |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `folder.path` | [1582](../../src/projection.rs#L1582) | receiver-type-required |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `Projector::default` | [1583](../../src/projection.rs#L1583) | external-constructor-callback-or-unresolved |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `Event::decode(&serde_json::to_vec(&raw).unwrap()).unwrap` | [1592](../../src/projection.rs#L1592) | receiver-type-required |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `Event::decode` | [1592](../../src/projection.rs#L1592) | external-constructor-callback-or-unresolved |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `serde_json::to_vec(&raw).unwrap` | [1592](../../src/projection.rs#L1592) | receiver-type-required |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `serde_json::to_vec` | [1592](../../src/projection.rs#L1592) | external-constructor-callback-or-unresolved |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `projector.project(&event, &journal).unwrap` | [1593](../../src/projection.rs#L1593) | receiver-type-required |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `projector.project` | [1593](../../src/projection.rs#L1593) | receiver-type-required |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `serde_json::to_value(&projected.data).unwrap` | [1603](../../src/projection.rs#L1603) | receiver-type-required |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `serde_json::to_value` | [1603](../../src/projection.rs#L1603) | external-constructor-callback-or-unresolved |
| `session_notice_meta_projects_as_a_turn_independent_surface_event` | `raw.clone` | [1613](../../src/projection.rs#L1613) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `tempfile::tempdir().unwrap` | [1620](../../src/projection.rs#L1620) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `tempfile::tempdir` | [1620](../../src/projection.rs#L1620) | external-constructor-callback-or-unresolved |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `EndpointJournal::open(folder.path()).unwrap` | [1621](../../src/projection.rs#L1621) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `EndpointJournal::open` | [1621](../../src/projection.rs#L1621) | external-constructor-callback-or-unresolved |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `folder.path` | [1621](../../src/projection.rs#L1621) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `Projector::default` | [1622](../../src/projection.rs#L1622) | external-constructor-callback-or-unresolved |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `projector.open_steps.insert` | [1623](../../src/projection.rs#L1623) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `"epoch".into` | [1628](../../src/projection.rs#L1628) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `Event::decode(&serde_json::to_vec(&raw).unwrap()).unwrap` | [1632](../../src/projection.rs#L1632) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `Event::decode` | [1632](../../src/projection.rs#L1632) | external-constructor-callback-or-unresolved |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `serde_json::to_vec(&raw).unwrap` | [1632](../../src/projection.rs#L1632) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `serde_json::to_vec` | [1632](../../src/projection.rs#L1632) | external-constructor-callback-or-unresolved |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `event` | [1633](../../src/projection.rs#L1633), [1640](../../src/projection.rs#L1640) | external-constructor-callback-or-unresolved |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `projector.project(&original, &journal).unwrap` | [1638](../../src/projection.rs#L1638) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `projector.project` | [1638](../../src/projection.rs#L1638), [1646](../../src/projection.rs#L1646) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `projector.open_steps.remove` | [1639](../../src/projection.rs#L1639) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `projector.project(&trimmed, &journal).unwrap` | [1646](../../src/projection.rs#L1646) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `serde_json::to_value(&wire[0].2.data).unwrap` | [1647](../../src/projection.rs#L1647) | receiver-type-required |
| `trim_of_closed_prior_turn_tool_result_keeps_original_surface_step` | `serde_json::to_value` | [1647](../../src/projection.rs#L1647) | external-constructor-callback-or-unresolved |
| `kernel_producer_rejects_dsh_private_state_events` | `session_event("turn/start", 1.0, json!({"turn": 0}), false).expect` | [1665](../../src/projection.rs#L1665) | receiver-type-required |
| `kernel_producer_rejects_dsh_private_state_events` | `session_event` | [1665](../../src/projection.rs#L1665) | external-constructor-callback-or-unresolved |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `tempfile::tempdir().expect` | [1670](../../src/projection.rs#L1670) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `tempfile::tempdir` | [1670](../../src/projection.rs#L1670) | external-constructor-callback-or-unresolved |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `EndpointJournal::open(folder.path()).expect` | [1671](../../src/projection.rs#L1671), [1701](../../src/projection.rs#L1701) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `EndpointJournal::open` | [1671](../../src/projection.rs#L1671), [1701](../../src/projection.rs#L1701) | external-constructor-callback-or-unresolved |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `folder.path` | [1671](../../src/projection.rs#L1671), [1697](../../src/projection.rs#L1697), [1699](../../src/projection.rs#L1699), [1701](../../src/projection.rs#L1701) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `Event::decode(             br#"{"classification":"transport","detail":"user_stop","kind":"error","recoverable":false,"seq":5,"ts":"2026-10-28T00:00:00.000Z","turn":1,"v":1}"#,         ).expect` | [1672](../../src/projection.rs#L1672) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `Event::decode` | [1672](../../src/projection.rs#L1672) | external-constructor-callback-or-unresolved |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `Projector::default()             .project(&event, &journal)             .expect` | [1675](../../src/projection.rs#L1675) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `Projector::default()             .project` | [1675](../../src/projection.rs#L1675) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `Projector::default` | [1675](../../src/projection.rs#L1675), [1702](../../src/projection.rs#L1702) | external-constructor-callback-or-unresolved |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `projected[0].2.clone` | [1678](../../src/projection.rs#L1678) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `schema::IJsonValue::parse(             &serde_json::to_vec(&json!({                 "turn":1,"classification":"transport","recoverable":false,                 "message":"The provider request failed."             }))             .unwrap(),         )         .unwrap` | [1680](../../src/projection.rs#L1680) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `schema::IJsonValue::parse` | [1680](../../src/projection.rs#L1680) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `serde_json::to_vec(&json!({                 "turn":1,"classification":"transport","recoverable":false,                 "message":"The provider request failed."             }))             .unwrap` | [1681](../../src/projection.rs#L1681) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `serde_json::to_vec` | [1681](../../src/projection.rs#L1681) | external-constructor-callback-or-unresolved |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `"response-error".to_owned` | [1692](../../src/projection.rs#L1692) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `old_record.canonical_bytes().expect` | [1694](../../src/projection.rs#L1694) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `old_record.canonical_bytes` | [1694](../../src/projection.rs#L1694) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `old_bytes.push` | [1695](../../src/projection.rs#L1695) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `drop` | [1696](../../src/projection.rs#L1696) | external-constructor-callback-or-unresolved |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `std::fs::write(folder.path().join(crate::journal::JOURNAL_FILE), &old_bytes).unwrap` | [1697](../../src/projection.rs#L1697) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `std::fs::write` | [1697](../../src/projection.rs#L1697), [1699](../../src/projection.rs#L1699) | external-constructor-callback-or-unresolved |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `folder.path().join` | [1697](../../src/projection.rs#L1697), [1699](../../src/projection.rs#L1699) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `event.raw().canonical_bytes().unwrap` | [1698](../../src/projection.rs#L1698) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `event.raw().canonical_bytes` | [1698](../../src/projection.rs#L1698) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `event.raw` | [1698](../../src/projection.rs#L1698) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `std::fs::write(folder.path().join("main.jsonl"), &original_semantic).unwrap` | [1699](../../src/projection.rs#L1699) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `Projector::default()             .reconcile(&[event], &reopened)             .expect` | [1702](../../src/projection.rs#L1702) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `Projector::default()             .reconcile` | [1702](../../src/projection.rs#L1702) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `reopened.records().unwrap` | [1710](../../src/projection.rs#L1710) | receiver-type-required |
| `user_stop_replays_a_prior_v5_projection_cache_after_upgrade` | `reopened.records` | [1710](../../src/projection.rs#L1710) | receiver-type-required |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `tempfile::tempdir().expect` | [1725](../../src/projection.rs#L1725) | receiver-type-required |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `tempfile::tempdir` | [1725](../../src/projection.rs#L1725) | external-constructor-callback-or-unresolved |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `EndpointJournal::open(folder.path()).expect` | [1726](../../src/projection.rs#L1726) | receiver-type-required |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `EndpointJournal::open` | [1726](../../src/projection.rs#L1726) | external-constructor-callback-or-unresolved |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `folder.path` | [1726](../../src/projection.rs#L1726) | receiver-type-required |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `Some` | [1730](../../src/projection.rs#L1730), [1736](../../src/projection.rs#L1736), [1741](../../src/projection.rs#L1741), [1746](../../src/projection.rs#L1746), [1751](../../src/projection.rs#L1751), [1756](../../src/projection.rs#L1756) | external-constructor-callback-or-unresolved |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `Event::decode(&serde_json::to_vec(&raw).expect("raw")).expect` | [1767](../../src/projection.rs#L1767) | receiver-type-required |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `Event::decode` | [1767](../../src/projection.rs#L1767) | external-constructor-callback-or-unresolved |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `serde_json::to_vec(&raw).expect` | [1767](../../src/projection.rs#L1767) | receiver-type-required |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `serde_json::to_vec` | [1767](../../src/projection.rs#L1767) | external-constructor-callback-or-unresolved |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `Projector::default()                 .project(&event, &journal)                 .expect` | [1768](../../src/projection.rs#L1768) | receiver-type-required |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `Projector::default()                 .project` | [1768](../../src/projection.rs#L1768) | receiver-type-required |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `Projector::default` | [1768](../../src/projection.rs#L1768) | external-constructor-callback-or-unresolved |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `serde_json::to_value(&wire.data).expect` | [1774](../../src/projection.rs#L1774) | receiver-type-required |
| `known_user_stop_projects_cancellation_without_leaking_transport_details` | `serde_json::to_value` | [1774](../../src/projection.rs#L1774) | external-constructor-callback-or-unresolved |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `tempfile::tempdir().expect` | [1790](../../src/projection.rs#L1790) | receiver-type-required |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `tempfile::tempdir` | [1790](../../src/projection.rs#L1790) | external-constructor-callback-or-unresolved |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `EndpointJournal::open(folder.path()).expect` | [1791](../../src/projection.rs#L1791) | receiver-type-required |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `EndpointJournal::open` | [1791](../../src/projection.rs#L1791) | external-constructor-callback-or-unresolved |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `folder.path` | [1791](../../src/projection.rs#L1791) | receiver-type-required |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `Event::decode(             br#"{"classification":"provider_terminal","detail":"network_disabled","kind":"error","recoverable":false,"seq":5,"ts":"2026-09-02T14:12:34.029Z","turn":1,"v":1}"#,         )         .expect` | [1792](../../src/projection.rs#L1792) | receiver-type-required |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `Event::decode` | [1792](../../src/projection.rs#L1792) | external-constructor-callback-or-unresolved |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `Projector::default()             .project(&event, &journal)             .expect` | [1797](../../src/projection.rs#L1797) | receiver-type-required |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `Projector::default()             .project` | [1797](../../src/projection.rs#L1797) | receiver-type-required |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `Projector::default` | [1797](../../src/projection.rs#L1797) | external-constructor-callback-or-unresolved |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `projected.first().expect` | [1800](../../src/projection.rs#L1800) | receiver-type-required |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `projected.first` | [1800](../../src/projection.rs#L1800) | receiver-type-required |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `serde_json::to_value(&wire.data).expect` | [1801](../../src/projection.rs#L1801) | receiver-type-required |
| `provider_error_projects_as_turn_scoped_transcript_surface` | `serde_json::to_value` | [1801](../../src/projection.rs#L1801) | external-constructor-callback-or-unresolved |
| `a_failed_effect_reports_its_message_and_its_own_code` | `tempfile::tempdir().expect` | [1820](../../src/projection.rs#L1820) | receiver-type-required |
| `a_failed_effect_reports_its_message_and_its_own_code` | `tempfile::tempdir` | [1820](../../src/projection.rs#L1820) | external-constructor-callback-or-unresolved |
| `a_failed_effect_reports_its_message_and_its_own_code` | `EndpointJournal::open(folder.path()).expect` | [1821](../../src/projection.rs#L1821) | receiver-type-required |
| `a_failed_effect_reports_its_message_and_its_own_code` | `EndpointJournal::open` | [1821](../../src/projection.rs#L1821) | external-constructor-callback-or-unresolved |
| `a_failed_effect_reports_its_message_and_its_own_code` | `folder.path` | [1821](../../src/projection.rs#L1821) | receiver-type-required |
| `a_failed_effect_reports_its_message_and_its_own_code` | `tool_result_wire(&value, &journal).expect` | [1832](../../src/projection.rs#L1832), [1849](../../src/projection.rs#L1849), [1867](../../src/projection.rs#L1867) | receiver-type-required |
| `a_failed_effect_reports_its_message_and_its_own_code` | `tool_result_wire` | [1832](../../src/projection.rs#L1832), [1849](../../src/projection.rs#L1849), [1867](../../src/projection.rs#L1867) | external-constructor-callback-or-unresolved |
| `a_failed_effect_reports_its_message_and_its_own_code` | `error.expect` | [1833](../../src/projection.rs#L1833) | receiver-type-required |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `tempfile::tempdir().expect` | [1875](../../src/projection.rs#L1875) | receiver-type-required |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `tempfile::tempdir` | [1875](../../src/projection.rs#L1875) | external-constructor-callback-or-unresolved |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `EndpointJournal::open(folder.path()).expect` | [1876](../../src/projection.rs#L1876) | receiver-type-required |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `EndpointJournal::open` | [1876](../../src/projection.rs#L1876) | external-constructor-callback-or-unresolved |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `folder.path` | [1876](../../src/projection.rs#L1876), [1914](../../src/projection.rs#L1914) | receiver-type-required |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `tool_result_wire(&value, &journal).expect` | [1904](../../src/projection.rs#L1904), [1922](../../src/projection.rs#L1922) | receiver-type-required |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `tool_result_wire` | [1904](../../src/projection.rs#L1904), [1922](../../src/projection.rs#L1922) | external-constructor-callback-or-unresolved |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `error.expect` | [1905](../../src/projection.rs#L1905) | receiver-type-required |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `AssetStore::new(folder.path().join("assets"))             .expect("assets")             .publish(bytes)             .expect` | [1914](../../src/projection.rs#L1914) | receiver-type-required |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `AssetStore::new(folder.path().join("assets"))             .expect("assets")             .publish` | [1914](../../src/projection.rs#L1914) | receiver-type-required |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `AssetStore::new(folder.path().join("assets"))             .expect` | [1914](../../src/projection.rs#L1914) | receiver-type-required |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `AssetStore::new` | [1914](../../src/projection.rs#L1914) | [store::asset::AssetStore::new](../../../store/src/asset.rs#L27) |
| `non_success_tool_results_have_closed_wire_shapes_and_spills_resolve` | `folder.path().join` | [1914](../../src/projection.rs#L1914) | receiver-type-required |
| `supervisor_lost_projects_distinct_local_loss_message` | `tempfile::tempdir().expect` | [1929](../../src/projection.rs#L1929) | receiver-type-required |
| `supervisor_lost_projects_distinct_local_loss_message` | `tempfile::tempdir` | [1929](../../src/projection.rs#L1929) | external-constructor-callback-or-unresolved |
| `supervisor_lost_projects_distinct_local_loss_message` | `EndpointJournal::open(folder.path()).expect` | [1930](../../src/projection.rs#L1930) | receiver-type-required |
| `supervisor_lost_projects_distinct_local_loss_message` | `EndpointJournal::open` | [1930](../../src/projection.rs#L1930) | external-constructor-callback-or-unresolved |
| `supervisor_lost_projects_distinct_local_loss_message` | `folder.path` | [1930](../../src/projection.rs#L1930) | receiver-type-required |
| `supervisor_lost_projects_distinct_local_loss_message` | `Projector::default` | [1931](../../src/projection.rs#L1931) | external-constructor-callback-or-unresolved |
| `supervisor_lost_projects_distinct_local_loss_message` | `Event::decode(             br#"{"classification":"transport","detail":"supervisor_lost","kind":"error","recoverable":false,"seq":1,"ts":"2026-10-28T00:00:00.000Z","turn":1,"v":1}"#,         )         .expect` | [1932](../../src/projection.rs#L1932) | receiver-type-required |
| `supervisor_lost_projects_distinct_local_loss_message` | `Event::decode` | [1932](../../src/projection.rs#L1932) | external-constructor-callback-or-unresolved |
| `supervisor_lost_projects_distinct_local_loss_message` | `projector.project(&error, &journal).expect` | [1936](../../src/projection.rs#L1936) | receiver-type-required |
| `supervisor_lost_projects_distinct_local_loss_message` | `projector.project` | [1936](../../src/projection.rs#L1936) | receiver-type-required |
| `supervisor_lost_projects_distinct_local_loss_message` | `serde_json::to_value(&wire[0].2.data).expect` | [1937](../../src/projection.rs#L1937) | receiver-type-required |
| `supervisor_lost_projects_distinct_local_loss_message` | `serde_json::to_value` | [1937](../../src/projection.rs#L1937) | external-constructor-callback-or-unresolved |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `tempfile::tempdir().expect` | [1963](../../src/projection.rs#L1963) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `tempfile::tempdir` | [1963](../../src/projection.rs#L1963) | external-constructor-callback-or-unresolved |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `EndpointJournal::open(folder.path()).expect` | [1964](../../src/projection.rs#L1964), [1994](../../src/projection.rs#L1994) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `EndpointJournal::open` | [1964](../../src/projection.rs#L1964), [1994](../../src/projection.rs#L1994) | external-constructor-callback-or-unresolved |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `folder.path` | [1964](../../src/projection.rs#L1964), [1992](../../src/projection.rs#L1992), [1994](../../src/projection.rs#L1994) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `Event::decode(             br#"{"classification":"transport","detail":"supervisor_lost","kind":"error","recoverable":false,"seq":5,"ts":"2026-10-28T00:00:00.000Z","turn":1,"v":1}"#,         )         .expect` | [1965](../../src/projection.rs#L1965) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `Event::decode` | [1965](../../src/projection.rs#L1965) | external-constructor-callback-or-unresolved |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `Projector::default` | [1969](../../src/projection.rs#L1969), [1995](../../src/projection.rs#L1995) | external-constructor-callback-or-unresolved |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `projector.project(&event, &journal).expect` | [1970](../../src/projection.rs#L1970) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `projector.project` | [1970](../../src/projection.rs#L1970) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `projected[0].2.clone` | [1971](../../src/projection.rs#L1971) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `schema::IJsonValue::parse(             &serde_json::to_vec(&json!({                 "turn": 1,                 "classification": "transport",                 "recoverable": false,                 "message": "The provider request failed."             }))             .expect("stale data JSON"),         )         .expect` | [1972](../../src/projection.rs#L1972) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `schema::IJsonValue::parse` | [1972](../../src/projection.rs#L1972) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `serde_json::to_vec(&json!({                 "turn": 1,                 "classification": "transport",                 "recoverable": false,                 "message": "The provider request failed."             }))             .expect` | [1973](../../src/projection.rs#L1973) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `serde_json::to_vec` | [1973](../../src/projection.rs#L1973) | external-constructor-callback-or-unresolved |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `"response-error".to_owned` | [1986](../../src/projection.rs#L1986) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `drop` | [1988](../../src/projection.rs#L1988) | external-constructor-callback-or-unresolved |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `serde_json_canonicalizer::to_vec(&stale_record).expect` | [1990](../../src/projection.rs#L1990) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `serde_json_canonicalizer::to_vec` | [1990](../../src/projection.rs#L1990) | external-constructor-callback-or-unresolved |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `line.push` | [1991](../../src/projection.rs#L1991) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `fs::write(folder.path().join("endpoint.jsonl"), line).expect` | [1992](../../src/projection.rs#L1992) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `fs::write` | [1992](../../src/projection.rs#L1992) | external-constructor-callback-or-unresolved |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `folder.path().join` | [1992](../../src/projection.rs#L1992) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `upgraded_projector             .reconcile(&[event], &upgraded)             .expect` | [1996](../../src/projection.rs#L1996) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `upgraded_projector             .reconcile` | [1996](../../src/projection.rs#L1996) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `upgraded.records().expect` | [1999](../../src/projection.rs#L1999) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `upgraded.records` | [1999](../../src/projection.rs#L1999) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `serde_json::to_value(&records[0].event.data).expect` | [2002](../../src/projection.rs#L2002) | receiver-type-required |
| `supervisor_lost_retires_prior_v6_projection_cache_after_upgrade` | `serde_json::to_value` | [2002](../../src/projection.rs#L2002) | external-constructor-callback-or-unresolved |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `Event::decode(&serde_json::to_vec(&value).expect("json")).expect` | [2014](../../src/projection.rs#L2014) | receiver-type-required |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `Event::decode` | [2014](../../src/projection.rs#L2014) | external-constructor-callback-or-unresolved |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `serde_json::to_vec(&value).expect` | [2014](../../src/projection.rs#L2014) | receiver-type-required |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `serde_json::to_vec` | [2014](../../src/projection.rs#L2014) | external-constructor-callback-or-unresolved |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `tempfile::tempdir().expect` | [2079](../../src/projection.rs#L2079), [2085](../../src/projection.rs#L2085) | receiver-type-required |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `tempfile::tempdir` | [2079](../../src/projection.rs#L2079), [2085](../../src/projection.rs#L2085) | external-constructor-callback-or-unresolved |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `EndpointJournal::open(full_dir.path()).expect` | [2080](../../src/projection.rs#L2080) | receiver-type-required |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `EndpointJournal::open` | [2080](../../src/projection.rs#L2080), [2086](../../src/projection.rs#L2086) | external-constructor-callback-or-unresolved |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `full_dir.path` | [2080](../../src/projection.rs#L2080) | receiver-type-required |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `Projector::default` | [2081](../../src/projection.rs#L2081), [2087](../../src/projection.rs#L2087) | external-constructor-callback-or-unresolved |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `full.reconcile(&events, &full_journal)             .expect` | [2082](../../src/projection.rs#L2082) | receiver-type-required |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `full.reconcile` | [2082](../../src/projection.rs#L2082) | receiver-type-required |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `EndpointJournal::open(inc_dir.path()).expect` | [2086](../../src/projection.rs#L2086) | receiver-type-required |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `inc_dir.path` | [2086](../../src/projection.rs#L2086) | receiver-type-required |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `inc.reconcile_incremental(&events[..split], count, &inc_journal)                 .expect` | [2090](../../src/projection.rs#L2090) | receiver-type-required |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `inc.reconcile_incremental` | [2090](../../src/projection.rs#L2090) | receiver-type-required |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `inc.validate_existing_kernel_slots(&inc_journal)             .expect` | [2094](../../src/projection.rs#L2094) | receiver-type-required |
| `incremental_reconcile_matches_full_reconcile_and_uses_constant_attempt_step_checks` | `inc.validate_existing_kernel_slots` | [2094](../../src/projection.rs#L2094) | receiver-type-required |
| `provider_http_401_projects_structured_safe_message_and_legacy_forms` | `tempfile::tempdir().expect` | [2108](../../src/projection.rs#L2108) | receiver-type-required |
| `provider_http_401_projects_structured_safe_message_and_legacy_forms` | `tempfile::tempdir` | [2108](../../src/projection.rs#L2108) | external-constructor-callback-or-unresolved |
| `provider_http_401_projects_structured_safe_message_and_legacy_forms` | `EndpointJournal::open(folder.path()).expect` | [2109](../../src/projection.rs#L2109) | receiver-type-required |
| `provider_http_401_projects_structured_safe_message_and_legacy_forms` | `EndpointJournal::open` | [2109](../../src/projection.rs#L2109) | external-constructor-callback-or-unresolved |
| `provider_http_401_projects_structured_safe_message_and_legacy_forms` | `folder.path` | [2109](../../src/projection.rs#L2109) | receiver-type-required |
| `provider_http_401_projects_structured_safe_message_and_legacy_forms` | `Projector::default` | [2110](../../src/projection.rs#L2110) | external-constructor-callback-or-unresolved |
| `provider_http_401_projects_structured_safe_message_and_legacy_forms` | `Event::decode(             br#"{"classification":"provider_terminal","code":"provider_auth_failed","detail":"http_401","kind":"error","recoverable":false,"seq":5,"ts":"2026-12-25T00:00:00.000Z","turn":1,"v":1}"#,         )         .expect` | [2113](../../src/projection.rs#L2113) | receiver-type-required |
| `provider_http_401_projects_structured_safe_message_and_legacy_forms` | `Event::decode` | [2113](../../src/projection.rs#L2113), [2118](../../src/projection.rs#L2118), [2123](../../src/projection.rs#L2123) | external-constructor-callback-or-unresolved |
| `provider_http_401_projects_structured_safe_message_and_legacy_forms` | `Event::decode(             br#"{"classification":"provider_terminal","detail":"http_401","kind":"error","recoverable":false,"seq":6,"ts":"2026-12-25T00:00:00.000Z","turn":1,"v":1}"#,         )         .expect` | [2118](../../src/projection.rs#L2118) | receiver-type-required |
| `provider_http_401_projects_structured_safe_message_and_legacy_forms` | `Event::decode(             br#"{"classification":"provider_terminal","detail":"http_401: {\"error\":{\"message\":\"TrialAuthorizationRejected\",\"url\":\"https://secret.example/v1\",\"auth\":\"Bearer sk-secret\"}}","kind":"error","recoverable":false,"seq":7,"ts":"2026-12-25T00:00:00.000Z","turn":1,"v":1}"#,         )         .expect` | [2123](../../src/projection.rs#L2123) | receiver-type-required |
| `provider_http_401_projects_structured_safe_message_and_legacy_forms` | `projector.project(&event, &journal).expect` | [2129](../../src/projection.rs#L2129) | receiver-type-required |
| `provider_http_401_projects_structured_safe_message_and_legacy_forms` | `projector.project` | [2129](../../src/projection.rs#L2129) | receiver-type-required |
| `provider_http_401_projects_structured_safe_message_and_legacy_forms` | `serde_json::to_value(&wire.data).expect` | [2133](../../src/projection.rs#L2133) | receiver-type-required |
| `provider_http_401_projects_structured_safe_message_and_legacy_forms` | `serde_json::to_value` | [2133](../../src/projection.rs#L2133) | external-constructor-callback-or-unresolved |
| `provider_http_401_projects_structured_safe_message_and_legacy_forms` | `serde_json::to_string(&data).expect` | [2145](../../src/projection.rs#L2145) | receiver-type-required |
| `provider_http_401_projects_structured_safe_message_and_legacy_forms` | `serde_json::to_string` | [2145](../../src/projection.rs#L2145) | external-constructor-callback-or-unresolved |
| `non_401_and_forged_details_never_generalize_to_provider_http_401` | `tempfile::tempdir().expect` | [2162](../../src/projection.rs#L2162) | receiver-type-required |
| `non_401_and_forged_details_never_generalize_to_provider_http_401` | `tempfile::tempdir` | [2162](../../src/projection.rs#L2162) | external-constructor-callback-or-unresolved |
| `non_401_and_forged_details_never_generalize_to_provider_http_401` | `EndpointJournal::open(folder.path()).expect` | [2163](../../src/projection.rs#L2163) | receiver-type-required |
| `non_401_and_forged_details_never_generalize_to_provider_http_401` | `EndpointJournal::open` | [2163](../../src/projection.rs#L2163) | external-constructor-callback-or-unresolved |
| `non_401_and_forged_details_never_generalize_to_provider_http_401` | `folder.path` | [2163](../../src/projection.rs#L2163) | receiver-type-required |
| `non_401_and_forged_details_never_generalize_to_provider_http_401` | `Projector::default` | [2164](../../src/projection.rs#L2164) | external-constructor-callback-or-unresolved |
| `non_401_and_forged_details_never_generalize_to_provider_http_401` | `Some` | [2170](../../src/projection.rs#L2170), [2176](../../src/projection.rs#L2176), [2182](../../src/projection.rs#L2182), [2188](../../src/projection.rs#L2188), [2194](../../src/projection.rs#L2194), [2200](../../src/projection.rs#L2200), [2206](../../src/projection.rs#L2206), [2212](../../src/projection.rs#L2212), [2218](../../src/projection.rs#L2218), [2224](../../src/projection.rs#L2224), [2229](../../src/projection.rs#L2229), [2230](../../src/projection.rs#L2230), [2236](../../src/projection.rs#L2236), [2242](../../src/projection.rs#L2242), [2248](../../src/projection.rs#L2248), [2254](../../src/projection.rs#L2254), [2260](../../src/projection.rs#L2260), [2266](../../src/projection.rs#L2266), [2272](../../src/projection.rs#L2272), [2278](../../src/projection.rs#L2278) | external-constructor-callback-or-unresolved |
| `non_401_and_forged_details_never_generalize_to_provider_http_401` | `Event::decode(&serde_json::to_vec(&raw).expect("raw")).expect` | [2294](../../src/projection.rs#L2294) | receiver-type-required |
| `non_401_and_forged_details_never_generalize_to_provider_http_401` | `Event::decode` | [2294](../../src/projection.rs#L2294) | external-constructor-callback-or-unresolved |
| `non_401_and_forged_details_never_generalize_to_provider_http_401` | `serde_json::to_vec(&raw).expect` | [2294](../../src/projection.rs#L2294) | receiver-type-required |
| `non_401_and_forged_details_never_generalize_to_provider_http_401` | `serde_json::to_vec` | [2294](../../src/projection.rs#L2294) | external-constructor-callback-or-unresolved |
| `non_401_and_forged_details_never_generalize_to_provider_http_401` | `projector.project(&event, &journal).expect` | [2295](../../src/projection.rs#L2295) | receiver-type-required |
| `non_401_and_forged_details_never_generalize_to_provider_http_401` | `projector.project` | [2295](../../src/projection.rs#L2295) | receiver-type-required |
| `non_401_and_forged_details_never_generalize_to_provider_http_401` | `serde_json::to_value(&projected[0].2.data).expect` | [2296](../../src/projection.rs#L2296) | receiver-type-required |
| `non_401_and_forged_details_never_generalize_to_provider_http_401` | `serde_json::to_value` | [2296](../../src/projection.rs#L2296) | external-constructor-callback-or-unresolved |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `tempfile::tempdir().expect` | [2317](../../src/projection.rs#L2317) | receiver-type-required |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `tempfile::tempdir` | [2317](../../src/projection.rs#L2317) | external-constructor-callback-or-unresolved |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `EndpointJournal::open(folder.path()).expect` | [2318](../../src/projection.rs#L2318), [2350](../../src/projection.rs#L2350) | receiver-type-required |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `EndpointJournal::open` | [2318](../../src/projection.rs#L2318), [2350](../../src/projection.rs#L2350) | external-constructor-callback-or-unresolved |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `folder.path` | [2318](../../src/projection.rs#L2318), [2347](../../src/projection.rs#L2347), [2348](../../src/projection.rs#L2348), [2350](../../src/projection.rs#L2350) | receiver-type-required |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `Event::decode(             br#"{"classification":"provider_terminal","detail":"http_401: TrialAuthorizationRejected","kind":"error","recoverable":false,"seq":5,"ts":"2026-12-25T00:00:00.000Z","turn":1,"v":1}"#,         )         .expect` | [2319](../../src/projection.rs#L2319) | receiver-type-required |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `Event::decode` | [2319](../../src/projection.rs#L2319) | external-constructor-callback-or-unresolved |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `event.raw().canonical_bytes().expect` | [2323](../../src/projection.rs#L2323) | receiver-type-required |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `event.raw().canonical_bytes` | [2323](../../src/projection.rs#L2323) | receiver-type-required |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `event.raw` | [2323](../../src/projection.rs#L2323) | receiver-type-required |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `Projector::default` | [2324](../../src/projection.rs#L2324), [2351](../../src/projection.rs#L2351) | external-constructor-callback-or-unresolved |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `projector.project(&event, &journal).expect` | [2325](../../src/projection.rs#L2325) | receiver-type-required |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `projector.project` | [2325](../../src/projection.rs#L2325) | receiver-type-required |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `projected[0].2.clone` | [2326](../../src/projection.rs#L2326) | receiver-type-required |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `schema::IJsonValue::parse(             &serde_json::to_vec(&json!({                 "turn": 1,                 "classification": "provider_terminal",                 "recoverable": false,                 "message": "The provider ended the response with an error."             }))             .expect("stale data JSON"),         )         .expect` | [2327](../../src/projection.rs#L2327) | receiver-type-required |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `schema::IJsonValue::parse` | [2327](../../src/projection.rs#L2327) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `serde_json::to_vec(&json!({                 "turn": 1,                 "classification": "provider_terminal",                 "recoverable": false,                 "message": "The provider ended the response with an error."             }))             .expect` | [2328](../../src/projection.rs#L2328) | receiver-type-required |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `serde_json::to_vec` | [2328](../../src/projection.rs#L2328) | external-constructor-callback-or-unresolved |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `"response-error".to_owned` | [2341](../../src/projection.rs#L2341) | receiver-type-required |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `drop` | [2343](../../src/projection.rs#L2343) | external-constructor-callback-or-unresolved |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `serde_json_canonicalizer::to_vec(&stale_record).expect` | [2345](../../src/projection.rs#L2345) | receiver-type-required |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `serde_json_canonicalizer::to_vec` | [2345](../../src/projection.rs#L2345) | external-constructor-callback-or-unresolved |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `line.push` | [2346](../../src/projection.rs#L2346) | receiver-type-required |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `fs::write(folder.path().join(crate::journal::JOURNAL_FILE), line).expect` | [2347](../../src/projection.rs#L2347) | receiver-type-required |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `fs::write` | [2347](../../src/projection.rs#L2347), [2348](../../src/projection.rs#L2348) | external-constructor-callback-or-unresolved |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `folder.path().join` | [2347](../../src/projection.rs#L2347), [2348](../../src/projection.rs#L2348) | receiver-type-required |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `fs::write(folder.path().join("main.jsonl"), &original_semantic).expect` | [2348](../../src/projection.rs#L2348) | receiver-type-required |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `upgraded_projector             .reconcile(&[event], &upgraded)             .expect` | [2352](../../src/projection.rs#L2352) | receiver-type-required |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `upgraded_projector             .reconcile` | [2352](../../src/projection.rs#L2352) | receiver-type-required |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `upgraded.records().expect` | [2355](../../src/projection.rs#L2355) | receiver-type-required |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `upgraded.records` | [2355](../../src/projection.rs#L2355) | receiver-type-required |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `serde_json::to_value(&records[0].event.data).expect` | [2359](../../src/projection.rs#L2359) | receiver-type-required |
| `provider_http_401_retires_prior_v7_projection_cache_after_upgrade` | `serde_json::to_value` | [2359](../../src/projection.rs#L2359) | external-constructor-callback-or-unresolved |
