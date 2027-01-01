# tekes-worker::provider_turn

[Package atlas](index.md) · [Source](../../src/provider_turn.rs)

## Declarations

Visibility is the declaration spelling; trait members and reexports require their enclosing interface. `cfg` is not evaluated.

| Symbol | Kind | Visibility | Test / cfg |
|---|---|---|---|
| [tekes-worker::provider_turn::set_provider_test_redirect](../../src/provider_turn.rs#L11) | function_item | `pub(crate)` | test; #[cfg(test)] |
| [tekes-worker::provider_turn::ProviderControlInput](../../src/provider_turn.rs#L15) | trait_item | `private` |  |
| [tekes-worker::provider_turn::ProviderControlInput::drain_provider_deliveries](../../src/provider_turn.rs#L16) | function_signature_item | `private` |  |
| [tekes-worker::provider_turn::ProviderControlInput::next_while_draining_deliveries](../../src/provider_turn.rs#L25) | function_signature_item | `private` |  |
| [tekes-worker::provider_turn::IteratorControlInput](../../src/provider_turn.rs#L36) | struct_item | `private` | test; #[cfg(test)] |
| [tekes-worker::provider_turn::Item](../../src/provider_turn.rs#L40) | type_item | `private` | test; #[cfg(test)] |
| [tekes-worker::provider_turn::IteratorControlInput::next](../../src/provider_turn.rs#L42) | function_item | `private` | test; #[cfg(test)] |
| [tekes-worker::provider_turn::IteratorControlInput::drain_provider_deliveries](../../src/provider_turn.rs#L49) | function_item | `private` | test; #[cfg(test)] |
| [tekes-worker::provider_turn::IteratorControlInput::next_while_draining_deliveries](../../src/provider_turn.rs#L60) | function_item | `private` | test; #[cfg(test)] |
| [tekes-worker::provider_turn::ControlLines::drain_provider_deliveries](../../src/provider_turn.rs#L74) | function_item | `private` |  |
| [tekes-worker::provider_turn::ControlLines::next_while_draining_deliveries](../../src/provider_turn.rs#L85) | function_item | `private` |  |
| [tekes-worker::provider_turn::ProviderOutcome](../../src/provider_turn.rs#L107) | struct_item | `pub(crate)` |  |
| [tekes-worker::provider_turn::ProviderContext](../../src/provider_turn.rs#L118) | struct_item | `pub(crate)` |  |
| [tekes-worker::provider_turn::run_provider_turn](../../src/provider_turn.rs#L126) | function_item | `pub(crate)` | test; #[cfg(test)] |
| [tekes-worker::provider_turn::run_provider_turn_with_controls](../../src/provider_turn.rs#L149) | function_item | `pub(crate)` |  |
| [tekes-worker::provider_turn::run_provider_turn_with_input](../../src/provider_turn.rs#L172) | function_item | `private` |  |
| [tekes-worker::provider_turn::ProviderLoopBudget](../../src/provider_turn.rs#L234) | struct_item | `private` |  |
| [tekes-worker::provider_turn::ProviderRunContext](../../src/provider_turn.rs#L243) | struct_item | `pub(crate)` |  |
| [tekes-worker::provider_turn::run_provider_turn_inner](../../src/provider_turn.rs#L249) | function_item | `private` |  |
| [tekes-worker::provider_turn::forward_provider_frame](../../src/provider_turn.rs#L1300) | function_item | `private` |  |
| [tekes-worker::provider_turn::EagerDispatch](../../src/provider_turn.rs#L1354) | struct_item | `pub(crate)` |  |
| [tekes-worker::provider_turn::EagerDispatch::contains](../../src/provider_turn.rs#L1364) | function_item | `pub(crate)` |  |
| [tekes-worker::provider_turn::local_provider_call_id](../../src/provider_turn.rs#L1372) | function_item | `pub(crate)` |  |
| [tekes-worker::provider_turn::repair_provider_call_arguments](../../src/provider_turn.rs#L1440) | function_item | `pub(crate)` |  |
| [tekes-worker::provider_turn::localize_provider_frame](../../src/provider_turn.rs#L1459) | function_item | `pub(crate)` |  |
| [tekes-worker::provider_turn::EagerReadyCall](../../src/provider_turn.rs#L1480) | struct_item | `pub(crate)` |  |
| [tekes-worker::provider_turn::eager_dispatch_ready_call](../../src/provider_turn.rs#L1496) | function_item | `pub(crate)` |  |
| [tekes-worker::provider_turn::append_provider_tool_call](../../src/provider_turn.rs#L1578) | function_item | `pub(crate)` | test; #[cfg(test)] |
| [tekes-worker::provider_turn::append_provider_tool_call_with_wire_id](../../src/provider_turn.rs#L1589) | function_item | `pub(crate)` |  |
| [tekes-worker::provider_turn::settle_provider_unavailable](../../src/provider_turn.rs#L1623) | function_item | `private` |  |
| [tekes-worker::provider_turn::SelectedProviderFailure](../../src/provider_turn.rs#L1649) | enum_item | `pub(crate)` |  |
| [tekes-worker::provider_turn::SelectedProviderFailure::detail](../../src/provider_turn.rs#L1658) | function_item | `private` |  |
| [tekes-worker::provider_turn::selected_provider](../../src/provider_turn.rs#L1669) | function_item | `pub(crate)` |  |
| [tekes-worker::provider_turn::current_turn_inputs](../../src/provider_turn.rs#L1701) | function_item | `pub(crate)` |  |
| [tekes-worker::provider_turn::repair_dialect_tests::repairs_quoted_null_exclusive_for_deepseek_chat_and_anthropic](../../src/provider_turn.rs#L1732) | function_item | `private` | test; #[cfg(test)] |

## Imports / reexports

| Local name | Source path | Visibility |
|---|---|---|
| `*` | `super::*` | `private` |
| `*` | `super::*` | `private` |
| `json` | `serde_json::json` | `private` |

## Module declarations

| Module | Visibility | Attributes |
|---|---|---|
| `tekes-worker::provider_turn::repair_dialect_tests` | `private` | #[cfg(test)] |

## Function call graphs

Edges below are syntactically resolved calls only, including private functions. Graphs partition callers into groups of 20; they are not execution order. All unresolved sites are listed below and in the JSON inventory.

<details><summary>Functions 1–16: 21 direct edges</summary>

```mermaid
flowchart TD
  n0["engine::context::plan_context_compaction"]
  n1["engine::context::plan_tool_result_trim"]
  n2["engine::dispatcher::side_effectful"]
  n3["provider::dialect::resolve_profile"]
  n4["provider::dialect::epoch_profile"]
  n5["provider::request::prepare_with_native_deferred_tools"]
  n6["session-controls::read_goal"]
  n7["store::asset::AssetStore::new"]
  n8["tools::schema_registry::fixed_schema"]
  n9["tekes-worker::provider_turn::forward_provider_frame"]
  n10["tekes-worker::provider_turn::EagerDispatch::contains"]
  n11["tekes-worker::provider_turn::local_provider_call_id"]
  n12["tekes-worker::provider_turn::repair_provider_call_arguments"]
  n13["tekes-worker::provider_turn::localize_provider_frame"]
  n14["tekes-worker::provider_turn::eager_dispatch_ready_call"]
  n15["tekes-worker::provider_turn::run_provider_turn_with_controls"]
  n16["tekes-worker::provider_turn::append_provider_tool_call_with_wire_id"]
  n17["tekes-worker::provider_turn::settle_provider_unavailable"]
  n18["tekes-worker::provider_turn::SelectedProviderFailure::detail"]
  n19["tekes-worker::provider_turn::selected_provider"]
  n20["tekes-worker::provider_turn::current_turn_inputs"]
  n21["tekes-worker::provider_turn::run_provider_turn_with_input"]
  n22["tekes-worker::provider_turn::run_provider_turn_inner"]
  n23["tekes-worker::provider_turn::ControlLines::drain_provider_deliveries"]
  n24["tekes-worker::provider_turn::ControlLines::next_while_draining_deliveries"]
  n12 --> n8
  n13 --> n11
  n14 --> n16
  n15 --> n21
  n16 --> n2
  n21 --> n22
  n22 --> n0
  n22 --> n1
  n22 --> n3
  n22 --> n4
  n22 --> n5
  n22 --> n6
  n22 --> n7
  n22 --> n9
  n22 --> n12
  n22 --> n13
  n22 --> n14
  n22 --> n17
  n22 --> n19
  n22 --> n20
  n22 --> n22
```

</details>

## Call sites

Includes test functions (marked in declarations). Receiver-type-required sites need type analysis/manual tracing. Calls in closures are attributed to their enclosing function; their occurrence here does not mean the closure executes immediately.

| Caller | Callee expression | Source lines | Target / classification |
|---|---|---|---|
| `set_provider_test_redirect` | `PROVIDER_TEST_REDIRECT.with` | [12](../../src/provider_turn.rs#L12) | receiver-type-required |
| `set_provider_test_redirect` | `slot.borrow_mut` | [12](../../src/provider_turn.rs#L12) | receiver-type-required |
| `next` | `self.0.next` | [43](../../src/provider_turn.rs#L43) | receiver-type-required |
| `drain_provider_deliveries` | `drain_parked_deliveries` | [57](../../src/provider_turn.rs#L57) | external-constructor-callback-or-unresolved |
| `next_while_draining_deliveries` | `drain_parked_deliveries` | [68](../../src/provider_turn.rs#L68) | external-constructor-callback-or-unresolved |
| `next_while_draining_deliveries` | `Ok` | [69](../../src/provider_turn.rs#L69) | external-constructor-callback-or-unresolved |
| `next_while_draining_deliveries` | `self.0.next` | [69](../../src/provider_turn.rs#L69) | receiver-type-required |
| `drain_provider_deliveries` | `drain_ready_deliveries` | [82](../../src/provider_turn.rs#L82) | external-constructor-callback-or-unresolved |
| `next_while_draining_deliveries` | `drain_parked_deliveries` | [94](../../src/provider_turn.rs#L94) | external-constructor-callback-or-unresolved |
| `next_while_draining_deliveries` | `cancellation.take_deferred` | [95](../../src/provider_turn.rs#L95) | receiver-type-required |
| `next_while_draining_deliveries` | `Ok` | [96](../../src/provider_turn.rs#L96), [99](../../src/provider_turn.rs#L99), [101](../../src/provider_turn.rs#L101) | external-constructor-callback-or-unresolved |
| `next_while_draining_deliveries` | `Some` | [96](../../src/provider_turn.rs#L96), [99](../../src/provider_turn.rs#L99) | external-constructor-callback-or-unresolved |
| `next_while_draining_deliveries` | `self.receiver.recv_timeout` | [98](../../src/provider_turn.rs#L98) | receiver-type-required |
| `next_while_draining_deliveries` | `Duration::from_millis` | [98](../../src/provider_turn.rs#L98) | external-constructor-callback-or-unresolved |
| `run_provider_turn` | `IteratorControlInput` | [136](../../src/provider_turn.rs#L136) | external-constructor-callback-or-unresolved |
| `run_provider_turn` | `run_provider_turn_with_input` | [137](../../src/provider_turn.rs#L137) | [tekes-worker::provider_turn::run_provider_turn_with_input](../../src/provider_turn.rs#L172) |
| `run_provider_turn_with_controls` | `lines.cancellation.clone` | [158](../../src/provider_turn.rs#L158) | receiver-type-required |
| `run_provider_turn_with_controls` | `run_provider_turn_with_input` | [159](../../src/provider_turn.rs#L159) | [tekes-worker::provider_turn::run_provider_turn_with_input](../../src/provider_turn.rs#L172) |
| `run_provider_turn_with_input` | `ledger.sync_prefix` | [183](../../src/provider_turn.rs#L183) | receiver-type-required |
| `run_provider_turn_with_input` | `ledger.projection().and_then` | [184](../../src/provider_turn.rs#L184) | receiver-type-required |
| `run_provider_turn_with_input` | `ledger.projection` | [184](../../src/provider_turn.rs#L184), [185](../../src/provider_turn.rs#L185) | receiver-type-required |
| `run_provider_turn_with_input` | `ledger.projection().is_some_and` | [185](../../src/provider_turn.rs#L185) | receiver-type-required |
| `run_provider_turn_with_input` | `hooks.before_turn` | [187](../../src/provider_turn.rs#L187) | receiver-type-required |
| `run_provider_turn_with_input` | `profile.clone` | [190](../../src/provider_turn.rs#L190) | receiver-type-required |
| `run_provider_turn_with_input` | `validation_runtime::activate_validator_profile` | [191](../../src/provider_turn.rs#L191) | external-constructor-callback-or-unresolved |
| `run_provider_turn_with_input` | `profile         .config         .execution         .policy         .max_wall_seconds         .map` | [193](../../src/provider_turn.rs#L193) | receiver-type-required |
| `run_provider_turn_with_input` | `Instant::now` | [198](../../src/provider_turn.rs#L198) | external-constructor-callback-or-unresolved |
| `run_provider_turn_with_input` | `Duration::from_secs` | [198](../../src/provider_turn.rs#L198) | external-constructor-callback-or-unresolved |
| `run_provider_turn_with_input` | `run_provider_turn_inner` | [199](../../src/provider_turn.rs#L199) | [tekes-worker::provider_turn::run_provider_turn_inner](../../src/provider_turn.rs#L249) |
| `run_provider_turn_with_input` | `Ok` | [219](../../src/provider_turn.rs#L219), [225](../../src/provider_turn.rs#L225), [227](../../src/provider_turn.rs#L227) | external-constructor-callback-or-unresolved |
| `run_provider_turn_with_input` | `is_protocol_failure` | [220](../../src/provider_turn.rs#L220) | external-constructor-callback-or-unresolved |
| `run_provider_turn_with_input` | `error.as_ref` | [220](../../src/provider_turn.rs#L220), [226](../../src/provider_turn.rs#L226) | receiver-type-required |
| `run_provider_turn_with_input` | `cancellation.supervisor_lost` | [220](../../src/provider_turn.rs#L220) | receiver-type-required |
| `run_provider_turn_with_input` | `Err` | [221](../../src/provider_turn.rs#L221), [228](../../src/provider_turn.rs#L228) | external-constructor-callback-or-unresolved |
| `run_provider_turn_with_input` | `cancellation.stop_requested` | [225](../../src/provider_turn.rs#L225) | receiver-type-required |
| `run_provider_turn_with_input` | `settle_internal_worker_failure` | [226](../../src/provider_turn.rs#L226) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `ledger         .projection()         .and_then(&#124;projection&#124; projection.latest_turn)         .ok_or` | [263](../../src/provider_turn.rs#L263) | receiver-type-required |
| `run_provider_turn_inner` | `ledger         .projection()         .and_then` | [263](../../src/provider_turn.rs#L263) | receiver-type-required |
| `run_provider_turn_inner` | `ledger         .projection` | [263](../../src/provider_turn.rs#L263), [280](../../src/provider_turn.rs#L280) | receiver-type-required |
| `run_provider_turn_inner` | `budget         .wall_deadline         .is_some_and` | [267](../../src/provider_turn.rs#L267) | receiver-type-required |
| `run_provider_turn_inner` | `Instant::now` | [269](../../src/provider_turn.rs#L269), [835](../../src/provider_turn.rs#L835) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `append_settle` | [271](../../src/provider_turn.rs#L271), [1086](../../src/provider_turn.rs#L1086), [1097](../../src/provider_turn.rs#L1097), [1259](../../src/provider_turn.rs#L1259) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `options.event_timestamp` | [273](../../src/provider_turn.rs#L273), [416](../../src/provider_turn.rs#L416), [968](../../src/provider_turn.rs#L968), [1088](../../src/provider_turn.rs#L1088), [1099](../../src/provider_turn.rs#L1099), [1261](../../src/provider_turn.rs#L1261) | receiver-type-required |
| `run_provider_turn_inner` | `Some` | [276](../../src/provider_turn.rs#L276), [379](../../src/provider_turn.rs#L379), [464](../../src/provider_turn.rs#L464), [593](../../src/provider_turn.rs#L593), [627](../../src/provider_turn.rs#L627), [882](../../src/provider_turn.rs#L882), [942](../../src/provider_turn.rs#L942), [1091](../../src/provider_turn.rs#L1091), [1102](../../src/provider_turn.rs#L1102) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `Ok` | [278](../../src/provider_turn.rs#L278), [284](../../src/provider_turn.rs#L284), [288](../../src/provider_turn.rs#L288), [291](../../src/provider_turn.rs#L291), [297](../../src/provider_turn.rs#L297), [311](../../src/provider_turn.rs#L311), [545](../../src/provider_turn.rs#L545), [575](../../src/provider_turn.rs#L575), [596](../../src/provider_turn.rs#L596), [604](../../src/provider_turn.rs#L604), [613](../../src/provider_turn.rs#L613), [793](../../src/provider_turn.rs#L793), [952](../../src/provider_turn.rs#L952), [1055](../../src/provider_turn.rs#L1055), [1093](../../src/provider_turn.rs#L1093), [1104](../../src/provider_turn.rs#L1104), [1120](../../src/provider_turn.rs#L1120), [1171](../../src/provider_turn.rs#L1171), [1218](../../src/provider_turn.rs#L1218), [1221](../../src/provider_turn.rs#L1221), [1242](../../src/provider_turn.rs#L1242), [1266](../../src/provider_turn.rs#L1266), [1269](../../src/provider_turn.rs#L1269), [1277](../../src/provider_turn.rs#L1277) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `ledger         .projection()         .is_some_and` | [280](../../src/provider_turn.rs#L280) | receiver-type-required |
| `run_provider_turn_inner` | `recover_provider_attempt_for_ordinary` | [286](../../src/provider_turn.rs#L286) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `validation_runtime::advance` | [290](../../src/provider_turn.rs#L290), [1241](../../src/provider_turn.rs#L1241) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `selected_provider` | [293](../../src/provider_turn.rs#L293) | [tekes-worker::provider_turn::selected_provider](../../src/provider_turn.rs#L1669) |
| `run_provider_turn_inner` | `settle_provider_unavailable` | [296](../../src/provider_turn.rs#L296), [310](../../src/provider_turn.rs#L310), [544](../../src/provider_turn.rs#L544), [574](../../src/provider_turn.rs#L574), [595](../../src/provider_turn.rs#L595), [599](../../src/provider_turn.rs#L599), [608](../../src/provider_turn.rs#L608), [1272](../../src/provider_turn.rs#L1272) | [tekes-worker::provider_turn::settle_provider_unavailable](../../src/provider_turn.rs#L1623) |
| `run_provider_turn_inner` | `reason.detail` | [296](../../src/provider_turn.rs#L296) | receiver-type-required |
| `run_provider_turn_inner` | `BuiltinManifest::compiled` | [300](../../src/provider_turn.rs#L300) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `manifest.validate` | [301](../../src/provider_turn.rs#L301) | receiver-type-required |
| `run_provider_turn_inner` | `ledger         .path()         .parent()         .ok_or("worker ledger has no thread folder")?         .to_path_buf` | [302](../../src/provider_turn.rs#L302) | receiver-type-required |
| `run_provider_turn_inner` | `ledger         .path()         .parent()         .ok_or` | [302](../../src/provider_turn.rs#L302) | receiver-type-required |
| `run_provider_turn_inner` | `ledger         .path()         .parent` | [302](../../src/provider_turn.rs#L302) | receiver-type-required |
| `run_provider_turn_inner` | `ledger         .path` | [302](../../src/provider_turn.rs#L302) | receiver-type-required |
| `run_provider_turn_inner` | `provider::resolve_profile` | [307](../../src/provider_turn.rs#L307) | [provider::dialect::resolve_profile](../../../provider/src/dialect.rs#L753) |
| `run_provider_turn_inner` | `resolved_profile.native_deferred_tools` | [318](../../src/provider_turn.rs#L318) | receiver-type-required |
| `run_provider_turn_inner` | `assemble_tool_backends` | [321](../../src/provider_turn.rs#L321) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `execution_access_for_profile` | [326](../../src/provider_turn.rs#L326) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `session_permission_policy` | [328](../../src/provider_turn.rs#L328) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `credential.as_ref` | [331](../../src/provider_turn.rs#L331), [581](../../src/provider_turn.rs#L581), [917](../../src/provider_turn.rs#L917), [1205](../../src/provider_turn.rs#L1205) | receiver-type-required |
| `run_provider_turn_inner` | `DynamicToolDispatcher::new` | [340](../../src/provider_turn.rs#L340) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `dynamic_dispatcher.deferred_search_entries` | [341](../../src/provider_turn.rs#L341) | receiver-type-required |
| `run_provider_turn_inner` | `deferred.is_empty` | [342](../../src/provider_turn.rs#L342) | receiver-type-required |
| `run_provider_turn_inner` | `tool_catalog_context` | [344](../../src/provider_turn.rs#L344) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `ToolDispatcher::new(&manifest, &catalog_context).provider_catalog` | [346](../../src/provider_turn.rs#L346) | receiver-type-required |
| `run_provider_turn_inner` | `ToolDispatcher::new` | [346](../../src/provider_turn.rs#L346) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `ledger.next_seq` | [347](../../src/provider_turn.rs#L347) | receiver-type-required |
| `run_provider_turn_inner` | `ToolPipeline::new` | [348](../../src/provider_turn.rs#L348) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `AssetStore::new` | [350](../../src/provider_turn.rs#L350) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `thread_folder.join` | [350](../../src/provider_turn.rs#L350), [557](../../src/provider_turn.rs#L557) | receiver-type-required |
| `run_provider_turn_inner` | `SecretScanner::default` | [351](../../src/provider_turn.rs#L351) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `catalog.extend` | [353](../../src/provider_turn.rs#L353) | receiver-type-required |
| `run_provider_turn_inner` | `dynamic_dispatcher.provider_catalog_visible` | [353](../../src/provider_turn.rs#L353) | receiver-type-required |
| `run_provider_turn_inner` | `native_mode.is_some` | [358](../../src/provider_turn.rs#L358) | receiver-type-required |
| `run_provider_turn_inner` | `catalog                 .iter()                 .filter_map(&#124;schema&#124; {                     serde_json::to_value(schema)                         .ok()?                         .get("name")?                         .as_str()                         .map(str::to_owned)                 })                 .collect::<BTreeSet<_>>` | [362](../../src/provider_turn.rs#L362) | receiver-type-required |
| `run_provider_turn_inner` | `catalog                 .iter()                 .filter_map` | [362](../../src/provider_turn.rs#L362) | receiver-type-required |
| `run_provider_turn_inner` | `catalog                 .iter` | [362](../../src/provider_turn.rs#L362) | receiver-type-required |
| `run_provider_turn_inner` | `serde_json::to_value(schema)                         .ok()?                         .get("name")?                         .as_str()                         .map` | [365](../../src/provider_turn.rs#L365) | receiver-type-required |
| `run_provider_turn_inner` | `serde_json::to_value(schema)                         .ok()?                         .get("name")?                         .as_str` | [365](../../src/provider_turn.rs#L365) | receiver-type-required |
| `run_provider_turn_inner` | `serde_json::to_value(schema)                         .ok()?                         .get` | [365](../../src/provider_turn.rs#L365) | receiver-type-required |
| `run_provider_turn_inner` | `serde_json::to_value(schema)                         .ok` | [365](../../src/provider_turn.rs#L365) | receiver-type-required |
| `run_provider_turn_inner` | `serde_json::to_value` | [365](../../src/provider_turn.rs#L365), [404](../../src/provider_turn.rs#L404) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `declared.contains` | [373](../../src/provider_turn.rs#L373) | receiver-type-required |
| `run_provider_turn_inner` | `catalog.push` | [374](../../src/provider_turn.rs#L374) | receiver-type-required |
| `run_provider_turn_inner` | `entry.content.clone` | [374](../../src/provider_turn.rs#L374), [393](../../src/provider_turn.rs#L393) | receiver-type-required |
| `run_provider_turn_inner` | `dynamic_catalog_revision` | [377](../../src/provider_turn.rs#L377) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `drop` | [378](../../src/provider_turn.rs#L378), [629](../../src/provider_turn.rs#L629), [659](../../src/provider_turn.rs#L659), [716](../../src/provider_turn.rs#L716), [792](../../src/provider_turn.rs#L792), [1013](../../src/provider_turn.rs#L1013), [1049](../../src/provider_turn.rs#L1049) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `native_search_references` | [380](../../src/provider_turn.rs#L380) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `"tool_search".to_owned` | [389](../../src/provider_turn.rs#L389) | receiver-type-required |
| `run_provider_turn_inner` | `deferred                     .iter()                     .map(&#124;entry&#124; provider::DeferredToolDefinition {                         schema: entry.content.clone(),                         schema_digest: entry.schema_digest.clone(),                     })                     .collect` | [390](../../src/provider_turn.rs#L390) | receiver-type-required |
| `run_provider_turn_inner` | `deferred                     .iter()                     .map` | [390](../../src/provider_turn.rs#L390) | receiver-type-required |
| `run_provider_turn_inner` | `deferred                     .iter` | [390](../../src/provider_turn.rs#L390) | receiver-type-required |
| `run_provider_turn_inner` | `entry.schema_digest.clone` | [394](../../src/provider_turn.rs#L394) | receiver-type-required |
| `run_provider_turn_inner` | `ijson` | [401](../../src/provider_turn.rs#L401) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `Value::Array` | [401](../../src/provider_turn.rs#L401) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `provider_catalog             .into_iter()             .map(&#124;value&#124; serde_json::to_value(value).expect("tool schema is JSON"))             .collect` | [402](../../src/provider_turn.rs#L402) | receiver-type-required |
| `run_provider_turn_inner` | `provider_catalog             .into_iter()             .map` | [402](../../src/provider_turn.rs#L402) | receiver-type-required |
| `run_provider_turn_inner` | `provider_catalog             .into_iter` | [402](../../src/provider_turn.rs#L402) | receiver-type-required |
| `run_provider_turn_inner` | `serde_json::to_value(value).expect` | [404](../../src/provider_turn.rs#L404) | receiver-type-required |
| `run_provider_turn_inner` | `current_turn_inputs` | [408](../../src/provider_turn.rs#L408) | [tekes-worker::provider_turn::current_turn_inputs](../../src/provider_turn.rs#L1701) |
| `run_provider_turn_inner` | `validation_runtime::JUDGE_SYSTEM.to_owned` | [414](../../src/provider_turn.rs#L414) | receiver-type-required |
| `run_provider_turn_inner` | `identity::resolve_preset` | [416](../../src/provider_turn.rs#L416) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `preset.render` | [417](../../src/provider_turn.rs#L417) | receiver-type-required |
| `run_provider_turn_inner` | `resolved_profile.wire_model` | [418](../../src/provider_turn.rs#L418) | receiver-type-required |
| `run_provider_turn_inner` | `profile.config.execution_cwd` | [419](../../src/provider_turn.rs#L419) | receiver-type-required |
| `run_provider_turn_inner` | `effective_system` | [420](../../src/provider_turn.rs#L420) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `profile.bindings.goal_id.as_deref` | [422](../../src/provider_turn.rs#L422) | receiver-type-required |
| `run_provider_turn_inner` | `goal_store_location` | [423](../../src/provider_turn.rs#L423) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `session_controls::read_goal` | [424](../../src/provider_turn.rs#L424) | [session-controls::read_goal](../../../session-controls/src/lib.rs#L366) |
| `run_provider_turn_inner` | `provider::epoch_profile` | [445](../../src/provider_turn.rs#L445) | [provider::dialect::epoch_profile](../../../provider/src/dialect.rs#L852) |
| `run_provider_turn_inner` | `profile.config.session_settings.as_ref` | [448](../../src/provider_turn.rs#L448) | receiver-type-required |
| `run_provider_turn_inner` | `(!reset_epoch)         .then(&#124;&#124; {             latest_compatible_epoch(                 ledger,                 dialect,                 &model.id,                 &profile_digest,                 &tools_digest,                 CONTEXT_RENDERER_VERSION,             )         })         .flatten` | [451](../../src/provider_turn.rs#L451) | receiver-type-required |
| `run_provider_turn_inner` | `(!reset_epoch)         .then` | [451](../../src/provider_turn.rs#L451) | receiver-type-required |
| `run_provider_turn_inner` | `latest_compatible_epoch` | [453](../../src/provider_turn.rs#L453), [618](../../src/provider_turn.rs#L618) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `epoch.is_none` | [463](../../src/provider_turn.rs#L463) | receiver-type-required |
| `run_provider_turn_inner` | `append_provider_epoch` | [464](../../src/provider_turn.rs#L464), [663](../../src/provider_turn.rs#L663), [718](../../src/provider_turn.rs#L718), [1061](../../src/provider_turn.rs#L1061), [1124](../../src/provider_turn.rs#L1124) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `ledger                         .projection()                         .map(&#124;p&#124; p.events.as_slice())                         .unwrap_or_default` | [473](../../src/provider_turn.rs#L473) | receiver-type-required |
| `run_provider_turn_inner` | `ledger                         .projection()                         .map` | [473](../../src/provider_turn.rs#L473) | receiver-type-required |
| `run_provider_turn_inner` | `ledger                         .projection` | [473](../../src/provider_turn.rs#L473) | receiver-type-required |
| `run_provider_turn_inner` | `p.events.as_slice` | [475](../../src/provider_turn.rs#L475) | receiver-type-required |
| `run_provider_turn_inner` | `events.iter().rev().find` | [477](../../src/provider_turn.rs#L477) | receiver-type-required |
| `run_provider_turn_inner` | `events.iter().rev` | [477](../../src/provider_turn.rs#L477) | receiver-type-required |
| `run_provider_turn_inner` | `events.iter` | [477](../../src/provider_turn.rs#L477) | receiver-type-required |
| `run_provider_turn_inner` | `e.kind` | [477](../../src/provider_turn.rs#L477), [481](../../src/provider_turn.rs#L481) | receiver-type-required |
| `run_provider_turn_inner` | `previous.is_some_and` | [478](../../src/provider_turn.rs#L478) | receiver-type-required |
| `run_provider_turn_inner` | `events                             .iter()                             .any` | [479](../../src/provider_turn.rs#L479) | receiver-type-required |
| `run_provider_turn_inner` | `events                             .iter` | [479](../../src/provider_turn.rs#L479) | receiver-type-required |
| `run_provider_turn_inner` | `e.seq` | [481](../../src/provider_turn.rs#L481) | receiver-type-required |
| `run_provider_turn_inner` | `epoch.seq` | [481](../../src/provider_turn.rs#L481) | receiver-type-required |
| `run_provider_turn_inner` | `epoch_open_reason` | [483](../../src/provider_turn.rs#L483) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `epoch.expect` | [496](../../src/provider_turn.rs#L496) | receiver-type-required |
| `run_provider_turn_inner` | `hooks.observe` | [500](../../src/provider_turn.rs#L500) | receiver-type-required |
| `run_provider_turn_inner` | `project_provider_context_mode` | [503](../../src/provider_turn.rs#L503) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `native_tools.is_some` | [503](../../src/provider_turn.rs#L503) | receiver-type-required |
| `run_provider_turn_inner` | `ledger.sync_prefix` | [505](../../src/provider_turn.rs#L505) | receiver-type-required |
| `run_provider_turn_inner` | `hooks.prepare` | [506](../../src/provider_turn.rs#L506) | receiver-type-required |
| `run_provider_turn_inner` | `context.items.push` | [507](../../src/provider_turn.rs#L507) | receiver-type-required |
| `run_provider_turn_inner` | `IJsonValue::parse` | [507](../../src/provider_turn.rs#L507) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `serde_json::to_vec` | [507](../../src/provider_turn.rs#L507) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `context.items.is_empty` | [512](../../src/provider_turn.rs#L512) | receiver-type-required |
| `run_provider_turn_inner` | `context.continuation_id.is_none` | [512](../../src/provider_turn.rs#L512) | receiver-type-required |
| `run_provider_turn_inner` | `Err` | [516](../../src/provider_turn.rs#L516), [779](../../src/provider_turn.rs#L779), [950](../../src/provider_turn.rs#L950), [1014](../../src/provider_turn.rs#L1014), [1214](../../src/provider_turn.rs#L1214), [1224](../../src/provider_turn.rs#L1224) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `format!("turn {turn} rendered no model-visible context").into` | [516](../../src/provider_turn.rs#L516) | receiver-type-required |
| `run_provider_turn_inner` | `attempt.clone` | [520](../../src/provider_turn.rs#L520), [587](../../src/provider_turn.rs#L587), [748](../../src/provider_turn.rs#L748), [1021](../../src/provider_turn.rs#L1021) | receiver-type-required |
| `run_provider_turn_inner` | `resolved_profile.target.clone` | [521](../../src/provider_turn.rs#L521) | receiver-type-required |
| `run_provider_turn_inner` | `provider_config.endpoint.clone` | [522](../../src/provider_turn.rs#L522) | receiver-type-required |
| `run_provider_turn_inner` | `profile_value.clone` | [523](../../src/provider_turn.rs#L523) | receiver-type-required |
| `run_provider_turn_inner` | `context.continuation_id.clone` | [524](../../src/provider_turn.rs#L524) | receiver-type-required |
| `run_provider_turn_inner` | `tool_catalog.clone` | [526](../../src/provider_turn.rs#L526) | receiver-type-required |
| `run_provider_turn_inner` | `native_tools.as_ref` | [529](../../src/provider_turn.rs#L529) | receiver-type-required |
| `run_provider_turn_inner` | `provider::prepare_with_native_deferred_tools` | [530](../../src/provider_turn.rs#L530) | [provider::request::prepare_with_native_deferred_tools](../../../provider/src/request.rs#L144) |
| `run_provider_turn_inner` | `prepare` | [534](../../src/provider_turn.rs#L534) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `provider_context_tests::prepare_live_choice` | [538](../../src/provider_turn.rs#L538) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `options.provider_test_redirect.as_deref` | [548](../../src/provider_turn.rs#L548) | receiver-type-required |
| `run_provider_turn_inner` | `ledger             .path()             .parent()             .ok_or` | [553](../../src/provider_turn.rs#L553) | receiver-type-required |
| `run_provider_turn_inner` | `ledger             .path()             .parent` | [553](../../src/provider_turn.rs#L553) | receiver-type-required |
| `run_provider_turn_inner` | `ledger             .path` | [553](../../src/provider_turn.rs#L553) | receiver-type-required |
| `run_provider_turn_inner` | `store::AssetStore::new(thread_folder.join("assets"))?.publish` | [557](../../src/provider_turn.rs#L557) | receiver-type-required |
| `run_provider_turn_inner` | `store::AssetStore::new` | [557](../../src/provider_turn.rs#L557) | [store::asset::AssetStore::new](../../../store/src/asset.rs#L27) |
| `run_provider_turn_inner` | `std::env::var` | [561](../../src/provider_turn.rs#L561), [838](../../src/provider_turn.rs#L838), [958](../../src/provider_turn.rs#L958) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `fs::write` | [562](../../src/provider_turn.rs#L562), [871](../../src/provider_turn.rs#L871), [960](../../src/provider_turn.rs#L960) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `PathBuf::from(directory).join` | [563](../../src/provider_turn.rs#L563), [841](../../src/provider_turn.rs#L841), [961](../../src/provider_turn.rs#L961) | receiver-type-required |
| `run_provider_turn_inner` | `PathBuf::from` | [563](../../src/provider_turn.rs#L563), [841](../../src/provider_turn.rs#L841), [961](../../src/provider_turn.rs#L961) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `PROVIDER_TEST_REDIRECT.with` | [568](../../src/provider_turn.rs#L568) | receiver-type-required |
| `run_provider_turn_inner` | `slot.borrow().clone` | [568](../../src/provider_turn.rs#L568) | receiver-type-required |
| `run_provider_turn_inner` | `slot.borrow` | [568](../../src/provider_turn.rs#L568) | receiver-type-required |
| `run_provider_turn_inner` | `thread_transport_endpoint.as_deref().or` | [570](../../src/provider_turn.rs#L570) | receiver-type-required |
| `run_provider_turn_inner` | `thread_transport_endpoint.as_deref` | [570](../../src/provider_turn.rs#L570) | receiver-type-required |
| `run_provider_turn_inner` | `endpoint_origin` | [571](../../src/provider_turn.rs#L571) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `Arc::clone` | [578](../../src/provider_turn.rs#L578), [850](../../src/provider_turn.rs#L850) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `client             .lock()             .map_err(&#124;_&#124; "credential client lock poisoned")?             .get` | [582](../../src/provider_turn.rs#L582) | receiver-type-required |
| `run_provider_turn_inner` | `client             .lock()             .map_err` | [582](../../src/provider_turn.rs#L582) | receiver-type-required |
| `run_provider_turn_inner` | `client             .lock` | [582](../../src/provider_turn.rs#L582) | receiver-type-required |
| `run_provider_turn_inner` | `credential_request_id` | [586](../../src/provider_turn.rs#L586) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `key.clone` | [588](../../src/provider_turn.rs#L588) | receiver-type-required |
| `run_provider_turn_inner` | `"provider".to_owned` | [589](../../src/provider_turn.rs#L589), [749](../../src/provider_turn.rs#L749) | receiver-type-required |
| `run_provider_turn_inner` | `provider_config.adapter.clone` | [590](../../src/provider_turn.rs#L590) | receiver-type-required |
| `run_provider_turn_inner` | `drain_parked_deliveries` | [617](../../src/provider_turn.rs#L617), [1228](../../src/provider_turn.rs#L1228), [1279](../../src/provider_turn.rs#L1279) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `latest_compatible_epoch(         ledger,         dialect,         &model.id,         &profile_digest,         &tools_digest,         CONTEXT_RENDERER_VERSION,     )     .as_deref` | [618](../../src/provider_turn.rs#L618) | receiver-type-required |
| `run_provider_turn_inner` | `epoch.as_str` | [627](../../src/provider_turn.rs#L627) | receiver-type-required |
| `run_provider_turn_inner` | `run_provider_turn_inner` | [630](../../src/provider_turn.rs#L630), [676](../../src/provider_turn.rs#L676), [732](../../src/provider_turn.rs#L732), [1073](../../src/provider_turn.rs#L1073), [1137](../../src/provider_turn.rs#L1137), [1229](../../src/provider_turn.rs#L1229), [1246](../../src/provider_turn.rs#L1246), [1280](../../src/provider_turn.rs#L1280) | [tekes-worker::provider_turn::run_provider_turn_inner](../../src/provider_turn.rs#L249) |
| `run_provider_turn_inner` | `preflight_compaction_due` | [650](../../src/provider_turn.rs#L650) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `engine::plan_tool_result_trim` | [652](../../src/provider_turn.rs#L652) | [engine::context::plan_tool_result_trim](../../../engine/src/context.rs#L431) |
| `run_provider_turn_inner` | `ledger                 .projection()                 .ok_or` | [653](../../src/provider_turn.rs#L653), [693](../../src/provider_turn.rs#L693) | receiver-type-required |
| `run_provider_turn_inner` | `ledger                 .projection` | [653](../../src/provider_turn.rs#L653), [693](../../src/provider_turn.rs#L693) | receiver-type-required |
| `run_provider_turn_inner` | `trims.is_empty` | [658](../../src/provider_turn.rs#L658) | receiver-type-required |
| `run_provider_turn_inner` | `append_tool_result_trim` | [661](../../src/provider_turn.rs#L661) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `announce_appended` | [675](../../src/provider_turn.rs#L675), [730](../../src/provider_turn.rs#L730), [1192](../../src/provider_turn.rs#L1192), [1210](../../src/provider_turn.rs#L1210) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `engine::plan_context_compaction(             &ledger                 .projection()                 .ok_or("ledger projection missing")?                 .events,             turn,         )?         .covers         .is_empty` | [692](../../src/provider_turn.rs#L692) | receiver-type-required |
| `run_provider_turn_inner` | `engine::plan_context_compaction` | [692](../../src/provider_turn.rs#L692) | [engine::context::plan_context_compaction](../../../engine/src/context.rs#L106) |
| `run_provider_turn_inner` | `run_compaction_summary` | [702](../../src/provider_turn.rs#L702), [1032](../../src/provider_turn.rs#L1032) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `credential_material                 .as_ref()                 .map_or` | [708](../../src/provider_turn.rs#L708), [1038](../../src/provider_turn.rs#L1038) | receiver-type-required |
| `run_provider_turn_inner` | `credential_material                 .as_ref` | [708](../../src/provider_turn.rs#L708), [1038](../../src/provider_turn.rs#L1038) | receiver-type-required |
| `run_provider_turn_inner` | `material.material.as_str` | [710](../../src/provider_turn.rs#L710), [832](../../src/provider_turn.rs#L832), [1040](../../src/provider_turn.rs#L1040) | receiver-type-required |
| `run_provider_turn_inner` | `auto_compact_for_turn` | [717](../../src/provider_turn.rs#L717), [1059](../../src/provider_turn.rs#L1059) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `stdout.write_all` | [745](../../src/provider_turn.rs#L745), [767](../../src/provider_turn.rs#L767), [1018](../../src/provider_turn.rs#L1018) | receiver-type-required |
| `run_provider_turn_inner` | `encode_line` | [745](../../src/provider_turn.rs#L745), [767](../../src/provider_turn.rs#L767), [1018](../../src/provider_turn.rs#L1018) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `stdout.flush` | [752](../../src/provider_turn.rs#L752), [768](../../src/provider_turn.rs#L768), [1025](../../src/provider_turn.rs#L1025) | receiver-type-required |
| `run_provider_turn_inner` | `lines             .next_while_draining_deliveries(ledger, options, run.selected, cancellation, stdout)?             .ok_or_else(&#124;&#124; {                 ProtocolFailure("supervisor EOF while awaiting provider lease".to_owned())             })?             .map_err` | [754](../../src/provider_turn.rs#L754) | receiver-type-required |
| `run_provider_turn_inner` | `lines             .next_while_draining_deliveries(ledger, options, run.selected, cancellation, stdout)?             .ok_or_else` | [754](../../src/provider_turn.rs#L754) | receiver-type-required |
| `run_provider_turn_inner` | `lines             .next_while_draining_deliveries` | [754](../../src/provider_turn.rs#L754) | receiver-type-required |
| `run_provider_turn_inner` | `ProtocolFailure` | [757](../../src/provider_turn.rs#L757), [760](../../src/provider_turn.rs#L760), [779](../../src/provider_turn.rs#L779), [1014](../../src/provider_turn.rs#L1014), [1214](../../src/provider_turn.rs#L1214), [1224](../../src/provider_turn.rs#L1224) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `"supervisor EOF while awaiting provider lease".to_owned` | [757](../../src/provider_turn.rs#L757) | receiver-type-required |
| `run_provider_turn_inner` | `decode_supervisor` | [764](../../src/provider_turn.rs#L764) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `line.as_bytes` | [764](../../src/provider_turn.rs#L764) | receiver-type-required |
| `run_provider_turn_inner` | `cancellation.cancel` | [771](../../src/provider_turn.rs#L771), [937](../../src/provider_turn.rs#L937) | receiver-type-required |
| `run_provider_turn_inner` | `cancellation.defer` | [772](../../src/provider_turn.rs#L772) | receiver-type-required |
| `run_provider_turn_inner` | `handle_delivery` | [776](../../src/provider_turn.rs#L776) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `Box::new` | [779](../../src/provider_turn.rs#L779), [1014](../../src/provider_turn.rs#L1014), [1214](../../src/provider_turn.rs#L1214), [1224](../../src/provider_turn.rs#L1224) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `"unexpected supervisor message while awaiting provider lease".to_owned` | [780](../../src/provider_turn.rs#L780) | receiver-type-required |
| `run_provider_turn_inner` | `make_event` | [796](../../src/provider_turn.rs#L796), [810](../../src/provider_turn.rs#L810) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `ledger.append_contract` | [808](../../src/provider_turn.rs#L808), [818](../../src/provider_turn.rs#L818) | receiver-type-required |
| `run_provider_turn_inner` | `BarrierContext::default` | [808](../../src/provider_turn.rs#L808), [818](../../src/provider_turn.rs#L818) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `EagerDispatch::default` | [821](../../src/provider_turn.rs#L821) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `cancelled.load` | [822](../../src/provider_turn.rs#L822), [1030](../../src/provider_turn.rs#L1030) | receiver-type-required |
| `run_provider_turn_inner` | `ProviderCompletion::Failure` | [823](../../src/provider_turn.rs#L823) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `credential_material             .as_ref()             .map_or` | [830](../../src/provider_turn.rs#L830) | receiver-type-required |
| `run_provider_turn_inner` | `credential_material             .as_ref` | [830](../../src/provider_turn.rs#L830) | receiver-type-required |
| `run_provider_turn_inner` | `budget             .wall_deadline             .map` | [833](../../src/provider_turn.rs#L833) | receiver-type-required |
| `run_provider_turn_inner` | `deadline.saturating_duration_since` | [835](../../src/provider_turn.rs#L835) | receiver-type-required |
| `run_provider_turn_inner` | `std::sync::mpsc::channel::<ProviderFrame>` | [836](../../src/provider_turn.rs#L836) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `std::env::var("TEKES_KERNEL_LIVE_ARTIFACT")             .ok()             .map` | [838](../../src/provider_turn.rs#L838) | receiver-type-required |
| `run_provider_turn_inner` | `std::env::var("TEKES_KERNEL_LIVE_ARTIFACT")             .ok` | [838](../../src/provider_turn.rs#L838) | receiver-type-required |
| `run_provider_turn_inner` | `std::thread::scope` | [844](../../src/provider_turn.rs#L844) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `scope.spawn` | [846](../../src/provider_turn.rs#L846) | receiver-type-required |
| `run_provider_turn_inner` | `HttpRuntime::new` | [847](../../src/provider_turn.rs#L847) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `Arc::new` | [848](../../src/provider_turn.rs#L848) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `Mutex::new` | [848](../../src/provider_turn.rs#L848) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `Vec::new` | [848](../../src/provider_turn.rs#L848) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `capture_path.is_some` | [849](../../src/provider_turn.rs#L849) | receiver-type-required |
| `run_provider_turn_inner` | `runtime.with_response_capture` | [850](../../src/provider_turn.rs#L850) | receiver-type-required |
| `run_provider_turn_inner` | `runtime.send_dialect_with_frames_and_wall_transport` | [854](../../src/provider_turn.rs#L854) | receiver-type-required |
| `run_provider_turn_inner` | `frame_sender.send(frame).map_err` | [862](../../src/provider_turn.rs#L862) | receiver-type-required |
| `run_provider_turn_inner` | `frame_sender.send` | [862](../../src/provider_turn.rs#L862) | receiver-type-required |
| `run_provider_turn_inner` | `provider::HttpRuntimeError::Request` | [863](../../src/provider_turn.rs#L863), [872](../../src/provider_turn.rs#L872) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `"provider frame receiver closed".to_owned` | [864](../../src/provider_turn.rs#L864) | receiver-type-required |
| `run_provider_turn_inner` | `capture.lock().expect` | [870](../../src/provider_turn.rs#L870) | receiver-type-required |
| `run_provider_turn_inner` | `capture.lock` | [870](../../src/provider_turn.rs#L870) | receiver-type-required |
| `run_provider_turn_inner` | `fs::write(path, &*body).map_err` | [871](../../src/provider_turn.rs#L871) | receiver-type-required |
| `run_provider_turn_inner` | `error.to_string` | [872](../../src/provider_turn.rs#L872) | receiver-type-required |
| `run_provider_turn_inner` | `frame_receiver.recv_timeout` | [881](../../src/provider_turn.rs#L881) | receiver-type-required |
| `run_provider_turn_inner` | `Duration::from_millis` | [881](../../src/provider_turn.rs#L881) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `main_failure.is_some` | [886](../../src/provider_turn.rs#L886) | receiver-type-required |
| `run_provider_turn_inner` | `(&#124;&#124; -> Result<(), Box<dyn std::error::Error>> {                         if let Some(mut frame) = frame {                             if let ProviderFrame::ToolCallReady(call) = &mut frame {                                 repair_provider_call_arguments(dialect, call);                             }                             localize_provider_frame(ledger, &attempt, &mut eager, &mut frame)?;                             let ledger_seq =                                 ledger.projection().map(&#124;projection&#124; projection.last_seq);                             if let Some(call) = forward_provider_frame(                                 ledger_seq, &attempt, &mut block, frame, stdout,                             )? {                                 // Eager dispatch: the call's arguments are complete                                 // and validated, so it executes now, while the                                 // response keeps streaming on its own thread. The                                 // terminal later has to name it unchanged.                                 eager_dispatch_ready_call(                                     ledger,                                     EagerReadyCall {                                         options,                                         profile,                                         selected: *selected,                                         manifest: &manifest,                                         attempt: &attempt,                                         turn,                                         cancellation,                                     },                                     call,                                     &mut eager,                                     credential.as_ref(),                                     lines,                                     stdout,                                 )?;                             }                         }                         lines.drain_provider_deliveries(                             ledger,                             options,                             run.selected,                             cancellation,                             stdout,                         )                     })` | [889](../../src/provider_turn.rs#L889) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `repair_provider_call_arguments` | [892](../../src/provider_turn.rs#L892) | [tekes-worker::provider_turn::repair_provider_call_arguments](../../src/provider_turn.rs#L1440) |
| `run_provider_turn_inner` | `localize_provider_frame` | [894](../../src/provider_turn.rs#L894) | [tekes-worker::provider_turn::localize_provider_frame](../../src/provider_turn.rs#L1459) |
| `run_provider_turn_inner` | `ledger.projection().map` | [896](../../src/provider_turn.rs#L896) | receiver-type-required |
| `run_provider_turn_inner` | `ledger.projection` | [896](../../src/provider_turn.rs#L896) | receiver-type-required |
| `run_provider_turn_inner` | `forward_provider_frame` | [897](../../src/provider_turn.rs#L897) | [tekes-worker::provider_turn::forward_provider_frame](../../src/provider_turn.rs#L1300) |
| `run_provider_turn_inner` | `eager_dispatch_ready_call` | [904](../../src/provider_turn.rs#L904) | [tekes-worker::provider_turn::eager_dispatch_ready_call](../../src/provider_turn.rs#L1496) |
| `run_provider_turn_inner` | `lines.drain_provider_deliveries` | [923](../../src/provider_turn.rs#L923) | receiver-type-required |
| `run_provider_turn_inner` | `cancelled_flag.store` | [932](../../src/provider_turn.rs#L932) | receiver-type-required |
| `run_provider_turn_inner` | `error                             .downcast_ref::<io::Error>()                             .is_some_and` | [933](../../src/provider_turn.rs#L933) | receiver-type-required |
| `run_provider_turn_inner` | `error                             .downcast_ref::<io::Error>` | [933](../../src/provider_turn.rs#L933) | receiver-type-required |
| `run_provider_turn_inner` | `err.kind` | [935](../../src/provider_turn.rs#L935) | receiver-type-required |
| `run_provider_turn_inner` | `cancellation.supervisor_lost` | [936](../../src/provider_turn.rs#L936), [939](../../src/provider_turn.rs#L939), [1012](../../src/provider_turn.rs#L1012), [1119](../../src/provider_turn.rs#L1119), [1164](../../src/provider_turn.rs#L1164), [1191](../../src/provider_turn.rs#L1191), [1209](../../src/provider_turn.rs#L1209), [1213](../../src/provider_turn.rs#L1213), [1223](../../src/provider_turn.rs#L1223) | receiver-type-required |
| `run_provider_turn_inner` | `request                     .join()                     .map_err` | [946](../../src/provider_turn.rs#L946) | receiver-type-required |
| `run_provider_turn_inner` | `request                     .join` | [946](../../src/provider_turn.rs#L946) | receiver-type-required |
| `run_provider_turn_inner` | `record_input_transformations` | [968](../../src/provider_turn.rs#L968) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `append_provider_terminal_error` | [981](../../src/provider_turn.rs#L981) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `append_context_overflow` | [986](../../src/provider_turn.rs#L986) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `terminal.usage.as_ref` | [986](../../src/provider_turn.rs#L986) | receiver-type-required |
| `run_provider_turn_inner` | `append_terminal` | [988](../../src/provider_turn.rs#L988) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `dialect.server_managed` | [995](../../src/provider_turn.rs#L995), [1123](../../src/provider_turn.rs#L1123) | receiver-type-required |
| `run_provider_turn_inner` | `append_provider_failure` | [1001](../../src/provider_turn.rs#L1001) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `"supervisor EOF during provider request".to_owned` | [1015](../../src/provider_turn.rs#L1015) | receiver-type-required |
| `run_provider_turn_inner` | `cancellation.stop_requested` | [1050](../../src/provider_turn.rs#L1050), [1119](../../src/provider_turn.rs#L1119), [1163](../../src/provider_turn.rs#L1163), [1220](../../src/provider_turn.rs#L1220), [1268](../../src/provider_turn.rs#L1268) | receiver-type-required |
| `run_provider_turn_inner` | `outcome.retry_classification.unwrap_or` | [1102](../../src/provider_turn.rs#L1102) | receiver-type-required |
| `run_provider_turn_inner` | `wait_provider_admission` | [1107](../../src/provider_turn.rs#L1107) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `outcome.tool_calls.is_empty` | [1150](../../src/provider_turn.rs#L1150) | receiver-type-required |
| `run_provider_turn_inner` | `pending_tool_calls(ledger)?.iter().any` | [1156](../../src/provider_turn.rs#L1156) | receiver-type-required |
| `run_provider_turn_inner` | `pending_tool_calls(ledger)?.iter` | [1156](../../src/provider_turn.rs#L1156) | receiver-type-required |
| `run_provider_turn_inner` | `pending_tool_calls` | [1156](../../src/provider_turn.rs#L1156) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `eager.contains` | [1157](../../src/provider_turn.rs#L1157) | receiver-type-required |
| `run_provider_turn_inner` | `call.approval_response.is_some` | [1159](../../src/provider_turn.rs#L1159) | receiver-type-required |
| `run_provider_turn_inner` | `ledger                     .projection()                     .ok_or` | [1165](../../src/provider_turn.rs#L1165) | receiver-type-required |
| `run_provider_turn_inner` | `ledger                     .projection` | [1165](../../src/provider_turn.rs#L1165) | receiver-type-required |
| `run_provider_turn_inner` | `ledger             .projection()             .ok_or("ledger projection missing")?             .events             .iter()             .filter(&#124;event&#124; *event.kind() == EventKind::ToolResult)             .filter_map(&#124;event&#124; event.string_field("call").map(str::to_owned))             .collect::<BTreeSet<_>>` | [1177](../../src/provider_turn.rs#L1177) | receiver-type-required |
| `run_provider_turn_inner` | `ledger             .projection()             .ok_or("ledger projection missing")?             .events             .iter()             .filter(&#124;event&#124; *event.kind() == EventKind::ToolResult)             .filter_map` | [1177](../../src/provider_turn.rs#L1177) | receiver-type-required |
| `run_provider_turn_inner` | `ledger             .projection()             .ok_or("ledger projection missing")?             .events             .iter()             .filter` | [1177](../../src/provider_turn.rs#L1177) | receiver-type-required |
| `run_provider_turn_inner` | `ledger             .projection()             .ok_or("ledger projection missing")?             .events             .iter` | [1177](../../src/provider_turn.rs#L1177) | receiver-type-required |
| `run_provider_turn_inner` | `ledger             .projection()             .ok_or` | [1177](../../src/provider_turn.rs#L1177) | receiver-type-required |
| `run_provider_turn_inner` | `ledger             .projection` | [1177](../../src/provider_turn.rs#L1177) | receiver-type-required |
| `run_provider_turn_inner` | `event.kind` | [1182](../../src/provider_turn.rs#L1182) | receiver-type-required |
| `run_provider_turn_inner` | `event.string_field("call").map` | [1183](../../src/provider_turn.rs#L1183) | receiver-type-required |
| `run_provider_turn_inner` | `event.string_field` | [1183](../../src/provider_turn.rs#L1183) | receiver-type-required |
| `run_provider_turn_inner` | `outcome             .tool_calls             .iter()             .filter(&#124;call&#124; !paired.contains(&call.call_id))             .cloned()             .collect::<Vec<_>>` | [1185](../../src/provider_turn.rs#L1185) | receiver-type-required |
| `run_provider_turn_inner` | `outcome             .tool_calls             .iter()             .filter(&#124;call&#124; !paired.contains(&call.call_id))             .cloned` | [1185](../../src/provider_turn.rs#L1185) | receiver-type-required |
| `run_provider_turn_inner` | `outcome             .tool_calls             .iter()             .filter` | [1185](../../src/provider_turn.rs#L1185) | receiver-type-required |
| `run_provider_turn_inner` | `outcome             .tool_calls             .iter` | [1185](../../src/provider_turn.rs#L1185) | receiver-type-required |
| `run_provider_turn_inner` | `paired.contains` | [1188](../../src/provider_turn.rs#L1188) | receiver-type-required |
| `run_provider_turn_inner` | `remaining.is_empty` | [1191](../../src/provider_turn.rs#L1191), [1209](../../src/provider_turn.rs#L1209) | receiver-type-required |
| `run_provider_turn_inner` | `execute_provider_tool_calls` | [1194](../../src/provider_turn.rs#L1194) | external-constructor-callback-or-unresolved |
| `run_provider_turn_inner` | `cancellation.protocol_failed` | [1213](../../src/provider_turn.rs#L1213), [1223](../../src/provider_turn.rs#L1223) | receiver-type-required |
| `run_provider_turn_inner` | `"supervisor lost during tool execution".to_owned` | [1215](../../src/provider_turn.rs#L1215), [1225](../../src/provider_turn.rs#L1225) | receiver-type-required |
| `run_provider_turn_inner` | `budget.nonfinal_responses_left.saturating_sub` | [1253](../../src/provider_turn.rs#L1253) | receiver-type-required |
| `forward_provider_frame` | `Some` | [1316](../../src/provider_turn.rs#L1316), [1318](../../src/provider_turn.rs#L1318), [1320](../../src/provider_turn.rs#L1320), [1321](../../src/provider_turn.rs#L1321), [1326](../../src/provider_turn.rs#L1326) | external-constructor-callback-or-unresolved |
| `forward_provider_frame` | `call.call_id.clone` | [1319](../../src/provider_turn.rs#L1319) | receiver-type-required |
| `forward_provider_frame` | `call.name.clone` | [1319](../../src/provider_turn.rs#L1319) | receiver-type-required |
| `forward_provider_frame` | `String::new` | [1321](../../src/provider_turn.rs#L1321) | external-constructor-callback-or-unresolved |
| `forward_provider_frame` | `serde_json::to_string` | [1326](../../src/provider_turn.rs#L1326) | external-constructor-callback-or-unresolved |
| `forward_provider_frame` | `usage_object` | [1326](../../src/provider_turn.rs#L1326) | external-constructor-callback-or-unresolved |
| `forward_provider_frame` | `Ok` | [1330](../../src/provider_turn.rs#L1330), [1347](../../src/provider_turn.rs#L1347) | external-constructor-callback-or-unresolved |
| `forward_provider_frame` | `stdout.write_all` | [1332](../../src/provider_turn.rs#L1332) | receiver-type-required |
| `forward_provider_frame` | `encode_line` | [1332](../../src/provider_turn.rs#L1332) | external-constructor-callback-or-unresolved |
| `forward_provider_frame` | `attempt.to_owned` | [1337](../../src/provider_turn.rs#L1337) | receiver-type-required |
| `forward_provider_frame` | `stdout.flush` | [1345](../../src/provider_turn.rs#L1345) | receiver-type-required |
| `forward_provider_frame` | `block.saturating_add` | [1346](../../src/provider_turn.rs#L1346) | receiver-type-required |
| `contains` | `self.calls.iter().any` | [1365](../../src/provider_turn.rs#L1365) | receiver-type-required |
| `contains` | `self.calls.iter` | [1365](../../src/provider_turn.rs#L1365) | receiver-type-required |
| `local_provider_call_id` | `ledger         .projection()         .ok_or` | [1377](../../src/provider_turn.rs#L1377) | receiver-type-required |
| `local_provider_call_id` | `ledger         .projection` | [1377](../../src/provider_turn.rs#L1377) | receiver-type-required |
| `local_provider_call_id` | `events         .iter()         .filter(&#124;event&#124; {             *event.kind() == EventKind::ToolCall                 && event                     .string_field("provider_call")                     .or_else(&#124;&#124; event.string_field("call"))                     == Some(wire_id)         })         .collect::<Vec<_>>` | [1381](../../src/provider_turn.rs#L1381) | receiver-type-required |
| `local_provider_call_id` | `events         .iter()         .filter` | [1381](../../src/provider_turn.rs#L1381) | receiver-type-required |
| `local_provider_call_id` | `events         .iter` | [1381](../../src/provider_turn.rs#L1381) | receiver-type-required |
| `local_provider_call_id` | `event.kind` | [1384](../../src/provider_turn.rs#L1384), [1412](../../src/provider_turn.rs#L1412), [1417](../../src/provider_turn.rs#L1417), [1420](../../src/provider_turn.rs#L1420), [1433](../../src/provider_turn.rs#L1433) | receiver-type-required |
| `local_provider_call_id` | `event                     .string_field("provider_call")                     .or_else` | [1385](../../src/provider_turn.rs#L1385) | receiver-type-required |
| `local_provider_call_id` | `event                     .string_field` | [1385](../../src/provider_turn.rs#L1385) | receiver-type-required |
| `local_provider_call_id` | `event.string_field` | [1387](../../src/provider_turn.rs#L1387), [1393](../../src/provider_turn.rs#L1393), [1410](../../src/provider_turn.rs#L1410), [1412](../../src/provider_turn.rs#L1412), [1433](../../src/provider_turn.rs#L1433) | receiver-type-required |
| `local_provider_call_id` | `Some` | [1388](../../src/provider_turn.rs#L1388), [1393](../../src/provider_turn.rs#L1393), [1410](../../src/provider_turn.rs#L1410), [1433](../../src/provider_turn.rs#L1433) | external-constructor-callback-or-unresolved |
| `local_provider_call_id` | `previous         .iter()         .find` | [1391](../../src/provider_turn.rs#L1391) | receiver-type-required |
| `local_provider_call_id` | `previous         .iter` | [1391](../../src/provider_turn.rs#L1391) | receiver-type-required |
| `local_provider_call_id` | `Ok` | [1395](../../src/provider_turn.rs#L1395), [1401](../../src/provider_turn.rs#L1401), [1437](../../src/provider_turn.rs#L1437) | external-constructor-callback-or-unresolved |
| `local_provider_call_id` | `call             .string_field("call")             .ok_or("tool_call lacks call")?             .to_owned` | [1395](../../src/provider_turn.rs#L1395) | receiver-type-required |
| `local_provider_call_id` | `call             .string_field("call")             .ok_or` | [1395](../../src/provider_turn.rs#L1395) | receiver-type-required |
| `local_provider_call_id` | `call             .string_field` | [1395](../../src/provider_turn.rs#L1395) | receiver-type-required |
| `local_provider_call_id` | `previous.is_empty` | [1400](../../src/provider_turn.rs#L1400) | receiver-type-required |
| `local_provider_call_id` | `wire_id.to_owned` | [1401](../../src/provider_turn.rs#L1401) | receiver-type-required |
| `local_provider_call_id` | `call.string_field("call").ok_or` | [1404](../../src/provider_turn.rs#L1404) | receiver-type-required |
| `local_provider_call_id` | `call.string_field` | [1404](../../src/provider_turn.rs#L1404), [1405](../../src/provider_turn.rs#L1405) | receiver-type-required |
| `local_provider_call_id` | `events             .iter()             .filter(&#124;event&#124; {                 event.seq() == call.seq()                     &#124;&#124; event.string_field("call") == Some(id)                         && matches!(event.kind(), EventKind::ToolResult &#124; EventKind::ChildResult)                     &#124;&#124; *event.kind() == EventKind::Output && event.string_field("attempt") == owner             })             .collect::<Vec<_>>` | [1406](../../src/provider_turn.rs#L1406) | receiver-type-required |
| `local_provider_call_id` | `events             .iter()             .filter` | [1406](../../src/provider_turn.rs#L1406) | receiver-type-required |
| `local_provider_call_id` | `events             .iter` | [1406](../../src/provider_turn.rs#L1406) | receiver-type-required |
| `local_provider_call_id` | `event.seq` | [1409](../../src/provider_turn.rs#L1409) | receiver-type-required |
| `local_provider_call_id` | `call.seq` | [1409](../../src/provider_turn.rs#L1409) | receiver-type-required |
| `local_provider_call_id` | `related             .iter()             .any` | [1415](../../src/provider_turn.rs#L1415) | receiver-type-required |
| `local_provider_call_id` | `related             .iter` | [1415](../../src/provider_turn.rs#L1415) | receiver-type-required |
| `local_provider_call_id` | `related                 .iter()                 .any` | [1418](../../src/provider_turn.rs#L1418) | receiver-type-required |
| `local_provider_call_id` | `related                 .iter` | [1418](../../src/provider_turn.rs#L1418) | receiver-type-required |
| `local_provider_call_id` | `Err` | [1422](../../src/provider_turn.rs#L1422), [1435](../../src/provider_turn.rs#L1435) | external-constructor-callback-or-unresolved |
| `local_provider_call_id` | `format!(                 "provider tool call id {wire_id} reuses an unresolved durable call"             )             .into` | [1422](../../src/provider_turn.rs#L1422) | receiver-type-required |
| `local_provider_call_id` | `Sha256::digest` | [1428](../../src/provider_turn.rs#L1428) | external-constructor-callback-or-unresolved |
| `local_provider_call_id` | `serde_json_canonicalizer::to_vec` | [1428](../../src/provider_turn.rs#L1428) | external-constructor-callback-or-unresolved |
| `local_provider_call_id` | `events.iter().any` | [1432](../../src/provider_turn.rs#L1432) | receiver-type-required |
| `local_provider_call_id` | `events.iter` | [1432](../../src/provider_turn.rs#L1432) | receiver-type-required |
| `local_provider_call_id` | `"scoped provider call identity collision".into` | [1435](../../src/provider_turn.rs#L1435) | receiver-type-required |
| `repair_provider_call_arguments` | `tools::fixed_schema(&call.name)         .and_then` | [1450](../../src/provider_turn.rs#L1450) | receiver-type-required |
| `repair_provider_call_arguments` | `tools::fixed_schema` | [1450](../../src/provider_turn.rs#L1450) | [tools::schema_registry::fixed_schema](../../../tools/src/schema_registry.rs#L1222) |
| `repair_provider_call_arguments` | `schema.repair_quoted_null_exclusive` | [1451](../../src/provider_turn.rs#L1451) | receiver-type-required |
| `localize_provider_frame` | `Ok` | [1468](../../src/provider_turn.rs#L1468), [1477](../../src/provider_turn.rs#L1477) | external-constructor-callback-or-unresolved |
| `localize_provider_frame` | `id.clone` | [1470](../../src/provider_turn.rs#L1470), [1475](../../src/provider_turn.rs#L1475) | receiver-type-required |
| `localize_provider_frame` | `eager.wire_ids.iter().find` | [1471](../../src/provider_turn.rs#L1471) | receiver-type-required |
| `localize_provider_frame` | `eager.wire_ids.iter` | [1471](../../src/provider_turn.rs#L1471) | receiver-type-required |
| `localize_provider_frame` | `local_id.clone` | [1472](../../src/provider_turn.rs#L1472) | receiver-type-required |
| `localize_provider_frame` | `local_provider_call_id` | [1474](../../src/provider_turn.rs#L1474) | [tekes-worker::provider_turn::local_provider_call_id](../../src/provider_turn.rs#L1372) |
| `localize_provider_frame` | `eager.wire_ids.insert` | [1475](../../src/provider_turn.rs#L1475) | receiver-type-required |
| `eager_dispatch_ready_call` | `Ok` | [1510](../../src/provider_turn.rs#L1510), [1574](../../src/provider_turn.rs#L1574) | external-constructor-callback-or-unresolved |
| `eager_dispatch_ready_call` | `call.call_id.is_empty` | [1521](../../src/provider_turn.rs#L1521) | receiver-type-required |
| `eager_dispatch_ready_call` | `eager.contains` | [1521](../../src/provider_turn.rs#L1521) | receiver-type-required |
| `eager_dispatch_ready_call` | `Err` | [1522](../../src/provider_turn.rs#L1522), [1538](../../src/provider_turn.rs#L1538) | external-constructor-callback-or-unresolved |
| `eager_dispatch_ready_call` | `format!(             "provider tool call id {} is empty or duplicated",             call.call_id         )         .into` | [1522](../../src/provider_turn.rs#L1522) | receiver-type-required |
| `eager_dispatch_ready_call` | `ledger         .projection()         .ok_or("ledger projection missing")?         .events         .iter()         .any` | [1528](../../src/provider_turn.rs#L1528) | receiver-type-required |
| `eager_dispatch_ready_call` | `ledger         .projection()         .ok_or("ledger projection missing")?         .events         .iter` | [1528](../../src/provider_turn.rs#L1528) | receiver-type-required |
| `eager_dispatch_ready_call` | `ledger         .projection()         .ok_or` | [1528](../../src/provider_turn.rs#L1528) | receiver-type-required |
| `eager_dispatch_ready_call` | `ledger         .projection` | [1528](../../src/provider_turn.rs#L1528) | receiver-type-required |
| `eager_dispatch_ready_call` | `event.kind` | [1534](../../src/provider_turn.rs#L1534) | receiver-type-required |
| `eager_dispatch_ready_call` | `event.string_field` | [1535](../../src/provider_turn.rs#L1535) | receiver-type-required |
| `eager_dispatch_ready_call` | `Some` | [1535](../../src/provider_turn.rs#L1535) | external-constructor-callback-or-unresolved |
| `eager_dispatch_ready_call` | `call.call_id.as_str` | [1535](../../src/provider_turn.rs#L1535) | receiver-type-required |
| `eager_dispatch_ready_call` | `format!(             "provider tool call id {} reuses a durable call",             call.call_id         )         .into` | [1538](../../src/provider_turn.rs#L1538) | receiver-type-required |
| `eager_dispatch_ready_call` | `append_provider_tool_call_with_wire_id` | [1544](../../src/provider_turn.rs#L1544) | [tekes-worker::provider_turn::append_provider_tool_call_with_wire_id](../../src/provider_turn.rs#L1589) |
| `eager_dispatch_ready_call` | `eager.wire_ids.get(&call.call_id).map` | [1551](../../src/provider_turn.rs#L1551) | receiver-type-required |
| `eager_dispatch_ready_call` | `eager.wire_ids.get` | [1551](../../src/provider_turn.rs#L1551) | receiver-type-required |
| `eager_dispatch_ready_call` | `announce_appended` | [1553](../../src/provider_turn.rs#L1553), [1573](../../src/provider_turn.rs#L1573) | external-constructor-callback-or-unresolved |
| `eager_dispatch_ready_call` | `execute_provider_tool_calls` | [1554](../../src/provider_turn.rs#L1554) | external-constructor-callback-or-unresolved |
| `eager_dispatch_ready_call` | `std::slice::from_ref` | [1562](../../src/provider_turn.rs#L1562) | external-constructor-callback-or-unresolved |
| `eager_dispatch_ready_call` | `eager.calls.push` | [1569](../../src/provider_turn.rs#L1569) | receiver-type-required |
| `append_provider_tool_call` | `append_provider_tool_call_with_wire_id` | [1586](../../src/provider_turn.rs#L1586) | [tekes-worker::provider_turn::append_provider_tool_call_with_wire_id](../../src/provider_turn.rs#L1589) |
| `append_provider_tool_call_with_wire_id` | `manifest         .tools         .iter()         .find(&#124;tool&#124; tool.name == call.name)         .map(&#124;tool&#124; engine::side_effectful(tool.effect))         .unwrap_or` | [1598](../../src/provider_turn.rs#L1598) | receiver-type-required |
| `append_provider_tool_call_with_wire_id` | `manifest         .tools         .iter()         .find(&#124;tool&#124; tool.name == call.name)         .map` | [1598](../../src/provider_turn.rs#L1598) | receiver-type-required |
| `append_provider_tool_call_with_wire_id` | `manifest         .tools         .iter()         .find` | [1598](../../src/provider_turn.rs#L1598) | receiver-type-required |
| `append_provider_tool_call_with_wire_id` | `manifest         .tools         .iter` | [1598](../../src/provider_turn.rs#L1598) | receiver-type-required |
| `append_provider_tool_call_with_wire_id` | `engine::side_effectful` | [1602](../../src/provider_turn.rs#L1602) | [engine::dispatcher::side_effectful](../../../engine/src/dispatcher.rs#L276) |
| `append_provider_tool_call_with_wire_id` | `spill_json` | [1604](../../src/provider_turn.rs#L1604) | external-constructor-callback-or-unresolved |
| `append_provider_tool_call_with_wire_id` | `wire_id.filter` | [1610](../../src/provider_turn.rs#L1610) | receiver-type-required |
| `append_provider_tool_call_with_wire_id` | `make_event` | [1613](../../src/provider_turn.rs#L1613) | external-constructor-callback-or-unresolved |
| `append_provider_tool_call_with_wire_id` | `ledger.append_contract` | [1614](../../src/provider_turn.rs#L1614) | receiver-type-required |
| `append_provider_tool_call_with_wire_id` | `Ok` | [1620](../../src/provider_turn.rs#L1620) | external-constructor-callback-or-unresolved |
| `settle_provider_unavailable` | `ledger         .projection()         .and_then(&#124;projection&#124; projection.latest_turn)         .ok_or` | [1628](../../src/provider_turn.rs#L1628) | receiver-type-required |
| `settle_provider_unavailable` | `ledger         .projection()         .and_then` | [1628](../../src/provider_turn.rs#L1628) | receiver-type-required |
| `settle_provider_unavailable` | `ledger         .projection` | [1628](../../src/provider_turn.rs#L1628) | receiver-type-required |
| `settle_provider_unavailable` | `make_event` | [1632](../../src/provider_turn.rs#L1632) | external-constructor-callback-or-unresolved |
| `settle_provider_unavailable` | `ledger.append_contract` | [1637](../../src/provider_turn.rs#L1637) | receiver-type-required |
| `settle_provider_unavailable` | `BarrierContext::default` | [1637](../../src/provider_turn.rs#L1637) | external-constructor-callback-or-unresolved |
| `settle_provider_unavailable` | `append_settle` | [1638](../../src/provider_turn.rs#L1638) | external-constructor-callback-or-unresolved |
| `settle_provider_unavailable` | `options.event_timestamp` | [1640](../../src/provider_turn.rs#L1640) | receiver-type-required |
| `settle_provider_unavailable` | `Some` | [1643](../../src/provider_turn.rs#L1643) | external-constructor-callback-or-unresolved |
| `settle_provider_unavailable` | `Ok` | [1645](../../src/provider_turn.rs#L1645) | external-constructor-callback-or-unresolved |
| `detail` | `"provider_not_selected".to_owned` | [1660](../../src/provider_turn.rs#L1660) | receiver-type-required |
| `detail` | `"model_not_selected".to_owned` | [1662](../../src/provider_turn.rs#L1662) | receiver-type-required |
| `selected_provider` | `config         .session_settings         .as_ref()         .map(&#124;settings&#124; settings.provider.as_str())         .or(config.settings.default_provider.as_deref())         .ok_or` | [1672](../../src/provider_turn.rs#L1672) | receiver-type-required |
| `selected_provider` | `config         .session_settings         .as_ref()         .map(&#124;settings&#124; settings.provider.as_str())         .or` | [1672](../../src/provider_turn.rs#L1672) | receiver-type-required |
| `selected_provider` | `config         .session_settings         .as_ref()         .map` | [1672](../../src/provider_turn.rs#L1672), [1678](../../src/provider_turn.rs#L1678) | receiver-type-required |
| `selected_provider` | `config         .session_settings         .as_ref` | [1672](../../src/provider_turn.rs#L1672), [1678](../../src/provider_turn.rs#L1678) | receiver-type-required |
| `selected_provider` | `settings.provider.as_str` | [1675](../../src/provider_turn.rs#L1675) | receiver-type-required |
| `selected_provider` | `config.settings.default_provider.as_deref` | [1676](../../src/provider_turn.rs#L1676) | receiver-type-required |
| `selected_provider` | `config         .session_settings         .as_ref()         .map(&#124;settings&#124; settings.model.as_str())         .or(config.settings.default_model.as_deref())         .ok_or` | [1678](../../src/provider_turn.rs#L1678) | receiver-type-required |
| `selected_provider` | `config         .session_settings         .as_ref()         .map(&#124;settings&#124; settings.model.as_str())         .or` | [1678](../../src/provider_turn.rs#L1678) | receiver-type-required |
| `selected_provider` | `settings.model.as_str` | [1681](../../src/provider_turn.rs#L1681) | receiver-type-required |
| `selected_provider` | `config.settings.default_model.as_deref` | [1682](../../src/provider_turn.rs#L1682) | receiver-type-required |
| `selected_provider` | `config         .providers         .providers         .iter()         .find(&#124;provider&#124; provider.id == provider_id)         .ok_or_else` | [1684](../../src/provider_turn.rs#L1684) | receiver-type-required |
| `selected_provider` | `config         .providers         .providers         .iter()         .find` | [1684](../../src/provider_turn.rs#L1684) | receiver-type-required |
| `selected_provider` | `config         .providers         .providers         .iter` | [1684](../../src/provider_turn.rs#L1684) | receiver-type-required |
| `selected_provider` | `SelectedProviderFailure::ProviderNotConfigured` | [1689](../../src/provider_turn.rs#L1689) | external-constructor-callback-or-unresolved |
| `selected_provider` | `provider_id.to_owned` | [1689](../../src/provider_turn.rs#L1689) | receiver-type-required |
| `selected_provider` | `provider         .models         .iter()         .find(&#124;model&#124; model.id == model_id)         .ok_or_else` | [1690](../../src/provider_turn.rs#L1690) | receiver-type-required |
| `selected_provider` | `provider         .models         .iter()         .find` | [1690](../../src/provider_turn.rs#L1690) | receiver-type-required |
| `selected_provider` | `provider         .models         .iter` | [1690](../../src/provider_turn.rs#L1690) | receiver-type-required |
| `selected_provider` | `SelectedProviderFailure::ModelNotConfigured` | [1694](../../src/provider_turn.rs#L1694) | external-constructor-callback-or-unresolved |
| `selected_provider` | `model_id.to_owned` | [1694](../../src/provider_turn.rs#L1694), [1696](../../src/provider_turn.rs#L1696) | receiver-type-required |
| `selected_provider` | `Err` | [1696](../../src/provider_turn.rs#L1696) | external-constructor-callback-or-unresolved |
| `selected_provider` | `SelectedProviderFailure::ModelDisabled` | [1696](../../src/provider_turn.rs#L1696) | external-constructor-callback-or-unresolved |
| `selected_provider` | `Ok` | [1698](../../src/provider_turn.rs#L1698) | external-constructor-callback-or-unresolved |
| `current_turn_inputs` | `ledger.projection().ok_or` | [1705](../../src/provider_turn.rs#L1705) | receiver-type-required |
| `current_turn_inputs` | `ledger.projection` | [1705](../../src/provider_turn.rs#L1705) | receiver-type-required |
| `current_turn_inputs` | `projection         .events         .iter()         .rev()         .find(&#124;event&#124; *event.kind() == EventKind::TurnOpen && event.turn() == Some(turn))         .ok_or` | [1706](../../src/provider_turn.rs#L1706) | receiver-type-required |
| `current_turn_inputs` | `projection         .events         .iter()         .rev()         .find` | [1706](../../src/provider_turn.rs#L1706) | receiver-type-required |
| `current_turn_inputs` | `projection         .events         .iter()         .rev` | [1706](../../src/provider_turn.rs#L1706) | receiver-type-required |
| `current_turn_inputs` | `projection         .events         .iter` | [1706](../../src/provider_turn.rs#L1706) | receiver-type-required |
| `current_turn_inputs` | `event.kind` | [1710](../../src/provider_turn.rs#L1710) | receiver-type-required |
| `current_turn_inputs` | `event.turn` | [1710](../../src/provider_turn.rs#L1710) | receiver-type-required |
| `current_turn_inputs` | `Some` | [1710](../../src/provider_turn.rs#L1710) | external-constructor-callback-or-unresolved |
| `current_turn_inputs` | `serde_json::to_value` | [1712](../../src/provider_turn.rs#L1712) | external-constructor-callback-or-unresolved |
| `current_turn_inputs` | `open.raw` | [1712](../../src/provider_turn.rs#L1712) | receiver-type-required |
| `current_turn_inputs` | `Ok` | [1713](../../src/provider_turn.rs#L1713) | external-constructor-callback-or-unresolved |
| `current_turn_inputs` | `raw         .as_object()         .expect("event object")         .get("trigger")         .and_then(Value::as_object)         .and_then(&#124;trigger&#124; trigger.get("inputs"))         .and_then(Value::as_array)         .into_iter()         .flatten()         .filter_map(Value::as_u64)         .collect` | [1713](../../src/provider_turn.rs#L1713) | receiver-type-required |
| `current_turn_inputs` | `raw         .as_object()         .expect("event object")         .get("trigger")         .and_then(Value::as_object)         .and_then(&#124;trigger&#124; trigger.get("inputs"))         .and_then(Value::as_array)         .into_iter()         .flatten()         .filter_map` | [1713](../../src/provider_turn.rs#L1713) | receiver-type-required |
| `current_turn_inputs` | `raw         .as_object()         .expect("event object")         .get("trigger")         .and_then(Value::as_object)         .and_then(&#124;trigger&#124; trigger.get("inputs"))         .and_then(Value::as_array)         .into_iter()         .flatten` | [1713](../../src/provider_turn.rs#L1713) | receiver-type-required |
| `current_turn_inputs` | `raw         .as_object()         .expect("event object")         .get("trigger")         .and_then(Value::as_object)         .and_then(&#124;trigger&#124; trigger.get("inputs"))         .and_then(Value::as_array)         .into_iter` | [1713](../../src/provider_turn.rs#L1713) | receiver-type-required |
| `current_turn_inputs` | `raw         .as_object()         .expect("event object")         .get("trigger")         .and_then(Value::as_object)         .and_then(&#124;trigger&#124; trigger.get("inputs"))         .and_then` | [1713](../../src/provider_turn.rs#L1713) | receiver-type-required |
| `current_turn_inputs` | `raw         .as_object()         .expect("event object")         .get("trigger")         .and_then(Value::as_object)         .and_then` | [1713](../../src/provider_turn.rs#L1713) | receiver-type-required |
| `current_turn_inputs` | `raw         .as_object()         .expect("event object")         .get("trigger")         .and_then` | [1713](../../src/provider_turn.rs#L1713) | receiver-type-required |
| `current_turn_inputs` | `raw         .as_object()         .expect("event object")         .get` | [1713](../../src/provider_turn.rs#L1713) | receiver-type-required |
| `current_turn_inputs` | `raw         .as_object()         .expect` | [1713](../../src/provider_turn.rs#L1713) | receiver-type-required |
| `current_turn_inputs` | `raw         .as_object` | [1713](../../src/provider_turn.rs#L1713) | receiver-type-required |
| `current_turn_inputs` | `trigger.get` | [1718](../../src/provider_turn.rs#L1718) | receiver-type-required |
| `repairs_quoted_null_exclusive_for_deepseek_chat_and_anthropic` | `"call_0".to_owned` | [1745](../../src/provider_turn.rs#L1745) | receiver-type-required |
| `repairs_quoted_null_exclusive_for_deepseek_chat_and_anthropic` | `"shell".to_owned` | [1746](../../src/provider_turn.rs#L1746), [1755](../../src/provider_turn.rs#L1755) | receiver-type-required |
| `repairs_quoted_null_exclusive_for_deepseek_chat_and_anthropic` | `raw_args.clone` | [1747](../../src/provider_turn.rs#L1747), [1756](../../src/provider_turn.rs#L1756) | receiver-type-required |
| `repairs_quoted_null_exclusive_for_deepseek_chat_and_anthropic` | `repair_provider_call_arguments` | [1749](../../src/provider_turn.rs#L1749), [1758](../../src/provider_turn.rs#L1758) | external-constructor-callback-or-unresolved |
| `repairs_quoted_null_exclusive_for_deepseek_chat_and_anthropic` | `"call_1".to_owned` | [1754](../../src/provider_turn.rs#L1754) | receiver-type-required |
| `repairs_quoted_null_exclusive_for_deepseek_chat_and_anthropic` | `tools::fixed_schema("shell")                 .unwrap()                 .validate(&call.arguments)                 .unwrap` | [1765](../../src/provider_turn.rs#L1765) | receiver-type-required |
| `repairs_quoted_null_exclusive_for_deepseek_chat_and_anthropic` | `tools::fixed_schema("shell")                 .unwrap()                 .validate` | [1765](../../src/provider_turn.rs#L1765) | receiver-type-required |
| `repairs_quoted_null_exclusive_for_deepseek_chat_and_anthropic` | `tools::fixed_schema("shell")                 .unwrap` | [1765](../../src/provider_turn.rs#L1765) | receiver-type-required |
| `repairs_quoted_null_exclusive_for_deepseek_chat_and_anthropic` | `tools::fixed_schema` | [1765](../../src/provider_turn.rs#L1765) | [tools::schema_registry::fixed_schema](../../../tools/src/schema_registry.rs#L1222) |
