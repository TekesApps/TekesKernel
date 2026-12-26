# tekes-worker::turn_terminal

[Package atlas](index.md) · [Source](../../src/turn_terminal.rs)

## Declarations

Visibility is the declaration spelling; trait members and reexports require their enclosing interface. `cfg` is not evaluated.

| Symbol | Kind | Visibility | Test / cfg |
|---|---|---|---|
| [tekes-worker::turn_terminal::PROVIDER_RETRIES](../../src/turn_terminal.rs#L4) | const_item | `pub(crate)` |  |
| [tekes-worker::turn_terminal::PROVIDER_ADMISSION_FLOOR](../../src/turn_terminal.rs#L5) | const_item | `private` |  |
| [tekes-worker::turn_terminal::PROVIDER_ADMISSION_CEILING](../../src/turn_terminal.rs#L6) | const_item | `private` |  |
| [tekes-worker::turn_terminal::PROVIDER_ADMISSION_SUBKIND](../../src/turn_terminal.rs#L7) | const_item | `pub(crate)` |  |
| [tekes-worker::turn_terminal::validate_terminal_tool_calls](../../src/turn_terminal.rs#L13) | function_item | `pub(crate)` |  |
| [tekes-worker::turn_terminal::TerminalAppend](../../src/turn_terminal.rs#L86) | struct_item | `pub(crate)` |  |
| [tekes-worker::turn_terminal::append_terminal](../../src/turn_terminal.rs#L96) | function_item | `pub(crate)` |  |
| [tekes-worker::turn_terminal::append_provider_terminal_error](../../src/turn_terminal.rs#L192) | function_item | `pub(crate)` |  |
| [tekes-worker::turn_terminal::provider_error_detail](../../src/turn_terminal.rs#L256) | function_item | `private` |  |
| [tekes-worker::turn_terminal::append_context_overflow](../../src/turn_terminal.rs#L271) | function_item | `pub(crate)` |  |
| [tekes-worker::turn_terminal::append_provider_failure](../../src/turn_terminal.rs#L297) | function_item | `pub(crate)` |  |
| [tekes-worker::turn_terminal::partial_carrier_for_eager_calls](../../src/turn_terminal.rs#L426) | function_item | `private` |  |
| [tekes-worker::turn_terminal::ProviderAdmissionRetry](../../src/turn_terminal.rs#L463) | struct_item | `pub(crate)` |  |
| [tekes-worker::turn_terminal::wait_provider_admission](../../src/turn_terminal.rs#L477) | function_item | `pub(crate)` |  |
| [tekes-worker::turn_terminal::settle_internal_worker_failure](../../src/turn_terminal.rs#L517) | function_item | `pub(crate)` |  |
| [tekes-worker::turn_terminal::bounded_ledger_detail](../../src/turn_terminal.rs#L549) | function_item | `pub(crate)` |  |
| [tekes-worker::turn_terminal::usage_object](../../src/turn_terminal.rs#L571) | function_item | `pub(crate)` |  |
| [tekes-worker::turn_terminal::record_input_transformations](../../src/turn_terminal.rs#L593) | function_item | `pub(crate)` |  |
| [tekes-worker::turn_terminal::sealed_fragments](../../src/turn_terminal.rs#L613) | function_item | `pub(crate)` |  |
| [tekes-worker::turn_terminal::spill_json](../../src/turn_terminal.rs#L627) | function_item | `pub(crate)` |  |
| [tekes-worker::turn_terminal::append_settle](../../src/turn_terminal.rs#L640) | function_item | `pub(crate)` |  |

## Imports / reexports

| Local name | Source path | Visibility |
|---|---|---|
| `*` | `super::*` | `private` |

## Module declarations

| Module | Visibility | Attributes |
|---|---|---|

## Function call graphs

Edges below are syntactically resolved calls only, including private functions. Graphs partition callers into groups of 20; they are not execution order. All unresolved sites are listed below and in the JSON inventory.

<details><summary>Functions 1–15: 9 direct edges</summary>

```mermaid
flowchart TD
  n0["store::asset::AssetStore::new"]
  n1["tekes-worker::turn_terminal::validate_terminal_tool_calls"]
  n2["tekes-worker::turn_terminal::append_provider_terminal_error"]
  n3["tekes-worker::turn_terminal::provider_error_detail"]
  n4["tekes-worker::turn_terminal::append_context_overflow"]
  n5["tekes-worker::turn_terminal::append_provider_failure"]
  n6["tekes-worker::turn_terminal::partial_carrier_for_eager_calls"]
  n7["tekes-worker::turn_terminal::wait_provider_admission"]
  n8["tekes-worker::turn_terminal::settle_internal_worker_failure"]
  n9["tekes-worker::turn_terminal::bounded_ledger_detail"]
  n10["tekes-worker::turn_terminal::usage_object"]
  n11["tekes-worker::turn_terminal::record_input_transformations"]
  n12["tekes-worker::turn_terminal::sealed_fragments"]
  n13["tekes-worker::turn_terminal::spill_json"]
  n14["tekes-worker::turn_terminal::append_settle"]
  n15["tekes-worker::turn_terminal::append_terminal"]
  n2 --> n9
  n5 --> n6
  n5 --> n9
  n6 --> n12
  n8 --> n14
  n11 --> n12
  n12 --> n0
  n15 --> n1
  n15 --> n12
```

</details>

## Call sites

Includes test functions (marked in declarations). Receiver-type-required sites need type analysis/manual tracing. Calls in closures are attributed to their enclosing function; their occurrence here does not mean the closure executes immediately.

| Caller | Callee expression | Source lines | Target / classification |
|---|---|---|---|
| `PROVIDER_ADMISSION_FLOOR` | `Duration::from_secs` | [5](../../src/turn_terminal.rs#L5) | external-constructor-callback-or-unresolved |
| `PROVIDER_ADMISSION_CEILING` | `Duration::from_secs` | [6](../../src/turn_terminal.rs#L6) | external-constructor-callback-or-unresolved |
| `validate_terminal_tool_calls` | `std::collections::BTreeMap::<&str, (&str, &str, &Value)>::new` | [19](../../src/turn_terminal.rs#L19) | external-constructor-callback-or-unresolved |
| `validate_terminal_tool_calls` | `ledger         .projection()         .ok_or` | [20](../../src/turn_terminal.rs#L20) | receiver-type-required |
| `validate_terminal_tool_calls` | `ledger         .projection` | [20](../../src/turn_terminal.rs#L20) | receiver-type-required |
| `validate_terminal_tool_calls` | `Vec::with_capacity` | [24](../../src/turn_terminal.rs#L24) | external-constructor-callback-or-unresolved |
| `validate_terminal_tool_calls` | `events.len` | [24](../../src/turn_terminal.rs#L24) | receiver-type-required |
| `validate_terminal_tool_calls` | `event.kind` | [26](../../src/turn_terminal.rs#L26) | receiver-type-required |
| `validate_terminal_tool_calls` | `raws.push` | [29](../../src/turn_terminal.rs#L29) | receiver-type-required |
| `validate_terminal_tool_calls` | `serde_json::to_value` | [29](../../src/turn_terminal.rs#L29) | external-constructor-callback-or-unresolved |
| `validate_terminal_tool_calls` | `event.raw` | [29](../../src/turn_terminal.rs#L29) | receiver-type-required |
| `validate_terminal_tool_calls` | `durable.insert` | [32](../../src/turn_terminal.rs#L32) | receiver-type-required |
| `validate_terminal_tool_calls` | `event                 .string_field("call")                 .ok_or` | [33](../../src/turn_terminal.rs#L33) | receiver-type-required |
| `validate_terminal_tool_calls` | `event                 .string_field` | [33](../../src/turn_terminal.rs#L33) | receiver-type-required |
| `validate_terminal_tool_calls` | `event                     .string_field("attempt")                     .ok_or` | [37](../../src/turn_terminal.rs#L37) | receiver-type-required |
| `validate_terminal_tool_calls` | `event                     .string_field` | [37](../../src/turn_terminal.rs#L37), [40](../../src/turn_terminal.rs#L40) | receiver-type-required |
| `validate_terminal_tool_calls` | `event                     .string_field("name")                     .ok_or` | [40](../../src/turn_terminal.rs#L40) | receiver-type-required |
| `validate_terminal_tool_calls` | `raw.get("args").ok_or` | [43](../../src/turn_terminal.rs#L43) | receiver-type-required |
| `validate_terminal_tool_calls` | `raw.get` | [43](../../src/turn_terminal.rs#L43) | receiver-type-required |
| `validate_terminal_tool_calls` | `BTreeSet::new` | [47](../../src/turn_terminal.rs#L47) | external-constructor-callback-or-unresolved |
| `validate_terminal_tool_calls` | `call.call_id.is_empty` | [49](../../src/turn_terminal.rs#L49) | receiver-type-required |
| `validate_terminal_tool_calls` | `incoming.insert` | [49](../../src/turn_terminal.rs#L49) | receiver-type-required |
| `validate_terminal_tool_calls` | `call.call_id.as_str` | [49](../../src/turn_terminal.rs#L49), [56](../../src/turn_terminal.rs#L56), [75](../../src/turn_terminal.rs#L75) | receiver-type-required |
| `validate_terminal_tool_calls` | `Err` | [50](../../src/turn_terminal.rs#L50), [60](../../src/turn_terminal.rs#L60), [67](../../src/turn_terminal.rs#L67), [76](../../src/turn_terminal.rs#L76) | external-constructor-callback-or-unresolved |
| `validate_terminal_tool_calls` | `format!(                 "provider tool call id {} is empty or duplicated",                 call.call_id             )             .into` | [50](../../src/turn_terminal.rs#L50) | receiver-type-required |
| `validate_terminal_tool_calls` | `durable.get` | [56](../../src/turn_terminal.rs#L56) | receiver-type-required |
| `validate_terminal_tool_calls` | `eager.contains` | [59](../../src/turn_terminal.rs#L59) | receiver-type-required |
| `validate_terminal_tool_calls` | `format!(                 "provider tool call id {} reuses a durable call",                 call.call_id             )             .into` | [60](../../src/turn_terminal.rs#L60) | receiver-type-required |
| `validate_terminal_tool_calls` | `materialize_json` | [66](../../src/turn_terminal.rs#L66) | external-constructor-callback-or-unresolved |
| `validate_terminal_tool_calls` | `format!(                 "response terminal changed eagerly dispatched call {}",                 call.call_id             )             .into` | [67](../../src/turn_terminal.rs#L67) | receiver-type-required |
| `validate_terminal_tool_calls` | `incoming.contains` | [75](../../src/turn_terminal.rs#L75) | receiver-type-required |
| `validate_terminal_tool_calls` | `format!(                 "response terminal omitted eagerly dispatched call {}",                 call.call_id             )             .into` | [76](../../src/turn_terminal.rs#L76) | receiver-type-required |
| `validate_terminal_tool_calls` | `Ok` | [83](../../src/turn_terminal.rs#L83) | external-constructor-callback-or-unresolved |
| `append_terminal` | `std::collections::BTreeMap::new` | [110](../../src/turn_terminal.rs#L110) | external-constructor-callback-or-unresolved |
| `append_terminal` | `repair_provider_call_arguments` | [112](../../src/turn_terminal.rs#L112) | external-constructor-callback-or-unresolved |
| `append_terminal` | `call.call_id.clone` | [113](../../src/turn_terminal.rs#L113), [116](../../src/turn_terminal.rs#L116) | receiver-type-required |
| `append_terminal` | `local_provider_call_id` | [114](../../src/turn_terminal.rs#L114) | external-constructor-callback-or-unresolved |
| `append_terminal` | `wire_ids.insert` | [116](../../src/turn_terminal.rs#L116) | receiver-type-required |
| `append_terminal` | `validate_terminal_tool_calls` | [119](../../src/turn_terminal.rs#L119) | [tekes-worker::turn_terminal::validate_terminal_tool_calls](../../src/turn_terminal.rs#L13) |
| `append_terminal` | `terminal.response_identity.is_none` | [120](../../src/turn_terminal.rs#L120) | receiver-type-required |
| `append_terminal` | `Err` | [121](../../src/turn_terminal.rs#L121) | external-constructor-callback-or-unresolved |
| `append_terminal` | `"server-managed provider terminal lacks continuation identity".into` | [121](../../src/turn_terminal.rs#L121) | receiver-type-required |
| `append_terminal` | `Vec::new` | [123](../../src/turn_terminal.rs#L123) | external-constructor-callback-or-unresolved |
| `append_terminal` | `output_content.push` | [126](../../src/turn_terminal.rs#L126) | receiver-type-required |
| `append_terminal` | `sealed_fragments` | [128](../../src/turn_terminal.rs#L128), [154](../../src/turn_terminal.rs#L154) | [tekes-worker::turn_terminal::sealed_fragments](../../src/turn_terminal.rs#L613) |
| `append_terminal` | `text.as_bytes` | [128](../../src/turn_terminal.rs#L128) | receiver-type-required |
| `append_terminal` | `make_event` | [129](../../src/turn_terminal.rs#L129), [167](../../src/turn_terminal.rs#L167) | external-constructor-callback-or-unresolved |
| `append_terminal` | `ledger.append_contract` | [133](../../src/turn_terminal.rs#L133), [169](../../src/turn_terminal.rs#L169) | receiver-type-required |
| `append_terminal` | `BarrierContext::default` | [133](../../src/turn_terminal.rs#L133), [169](../../src/turn_terminal.rs#L169) | external-constructor-callback-or-unresolved |
| `append_terminal` | `eager.contains` | [140](../../src/turn_terminal.rs#L140) | receiver-type-required |
| `append_terminal` | `append_provider_tool_call_with_wire_id` | [143](../../src/turn_terminal.rs#L143) | external-constructor-callback-or-unresolved |
| `append_terminal` | `wire_ids.get(&call.call_id).map` | [150](../../src/turn_terminal.rs#L150) | receiver-type-required |
| `append_terminal` | `wire_ids.get` | [150](../../src/turn_terminal.rs#L150) | receiver-type-required |
| `append_terminal` | `serde_json_canonicalizer::to_vec` | [153](../../src/turn_terminal.rs#L153) | external-constructor-callback-or-unresolved |
| `append_terminal` | `terminal.response_identity.as_deref` | [161](../../src/turn_terminal.rs#L161) | receiver-type-required |
| `append_terminal` | `output             .as_object_mut()             .expect("output object")             .insert` | [162](../../src/turn_terminal.rs#L162) | receiver-type-required |
| `append_terminal` | `output             .as_object_mut()             .expect` | [162](../../src/turn_terminal.rs#L162) | receiver-type-required |
| `append_terminal` | `output             .as_object_mut` | [162](../../src/turn_terminal.rs#L162) | receiver-type-required |
| `append_terminal` | `"continuation".to_owned` | [165](../../src/turn_terminal.rs#L165) | receiver-type-required |
| `append_terminal` | `event.seq` | [168](../../src/turn_terminal.rs#L168) | receiver-type-required |
| `append_terminal` | `terminal.is_final_answer` | [171](../../src/turn_terminal.rs#L171) | receiver-type-required |
| `append_terminal` | `Some` | [171](../../src/turn_terminal.rs#L171), [173](../../src/turn_terminal.rs#L173) | external-constructor-callback-or-unresolved |
| `append_terminal` | `Ok` | [181](../../src/turn_terminal.rs#L181) | external-constructor-callback-or-unresolved |
| `append_provider_terminal_error` | `Some` | [207](../../src/turn_terminal.rs#L207), [234](../../src/turn_terminal.rs#L234), [236](../../src/turn_terminal.rs#L236), [247](../../src/turn_terminal.rs#L247) | external-constructor-callback-or-unresolved |
| `append_provider_terminal_error` | `terminal                 .stop_details                 .as_ref()                 .and_then(&#124;details&#124; details.get("category"))                 .and_then` | [208](../../src/turn_terminal.rs#L208) | receiver-type-required |
| `append_provider_terminal_error` | `terminal                 .stop_details                 .as_ref()                 .and_then` | [208](../../src/turn_terminal.rs#L208) | receiver-type-required |
| `append_provider_terminal_error` | `terminal                 .stop_details                 .as_ref` | [208](../../src/turn_terminal.rs#L208) | receiver-type-required |
| `append_provider_terminal_error` | `details.get` | [211](../../src/turn_terminal.rs#L211) | receiver-type-required |
| `append_provider_terminal_error` | `bounded_ledger_detail` | [214](../../src/turn_terminal.rs#L214), [230](../../src/turn_terminal.rs#L230), [234](../../src/turn_terminal.rs#L234) | [tekes-worker::turn_terminal::bounded_ledger_detail](../../src/turn_terminal.rs#L549) |
| `append_provider_terminal_error` | `"content_filter".to_owned` | [215](../../src/turn_terminal.rs#L215) | receiver-type-required |
| `append_provider_terminal_error` | `terminal             .provider_error             .as_ref()             .and_then(provider_error_detail)             .or_else(&#124;&#124; {                 terminal                     .incomplete_reason                     .as_deref()                     .filter(&#124;s&#124; !s.is_empty())                     .map(&#124;s&#124; format!("incomplete_reason={s}"))             })             .map` | [219](../../src/turn_terminal.rs#L219) | receiver-type-required |
| `append_provider_terminal_error` | `terminal             .provider_error             .as_ref()             .and_then(provider_error_detail)             .or_else` | [219](../../src/turn_terminal.rs#L219) | receiver-type-required |
| `append_provider_terminal_error` | `terminal             .provider_error             .as_ref()             .and_then` | [219](../../src/turn_terminal.rs#L219) | receiver-type-required |
| `append_provider_terminal_error` | `terminal             .provider_error             .as_ref` | [219](../../src/turn_terminal.rs#L219) | receiver-type-required |
| `append_provider_terminal_error` | `terminal                     .incomplete_reason                     .as_deref()                     .filter(&#124;s&#124; !s.is_empty())                     .map` | [224](../../src/turn_terminal.rs#L224) | receiver-type-required |
| `append_provider_terminal_error` | `terminal                     .incomplete_reason                     .as_deref()                     .filter` | [224](../../src/turn_terminal.rs#L224) | receiver-type-required |
| `append_provider_terminal_error` | `terminal                     .incomplete_reason                     .as_deref` | [224](../../src/turn_terminal.rs#L224) | receiver-type-required |
| `append_provider_terminal_error` | `s.is_empty` | [227](../../src/turn_terminal.rs#L227) | receiver-type-required |
| `append_provider_terminal_error` | `Value::String` | [240](../../src/turn_terminal.rs#L240) | external-constructor-callback-or-unresolved |
| `append_provider_terminal_error` | `make_event` | [242](../../src/turn_terminal.rs#L242) | external-constructor-callback-or-unresolved |
| `append_provider_terminal_error` | `event.seq` | [243](../../src/turn_terminal.rs#L243) | receiver-type-required |
| `append_provider_terminal_error` | `ledger.append_contract` | [244](../../src/turn_terminal.rs#L244) | receiver-type-required |
| `append_provider_terminal_error` | `BarrierContext::default` | [244](../../src/turn_terminal.rs#L244) | external-constructor-callback-or-unresolved |
| `append_provider_terminal_error` | `Ok` | [245](../../src/turn_terminal.rs#L245) | external-constructor-callback-or-unresolved |
| `append_provider_terminal_error` | `Vec::new` | [252](../../src/turn_terminal.rs#L252) | external-constructor-callback-or-unresolved |
| `provider_error_detail` | `value.get("error").unwrap_or` | [257](../../src/turn_terminal.rs#L257) | receiver-type-required |
| `provider_error_detail` | `value.get` | [257](../../src/turn_terminal.rs#L257) | receiver-type-required |
| `provider_error_detail` | `["code", "type", "message"]         .into_iter()         .filter_map(&#124;field&#124; {             value                 .get(field)                 .and_then(Value::as_str)                 .filter(&#124;value&#124; !value.is_empty())                 .map(&#124;value&#124; format!("{field}={value}"))         })         .collect::<Vec<_>>` | [258](../../src/turn_terminal.rs#L258) | receiver-type-required |
| `provider_error_detail` | `["code", "type", "message"]         .into_iter()         .filter_map` | [258](../../src/turn_terminal.rs#L258) | receiver-type-required |
| `provider_error_detail` | `["code", "type", "message"]         .into_iter` | [258](../../src/turn_terminal.rs#L258) | receiver-type-required |
| `provider_error_detail` | `value                 .get(field)                 .and_then(Value::as_str)                 .filter(&#124;value&#124; !value.is_empty())                 .map` | [261](../../src/turn_terminal.rs#L261) | receiver-type-required |
| `provider_error_detail` | `value                 .get(field)                 .and_then(Value::as_str)                 .filter` | [261](../../src/turn_terminal.rs#L261) | receiver-type-required |
| `provider_error_detail` | `value                 .get(field)                 .and_then` | [261](../../src/turn_terminal.rs#L261) | receiver-type-required |
| `provider_error_detail` | `value                 .get` | [261](../../src/turn_terminal.rs#L261) | receiver-type-required |
| `provider_error_detail` | `value.is_empty` | [264](../../src/turn_terminal.rs#L264) | receiver-type-required |
| `provider_error_detail` | `(!fields.is_empty()).then` | [268](../../src/turn_terminal.rs#L268) | receiver-type-required |
| `provider_error_detail` | `fields.is_empty` | [268](../../src/turn_terminal.rs#L268) | receiver-type-required |
| `provider_error_detail` | `fields.join` | [268](../../src/turn_terminal.rs#L268) | receiver-type-required |
| `append_context_overflow` | `make_event` | [278](../../src/turn_terminal.rs#L278) | external-constructor-callback-or-unresolved |
| `append_context_overflow` | `event.seq` | [283](../../src/turn_terminal.rs#L283) | receiver-type-required |
| `append_context_overflow` | `ledger.append_contract` | [284](../../src/turn_terminal.rs#L284) | receiver-type-required |
| `append_context_overflow` | `BarrierContext::default` | [284](../../src/turn_terminal.rs#L284) | external-constructor-callback-or-unresolved |
| `append_context_overflow` | `Ok` | [285](../../src/turn_terminal.rs#L285) | external-constructor-callback-or-unresolved |
| `append_context_overflow` | `Vec::new` | [292](../../src/turn_terminal.rs#L292) | external-constructor-callback-or-unresolved |
| `append_provider_failure` | `(*status == 401).then_some` | [310](../../src/turn_terminal.rs#L310) | receiver-type-required |
| `append_provider_failure` | `Some` | [315](../../src/turn_terminal.rs#L315), [353](../../src/turn_terminal.rs#L353), [369](../../src/turn_terminal.rs#L369) | external-constructor-callback-or-unresolved |
| `append_provider_failure` | `status.map_or_else` | [339](../../src/turn_terminal.rs#L339) | receiver-type-required |
| `append_provider_failure` | `detail.clone` | [340](../../src/turn_terminal.rs#L340) | receiver-type-required |
| `append_provider_failure` | `cancellation.supervisor_lost` | [355](../../src/turn_terminal.rs#L355) | receiver-type-required |
| `append_provider_failure` | `"supervisor_lost".to_owned` | [358](../../src/turn_terminal.rs#L358) | receiver-type-required |
| `append_provider_failure` | `cancellation.stop_requested` | [363](../../src/turn_terminal.rs#L363) | receiver-type-required |
| `append_provider_failure` | `"user_stop".to_owned` | [366](../../src/turn_terminal.rs#L366) | receiver-type-required |
| `append_provider_failure` | `"cancelled".to_owned` | [372](../../src/turn_terminal.rs#L372) | receiver-type-required |
| `append_provider_failure` | `bounded_ledger_detail` | [375](../../src/turn_terminal.rs#L375) | [tekes-worker::turn_terminal::bounded_ledger_detail](../../src/turn_terminal.rs#L549) |
| `append_provider_failure` | `error             .as_object_mut()             .expect("error object")             .insert` | [382](../../src/turn_terminal.rs#L382), [393](../../src/turn_terminal.rs#L393) | receiver-type-required |
| `append_provider_failure` | `error             .as_object_mut()             .expect` | [382](../../src/turn_terminal.rs#L382), [393](../../src/turn_terminal.rs#L393) | receiver-type-required |
| `append_provider_failure` | `error             .as_object_mut` | [382](../../src/turn_terminal.rs#L382), [393](../../src/turn_terminal.rs#L393) | receiver-type-required |
| `append_provider_failure` | `"code".to_owned` | [385](../../src/turn_terminal.rs#L385) | receiver-type-required |
| `append_provider_failure` | `Value::String` | [385](../../src/turn_terminal.rs#L385) | external-constructor-callback-or-unresolved |
| `append_provider_failure` | `code.to_owned` | [385](../../src/turn_terminal.rs#L385) | receiver-type-required |
| `append_provider_failure` | `partial_carrier_for_eager_calls` | [391](../../src/turn_terminal.rs#L391) | [tekes-worker::turn_terminal::partial_carrier_for_eager_calls](../../src/turn_terminal.rs#L426) |
| `append_provider_failure` | `"sealed".to_owned` | [396](../../src/turn_terminal.rs#L396) | receiver-type-required |
| `append_provider_failure` | `make_event` | [398](../../src/turn_terminal.rs#L398) | external-constructor-callback-or-unresolved |
| `append_provider_failure` | `event.seq` | [399](../../src/turn_terminal.rs#L399) | receiver-type-required |
| `append_provider_failure` | `ledger.append_contract` | [400](../../src/turn_terminal.rs#L400) | receiver-type-required |
| `append_provider_failure` | `BarrierContext::default` | [400](../../src/turn_terminal.rs#L400) | external-constructor-callback-or-unresolved |
| `append_provider_failure` | `Ok` | [401](../../src/turn_terminal.rs#L401) | external-constructor-callback-or-unresolved |
| `append_provider_failure` | `retry.then_some` | [405](../../src/turn_terminal.rs#L405) | receiver-type-required |
| `append_provider_failure` | `Vec::new` | [414](../../src/turn_terminal.rs#L414) | external-constructor-callback-or-unresolved |
| `partial_carrier_for_eager_calls` | `eager.calls.is_empty` | [432](../../src/turn_terminal.rs#L432) | receiver-type-required |
| `partial_carrier_for_eager_calls` | `Ok` | [433](../../src/turn_terminal.rs#L433), [436](../../src/turn_terminal.rs#L436), [453](../../src/turn_terminal.rs#L453), [457](../../src/turn_terminal.rs#L457) | external-constructor-callback-or-unresolved |
| `partial_carrier_for_eager_calls` | `partial.as_array` | [435](../../src/turn_terminal.rs#L435) | receiver-type-required |
| `partial_carrier_for_eager_calls` | `items         .iter()         .filter_map(&#124;item&#124; {             match item.get("type").and_then(Value::as_str)? {                 "tool_use" => item.get("id"),                 _ => item.get("call_id"),             }             .and_then(Value::as_str)         })         .collect::<BTreeSet<_>>` | [438](../../src/turn_terminal.rs#L438) | receiver-type-required |
| `partial_carrier_for_eager_calls` | `items         .iter()         .filter_map` | [438](../../src/turn_terminal.rs#L438) | receiver-type-required |
| `partial_carrier_for_eager_calls` | `items         .iter` | [438](../../src/turn_terminal.rs#L438) | receiver-type-required |
| `partial_carrier_for_eager_calls` | `match item.get("type").and_then(Value::as_str)? {                 "tool_use" => item.get("id"),                 _ => item.get("call_id"),             }             .and_then` | [441](../../src/turn_terminal.rs#L441) | receiver-type-required |
| `partial_carrier_for_eager_calls` | `item.get("type").and_then` | [441](../../src/turn_terminal.rs#L441) | receiver-type-required |
| `partial_carrier_for_eager_calls` | `item.get` | [441](../../src/turn_terminal.rs#L441), [442](../../src/turn_terminal.rs#L442), [443](../../src/turn_terminal.rs#L443) | receiver-type-required |
| `partial_carrier_for_eager_calls` | `eager.calls.iter().all` | [448](../../src/turn_terminal.rs#L448) | receiver-type-required |
| `partial_carrier_for_eager_calls` | `eager.calls.iter` | [448](../../src/turn_terminal.rs#L448) | receiver-type-required |
| `partial_carrier_for_eager_calls` | `eager.wire_ids.get(&call.call_id).unwrap_or` | [449](../../src/turn_terminal.rs#L449) | receiver-type-required |
| `partial_carrier_for_eager_calls` | `eager.wire_ids.get` | [449](../../src/turn_terminal.rs#L449) | receiver-type-required |
| `partial_carrier_for_eager_calls` | `sealed_calls.contains` | [450](../../src/turn_terminal.rs#L450) | receiver-type-required |
| `partial_carrier_for_eager_calls` | `wire_id.as_str` | [450](../../src/turn_terminal.rs#L450) | receiver-type-required |
| `partial_carrier_for_eager_calls` | `serde_json_canonicalizer::to_vec` | [455](../../src/turn_terminal.rs#L455) | external-constructor-callback-or-unresolved |
| `partial_carrier_for_eager_calls` | `sealed_fragments` | [456](../../src/turn_terminal.rs#L456) | [tekes-worker::turn_terminal::sealed_fragments](../../src/turn_terminal.rs#L613) |
| `partial_carrier_for_eager_calls` | `Some` | [457](../../src/turn_terminal.rs#L457) | external-constructor-callback-or-unresolved |
| `wait_provider_admission` | `PROVIDER_RETRIES.saturating_sub` | [490](../../src/turn_terminal.rs#L490) | receiver-type-required |
| `wait_provider_admission` | `Duration::from_secs` | [491](../../src/turn_terminal.rs#L491) | external-constructor-callback-or-unresolved |
| `wait_provider_admission` | `u32::from` | [491](../../src/turn_terminal.rs#L491) | external-constructor-callback-or-unresolved |
| `wait_provider_admission` | `exhausted.min` | [491](../../src/turn_terminal.rs#L491) | receiver-type-required |
| `wait_provider_admission` | `retry_after_seconds         .map_or(backoff, Duration::from_secs)         .clamp` | [492](../../src/turn_terminal.rs#L492) | receiver-type-required |
| `wait_provider_admission` | `retry_after_seconds         .map_or` | [492](../../src/turn_terminal.rs#L492) | receiver-type-required |
| `wait_provider_admission` | `rfc3339_after` | [495](../../src/turn_terminal.rs#L495) | external-constructor-callback-or-unresolved |
| `wait_provider_admission` | `make_event` | [496](../../src/turn_terminal.rs#L496) | external-constructor-callback-or-unresolved |
| `wait_provider_admission` | `ledger.append_contract` | [506](../../src/turn_terminal.rs#L506) | receiver-type-required |
| `wait_provider_admission` | `BarrierContext::default` | [506](../../src/turn_terminal.rs#L506) | external-constructor-callback-or-unresolved |
| `wait_provider_admission` | `Instant::now` | [507](../../src/turn_terminal.rs#L507), [508](../../src/turn_terminal.rs#L508), [512](../../src/turn_terminal.rs#L512) | external-constructor-callback-or-unresolved |
| `wait_provider_admission` | `cancellation.stop_requested` | [509](../../src/turn_terminal.rs#L509) | receiver-type-required |
| `wait_provider_admission` | `cancellation.supervisor_lost` | [509](../../src/turn_terminal.rs#L509) | receiver-type-required |
| `wait_provider_admission` | `std::thread::sleep` | [512](../../src/turn_terminal.rs#L512) | external-constructor-callback-or-unresolved |
| `wait_provider_admission` | `(deadline - Instant::now()).min` | [512](../../src/turn_terminal.rs#L512) | receiver-type-required |
| `wait_provider_admission` | `Duration::from_millis` | [512](../../src/turn_terminal.rs#L512) | external-constructor-callback-or-unresolved |
| `wait_provider_admission` | `Ok` | [514](../../src/turn_terminal.rs#L514) | external-constructor-callback-or-unresolved |
| `settle_internal_worker_failure` | `ledger.projection` | [522](../../src/turn_terminal.rs#L522) | receiver-type-required |
| `settle_internal_worker_failure` | `Err` | [523](../../src/turn_terminal.rs#L523), [529](../../src/turn_terminal.rs#L529), [532](../../src/turn_terminal.rs#L532) | external-constructor-callback-or-unresolved |
| `settle_internal_worker_failure` | `"worker ledger projection missing while reporting failure".into` | [523](../../src/turn_terminal.rs#L523) | receiver-type-required |
| `settle_internal_worker_failure` | `unresolved_attempt(ledger)?.is_some` | [527](../../src/turn_terminal.rs#L527) | receiver-type-required |
| `settle_internal_worker_failure` | `unresolved_attempt` | [527](../../src/turn_terminal.rs#L527) | external-constructor-callback-or-unresolved |
| `settle_internal_worker_failure` | `error.to_string().into` | [529](../../src/turn_terminal.rs#L529), [532](../../src/turn_terminal.rs#L532) | receiver-type-required |
| `settle_internal_worker_failure` | `error.to_string` | [529](../../src/turn_terminal.rs#L529), [532](../../src/turn_terminal.rs#L532) | receiver-type-required |
| `settle_internal_worker_failure` | `make_event` | [534](../../src/turn_terminal.rs#L534) | external-constructor-callback-or-unresolved |
| `settle_internal_worker_failure` | `ledger.append_contract` | [539](../../src/turn_terminal.rs#L539) | receiver-type-required |
| `settle_internal_worker_failure` | `BarrierContext::default` | [539](../../src/turn_terminal.rs#L539) | external-constructor-callback-or-unresolved |
| `settle_internal_worker_failure` | `append_settle` | [540](../../src/turn_terminal.rs#L540) | [tekes-worker::turn_terminal::append_settle](../../src/turn_terminal.rs#L640) |
| `settle_internal_worker_failure` | `options.event_timestamp` | [542](../../src/turn_terminal.rs#L542) | receiver-type-required |
| `settle_internal_worker_failure` | `Some` | [545](../../src/turn_terminal.rs#L545) | external-constructor-callback-or-unresolved |
| `bounded_ledger_detail` | `value.replace` | [550](../../src/turn_terminal.rs#L550) | receiver-type-required |
| `bounded_ledger_detail` | `IJsonValue::parse(         &serde_json::to_vec(&sanitized).expect("diagnostic string is JSON serializable"),     )     .map` | [551](../../src/turn_terminal.rs#L551) | receiver-type-required |
| `bounded_ledger_detail` | `IJsonValue::parse` | [551](../../src/turn_terminal.rs#L551) | external-constructor-callback-or-unresolved |
| `bounded_ledger_detail` | `serde_json::to_vec(&sanitized).expect` | [552](../../src/turn_terminal.rs#L552) | receiver-type-required |
| `bounded_ledger_detail` | `serde_json::to_vec` | [552](../../src/turn_terminal.rs#L552) | external-constructor-callback-or-unresolved |
| `bounded_ledger_detail` | `SecretScanner::default().scan` | [554](../../src/turn_terminal.rs#L554) | receiver-type-required |
| `bounded_ledger_detail` | `SecretScanner::default` | [554](../../src/turn_terminal.rs#L554) | external-constructor-callback-or-unresolved |
| `bounded_ledger_detail` | `serde_json::to_value(value)             .ok()             .and_then(&#124;value&#124; value.as_str().map(str::to_owned))             .unwrap_or_else` | [556](../../src/turn_terminal.rs#L556) | receiver-type-required |
| `bounded_ledger_detail` | `serde_json::to_value(value)             .ok()             .and_then` | [556](../../src/turn_terminal.rs#L556) | receiver-type-required |
| `bounded_ledger_detail` | `serde_json::to_value(value)             .ok` | [556](../../src/turn_terminal.rs#L556) | receiver-type-required |
| `bounded_ledger_detail` | `serde_json::to_value` | [556](../../src/turn_terminal.rs#L556) | external-constructor-callback-or-unresolved |
| `bounded_ledger_detail` | `value.as_str().map` | [558](../../src/turn_terminal.rs#L558) | receiver-type-required |
| `bounded_ledger_detail` | `value.as_str` | [558](../../src/turn_terminal.rs#L558) | receiver-type-required |
| `bounded_ledger_detail` | `"diagnostic unavailable".to_owned` | [559](../../src/turn_terminal.rs#L559) | receiver-type-required |
| `bounded_ledger_detail` | `"diagnostic withheld".to_owned` | [560](../../src/turn_terminal.rs#L560) | receiver-type-required |
| `bounded_ledger_detail` | `sanitized.len().min` | [562](../../src/turn_terminal.rs#L562) | receiver-type-required |
| `bounded_ledger_detail` | `sanitized.len` | [562](../../src/turn_terminal.rs#L562) | receiver-type-required |
| `bounded_ledger_detail` | `sanitized.is_char_boundary` | [563](../../src/turn_terminal.rs#L563) | receiver-type-required |
| `bounded_ledger_detail` | `sanitized[..end].to_owned` | [566](../../src/turn_terminal.rs#L566) | receiver-type-required |
| `usage_object` | `value.as_object_mut().expect` | [576](../../src/turn_terminal.rs#L576) | receiver-type-required |
| `usage_object` | `value.as_object_mut` | [576](../../src/turn_terminal.rs#L576) | receiver-type-required |
| `usage_object` | `usage.input_tokens.as_ref` | [578](../../src/turn_terminal.rs#L578) | receiver-type-required |
| `usage_object` | `usage.output_tokens.as_ref` | [579](../../src/turn_terminal.rs#L579) | receiver-type-required |
| `usage_object` | `usage.cache_read.as_ref` | [580](../../src/turn_terminal.rs#L580) | receiver-type-required |
| `usage_object` | `usage.cache_miss.as_ref` | [581](../../src/turn_terminal.rs#L581) | receiver-type-required |
| `usage_object` | `usage.cache_write.as_ref` | [582](../../src/turn_terminal.rs#L582) | receiver-type-required |
| `usage_object` | `usage.reasoning_tokens.as_ref` | [583](../../src/turn_terminal.rs#L583) | receiver-type-required |
| `usage_object` | `object.insert` | [586](../../src/turn_terminal.rs#L586) | receiver-type-required |
| `usage_object` | `field.to_owned` | [586](../../src/turn_terminal.rs#L586) | receiver-type-required |
| `usage_object` | `Value::String` | [586](../../src/turn_terminal.rs#L586) | external-constructor-callback-or-unresolved |
| `usage_object` | `figure.clone` | [586](../../src/turn_terminal.rs#L586) | receiver-type-required |
| `record_input_transformations` | `sealed_fragments` | [602](../../src/turn_terminal.rs#L602) | [tekes-worker::turn_terminal::sealed_fragments](../../src/turn_terminal.rs#L613) |
| `record_input_transformations` | `serde_json_canonicalizer::to_vec` | [602](../../src/turn_terminal.rs#L602) | external-constructor-callback-or-unresolved |
| `record_input_transformations` | `make_event` | [603](../../src/turn_terminal.rs#L603) | external-constructor-callback-or-unresolved |
| `record_input_transformations` | `ledger.append_contract` | [609](../../src/turn_terminal.rs#L609) | receiver-type-required |
| `record_input_transformations` | `BarrierContext::default` | [609](../../src/turn_terminal.rs#L609) | external-constructor-callback-or-unresolved |
| `record_input_transformations` | `Ok` | [610](../../src/turn_terminal.rs#L610) | external-constructor-callback-or-unresolved |
| `sealed_fragments` | `std::str::from_utf8` | [617](../../src/turn_terminal.rs#L617) | external-constructor-callback-or-unresolved |
| `sealed_fragments` | `serde_json_canonicalizer::to_vec` | [618](../../src/turn_terminal.rs#L618) | external-constructor-callback-or-unresolved |
| `sealed_fragments` | `Value::String` | [618](../../src/turn_terminal.rs#L618), [620](../../src/turn_terminal.rs#L620) | external-constructor-callback-or-unresolved |
| `sealed_fragments` | `text.to_owned` | [618](../../src/turn_terminal.rs#L618), [620](../../src/turn_terminal.rs#L620) | receiver-type-required |
| `sealed_fragments` | `encoded.len` | [619](../../src/turn_terminal.rs#L619) | receiver-type-required |
| `sealed_fragments` | `Ok` | [620](../../src/turn_terminal.rs#L620), [624](../../src/turn_terminal.rs#L624) | external-constructor-callback-or-unresolved |
| `sealed_fragments` | `ledger.path().parent().ok_or` | [622](../../src/turn_terminal.rs#L622) | receiver-type-required |
| `sealed_fragments` | `ledger.path().parent` | [622](../../src/turn_terminal.rs#L622) | receiver-type-required |
| `sealed_fragments` | `ledger.path` | [622](../../src/turn_terminal.rs#L622) | receiver-type-required |
| `sealed_fragments` | `store::AssetStore::new(folder.join("assets"))?.publish` | [623](../../src/turn_terminal.rs#L623) | receiver-type-required |
| `sealed_fragments` | `store::AssetStore::new` | [623](../../src/turn_terminal.rs#L623) | [store::asset::AssetStore::new](../../../store/src/asset.rs#L27) |
| `sealed_fragments` | `folder.join` | [623](../../src/turn_terminal.rs#L623) | receiver-type-required |
| `spill_json` | `serde_json_canonicalizer::to_vec` | [631](../../src/turn_terminal.rs#L631) | external-constructor-callback-or-unresolved |
| `spill_json` | `bytes.len` | [632](../../src/turn_terminal.rs#L632) | receiver-type-required |
| `spill_json` | `Ok` | [633](../../src/turn_terminal.rs#L633), [637](../../src/turn_terminal.rs#L637) | external-constructor-callback-or-unresolved |
| `spill_json` | `value.clone` | [633](../../src/turn_terminal.rs#L633) | receiver-type-required |
| `spill_json` | `ledger.path().parent().ok_or` | [635](../../src/turn_terminal.rs#L635) | receiver-type-required |
| `spill_json` | `ledger.path().parent` | [635](../../src/turn_terminal.rs#L635) | receiver-type-required |
| `spill_json` | `ledger.path` | [635](../../src/turn_terminal.rs#L635) | receiver-type-required |
| `spill_json` | `AssetStore::new(folder.join("assets"))?.publish` | [636](../../src/turn_terminal.rs#L636) | receiver-type-required |
| `spill_json` | `AssetStore::new` | [636](../../src/turn_terminal.rs#L636) | external-constructor-callback-or-unresolved |
| `spill_json` | `folder.join` | [636](../../src/turn_terminal.rs#L636) | receiver-type-required |
| `append_settle` | `value.as_object_mut().expect("settle object").insert` | [652](../../src/turn_terminal.rs#L652) | receiver-type-required |
| `append_settle` | `value.as_object_mut().expect` | [652](../../src/turn_terminal.rs#L652) | receiver-type-required |
| `append_settle` | `value.as_object_mut` | [652](../../src/turn_terminal.rs#L652) | receiver-type-required |
| `append_settle` | `if outcome == "error" {                 "classification"             } else {                 "reason"             }             .to_owned` | [653](../../src/turn_terminal.rs#L653) | receiver-type-required |
| `append_settle` | `Value::String` | [659](../../src/turn_terminal.rs#L659) | external-constructor-callback-or-unresolved |
| `append_settle` | `reason.to_owned` | [659](../../src/turn_terminal.rs#L659) | receiver-type-required |
| `append_settle` | `ledger.append_contract` | [662](../../src/turn_terminal.rs#L662) | receiver-type-required |
| `append_settle` | `make_event` | [662](../../src/turn_terminal.rs#L662) | external-constructor-callback-or-unresolved |
| `append_settle` | `BarrierContext::default` | [662](../../src/turn_terminal.rs#L662) | external-constructor-callback-or-unresolved |
| `append_settle` | `Ok` | [663](../../src/turn_terminal.rs#L663) | external-constructor-callback-or-unresolved |
