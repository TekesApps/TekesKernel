# tekes-worker::context_projection

[Package atlas](index.md) · [Source](../../src/context_projection.rs)

## Declarations

Visibility is the declaration spelling; trait members and reexports require their enclosing interface. `cfg` is not evaluated.

| Symbol | Kind | Visibility | Test / cfg |
|---|---|---|---|
| [tekes-worker::context_projection::dynamic_catalog_revision](../../src/context_projection.rs#L4) | function_item | `pub(crate)` |  |
| [tekes-worker::context_projection::native_search_references](../../src/context_projection.rs#L20) | function_item | `pub(crate)` |  |
| [tekes-worker::context_projection::project_provider_context](../../src/context_projection.rs#L124) | function_item | `pub(crate)` | test; #[cfg(test)] |
| [tekes-worker::context_projection::project_provider_context_mode](../../src/context_projection.rs#L134) | function_item | `pub(crate)` |  |
| [tekes-worker::context_projection::seed_provider_items](../../src/context_projection.rs#L692) | function_item | `pub(crate)` |  |
| [tekes-worker::context_projection::provider_wire_call_id](../../src/context_projection.rs#L795) | function_item | `private` |  |
| [tekes-worker::context_projection::AttemptProvenance](../../src/context_projection.rs#L808) | enum_item | `private` |  |
| [tekes-worker::context_projection::RenderedItemOrigin](../../src/context_projection.rs#L814) | enum_item | `private` |  |
| [tekes-worker::context_projection::EventRender](../../src/context_projection.rs#L819) | enum_item | `private` |  |
| [tekes-worker::context_projection::resolve_attempt_provenance](../../src/context_projection.rs#L825) | function_item | `private` |  |
| [tekes-worker::context_projection::verify_sealed_carrier](../../src/context_projection.rs#L849) | function_item | `private` |  |
| [tekes-worker::context_projection::render_sealed_carrier](../../src/context_projection.rs#L877) | function_item | `private` |  |
| [tekes-worker::context_projection::tool_call_block](../../src/context_projection.rs#L888) | function_item | `private` |  |
| [tekes-worker::context_projection::render_portable_attempt_assistant](../../src/context_projection.rs#L910) | function_item | `private` |  |
| [tekes-worker::context_projection::render_tool_result_blocks](../../src/context_projection.rs#L967) | function_item | `private` |  |
| [tekes-worker::context_projection::render_tool_outcome_item](../../src/context_projection.rs#L988) | function_item | `private` |  |
| [tekes-worker::context_projection::push_rendered_item](../../src/context_projection.rs#L1048) | function_item | `private` |  |
| [tekes-worker::context_projection::render_event_item](../../src/context_projection.rs#L1068) | function_item | `pub(crate)` |  |
| [tekes-worker::context_projection::render_blocks](../../src/context_projection.rs#L1105) | function_item | `pub(crate)` |  |
| [tekes-worker::context_projection::materialize_json](../../src/context_projection.rs#L1156) | function_item | `pub(crate)` |  |
| [tekes-worker::context_projection::materialize_json_at](../../src/context_projection.rs#L1163) | function_item | `pub(crate)` |  |
| [tekes-worker::context_projection::materialize_string](../../src/context_projection.rs#L1184) | function_item | `pub(crate)` |  |
| [tekes-worker::context_projection::seqs_from_ranges](../../src/context_projection.rs#L1195) | function_item | `private` |  |
| [tekes-worker::context_projection::effective_system](../../src/context_projection.rs#L1211) | function_item | `pub(crate)` |  |
| [tekes-worker::context_projection::EpochAppend](../../src/context_projection.rs#L1223) | struct_item | `pub(crate)` |  |
| [tekes-worker::context_projection::epoch_open_reason](../../src/context_projection.rs#L1238) | function_item | `pub(crate)` |  |
| [tekes-worker::context_projection::append_tool_result_trim](../../src/context_projection.rs#L1282) | function_item | `pub(crate)` |  |
| [tekes-worker::context_projection::append_provider_epoch](../../src/context_projection.rs#L1322) | function_item | `pub(crate)` |  |
| [tekes-worker::context_projection::latest_compatible_epoch](../../src/context_projection.rs#L1383) | function_item | `pub(crate)` |  |
| [tekes-worker::context_projection::ranges](../../src/context_projection.rs#L1418) | function_item | `pub(crate)` |  |

## Imports / reexports

| Local name | Source path | Visibility |
|---|---|---|
| `*` | `super::*` | `private` |

## Module declarations

| Module | Visibility | Attributes |
|---|---|---|

## Function call graphs

Edges below are syntactically resolved calls only, including private functions. Graphs partition callers into groups of 20; they are not execution order. All unresolved sites are listed below and in the JSON inventory.

<details><summary>Functions 1–20: 25 direct edges</summary>

```mermaid
flowchart TD
  n0["store::asset::AssetStore::new"]
  n1["tekes-worker::context_projection::push_rendered_item"]
  n2["tekes-worker::context_projection::render_event_item"]
  n3["tekes-worker::context_projection::render_blocks"]
  n4["tekes-worker::context_projection::materialize_json"]
  n5["tekes-worker::context_projection::materialize_json_at"]
  n6["tekes-worker::context_projection::materialize_string"]
  n7["tekes-worker::context_projection::seqs_from_ranges"]
  n8["tekes-worker::context_projection::effective_system"]
  n9["tekes-worker::context_projection::project_provider_context_mode"]
  n10["tekes-worker::context_projection::native_search_references"]
  n11["tekes-worker::context_projection::dynamic_catalog_revision"]
  n12["tekes-worker::context_projection::seed_provider_items"]
  n13["tekes-worker::context_projection::provider_wire_call_id"]
  n14["tekes-worker::context_projection::resolve_attempt_provenance"]
  n15["tekes-worker::context_projection::verify_sealed_carrier"]
  n16["tekes-worker::context_projection::render_sealed_carrier"]
  n17["tekes-worker::context_projection::tool_call_block"]
  n18["tekes-worker::context_projection::render_portable_attempt_assistant"]
  n19["tekes-worker::context_projection::render_tool_result_blocks"]
  n20["tekes-worker::context_projection::render_tool_outcome_item"]
  n2 --> n16
  n2 --> n20
  n3 --> n0
  n3 --> n4
  n4 --> n5
  n5 --> n0
  n6 --> n4
  n9 --> n1
  n9 --> n2
  n9 --> n6
  n9 --> n7
  n9 --> n12
  n9 --> n14
  n9 --> n18
  n9 --> n20
  n10 --> n4
  n12 --> n0
  n15 --> n6
  n16 --> n15
  n18 --> n3
  n18 --> n15
  n18 --> n17
  n19 --> n3
  n20 --> n13
  n20 --> n19
```

</details>

<details><summary>Functions 21–25: 3 direct edges</summary>

```mermaid
flowchart TD
  n0["engine::context::trimmed_tool_result_content"]
  n1["store::asset::AssetStore::new"]
  n2["tekes-worker::context_projection::materialize_json"]
  n3["tekes-worker::context_projection::epoch_open_reason"]
  n4["tekes-worker::context_projection::append_tool_result_trim"]
  n5["tekes-worker::context_projection::append_provider_epoch"]
  n6["tekes-worker::context_projection::latest_compatible_epoch"]
  n7["tekes-worker::context_projection::ranges"]
  n4 --> n0
  n4 --> n2
  n5 --> n1
```

</details>

## Call sites

Includes test functions (marked in declarations). Receiver-type-required sites need type analysis/manual tracing. Calls in closures are attributed to their enclosing function; their occurrence here does not mean the closure executes immediately.

| Caller | Callee expression | Source lines | Target / classification |
|---|---|---|---|
| `dynamic_catalog_revision` | `Sha256::new` | [5](../../src/context_projection.rs#L5) | external-constructor-callback-or-unresolved |
| `dynamic_catalog_revision` | `digest.update` | [6](../../src/context_projection.rs#L6), [8](../../src/context_projection.rs#L8), [9](../../src/context_projection.rs#L9), [10](../../src/context_projection.rs#L10), [11](../../src/context_projection.rs#L11) | receiver-type-required |
| `dynamic_catalog_revision` | `entry.name.as_bytes` | [8](../../src/context_projection.rs#L8) | receiver-type-required |
| `dynamic_catalog_revision` | `entry.schema_digest.as_bytes` | [10](../../src/context_projection.rs#L10) | receiver-type-required |
| `native_search_references` | `ledger.projection().ok_or` | [28](../../src/context_projection.rs#L28) | receiver-type-required |
| `native_search_references` | `ledger.projection` | [28](../../src/context_projection.rs#L28) | receiver-type-required |
| `native_search_references` | `std::collections::BTreeMap::<String, String>::new` | [29](../../src/context_projection.rs#L29), [30](../../src/context_projection.rs#L30) | external-constructor-callback-or-unresolved |
| `native_search_references` | `event.seq` | [32](../../src/context_projection.rs#L32), [57](../../src/context_projection.rs#L57), [73](../../src/context_projection.rs#L73) | receiver-type-required |
| `native_search_references` | `event.kind` | [35](../../src/context_projection.rs#L35), [59](../../src/context_projection.rs#L59), [74](../../src/context_projection.rs#L74) | receiver-type-required |
| `native_search_references` | `event.string_field` | [38](../../src/context_projection.rs#L38), [45](../../src/context_projection.rs#L45), [60](../../src/context_projection.rs#L60), [67](../../src/context_projection.rs#L67), [75](../../src/context_projection.rs#L75) | receiver-type-required |
| `native_search_references` | `epoch_adapters.insert` | [40](../../src/context_projection.rs#L40) | receiver-type-required |
| `native_search_references` | `id.to_owned` | [40](../../src/context_projection.rs#L40) | receiver-type-required |
| `native_search_references` | `adapter.to_owned` | [40](../../src/context_projection.rs#L40) | receiver-type-required |
| `native_search_references` | `attempt_epoch.insert` | [47](../../src/context_projection.rs#L47) | receiver-type-required |
| `native_search_references` | `attempt.to_owned` | [47](../../src/context_projection.rs#L47) | receiver-type-required |
| `native_search_references` | `epoch.to_owned` | [47](../../src/context_projection.rs#L47) | receiver-type-required |
| `native_search_references` | `projection         .events         .iter()         .filter(&#124;event&#124; {             event.seq() < before_seq                 && event.turn() == Some(turn)                 && *event.kind() == EventKind::ToolCall                 && event.string_field("name") == Some("tool_search")                 && event                     .string_field("attempt")                     .and_then(&#124;attempt&#124; attempt_epoch.get(attempt))                     .and_then(&#124;epoch&#124; epoch_adapters.get(epoch))                     .is_some_and(&#124;adapter&#124; adapter == dialect.as_str())         })         .filter_map(&#124;event&#124; event.string_field("call").map(str::to_owned))         .collect::<Vec<_>>` | [53](../../src/context_projection.rs#L53) | receiver-type-required |
| `native_search_references` | `projection         .events         .iter()         .filter(&#124;event&#124; {             event.seq() < before_seq                 && event.turn() == Some(turn)                 && *event.kind() == EventKind::ToolCall                 && event.string_field("name") == Some("tool_search")                 && event                     .string_field("attempt")                     .and_then(&#124;attempt&#124; attempt_epoch.get(attempt))                     .and_then(&#124;epoch&#124; epoch_adapters.get(epoch))                     .is_some_and(&#124;adapter&#124; adapter == dialect.as_str())         })         .filter_map` | [53](../../src/context_projection.rs#L53) | receiver-type-required |
| `native_search_references` | `projection         .events         .iter()         .filter` | [53](../../src/context_projection.rs#L53) | receiver-type-required |
| `native_search_references` | `projection         .events         .iter` | [53](../../src/context_projection.rs#L53) | receiver-type-required |
| `native_search_references` | `event.turn` | [58](../../src/context_projection.rs#L58) | receiver-type-required |
| `native_search_references` | `Some` | [58](../../src/context_projection.rs#L58), [60](../../src/context_projection.rs#L60), [75](../../src/context_projection.rs#L75), [80](../../src/context_projection.rs#L80) | external-constructor-callback-or-unresolved |
| `native_search_references` | `event                     .string_field("attempt")                     .and_then(&#124;attempt&#124; attempt_epoch.get(attempt))                     .and_then(&#124;epoch&#124; epoch_adapters.get(epoch))                     .is_some_and` | [61](../../src/context_projection.rs#L61) | receiver-type-required |
| `native_search_references` | `event                     .string_field("attempt")                     .and_then(&#124;attempt&#124; attempt_epoch.get(attempt))                     .and_then` | [61](../../src/context_projection.rs#L61) | receiver-type-required |
| `native_search_references` | `event                     .string_field("attempt")                     .and_then` | [61](../../src/context_projection.rs#L61) | receiver-type-required |
| `native_search_references` | `event                     .string_field` | [61](../../src/context_projection.rs#L61) | receiver-type-required |
| `native_search_references` | `attempt_epoch.get` | [63](../../src/context_projection.rs#L63) | receiver-type-required |
| `native_search_references` | `epoch_adapters.get` | [64](../../src/context_projection.rs#L64) | receiver-type-required |
| `native_search_references` | `dialect.as_str` | [65](../../src/context_projection.rs#L65) | receiver-type-required |
| `native_search_references` | `event.string_field("call").map` | [67](../../src/context_projection.rs#L67) | receiver-type-required |
| `native_search_references` | `Vec::new` | [69](../../src/context_projection.rs#L69) | external-constructor-callback-or-unresolved |
| `native_search_references` | `BTreeSet::new` | [70](../../src/context_projection.rs#L70) | external-constructor-callback-or-unresolved |
| `native_search_references` | `projection.events.iter().find` | [72](../../src/context_projection.rs#L72) | receiver-type-required |
| `native_search_references` | `projection.events.iter` | [72](../../src/context_projection.rs#L72) | receiver-type-required |
| `native_search_references` | `call.as_str` | [75](../../src/context_projection.rs#L75) | receiver-type-required |
| `native_search_references` | `serde_json::to_value` | [79](../../src/context_projection.rs#L79) | external-constructor-callback-or-unresolved |
| `native_search_references` | `result.raw` | [79](../../src/context_projection.rs#L79) | receiver-type-required |
| `native_search_references` | `raw.get("outcome").and_then` | [80](../../src/context_projection.rs#L80) | receiver-type-required |
| `native_search_references` | `raw.get` | [80](../../src/context_projection.rs#L80), [83](../../src/context_projection.rs#L83) | receiver-type-required |
| `native_search_references` | `materialize_json` | [86](../../src/context_projection.rs#L86) | [tekes-worker::context_projection::materialize_json](../../src/context_projection.rs#L1156) |
| `native_search_references` | `content.as_array().into_iter().flatten` | [87](../../src/context_projection.rs#L87) | receiver-type-required |
| `native_search_references` | `content.as_array().into_iter` | [87](../../src/context_projection.rs#L87) | receiver-type-required |
| `native_search_references` | `content.as_array` | [87](../../src/context_projection.rs#L87) | receiver-type-required |
| `native_search_references` | `block.get("text").and_then` | [88](../../src/context_projection.rs#L88) | receiver-type-required |
| `native_search_references` | `block.get` | [88](../../src/context_projection.rs#L88) | receiver-type-required |
| `native_search_references` | `serde_json::from_str::<Value>` | [91](../../src/context_projection.rs#L91) | external-constructor-callback-or-unresolved |
| `native_search_references` | `offer                 .get("items")                 .and_then(Value::as_array)                 .into_iter()                 .flatten` | [94](../../src/context_projection.rs#L94) | receiver-type-required |
| `native_search_references` | `offer                 .get("items")                 .and_then(Value::as_array)                 .into_iter` | [94](../../src/context_projection.rs#L94) | receiver-type-required |
| `native_search_references` | `offer                 .get("items")                 .and_then` | [94](../../src/context_projection.rs#L94) | receiver-type-required |
| `native_search_references` | `offer                 .get` | [94](../../src/context_projection.rs#L94) | receiver-type-required |
| `native_search_references` | `item.get("name").and_then` | [101](../../src/context_projection.rs#L101) | receiver-type-required |
| `native_search_references` | `item.get` | [101](../../src/context_projection.rs#L101), [102](../../src/context_projection.rs#L102) | receiver-type-required |
| `native_search_references` | `item.get("schema_digest").and_then` | [102](../../src/context_projection.rs#L102) | receiver-type-required |
| `native_search_references` | `deferred                     .iter()                     .any` | [106](../../src/context_projection.rs#L106) | receiver-type-required |
| `native_search_references` | `deferred                     .iter` | [106](../../src/context_projection.rs#L106) | receiver-type-required |
| `native_search_references` | `seen.insert` | [109](../../src/context_projection.rs#L109) | receiver-type-required |
| `native_search_references` | `call.clone` | [109](../../src/context_projection.rs#L109), [114](../../src/context_projection.rs#L114) | receiver-type-required |
| `native_search_references` | `name.to_owned` | [109](../../src/context_projection.rs#L109), [111](../../src/context_projection.rs#L111) | receiver-type-required |
| `native_search_references` | `references.push` | [110](../../src/context_projection.rs#L110) | receiver-type-required |
| `native_search_references` | `digest.to_owned` | [112](../../src/context_projection.rs#L112) | receiver-type-required |
| `native_search_references` | `catalog_revision.to_owned` | [113](../../src/context_projection.rs#L113) | receiver-type-required |
| `native_search_references` | `Ok` | [120](../../src/context_projection.rs#L120) | external-constructor-callback-or-unresolved |
| `project_provider_context` | `project_provider_context_mode` | [130](../../src/context_projection.rs#L130) | [tekes-worker::context_projection::project_provider_context_mode](../../src/context_projection.rs#L134) |
| `project_provider_context_mode` | `ledger.projection().ok_or` | [141](../../src/context_projection.rs#L141) | receiver-type-required |
| `project_provider_context_mode` | `ledger.projection` | [141](../../src/context_projection.rs#L141) | receiver-type-required |
| `project_provider_context_mode` | `std::collections::BTreeMap::<String, (u64, String)>::new` | [142](../../src/context_projection.rs#L142) | external-constructor-callback-or-unresolved |
| `project_provider_context_mode` | `std::collections::BTreeMap::<String, String>::new` | [143](../../src/context_projection.rs#L143), [154](../../src/context_projection.rs#L154), [160](../../src/context_projection.rs#L160) | external-constructor-callback-or-unresolved |
| `project_provider_context_mode` | `std::collections::BTreeMap::<String, Vec<u64>>::new` | [144](../../src/context_projection.rs#L144) | external-constructor-callback-or-unresolved |
| `project_provider_context_mode` | `std::collections::BTreeMap::<String, Vec<usize>>::new` | [145](../../src/context_projection.rs#L145) | external-constructor-callback-or-unresolved |
| `project_provider_context_mode` | `std::collections::BTreeSet::<String>::new` | [146](../../src/context_projection.rs#L146), [150](../../src/context_projection.rs#L150), [163](../../src/context_projection.rs#L163) | external-constructor-callback-or-unresolved |
| `project_provider_context_mode` | `std::collections::BTreeMap::<String, u64>::new` | [153](../../src/context_projection.rs#L153), [159](../../src/context_projection.rs#L159), [162](../../src/context_projection.rs#L162) | external-constructor-callback-or-unresolved |
| `project_provider_context_mode` | `std::collections::BTreeSet::<u64>::new` | [155](../../src/context_projection.rs#L155), [156](../../src/context_projection.rs#L156), [167](../../src/context_projection.rs#L167) | external-constructor-callback-or-unresolved |
| `project_provider_context_mode` | `std::collections::BTreeMap::<u64, u64>::new` | [157](../../src/context_projection.rs#L157), [158](../../src/context_projection.rs#L158), [363](../../src/context_projection.rs#L363), [408](../../src/context_projection.rs#L408) | external-constructor-callback-or-unresolved |
| `project_provider_context_mode` | `Vec::<u64>::new` | [161](../../src/context_projection.rs#L161) | external-constructor-callback-or-unresolved |
| `project_provider_context_mode` | `projection.events.iter().enumerate` | [169](../../src/context_projection.rs#L169) | receiver-type-required |
| `project_provider_context_mode` | `projection.events.iter` | [169](../../src/context_projection.rs#L169), [451](../../src/context_projection.rs#L451) | receiver-type-required |
| `project_provider_context_mode` | `serde_json::to_value` | [170](../../src/context_projection.rs#L170), [334](../../src/context_projection.rs#L334), [368](../../src/context_projection.rs#L368), [458](../../src/context_projection.rs#L458) | external-constructor-callback-or-unresolved |
| `project_provider_context_mode` | `event.raw` | [170](../../src/context_projection.rs#L170), [334](../../src/context_projection.rs#L334), [368](../../src/context_projection.rs#L368), [458](../../src/context_projection.rs#L458) | receiver-type-required |
| `project_provider_context_mode` | `raw.as_object().ok_or` | [171](../../src/context_projection.rs#L171), [335](../../src/context_projection.rs#L335), [369](../../src/context_projection.rs#L369), [459](../../src/context_projection.rs#L459) | receiver-type-required |
| `project_provider_context_mode` | `raw.as_object` | [171](../../src/context_projection.rs#L171), [335](../../src/context_projection.rs#L335), [369](../../src/context_projection.rs#L369), [459](../../src/context_projection.rs#L459) | receiver-type-required |
| `project_provider_context_mode` | `seqs_from_ranges` | [172](../../src/context_projection.rs#L172), [176](../../src/context_projection.rs#L176), [240](../../src/context_projection.rs#L240), [370](../../src/context_projection.rs#L370) | [tekes-worker::context_projection::seqs_from_ranges](../../src/context_projection.rs#L1195) |
| `project_provider_context_mode` | `object.get` | [172](../../src/context_projection.rs#L172), [176](../../src/context_projection.rs#L176), [222](../../src/context_projection.rs#L222), [240](../../src/context_projection.rs#L240), [338](../../src/context_projection.rs#L338), [370](../../src/context_projection.rs#L370), [506](../../src/context_projection.rs#L506) | receiver-type-required |
| `project_provider_context_mode` | `superseded.insert` | [173](../../src/context_projection.rs#L173) | receiver-type-required |
| `project_provider_context_mode` | `event.kind` | [175](../../src/context_projection.rs#L175), [180](../../src/context_projection.rs#L180), [328](../../src/context_projection.rs#L328), [365](../../src/context_projection.rs#L365), [421](../../src/context_projection.rs#L421), [466](../../src/context_projection.rs#L466), [479](../../src/context_projection.rs#L479), [489](../../src/context_projection.rs#L489), [504](../../src/context_projection.rs#L504), [520](../../src/context_projection.rs#L520), [565](../../src/context_projection.rs#L565), [567](../../src/context_projection.rs#L567), [569](../../src/context_projection.rs#L569) | receiver-type-required |
| `project_provider_context_mode` | `compacted.insert` | [177](../../src/context_projection.rs#L177) | receiver-type-required |
| `project_provider_context_mode` | `event.string_field("id").ok_or("epoch lacks id")?.to_owned` | [182](../../src/context_projection.rs#L182) | receiver-type-required |
| `project_provider_context_mode` | `event.string_field("id").ok_or` | [182](../../src/context_projection.rs#L182) | receiver-type-required |
| `project_provider_context_mode` | `event.string_field` | [182](../../src/context_projection.rs#L182), [269](../../src/context_projection.rs#L269), [270](../../src/context_projection.rs#L270), [389](../../src/context_projection.rs#L389), [430](../../src/context_projection.rs#L430), [489](../../src/context_projection.rs#L489), [543](../../src/context_projection.rs#L543), [636](../../src/context_projection.rs#L636) | receiver-type-required |
| `project_provider_context_mode` | `event                     .string_field("adapter")                     .ok_or("epoch lacks adapter")?                     .to_owned` | [183](../../src/context_projection.rs#L183) | receiver-type-required |
| `project_provider_context_mode` | `event                     .string_field("adapter")                     .ok_or` | [183](../../src/context_projection.rs#L183) | receiver-type-required |
| `project_provider_context_mode` | `event                     .string_field` | [183](../../src/context_projection.rs#L183), [229](../../src/context_projection.rs#L229), [243](../../src/context_projection.rs#L243), [260](../../src/context_projection.rs#L260), [570](../../src/context_projection.rs#L570), [600](../../src/context_projection.rs#L600), [615](../../src/context_projection.rs#L615) | receiver-type-required |
| `project_provider_context_mode` | `epoch_adapters.insert` | [188](../../src/context_projection.rs#L188) | receiver-type-required |
| `project_provider_context_mode` | `event.seq` | [188](../../src/context_projection.rs#L188), [190](../../src/context_projection.rs#L190), [216](../../src/context_projection.rs#L216), [223](../../src/context_projection.rs#L223), [225](../../src/context_projection.rs#L225), [249](../../src/context_projection.rs#L249), [266](../../src/context_projection.rs#L266), [278](../../src/context_projection.rs#L278), [329](../../src/context_projection.rs#L329), [330](../../src/context_projection.rs#L330), [350](../../src/context_projection.rs#L350), [374](../../src/context_projection.rs#L374), [388](../../src/context_projection.rs#L388), [393](../../src/context_projection.rs#L393), [420](../../src/context_projection.rs#L420), [452](../../src/context_projection.rs#L452), [453](../../src/context_projection.rs#L453), [460](../../src/context_projection.rs#L460), [461](../../src/context_projection.rs#L461), [505](../../src/context_projection.rs#L505), [507](../../src/context_projection.rs#L507), [522](../../src/context_projection.rs#L522), [532](../../src/context_projection.rs#L532), [533](../../src/context_projection.rs#L533), [537](../../src/context_projection.rs#L537), [671](../../src/context_projection.rs#L671), [672](../../src/context_projection.rs#L672) | receiver-type-required |
| `project_provider_context_mode` | `Some` | [190](../../src/context_projection.rs#L190), [206](../../src/context_projection.rs#L206), [222](../../src/context_projection.rs#L222), [318](../../src/context_projection.rs#L318), [437](../../src/context_projection.rs#L437), [489](../../src/context_projection.rs#L489), [506](../../src/context_projection.rs#L506), [529](../../src/context_projection.rs#L529), [658](../../src/context_projection.rs#L658), [659](../../src/context_projection.rs#L659) | external-constructor-callback-or-unresolved |
| `project_provider_context_mode` | `object                         .get("pending")                         .and_then(Value::as_object)                         .into_iter()                         .flat_map(&#124;pending&#124; [pending.get("eligible"), pending.get("withheld")])                         .flatten()                         .flat_map(&#124;value&#124; value.as_array().into_iter().flatten())                         .filter_map` | [191](../../src/context_projection.rs#L191) | receiver-type-required |
| `project_provider_context_mode` | `object                         .get("pending")                         .and_then(Value::as_object)                         .into_iter()                         .flat_map(&#124;pending&#124; [pending.get("eligible"), pending.get("withheld")])                         .flatten()                         .flat_map` | [191](../../src/context_projection.rs#L191) | receiver-type-required |
| `project_provider_context_mode` | `object                         .get("pending")                         .and_then(Value::as_object)                         .into_iter()                         .flat_map(&#124;pending&#124; [pending.get("eligible"), pending.get("withheld")])                         .flatten` | [191](../../src/context_projection.rs#L191) | receiver-type-required |
| `project_provider_context_mode` | `object                         .get("pending")                         .and_then(Value::as_object)                         .into_iter()                         .flat_map` | [191](../../src/context_projection.rs#L191) | receiver-type-required |
| `project_provider_context_mode` | `object                         .get("pending")                         .and_then(Value::as_object)                         .into_iter` | [191](../../src/context_projection.rs#L191) | receiver-type-required |
| `project_provider_context_mode` | `object                         .get("pending")                         .and_then` | [191](../../src/context_projection.rs#L191) | receiver-type-required |
| `project_provider_context_mode` | `object                         .get` | [191](../../src/context_projection.rs#L191), [251](../../src/context_projection.rs#L251) | receiver-type-required |
| `project_provider_context_mode` | `pending.get` | [195](../../src/context_projection.rs#L195) | receiver-type-required |
| `project_provider_context_mode` | `value.as_array().into_iter().flatten` | [197](../../src/context_projection.rs#L197) | receiver-type-required |
| `project_provider_context_mode` | `value.as_array().into_iter` | [197](../../src/context_projection.rs#L197) | receiver-type-required |
| `project_provider_context_mode` | `value.as_array` | [197](../../src/context_projection.rs#L197) | receiver-type-required |
| `project_provider_context_mode` | `epoch_pending.insert` | [200](../../src/context_projection.rs#L200) | receiver-type-required |
| `project_provider_context_mode` | `event.turn().ok_or` | [205](../../src/context_projection.rs#L205), [277](../../src/context_projection.rs#L277) | receiver-type-required |
| `project_provider_context_mode` | `event.turn` | [205](../../src/context_projection.rs#L205), [219](../../src/context_projection.rs#L219), [277](../../src/context_projection.rs#L277), [517](../../src/context_projection.rs#L517), [529](../../src/context_projection.rs#L529) | receiver-type-required |
| `project_provider_context_mode` | `object                     .get("trigger")                     .and_then(&#124;trigger&#124; trigger.get("inputs"))                     .and_then(Value::as_array)                     .into_iter()                     .flatten()                     .filter_map` | [207](../../src/context_projection.rs#L207) | receiver-type-required |
| `project_provider_context_mode` | `object                     .get("trigger")                     .and_then(&#124;trigger&#124; trigger.get("inputs"))                     .and_then(Value::as_array)                     .into_iter()                     .flatten` | [207](../../src/context_projection.rs#L207) | receiver-type-required |
| `project_provider_context_mode` | `object                     .get("trigger")                     .and_then(&#124;trigger&#124; trigger.get("inputs"))                     .and_then(Value::as_array)                     .into_iter` | [207](../../src/context_projection.rs#L207) | receiver-type-required |
| `project_provider_context_mode` | `object                     .get("trigger")                     .and_then(&#124;trigger&#124; trigger.get("inputs"))                     .and_then` | [207](../../src/context_projection.rs#L207) | receiver-type-required |
| `project_provider_context_mode` | `object                     .get("trigger")                     .and_then` | [207](../../src/context_projection.rs#L207) | receiver-type-required |
| `project_provider_context_mode` | `object                     .get` | [207](../../src/context_projection.rs#L207) | receiver-type-required |
| `project_provider_context_mode` | `trigger.get` | [209](../../src/context_projection.rs#L209) | receiver-type-required |
| `project_provider_context_mode` | `input_turn.insert` | [215](../../src/context_projection.rs#L215), [225](../../src/context_projection.rs#L225) | receiver-type-required |
| `project_provider_context_mode` | `input_position.insert` | [216](../../src/context_projection.rs#L216) | receiver-type-required |
| `project_provider_context_mode` | `object.get("steer").and_then` | [222](../../src/context_projection.rs#L222), [506](../../src/context_projection.rs#L506) | receiver-type-required |
| `project_provider_context_mode` | `steer_seqs.push` | [223](../../src/context_projection.rs#L223) | receiver-type-required |
| `project_provider_context_mode` | `event                     .string_field("attempt")                     .ok_or("attempt lacks id")?                     .to_owned` | [229](../../src/context_projection.rs#L229) | receiver-type-required |
| `project_provider_context_mode` | `event                     .string_field("attempt")                     .ok_or` | [229](../../src/context_projection.rs#L229), [243](../../src/context_projection.rs#L243), [260](../../src/context_projection.rs#L260), [600](../../src/context_projection.rs#L600), [615](../../src/context_projection.rs#L615) | receiver-type-required |
| `project_provider_context_mode` | `attempt_epoch.insert` | [233](../../src/context_projection.rs#L233) | receiver-type-required |
| `project_provider_context_mode` | `id.clone` | [234](../../src/context_projection.rs#L234) | receiver-type-required |
| `project_provider_context_mode` | `event                         .string_field("epoch")                         .ok_or("attempt lacks epoch")?                         .to_owned` | [235](../../src/context_projection.rs#L235) | receiver-type-required |
| `project_provider_context_mode` | `event                         .string_field("epoch")                         .ok_or` | [235](../../src/context_projection.rs#L235) | receiver-type-required |
| `project_provider_context_mode` | `event                         .string_field` | [235](../../src/context_projection.rs#L235), [281](../../src/context_projection.rs#L281), [289](../../src/context_projection.rs#L289) | receiver-type-required |
| `project_provider_context_mode` | `attempt_admits.insert` | [240](../../src/context_projection.rs#L240) | receiver-type-required |
| `project_provider_context_mode` | `settled_outputs.insert` | [246](../../src/context_projection.rs#L246) | receiver-type-required |
| `project_provider_context_mode` | `attempt.to_owned` | [246](../../src/context_projection.rs#L246), [248](../../src/context_projection.rs#L248), [263](../../src/context_projection.rs#L263), [265](../../src/context_projection.rs#L265), [271](../../src/context_projection.rs#L271), [273](../../src/context_projection.rs#L273) | receiver-type-required |
| `project_provider_context_mode` | `output_positions                     .entry(attempt.to_owned())                     .or_insert` | [247](../../src/context_projection.rs#L247), [264](../../src/context_projection.rs#L264) | receiver-type-required |
| `project_provider_context_mode` | `output_positions                     .entry` | [247](../../src/context_projection.rs#L247), [264](../../src/context_projection.rs#L264) | receiver-type-required |
| `project_provider_context_mode` | `attempt_epoch.get(attempt).is_some_and` | [250](../../src/context_projection.rs#L250) | receiver-type-required |
| `project_provider_context_mode` | `attempt_epoch.get` | [250](../../src/context_projection.rs#L250), [308](../../src/context_projection.rs#L308) | receiver-type-required |
| `project_provider_context_mode` | `object                         .get("continuation")                         .and_then(&#124;continuation&#124; continuation.get("id"))                         .and_then(Value::as_str)                         .map(str::to_owned)                         .or` | [251](../../src/context_projection.rs#L251) | receiver-type-required |
| `project_provider_context_mode` | `object                         .get("continuation")                         .and_then(&#124;continuation&#124; continuation.get("id"))                         .and_then(Value::as_str)                         .map` | [251](../../src/context_projection.rs#L251) | receiver-type-required |
| `project_provider_context_mode` | `object                         .get("continuation")                         .and_then(&#124;continuation&#124; continuation.get("id"))                         .and_then` | [251](../../src/context_projection.rs#L251) | receiver-type-required |
| `project_provider_context_mode` | `object                         .get("continuation")                         .and_then` | [251](../../src/context_projection.rs#L251) | receiver-type-required |
| `project_provider_context_mode` | `continuation.get` | [253](../../src/context_projection.rs#L253) | receiver-type-required |
| `project_provider_context_mode` | `object.contains_key` | [259](../../src/context_projection.rs#L259), [467](../../src/context_projection.rs#L467) | receiver-type-required |
| `project_provider_context_mode` | `partial_carriers.insert` | [263](../../src/context_projection.rs#L263) | receiver-type-required |
| `project_provider_context_mode` | `event.string_field("call").ok_or` | [269](../../src/context_projection.rs#L269), [636](../../src/context_projection.rs#L636) | receiver-type-required |
| `project_provider_context_mode` | `call_attempts.insert` | [271](../../src/context_projection.rs#L271) | receiver-type-required |
| `project_provider_context_mode` | `call.to_owned` | [271](../../src/context_projection.rs#L271), [277](../../src/context_projection.rs#L277), [278](../../src/context_projection.rs#L278), [280](../../src/context_projection.rs#L280) | receiver-type-required |
| `project_provider_context_mode` | `attempt_tool_calls                         .entry(attempt.to_owned())                         .or_default()                         .push` | [272](../../src/context_projection.rs#L272) | receiver-type-required |
| `project_provider_context_mode` | `attempt_tool_calls                         .entry(attempt.to_owned())                         .or_default` | [272](../../src/context_projection.rs#L272) | receiver-type-required |
| `project_provider_context_mode` | `attempt_tool_calls                         .entry` | [272](../../src/context_projection.rs#L272) | receiver-type-required |
| `project_provider_context_mode` | `call_turn.insert` | [277](../../src/context_projection.rs#L277) | receiver-type-required |
| `project_provider_context_mode` | `call_seqs.insert` | [278](../../src/context_projection.rs#L278) | receiver-type-required |
| `project_provider_context_mode` | `call_name.insert` | [279](../../src/context_projection.rs#L279) | receiver-type-required |
| `project_provider_context_mode` | `event                         .string_field("name")                         .ok_or("tool_call lacks name")?                         .to_owned` | [281](../../src/context_projection.rs#L281) | receiver-type-required |
| `project_provider_context_mode` | `event                         .string_field("name")                         .ok_or` | [281](../../src/context_projection.rs#L281) | receiver-type-required |
| `project_provider_context_mode` | `spawned_calls.insert` | [288](../../src/context_projection.rs#L288) | receiver-type-required |
| `project_provider_context_mode` | `event                         .string_field("call")                         .ok_or("spawn lacks call")?                         .to_owned` | [289](../../src/context_projection.rs#L289) | receiver-type-required |
| `project_provider_context_mode` | `event                         .string_field("call")                         .ok_or` | [289](../../src/context_projection.rs#L289) | receiver-type-required |
| `project_provider_context_mode` | `attempt_admits         .iter()         .filter(&#124;(attempt, _)&#124; settled_outputs.contains(*attempt))         .flat_map(&#124;(_, seqs)&#124; seqs.iter().copied())         .collect::<std::collections::BTreeSet<_>>` | [299](../../src/context_projection.rs#L299) | receiver-type-required |
| `project_provider_context_mode` | `attempt_admits         .iter()         .filter(&#124;(attempt, _)&#124; settled_outputs.contains(*attempt))         .flat_map` | [299](../../src/context_projection.rs#L299) | receiver-type-required |
| `project_provider_context_mode` | `attempt_admits         .iter()         .filter` | [299](../../src/context_projection.rs#L299), [304](../../src/context_projection.rs#L304) | receiver-type-required |
| `project_provider_context_mode` | `attempt_admits         .iter` | [299](../../src/context_projection.rs#L299), [304](../../src/context_projection.rs#L304) | receiver-type-required |
| `project_provider_context_mode` | `settled_outputs.contains` | [301](../../src/context_projection.rs#L301), [307](../../src/context_projection.rs#L307), [544](../../src/context_projection.rs#L544) | receiver-type-required |
| `project_provider_context_mode` | `seqs.iter().copied` | [302](../../src/context_projection.rs#L302), [310](../../src/context_projection.rs#L310) | receiver-type-required |
| `project_provider_context_mode` | `seqs.iter` | [302](../../src/context_projection.rs#L302), [310](../../src/context_projection.rs#L310) | receiver-type-required |
| `project_provider_context_mode` | `attempt_admits         .iter()         .filter(&#124;(attempt, _)&#124; {             settled_outputs.contains(*attempt)                 && attempt_epoch.get(*attempt).is_some_and(&#124;id&#124; id == epoch_id)         })         .flat_map(&#124;(_, seqs)&#124; seqs.iter().copied())         .collect::<std::collections::BTreeSet<_>>` | [304](../../src/context_projection.rs#L304) | receiver-type-required |
| `project_provider_context_mode` | `attempt_admits         .iter()         .filter(&#124;(attempt, _)&#124; {             settled_outputs.contains(*attempt)                 && attempt_epoch.get(*attempt).is_some_and(&#124;id&#124; id == epoch_id)         })         .flat_map` | [304](../../src/context_projection.rs#L304) | receiver-type-required |
| `project_provider_context_mode` | `attempt_epoch.get(*attempt).is_some_and` | [308](../../src/context_projection.rs#L308) | receiver-type-required |
| `project_provider_context_mode` | `dialect.server_managed` | [312](../../src/context_projection.rs#L312) | receiver-type-required |
| `project_provider_context_mode` | `continuation_id.is_some` | [313](../../src/context_projection.rs#L313) | receiver-type-required |
| `project_provider_context_mode` | `epoch_seq.ok_or` | [314](../../src/context_projection.rs#L314) | receiver-type-required |
| `project_provider_context_mode` | `epoch_adapters         .get(epoch_id)         .map` | [315](../../src/context_projection.rs#L315) | receiver-type-required |
| `project_provider_context_mode` | `epoch_adapters         .get` | [315](../../src/context_projection.rs#L315) | receiver-type-required |
| `project_provider_context_mode` | `adapter.as_str` | [317](../../src/context_projection.rs#L317) | receiver-type-required |
| `project_provider_context_mode` | `dialect.as_str` | [318](../../src/context_projection.rs#L318) | receiver-type-required |
| `project_provider_context_mode` | `Err` | [320](../../src/context_projection.rs#L320) | external-constructor-callback-or-unresolved |
| `project_provider_context_mode` | `"active epoch adapter does not match active dialect".into` | [320](../../src/context_projection.rs#L320) | receiver-type-required |
| `project_provider_context_mode` | `Vec::new` | [322](../../src/context_projection.rs#L322), [352](../../src/context_projection.rs#L352) | external-constructor-callback-or-unresolved |
| `project_provider_context_mode` | `items.extend` | [324](../../src/context_projection.rs#L324) | receiver-type-required |
| `project_provider_context_mode` | `seed_provider_items` | [324](../../src/context_projection.rs#L324) | [tekes-worker::context_projection::seed_provider_items](../../src/context_projection.rs#L692) |
| `project_provider_context_mode` | `superseded.contains` | [329](../../src/context_projection.rs#L329), [412](../../src/context_projection.rs#L412), [420](../../src/context_projection.rs#L420), [461](../../src/context_projection.rs#L461), [556](../../src/context_projection.rs#L556) | receiver-type-required |
| `project_provider_context_mode` | `compacted.contains` | [330](../../src/context_projection.rs#L330), [461](../../src/context_projection.rs#L461), [557](../../src/context_projection.rs#L557) | receiver-type-required |
| `project_provider_context_mode` | `materialize_string` | [336](../../src/context_projection.rs#L336) | [tekes-worker::context_projection::materialize_string](../../src/context_projection.rs#L1184) |
| `project_provider_context_mode` | `object.get("summary").ok_or` | [338](../../src/context_projection.rs#L338) | receiver-type-required |
| `project_provider_context_mode` | `items.push` | [340](../../src/context_projection.rs#L340), [679](../../src/context_projection.rs#L679) | receiver-type-required |
| `project_provider_context_mode` | `ijson` | [340](../../src/context_projection.rs#L340), [679](../../src/context_projection.rs#L679) | external-constructor-callback-or-unresolved |
| `project_provider_context_mode` | `projection         .events         .partition_point` | [348](../../src/context_projection.rs#L348) | receiver-type-required |
| `project_provider_context_mode` | `compaction_anchor_sequences` | [351](../../src/context_projection.rs#L351) | external-constructor-callback-or-unresolved |
| `project_provider_context_mode` | `seqs_from_ranges(object.get("supersedes"))?             .into_iter()             .max` | [370](../../src/context_projection.rs#L370) | receiver-type-required |
| `project_provider_context_mode` | `seqs_from_ranges(object.get("supersedes"))?             .into_iter` | [370](../../src/context_projection.rs#L370) | receiver-type-required |
| `project_provider_context_mode` | `replaced_result.insert` | [374](../../src/context_projection.rs#L374) | receiver-type-required |
| `project_provider_context_mode` | `replaced_result.get` | [379](../../src/context_projection.rs#L379) | receiver-type-required |
| `project_provider_context_mode` | `render_anchor` | [388](../../src/context_projection.rs#L388), [393](../../src/context_projection.rs#L393) | external-constructor-callback-or-unresolved |
| `project_provider_context_mode` | `output_positions.get` | [389](../../src/context_projection.rs#L389), [435](../../src/context_projection.rs#L435) | receiver-type-required |
| `project_provider_context_mode` | `call_attempts.get` | [389](../../src/context_projection.rs#L389) | receiver-type-required |
| `project_provider_context_mode` | `(*output > anchor).then_some` | [390](../../src/context_projection.rs#L390) | receiver-type-required |
| `project_provider_context_mode` | `input_position.get` | [394](../../src/context_projection.rs#L394) | receiver-type-required |
| `project_provider_context_mode` | `deferred_result_position` | [396](../../src/context_projection.rs#L396) | external-constructor-callback-or-unresolved |
| `project_provider_context_mode` | `steer_seqs         .iter()         .copied()         .filter(&#124;seq&#124; !superseded.contains(seq) && !input_position.contains_key(seq))         .collect::<Vec<_>>` | [409](../../src/context_projection.rs#L409) | receiver-type-required |
| `project_provider_context_mode` | `steer_seqs         .iter()         .copied()         .filter` | [409](../../src/context_projection.rs#L409) | receiver-type-required |
| `project_provider_context_mode` | `steer_seqs         .iter()         .copied` | [409](../../src/context_projection.rs#L409) | receiver-type-required |
| `project_provider_context_mode` | `steer_seqs         .iter` | [409](../../src/context_projection.rs#L409) | receiver-type-required |
| `project_provider_context_mode` | `input_position.contains_key` | [412](../../src/context_projection.rs#L412) | receiver-type-required |
| `project_provider_context_mode` | `steers.is_empty` | [414](../../src/context_projection.rs#L414) | receiver-type-required |
| `project_provider_context_mode` | `projection             .events             .iter()             .filter(&#124;event&#124; {                 !superseded.contains(&event.seq())                     && match event.kind() {                         EventKind::ChildResult => true,                         EventKind::ToolResult => event                             .string_field("call")                             .is_some_and(&#124;call&#124; !spawned_calls.contains(call)),                         _ => false,                     }             })             .filter_map(&#124;event&#124; {                 let call = event.string_field("call")?;                 // An attempt's sealed output carries its calls; before one                 // exists the call renders at its own event.                 let call_position = call_attempts                     .get(call)                     .and_then(&#124;attempt&#124; output_positions.get(attempt))                     .or_else(&#124;&#124; call_seqs.get(call))?;                 Some((*call_position, base_key(event).0))             })             .collect::<Vec<_>>` | [416](../../src/context_projection.rs#L416) | receiver-type-required |
| `project_provider_context_mode` | `projection             .events             .iter()             .filter(&#124;event&#124; {                 !superseded.contains(&event.seq())                     && match event.kind() {                         EventKind::ChildResult => true,                         EventKind::ToolResult => event                             .string_field("call")                             .is_some_and(&#124;call&#124; !spawned_calls.contains(call)),                         _ => false,                     }             })             .filter_map` | [416](../../src/context_projection.rs#L416) | receiver-type-required |
| `project_provider_context_mode` | `projection             .events             .iter()             .filter` | [416](../../src/context_projection.rs#L416) | receiver-type-required |
| `project_provider_context_mode` | `projection             .events             .iter` | [416](../../src/context_projection.rs#L416) | receiver-type-required |
| `project_provider_context_mode` | `event                             .string_field("call")                             .is_some_and` | [423](../../src/context_projection.rs#L423) | receiver-type-required |
| `project_provider_context_mode` | `event                             .string_field` | [423](../../src/context_projection.rs#L423) | receiver-type-required |
| `project_provider_context_mode` | `spawned_calls.contains` | [425](../../src/context_projection.rs#L425), [482](../../src/context_projection.rs#L482) | receiver-type-required |
| `project_provider_context_mode` | `call_attempts                     .get(call)                     .and_then(&#124;attempt&#124; output_positions.get(attempt))                     .or_else` | [433](../../src/context_projection.rs#L433) | receiver-type-required |
| `project_provider_context_mode` | `call_attempts                     .get(call)                     .and_then` | [433](../../src/context_projection.rs#L433) | receiver-type-required |
| `project_provider_context_mode` | `call_attempts                     .get` | [433](../../src/context_projection.rs#L433), [637](../../src/context_projection.rs#L637) | receiver-type-required |
| `project_provider_context_mode` | `call_seqs.get` | [436](../../src/context_projection.rs#L436) | receiver-type-required |
| `project_provider_context_mode` | `base_key` | [437](../../src/context_projection.rs#L437), [454](../../src/context_projection.rs#L454) | external-constructor-callback-or-unresolved |
| `project_provider_context_mode` | `spans                 .iter()                 .filter(&#124;(call, result)&#124; *call < steer && steer < *result)                 .map(&#124;(_, result)&#124; *result)                 .max` | [441](../../src/context_projection.rs#L441) | receiver-type-required |
| `project_provider_context_mode` | `spans                 .iter()                 .filter(&#124;(call, result)&#124; *call < steer && steer < *result)                 .map` | [441](../../src/context_projection.rs#L441) | receiver-type-required |
| `project_provider_context_mode` | `spans                 .iter()                 .filter` | [441](../../src/context_projection.rs#L441) | receiver-type-required |
| `project_provider_context_mode` | `spans                 .iter` | [441](../../src/context_projection.rs#L441) | receiver-type-required |
| `project_provider_context_mode` | `steer_anchor.insert` | [447](../../src/context_projection.rs#L447) | receiver-type-required |
| `project_provider_context_mode` | `projection.events.iter().collect::<Vec<_>>` | [451](../../src/context_projection.rs#L451) | receiver-type-required |
| `project_provider_context_mode` | `ordered_events.sort_by_key` | [452](../../src/context_projection.rs#L452) | receiver-type-required |
| `project_provider_context_mode` | `steer_anchor.get` | [452](../../src/context_projection.rs#L452) | receiver-type-required |
| `project_provider_context_mode` | `Vec::<(RenderedItemOrigin, Value)>::new` | [456](../../src/context_projection.rs#L456) | external-constructor-callback-or-unresolved |
| `project_provider_context_mode` | `semantic_anchors.contains` | [460](../../src/context_projection.rs#L460), [557](../../src/context_projection.rs#L557) | receiver-type-required |
| `project_provider_context_mode` | `event                 .string_field("attempt")                 .is_some_and` | [468](../../src/context_projection.rs#L468) | receiver-type-required |
| `project_provider_context_mode` | `event                 .string_field` | [468](../../src/context_projection.rs#L468), [480](../../src/context_projection.rs#L480) | receiver-type-required |
| `project_provider_context_mode` | `partial_carriers.contains` | [470](../../src/context_projection.rs#L470), [544](../../src/context_projection.rs#L544) | receiver-type-required |
| `project_provider_context_mode` | `event                 .string_field("call")                 .is_some_and` | [480](../../src/context_projection.rs#L480) | receiver-type-required |
| `project_provider_context_mode` | `input_turn.get(&event.seq()).is_some_and` | [505](../../src/context_projection.rs#L505) | receiver-type-required |
| `project_provider_context_mode` | `input_turn.get` | [505](../../src/context_projection.rs#L505) | receiver-type-required |
| `project_provider_context_mode` | `admitted_all.contains` | [507](../../src/context_projection.rs#L507) | receiver-type-required |
| `project_provider_context_mode` | `object                 .get("call")                 .and_then(Value::as_str)                 .and_then(&#124;call&#124; call_turn.get(call))                 .is_some_and` | [512](../../src/context_projection.rs#L512), [524](../../src/context_projection.rs#L524) | receiver-type-required |
| `project_provider_context_mode` | `object                 .get("call")                 .and_then(Value::as_str)                 .and_then` | [512](../../src/context_projection.rs#L512), [524](../../src/context_projection.rs#L524) | receiver-type-required |
| `project_provider_context_mode` | `object                 .get("call")                 .and_then` | [512](../../src/context_projection.rs#L512), [524](../../src/context_projection.rs#L524) | receiver-type-required |
| `project_provider_context_mode` | `object                 .get` | [512](../../src/context_projection.rs#L512), [524](../../src/context_projection.rs#L524) | receiver-type-required |
| `project_provider_context_mode` | `call_turn.get` | [515](../../src/context_projection.rs#L515), [527](../../src/context_projection.rs#L527) | receiver-type-required |
| `project_provider_context_mode` | `event.turn().is_none_or` | [517](../../src/context_projection.rs#L517) | receiver-type-required |
| `project_provider_context_mode` | `input_turn                 .get(&event.seq())                 .is_some_and` | [521](../../src/context_projection.rs#L521) | receiver-type-required |
| `project_provider_context_mode` | `input_turn                 .get` | [521](../../src/context_projection.rs#L521) | receiver-type-required |
| `project_provider_context_mode` | `epoch_pending.contains` | [533](../../src/context_projection.rs#L533) | receiver-type-required |
| `project_provider_context_mode` | `admitted.contains` | [537](../../src/context_projection.rs#L537), [671](../../src/context_projection.rs#L671) | receiver-type-required |
| `project_provider_context_mode` | `event.string_field("attempt").is_some_and` | [543](../../src/context_projection.rs#L543) | receiver-type-required |
| `project_provider_context_mode` | `attempt_tool_calls                 .get(attempt)                 .into_iter()                 .flatten()                 .map(&#124;&idx&#124; &projection.events[idx])                 .filter(&#124;tc&#124; {                     !superseded.contains(&tc.seq())                         && (!compacted.contains(&tc.seq()) &#124;&#124; semantic_anchors.contains(&tc.seq()))                         && matches!(                             tc.effective_visibility(),                             Visibility::Model &#124; Visibility::DialectDependent                         )                 })                 .collect::<Vec<_>>` | [550](../../src/context_projection.rs#L550) | receiver-type-required |
| `project_provider_context_mode` | `attempt_tool_calls                 .get(attempt)                 .into_iter()                 .flatten()                 .map(&#124;&idx&#124; &projection.events[idx])                 .filter` | [550](../../src/context_projection.rs#L550) | receiver-type-required |
| `project_provider_context_mode` | `attempt_tool_calls                 .get(attempt)                 .into_iter()                 .flatten()                 .map` | [550](../../src/context_projection.rs#L550) | receiver-type-required |
| `project_provider_context_mode` | `attempt_tool_calls                 .get(attempt)                 .into_iter()                 .flatten` | [550](../../src/context_projection.rs#L550) | receiver-type-required |
| `project_provider_context_mode` | `attempt_tool_calls                 .get(attempt)                 .into_iter` | [550](../../src/context_projection.rs#L550) | receiver-type-required |
| `project_provider_context_mode` | `attempt_tool_calls                 .get` | [550](../../src/context_projection.rs#L550) | receiver-type-required |
| `project_provider_context_mode` | `tc.seq` | [556](../../src/context_projection.rs#L556), [557](../../src/context_projection.rs#L557) | receiver-type-required |
| `project_provider_context_mode` | `event.kind().as_str` | [569](../../src/context_projection.rs#L569) | receiver-type-required |
| `project_provider_context_mode` | `event                     .string_field("attempt")                     .ok_or_else` | [570](../../src/context_projection.rs#L570) | receiver-type-required |
| `project_provider_context_mode` | `resolve_attempt_provenance` | [573](../../src/context_projection.rs#L573), [603](../../src/context_projection.rs#L603), [618](../../src/context_projection.rs#L618), [640](../../src/context_projection.rs#L640) | [tekes-worker::context_projection::resolve_attempt_provenance](../../src/context_projection.rs#L825) |
| `project_provider_context_mode` | `live_attempt_calls` | [582](../../src/context_projection.rs#L582) | external-constructor-callback-or-unresolved |
| `project_provider_context_mode` | `render_portable_attempt_assistant` | [583](../../src/context_projection.rs#L583) | [tekes-worker::context_projection::render_portable_attempt_assistant](../../src/context_projection.rs#L910) |
| `project_provider_context_mode` | `EventRender::Portable` | [592](../../src/context_projection.rs#L592), [626](../../src/context_projection.rs#L626), [648](../../src/context_projection.rs#L648) | external-constructor-callback-or-unresolved |
| `project_provider_context_mode` | `call_attempts                     .get(call)                     .ok_or` | [637](../../src/context_projection.rs#L637) | receiver-type-required |
| `project_provider_context_mode` | `render_tool_outcome_item` | [650](../../src/context_projection.rs#L650) | [tekes-worker::context_projection::render_tool_outcome_item](../../src/context_projection.rs#L988) |
| `project_provider_context_mode` | `render_event_item(ledger, event, object, &call_name, dialect)?.ok_or_else` | [661](../../src/context_projection.rs#L661) | receiver-type-required |
| `project_provider_context_mode` | `render_event_item` | [661](../../src/context_projection.rs#L661) | [tekes-worker::context_projection::render_event_item](../../src/context_projection.rs#L1068) |
| `project_provider_context_mode` | `admits.push` | [672](../../src/context_projection.rs#L672) | receiver-type-required |
| `project_provider_context_mode` | `push_rendered_item` | [675](../../src/context_projection.rs#L675) | [tekes-worker::context_projection::push_rendered_item](../../src/context_projection.rs#L1048) |
| `project_provider_context_mode` | `admits.sort_unstable` | [681](../../src/context_projection.rs#L681) | receiver-type-required |
| `project_provider_context_mode` | `admits.dedup` | [682](../../src/context_projection.rs#L682) | receiver-type-required |
| `project_provider_context_mode` | `Ok` | [683](../../src/context_projection.rs#L683) | external-constructor-callback-or-unresolved |
| `project_provider_context_mode` | `incremental_continuation             .then_some(continuation_id)             .flatten` | [686](../../src/context_projection.rs#L686) | receiver-type-required |
| `project_provider_context_mode` | `incremental_continuation             .then_some` | [686](../../src/context_projection.rs#L686) | receiver-type-required |
| `seed_provider_items` | `ledger.projection().ok_or` | [695](../../src/context_projection.rs#L695) | receiver-type-required |
| `seed_provider_items` | `ledger.projection` | [695](../../src/context_projection.rs#L695) | receiver-type-required |
| `seed_provider_items` | `projection.events.first` | [696](../../src/context_projection.rs#L696) | receiver-type-required |
| `seed_provider_items` | `Ok` | [697](../../src/context_projection.rs#L697), [701](../../src/context_projection.rs#L701), [792](../../src/context_projection.rs#L792) | external-constructor-callback-or-unresolved |
| `seed_provider_items` | `Vec::new` | [697](../../src/context_projection.rs#L697), [701](../../src/context_projection.rs#L701), [705](../../src/context_projection.rs#L705) | external-constructor-callback-or-unresolved |
| `seed_provider_items` | `serde_json::to_value` | [699](../../src/context_projection.rs#L699), [718](../../src/context_projection.rs#L718) | external-constructor-callback-or-unresolved |
| `seed_provider_items` | `genesis.raw` | [699](../../src/context_projection.rs#L699) | receiver-type-required |
| `seed_provider_items` | `raw.pointer("/seed/snapshot/asset").and_then` | [700](../../src/context_projection.rs#L700) | receiver-type-required |
| `seed_provider_items` | `raw.pointer` | [700](../../src/context_projection.rs#L700) | receiver-type-required |
| `seed_provider_items` | `ledger.path().parent().ok_or` | [703](../../src/context_projection.rs#L703) | receiver-type-required |
| `seed_provider_items` | `ledger.path().parent` | [703](../../src/context_projection.rs#L703) | receiver-type-required |
| `seed_provider_items` | `ledger.path` | [703](../../src/context_projection.rs#L703) | receiver-type-required |
| `seed_provider_items` | `store::AssetStore::new(folder.join("assets"))?.read_verified` | [704](../../src/context_projection.rs#L704) | receiver-type-required |
| `seed_provider_items` | `store::AssetStore::new` | [704](../../src/context_projection.rs#L704) | [store::asset::AssetStore::new](../../../store/src/asset.rs#L27) |
| `seed_provider_items` | `folder.join` | [704](../../src/context_projection.rs#L704) | receiver-type-required |
| `seed_provider_items` | `bytes.split_inclusive` | [706](../../src/context_projection.rs#L706) | receiver-type-required |
| `seed_provider_items` | `line.strip_suffix(b"\n").ok_or` | [707](../../src/context_projection.rs#L707) | receiver-type-required |
| `seed_provider_items` | `line.strip_suffix` | [707](../../src/context_projection.rs#L707) | receiver-type-required |
| `seed_provider_items` | `canonical.is_empty` | [708](../../src/context_projection.rs#L708) | receiver-type-required |
| `seed_provider_items` | `Err` | [709](../../src/context_projection.rs#L709), [783](../../src/context_projection.rs#L783) | external-constructor-callback-or-unresolved |
| `seed_provider_items` | `"seed snapshot has an empty line".into` | [709](../../src/context_projection.rs#L709) | receiver-type-required |
| `seed_provider_items` | `Event::decode_canonical` | [711](../../src/context_projection.rs#L711) | external-constructor-callback-or-unresolved |
| `seed_provider_items` | `event.raw` | [718](../../src/context_projection.rs#L718) | receiver-type-required |
| `seed_provider_items` | `raw.as_object().ok_or` | [719](../../src/context_projection.rs#L719) | receiver-type-required |
| `seed_provider_items` | `raw.as_object` | [719](../../src/context_projection.rs#L719) | receiver-type-required |
| `seed_provider_items` | `event.kind` | [720](../../src/context_projection.rs#L720) | receiver-type-required |
| `seed_provider_items` | `event                     .string_field("call")                     .ok_or` | [734](../../src/context_projection.rs#L734) | receiver-type-required |
| `seed_provider_items` | `event                     .string_field` | [734](../../src/context_projection.rs#L734) | receiver-type-required |
| `seed_provider_items` | `object                     .get("outcome")                     .ok_or` | [737](../../src/context_projection.rs#L737) | receiver-type-required |
| `seed_provider_items` | `object                     .get` | [737](../../src/context_projection.rs#L737), [759](../../src/context_projection.rs#L759) | receiver-type-required |
| `seed_provider_items` | `event.string_field` | [758](../../src/context_projection.rs#L758) | receiver-type-required |
| `seed_provider_items` | `Some` | [758](../../src/context_projection.rs#L758) | external-constructor-callback-or-unresolved |
| `seed_provider_items` | `object                     .get("payload")                     .and_then(Value::as_object)                     .ok_or` | [759](../../src/context_projection.rs#L759) | receiver-type-required |
| `seed_provider_items` | `object                     .get("payload")                     .and_then` | [759](../../src/context_projection.rs#L759) | receiver-type-required |
| `seed_provider_items` | `format!(                     "model-visible seed kind {} has no provider projection",                     other.as_str()                 )                 .into` | [783](../../src/context_projection.rs#L783) | receiver-type-required |
| `seed_provider_items` | `items.push` | [790](../../src/context_projection.rs#L790) | receiver-type-required |
| `seed_provider_items` | `ijson` | [790](../../src/context_projection.rs#L790) | external-constructor-callback-or-unresolved |
| `provider_wire_call_id` | `ledger         .projection()         .and_then(&#124;projection&#124; {             projection.events.iter().find(&#124;event&#124; {                 *event.kind() == EventKind::ToolCall && event.string_field("call") == Some(call)             })         })         .and_then(&#124;event&#124; event.string_field("provider_call"))         .unwrap_or` | [796](../../src/context_projection.rs#L796) | receiver-type-required |
| `provider_wire_call_id` | `ledger         .projection()         .and_then(&#124;projection&#124; {             projection.events.iter().find(&#124;event&#124; {                 *event.kind() == EventKind::ToolCall && event.string_field("call") == Some(call)             })         })         .and_then` | [796](../../src/context_projection.rs#L796) | receiver-type-required |
| `provider_wire_call_id` | `ledger         .projection()         .and_then` | [796](../../src/context_projection.rs#L796) | receiver-type-required |
| `provider_wire_call_id` | `ledger         .projection` | [796](../../src/context_projection.rs#L796) | receiver-type-required |
| `provider_wire_call_id` | `projection.events.iter().find` | [799](../../src/context_projection.rs#L799) | receiver-type-required |
| `provider_wire_call_id` | `projection.events.iter` | [799](../../src/context_projection.rs#L799) | receiver-type-required |
| `provider_wire_call_id` | `event.kind` | [800](../../src/context_projection.rs#L800) | receiver-type-required |
| `provider_wire_call_id` | `event.string_field` | [800](../../src/context_projection.rs#L800), [803](../../src/context_projection.rs#L803) | receiver-type-required |
| `provider_wire_call_id` | `Some` | [800](../../src/context_projection.rs#L800) | external-constructor-callback-or-unresolved |
| `resolve_attempt_provenance` | `attempt_epoch         .get(attempt)         .ok_or` | [832](../../src/context_projection.rs#L832) | receiver-type-required |
| `resolve_attempt_provenance` | `attempt_epoch         .get` | [832](../../src/context_projection.rs#L832) | receiver-type-required |
| `resolve_attempt_provenance` | `epoch_adapters         .get(source_epoch_id)         .ok_or` | [835](../../src/context_projection.rs#L835) | receiver-type-required |
| `resolve_attempt_provenance` | `epoch_adapters         .get` | [835](../../src/context_projection.rs#L835) | receiver-type-required |
| `resolve_attempt_provenance` | `active_dialect.as_str` | [838](../../src/context_projection.rs#L838) | receiver-type-required |
| `resolve_attempt_provenance` | `Ok` | [839](../../src/context_projection.rs#L839), [846](../../src/context_projection.rs#L846) | external-constructor-callback-or-unresolved |
| `resolve_attempt_provenance` | `Err` | [842](../../src/context_projection.rs#L842) | external-constructor-callback-or-unresolved |
| `resolve_attempt_provenance` | `"sealed carrier adapter disagrees with the active epoch".into` | [842](../../src/context_projection.rs#L842) | receiver-type-required |
| `resolve_attempt_provenance` | `DialectId::from_str(source_adapter).map_err` | [845](../../src/context_projection.rs#L845) | receiver-type-required |
| `resolve_attempt_provenance` | `DialectId::from_str` | [845](../../src/context_projection.rs#L845) | external-constructor-callback-or-unresolved |
| `resolve_attempt_provenance` | `AttemptProvenance::CrossProtocol` | [846](../../src/context_projection.rs#L846) | external-constructor-callback-or-unresolved |
| `verify_sealed_carrier` | `object         .get("sealed")         .and_then(Value::as_object)         .ok_or_else` | [856](../../src/context_projection.rs#L856) | receiver-type-required |
| `verify_sealed_carrier` | `object         .get("sealed")         .and_then` | [856](../../src/context_projection.rs#L856) | receiver-type-required |
| `verify_sealed_carrier` | `object         .get` | [856](../../src/context_projection.rs#L856) | receiver-type-required |
| `verify_sealed_carrier` | `sealed.get("version").and_then` | [860](../../src/context_projection.rs#L860) | receiver-type-required |
| `verify_sealed_carrier` | `sealed.get` | [860](../../src/context_projection.rs#L860), [861](../../src/context_projection.rs#L861) | receiver-type-required |
| `verify_sealed_carrier` | `Some` | [860](../../src/context_projection.rs#L860), [861](../../src/context_projection.rs#L861) | external-constructor-callback-or-unresolved |
| `verify_sealed_carrier` | `sealed.get("adapter").and_then` | [861](../../src/context_projection.rs#L861) | receiver-type-required |
| `verify_sealed_carrier` | `expected_dialect.as_str` | [861](../../src/context_projection.rs#L861) | receiver-type-required |
| `verify_sealed_carrier` | `Err` | [863](../../src/context_projection.rs#L863) | external-constructor-callback-or-unresolved |
| `verify_sealed_carrier` | `mismatch_message.to_owned().into` | [863](../../src/context_projection.rs#L863) | receiver-type-required |
| `verify_sealed_carrier` | `mismatch_message.to_owned` | [863](../../src/context_projection.rs#L863) | receiver-type-required |
| `verify_sealed_carrier` | `materialize_string` | [865](../../src/context_projection.rs#L865) | [tekes-worker::context_projection::materialize_string](../../src/context_projection.rs#L1184) |
| `verify_sealed_carrier` | `sealed             .get("fragments")             .ok_or` | [867](../../src/context_projection.rs#L867) | receiver-type-required |
| `verify_sealed_carrier` | `sealed             .get` | [867](../../src/context_projection.rs#L867) | receiver-type-required |
| `verify_sealed_carrier` | `serde_json::to_value` | [871](../../src/context_projection.rs#L871) | external-constructor-callback-or-unresolved |
| `verify_sealed_carrier` | `IJsonValue::parse` | [871](../../src/context_projection.rs#L871) | external-constructor-callback-or-unresolved |
| `verify_sealed_carrier` | `fragments.as_bytes` | [871](../../src/context_projection.rs#L871) | receiver-type-required |
| `verify_sealed_carrier` | `Ok` | [872](../../src/context_projection.rs#L872) | external-constructor-callback-or-unresolved |
| `render_sealed_carrier` | `verify_sealed_carrier` | [884](../../src/context_projection.rs#L884) | [tekes-worker::context_projection::verify_sealed_carrier](../../src/context_projection.rs#L849) |
| `render_sealed_carrier` | `Ok` | [885](../../src/context_projection.rs#L885) | external-constructor-callback-or-unresolved |
| `tool_call_block` | `if use_wire_call_id {         event             .string_field("provider_call")             .or_else(&#124;&#124; event.string_field("call"))     } else {         event.string_field("call")     }     .ok_or` | [894](../../src/context_projection.rs#L894) | receiver-type-required |
| `tool_call_block` | `event             .string_field("provider_call")             .or_else` | [895](../../src/context_projection.rs#L895) | receiver-type-required |
| `tool_call_block` | `event             .string_field` | [895](../../src/context_projection.rs#L895) | receiver-type-required |
| `tool_call_block` | `event.string_field` | [897](../../src/context_projection.rs#L897), [899](../../src/context_projection.rs#L899) | receiver-type-required |
| `tool_call_block` | `Ok` | [902](../../src/context_projection.rs#L902) | external-constructor-callback-or-unresolved |
| `render_portable_attempt_assistant` | `verify_sealed_carrier` | [921](../../src/context_projection.rs#L921) | [tekes-worker::context_projection::verify_sealed_carrier](../../src/context_projection.rs#L849) |
| `render_portable_attempt_assistant` | `attempt_call_events         .iter()         .filter_map(&#124;tc&#124; tc.string_field("call"))         .map(str::to_owned)         .collect::<BTreeSet<_>>` | [922](../../src/context_projection.rs#L922) | receiver-type-required |
| `render_portable_attempt_assistant` | `attempt_call_events         .iter()         .filter_map(&#124;tc&#124; tc.string_field("call"))         .map` | [922](../../src/context_projection.rs#L922) | receiver-type-required |
| `render_portable_attempt_assistant` | `attempt_call_events         .iter()         .filter_map` | [922](../../src/context_projection.rs#L922) | receiver-type-required |
| `render_portable_attempt_assistant` | `attempt_call_events         .iter` | [922](../../src/context_projection.rs#L922) | receiver-type-required |
| `render_portable_attempt_assistant` | `tc.string_field` | [924](../../src/context_projection.rs#L924) | receiver-type-required |
| `render_portable_attempt_assistant` | `Vec::new` | [927](../../src/context_projection.rs#L927) | external-constructor-callback-or-unresolved |
| `render_portable_attempt_assistant` | `event.kind` | [928](../../src/context_projection.rs#L928) | receiver-type-required |
| `render_portable_attempt_assistant` | `render_blocks` | [929](../../src/context_projection.rs#L929) | [tekes-worker::context_projection::render_blocks](../../src/context_projection.rs#L1105) |
| `render_portable_attempt_assistant` | `object.get("content").ok_or` | [929](../../src/context_projection.rs#L929) | receiver-type-required |
| `render_portable_attempt_assistant` | `object.get` | [929](../../src/context_projection.rs#L929) | receiver-type-required |
| `render_portable_attempt_assistant` | `block.get("type").and_then` | [930](../../src/context_projection.rs#L930) | receiver-type-required |
| `render_portable_attempt_assistant` | `block.get` | [930](../../src/context_projection.rs#L930) | receiver-type-required |
| `render_portable_attempt_assistant` | `block                         .get("text")                         .and_then(Value::as_str)                         .ok_or` | [932](../../src/context_projection.rs#L932) | receiver-type-required |
| `render_portable_attempt_assistant` | `block                         .get("text")                         .and_then` | [932](../../src/context_projection.rs#L932) | receiver-type-required |
| `render_portable_attempt_assistant` | `block                         .get` | [932](../../src/context_projection.rs#L932), [943](../../src/context_projection.rs#L943) | receiver-type-required |
| `render_portable_attempt_assistant` | `text.is_empty` | [936](../../src/context_projection.rs#L936) | receiver-type-required |
| `render_portable_attempt_assistant` | `blocks.push` | [937](../../src/context_projection.rs#L937), [948](../../src/context_projection.rs#L948), [951](../../src/context_projection.rs#L951), [959](../../src/context_projection.rs#L959) | receiver-type-required |
| `render_portable_attempt_assistant` | `block                         .get("call_id")                         .and_then(Value::as_str)                         .ok_or` | [943](../../src/context_projection.rs#L943) | receiver-type-required |
| `render_portable_attempt_assistant` | `block                         .get("call_id")                         .and_then` | [943](../../src/context_projection.rs#L943) | receiver-type-required |
| `render_portable_attempt_assistant` | `seen_calls.insert` | [947](../../src/context_projection.rs#L947) | receiver-type-required |
| `render_portable_attempt_assistant` | `call_id.to_owned` | [947](../../src/context_projection.rs#L947) | receiver-type-required |
| `render_portable_attempt_assistant` | `Err` | [952](../../src/context_projection.rs#L952) | external-constructor-callback-or-unresolved |
| `render_portable_attempt_assistant` | `"unknown block kind".into` | [952](../../src/context_projection.rs#L952) | receiver-type-required |
| `render_portable_attempt_assistant` | `serde_json::to_value` | [957](../../src/context_projection.rs#L957) | external-constructor-callback-or-unresolved |
| `render_portable_attempt_assistant` | `tc.raw` | [957](../../src/context_projection.rs#L957) | receiver-type-required |
| `render_portable_attempt_assistant` | `tc_raw.as_object().ok_or` | [958](../../src/context_projection.rs#L958) | receiver-type-required |
| `render_portable_attempt_assistant` | `tc_raw.as_object` | [958](../../src/context_projection.rs#L958) | receiver-type-required |
| `render_portable_attempt_assistant` | `tool_call_block` | [959](../../src/context_projection.rs#L959) | [tekes-worker::context_projection::tool_call_block](../../src/context_projection.rs#L888) |
| `render_portable_attempt_assistant` | `blocks.is_empty` | [961](../../src/context_projection.rs#L961) | receiver-type-required |
| `render_portable_attempt_assistant` | `Ok` | [962](../../src/context_projection.rs#L962), [964](../../src/context_projection.rs#L964) | external-constructor-callback-or-unresolved |
| `render_portable_attempt_assistant` | `Some` | [964](../../src/context_projection.rs#L964) | external-constructor-callback-or-unresolved |
| `render_tool_result_blocks` | `render_blocks` | [973](../../src/context_projection.rs#L973) | [tekes-worker::context_projection::render_blocks](../../src/context_projection.rs#L1105) |
| `render_tool_result_blocks` | `blocks.as_mut_slice` | [976](../../src/context_projection.rs#L976) | receiver-type-required |
| `render_tool_result_blocks` | `block             .get("text")             .and_then(Value::as_str)             .filter(&#124;_&#124; block.get("type").and_then(Value::as_str) == Some("text"))             .and_then` | [977](../../src/context_projection.rs#L977) | receiver-type-required |
| `render_tool_result_blocks` | `block             .get("text")             .and_then(Value::as_str)             .filter` | [977](../../src/context_projection.rs#L977) | receiver-type-required |
| `render_tool_result_blocks` | `block             .get("text")             .and_then` | [977](../../src/context_projection.rs#L977) | receiver-type-required |
| `render_tool_result_blocks` | `block             .get` | [977](../../src/context_projection.rs#L977) | receiver-type-required |
| `render_tool_result_blocks` | `block.get("type").and_then` | [980](../../src/context_projection.rs#L980) | receiver-type-required |
| `render_tool_result_blocks` | `block.get` | [980](../../src/context_projection.rs#L980) | receiver-type-required |
| `render_tool_result_blocks` | `Some` | [980](../../src/context_projection.rs#L980) | external-constructor-callback-or-unresolved |
| `render_tool_result_blocks` | `result_presentation::present` | [981](../../src/context_projection.rs#L981) | external-constructor-callback-or-unresolved |
| `render_tool_result_blocks` | `Ok` | [985](../../src/context_projection.rs#L985) | external-constructor-callback-or-unresolved |
| `render_tool_outcome_item` | `event.string_field("call").ok_or` | [995](../../src/context_projection.rs#L995) | receiver-type-required |
| `render_tool_outcome_item` | `event.string_field` | [995](../../src/context_projection.rs#L995) | receiver-type-required |
| `render_tool_outcome_item` | `provider_wire_call_id` | [997](../../src/context_projection.rs#L997) | [tekes-worker::context_projection::provider_wire_call_id](../../src/context_projection.rs#L795) |
| `render_tool_outcome_item` | `event.kind` | [1001](../../src/context_projection.rs#L1001) | receiver-type-required |
| `render_tool_outcome_item` | `Value::Object` | [1003](../../src/context_projection.rs#L1003), [1011](../../src/context_projection.rs#L1011) | external-constructor-callback-or-unresolved |
| `render_tool_outcome_item` | `object.clone` | [1003](../../src/context_projection.rs#L1003) | receiver-type-required |
| `render_tool_outcome_item` | `Map::new` | [1005](../../src/context_projection.rs#L1005) | external-constructor-callback-or-unresolved |
| `render_tool_outcome_item` | `object.get` | [1007](../../src/context_projection.rs#L1007), [1024](../../src/context_projection.rs#L1024), [1026](../../src/context_projection.rs#L1026) | receiver-type-required |
| `render_tool_outcome_item` | `payload.insert` | [1008](../../src/context_projection.rs#L1008) | receiver-type-required |
| `render_tool_outcome_item` | `field.to_owned` | [1008](../../src/context_projection.rs#L1008) | receiver-type-required |
| `render_tool_outcome_item` | `value.clone` | [1008](../../src/context_projection.rs#L1008) | receiver-type-required |
| `render_tool_outcome_item` | `Ok` | [1013](../../src/context_projection.rs#L1013), [1036](../../src/context_projection.rs#L1036) | external-constructor-callback-or-unresolved |
| `render_tool_outcome_item` | `object.get("outcome").ok_or` | [1024](../../src/context_projection.rs#L1024) | receiver-type-required |
| `render_tool_outcome_item` | `call_names.get(call).map(String::as_str).unwrap_or` | [1025](../../src/context_projection.rs#L1025) | receiver-type-required |
| `render_tool_outcome_item` | `call_names.get(call).map` | [1025](../../src/context_projection.rs#L1025) | receiver-type-required |
| `render_tool_outcome_item` | `call_names.get` | [1025](../../src/context_projection.rs#L1025) | receiver-type-required |
| `render_tool_outcome_item` | `Value::Array` | [1027](../../src/context_projection.rs#L1027) | external-constructor-callback-or-unresolved |
| `render_tool_outcome_item` | `render_tool_result_blocks` | [1027](../../src/context_projection.rs#L1027) | [tekes-worker::context_projection::render_tool_result_blocks](../../src/context_projection.rs#L967) |
| `push_rendered_item` | `items             .last_mut()             .filter` | [1054](../../src/context_projection.rs#L1054) | receiver-type-required |
| `push_rendered_item` | `items             .last_mut` | [1054](../../src/context_projection.rs#L1054) | receiver-type-required |
| `push_rendered_item` | `previous.get_mut("content").and_then` | [1058](../../src/context_projection.rs#L1058) | receiver-type-required |
| `push_rendered_item` | `previous.get_mut` | [1058](../../src/context_projection.rs#L1058) | receiver-type-required |
| `push_rendered_item` | `item.get_mut("content").and_then` | [1059](../../src/context_projection.rs#L1059) | receiver-type-required |
| `push_rendered_item` | `item.get_mut` | [1059](../../src/context_projection.rs#L1059) | receiver-type-required |
| `push_rendered_item` | `previous_content.append` | [1062](../../src/context_projection.rs#L1062) | receiver-type-required |
| `push_rendered_item` | `items.push` | [1065](../../src/context_projection.rs#L1065) | receiver-type-required |
| `render_event_item` | `event.kind` | [1075](../../src/context_projection.rs#L1075) | receiver-type-required |
| `render_event_item` | `render_sealed_carrier` | [1080](../../src/context_projection.rs#L1080), [1083](../../src/context_projection.rs#L1083) | [tekes-worker::context_projection::render_sealed_carrier](../../src/context_projection.rs#L877) |
| `render_event_item` | `object.contains_key` | [1082](../../src/context_projection.rs#L1082) | receiver-type-required |
| `render_event_item` | `render_tool_outcome_item` | [1094](../../src/context_projection.rs#L1094) | [tekes-worker::context_projection::render_tool_outcome_item](../../src/context_projection.rs#L988) |
| `render_event_item` | `Ok` | [1100](../../src/context_projection.rs#L1100), [1102](../../src/context_projection.rs#L1102) | external-constructor-callback-or-unresolved |
| `render_event_item` | `Some` | [1102](../../src/context_projection.rs#L1102) | external-constructor-callback-or-unresolved |
| `render_blocks` | `materialize_json` | [1109](../../src/context_projection.rs#L1109) | [tekes-worker::context_projection::materialize_json](../../src/context_projection.rs#L1156) |
| `render_blocks` | `value.as_array().ok_or` | [1110](../../src/context_projection.rs#L1110) | receiver-type-required |
| `render_blocks` | `value.as_array` | [1110](../../src/context_projection.rs#L1110) | receiver-type-required |
| `render_blocks` | `blocks         .iter()         .map(&#124;block&#124; {             let object = block.as_object().ok_or("block is not an object")?;             Ok(match object.get("type").and_then(Value::as_str) {                 Some("text") => json!({"type":"text","text":object.get("text").and_then(Value::as_str).ok_or("text block lacks text")?}),                 Some("reasoning") => json!({"type":"reasoning","text":object.get("text").and_then(Value::as_str).ok_or("reasoning block lacks text")?}),                 Some("image") => {                     let asset = object.get("asset").and_then(Value::as_str).ok_or("image block lacks asset")?;                     let folder = ledger.path().parent().ok_or("ledger has no folder")?;                     let bytes = store::AssetStore::new(folder.join("assets"))?.read_verified(asset)?;                     json!({                         "type":"file","name":asset,                         "data":base64::engine::general_purpose::STANDARD.encode(bytes),                         "mime":object.get("mime").and_then(Value::as_str).ok_or("image block lacks mime")?                     })                 },                 Some("file") => {                     let asset = object.get("asset").and_then(Value::as_str).ok_or("file block lacks asset")?;                     let folder = ledger.path().parent().ok_or("ledger has no folder")?;                     let bytes = store::AssetStore::new(folder.join("assets"))?.read_verified(asset)?;                     json!({                         "type":"file",                         "name":object.get("name").and_then(Value::as_str).ok_or("file block lacks name")?,                         "mime":object.get("mime").and_then(Value::as_str).ok_or("file block lacks mime")?,                         "bytes":bytes.len(),                         "data":base64::engine::general_purpose::STANDARD.encode(bytes)                     })                 },                 Some("tool-call") => json!({                     "type":"tool_call","call_id":object.get("call").and_then(Value::as_str).ok_or("nested call lacks id")?,                     "name":object.get("name").and_then(Value::as_str).ok_or("nested call lacks name")?,                     "arguments":object.get("args").cloned().ok_or("nested call lacks args")?                 }),                 Some("tool-result") => json!({                     "type":"tool_result","call_id":object.get("call").and_then(Value::as_str).ok_or("nested result lacks call")?,                     "name":"tool","result":object.get("content").cloned().ok_or("nested result lacks content")?,                     "error":object.get("error").and_then(Value::as_bool).unwrap_or(false)                 }),                 _ => return Err("unknown block kind".into()),             })         })         .collect` | [1111](../../src/context_projection.rs#L1111) | receiver-type-required |
| `render_blocks` | `blocks         .iter()         .map` | [1111](../../src/context_projection.rs#L1111) | receiver-type-required |
| `render_blocks` | `blocks         .iter` | [1111](../../src/context_projection.rs#L1111) | receiver-type-required |
| `render_blocks` | `block.as_object().ok_or` | [1114](../../src/context_projection.rs#L1114) | receiver-type-required |
| `render_blocks` | `block.as_object` | [1114](../../src/context_projection.rs#L1114) | receiver-type-required |
| `render_blocks` | `Ok` | [1115](../../src/context_projection.rs#L1115) | external-constructor-callback-or-unresolved |
| `render_blocks` | `object.get("type").and_then` | [1115](../../src/context_projection.rs#L1115) | receiver-type-required |
| `render_blocks` | `object.get` | [1115](../../src/context_projection.rs#L1115), [1119](../../src/context_projection.rs#L1119), [1129](../../src/context_projection.rs#L1129) | receiver-type-required |
| `render_blocks` | `object.get("asset").and_then(Value::as_str).ok_or` | [1119](../../src/context_projection.rs#L1119), [1129](../../src/context_projection.rs#L1129) | receiver-type-required |
| `render_blocks` | `object.get("asset").and_then` | [1119](../../src/context_projection.rs#L1119), [1129](../../src/context_projection.rs#L1129) | receiver-type-required |
| `render_blocks` | `ledger.path().parent().ok_or` | [1120](../../src/context_projection.rs#L1120), [1130](../../src/context_projection.rs#L1130) | receiver-type-required |
| `render_blocks` | `ledger.path().parent` | [1120](../../src/context_projection.rs#L1120), [1130](../../src/context_projection.rs#L1130) | receiver-type-required |
| `render_blocks` | `ledger.path` | [1120](../../src/context_projection.rs#L1120), [1130](../../src/context_projection.rs#L1130) | receiver-type-required |
| `render_blocks` | `store::AssetStore::new(folder.join("assets"))?.read_verified` | [1121](../../src/context_projection.rs#L1121), [1131](../../src/context_projection.rs#L1131) | receiver-type-required |
| `render_blocks` | `store::AssetStore::new` | [1121](../../src/context_projection.rs#L1121), [1131](../../src/context_projection.rs#L1131) | [store::asset::AssetStore::new](../../../store/src/asset.rs#L27) |
| `render_blocks` | `folder.join` | [1121](../../src/context_projection.rs#L1121), [1131](../../src/context_projection.rs#L1131) | receiver-type-required |
| `render_blocks` | `Err` | [1150](../../src/context_projection.rs#L1150) | external-constructor-callback-or-unresolved |
| `render_blocks` | `"unknown block kind".into` | [1150](../../src/context_projection.rs#L1150) | receiver-type-required |
| `materialize_json` | `materialize_json_at` | [1160](../../src/context_projection.rs#L1160) | [tekes-worker::context_projection::materialize_json_at](../../src/context_projection.rs#L1163) |
| `materialize_json` | `ledger.path` | [1160](../../src/context_projection.rs#L1160) | receiver-type-required |
| `materialize_json_at` | `value         .as_object()         .filter(&#124;object&#124; object.len() == 1)         .and_then(&#124;object&#124; object.get("$spill"))         .and_then` | [1167](../../src/context_projection.rs#L1167) | receiver-type-required |
| `materialize_json_at` | `value         .as_object()         .filter(&#124;object&#124; object.len() == 1)         .and_then` | [1167](../../src/context_projection.rs#L1167) | receiver-type-required |
| `materialize_json_at` | `value         .as_object()         .filter` | [1167](../../src/context_projection.rs#L1167) | receiver-type-required |
| `materialize_json_at` | `value         .as_object` | [1167](../../src/context_projection.rs#L1167) | receiver-type-required |
| `materialize_json_at` | `object.len` | [1169](../../src/context_projection.rs#L1169) | receiver-type-required |
| `materialize_json_at` | `object.get` | [1170](../../src/context_projection.rs#L1170) | receiver-type-required |
| `materialize_json_at` | `Ok` | [1173](../../src/context_projection.rs#L1173), [1181](../../src/context_projection.rs#L1181) | external-constructor-callback-or-unresolved |
| `materialize_json_at` | `value.clone` | [1173](../../src/context_projection.rs#L1173) | receiver-type-required |
| `materialize_json_at` | `spill         .get("asset")         .and_then(Value::as_str)         .ok_or` | [1175](../../src/context_projection.rs#L1175) | receiver-type-required |
| `materialize_json_at` | `spill         .get("asset")         .and_then` | [1175](../../src/context_projection.rs#L1175) | receiver-type-required |
| `materialize_json_at` | `spill         .get` | [1175](../../src/context_projection.rs#L1175) | receiver-type-required |
| `materialize_json_at` | `ledger_path.parent().ok_or` | [1179](../../src/context_projection.rs#L1179) | receiver-type-required |
| `materialize_json_at` | `ledger_path.parent` | [1179](../../src/context_projection.rs#L1179) | receiver-type-required |
| `materialize_json_at` | `store::AssetStore::new(folder.join("assets"))?.read_verified` | [1180](../../src/context_projection.rs#L1180) | receiver-type-required |
| `materialize_json_at` | `store::AssetStore::new` | [1180](../../src/context_projection.rs#L1180) | [store::asset::AssetStore::new](../../../store/src/asset.rs#L27) |
| `materialize_json_at` | `folder.join` | [1180](../../src/context_projection.rs#L1180) | receiver-type-required |
| `materialize_json_at` | `serde_json::to_value` | [1181](../../src/context_projection.rs#L1181) | external-constructor-callback-or-unresolved |
| `materialize_json_at` | `IJsonValue::parse` | [1181](../../src/context_projection.rs#L1181) | external-constructor-callback-or-unresolved |
| `materialize_string` | `materialize_json` | [1188](../../src/context_projection.rs#L1188) | [tekes-worker::context_projection::materialize_json](../../src/context_projection.rs#L1156) |
| `materialize_string` | `value         .as_str()         .map(str::to_owned)         .ok_or_else` | [1189](../../src/context_projection.rs#L1189) | receiver-type-required |
| `materialize_string` | `value         .as_str()         .map` | [1189](../../src/context_projection.rs#L1189) | receiver-type-required |
| `materialize_string` | `value         .as_str` | [1189](../../src/context_projection.rs#L1189) | receiver-type-required |
| `materialize_string` | `"spilled value is not a string".into` | [1192](../../src/context_projection.rs#L1192) | receiver-type-required |
| `seqs_from_ranges` | `Vec::new` | [1196](../../src/context_projection.rs#L1196) | external-constructor-callback-or-unresolved |
| `seqs_from_ranges` | `value.and_then(Value::as_array).into_iter().flatten` | [1197](../../src/context_projection.rs#L1197) | receiver-type-required |
| `seqs_from_ranges` | `value.and_then(Value::as_array).into_iter` | [1197](../../src/context_projection.rs#L1197) | receiver-type-required |
| `seqs_from_ranges` | `value.and_then` | [1197](../../src/context_projection.rs#L1197) | receiver-type-required |
| `seqs_from_ranges` | `range             .get("from")             .and_then(Value::as_u64)             .ok_or` | [1198](../../src/context_projection.rs#L1198) | receiver-type-required |
| `seqs_from_ranges` | `range             .get("from")             .and_then` | [1198](../../src/context_projection.rs#L1198) | receiver-type-required |
| `seqs_from_ranges` | `range             .get` | [1198](../../src/context_projection.rs#L1198), [1202](../../src/context_projection.rs#L1202) | receiver-type-required |
| `seqs_from_ranges` | `range             .get("to")             .and_then(Value::as_u64)             .ok_or` | [1202](../../src/context_projection.rs#L1202) | receiver-type-required |
| `seqs_from_ranges` | `range             .get("to")             .and_then` | [1202](../../src/context_projection.rs#L1202) | receiver-type-required |
| `seqs_from_ranges` | `seqs.extend` | [1206](../../src/context_projection.rs#L1206) | receiver-type-required |
| `seqs_from_ranges` | `Ok` | [1208](../../src/context_projection.rs#L1208) | external-constructor-callback-or-unresolved |
| `effective_system` | `instruction         .effective         .agents         .iter()         .filter_map(&#124;index&#124; instruction.sources.get(*index as usize))         .filter(&#124;source&#124; source.kind == InstructionKind::Agents)         .map(&#124;source&#124; source.content.as_str())         .collect::<Vec<_>>()         .join` | [1212](../../src/context_projection.rs#L1212) | receiver-type-required |
| `effective_system` | `instruction         .effective         .agents         .iter()         .filter_map(&#124;index&#124; instruction.sources.get(*index as usize))         .filter(&#124;source&#124; source.kind == InstructionKind::Agents)         .map(&#124;source&#124; source.content.as_str())         .collect::<Vec<_>>` | [1212](../../src/context_projection.rs#L1212) | receiver-type-required |
| `effective_system` | `instruction         .effective         .agents         .iter()         .filter_map(&#124;index&#124; instruction.sources.get(*index as usize))         .filter(&#124;source&#124; source.kind == InstructionKind::Agents)         .map` | [1212](../../src/context_projection.rs#L1212) | receiver-type-required |
| `effective_system` | `instruction         .effective         .agents         .iter()         .filter_map(&#124;index&#124; instruction.sources.get(*index as usize))         .filter` | [1212](../../src/context_projection.rs#L1212) | receiver-type-required |
| `effective_system` | `instruction         .effective         .agents         .iter()         .filter_map` | [1212](../../src/context_projection.rs#L1212) | receiver-type-required |
| `effective_system` | `instruction         .effective         .agents         .iter` | [1212](../../src/context_projection.rs#L1212) | receiver-type-required |
| `effective_system` | `instruction.sources.get` | [1216](../../src/context_projection.rs#L1216) | receiver-type-required |
| `effective_system` | `source.content.as_str` | [1218](../../src/context_projection.rs#L1218) | receiver-type-required |
| `epoch_open_reason` | `previous.string_field` | [1255](../../src/context_projection.rs#L1255) | receiver-type-required |
| `epoch_open_reason` | `Some` | [1255](../../src/context_projection.rs#L1255), [1258](../../src/context_projection.rs#L1258), [1269](../../src/context_projection.rs#L1269), [1272](../../src/context_projection.rs#L1272) | external-constructor-callback-or-unresolved |
| `epoch_open_reason` | `dialect.as_str` | [1255](../../src/context_projection.rs#L1255) | receiver-type-required |
| `epoch_open_reason` | `previous.integer_field` | [1258](../../src/context_projection.rs#L1258) | receiver-type-required |
| `epoch_open_reason` | `serde_json::to_value(previous.raw()).ok` | [1261](../../src/context_projection.rs#L1261) | receiver-type-required |
| `epoch_open_reason` | `serde_json::to_value` | [1261](../../src/context_projection.rs#L1261) | external-constructor-callback-or-unresolved |
| `epoch_open_reason` | `previous.raw` | [1261](../../src/context_projection.rs#L1261) | receiver-type-required |
| `epoch_open_reason` | `head.as_ref().and_then` | [1263](../../src/context_projection.rs#L1263) | receiver-type-required |
| `epoch_open_reason` | `head.as_ref` | [1263](../../src/context_projection.rs#L1263) | receiver-type-required |
| `epoch_open_reason` | `raw.pointer(pointer)                 .and_then(Value::as_str)                 .map` | [1264](../../src/context_projection.rs#L1264) | receiver-type-required |
| `epoch_open_reason` | `raw.pointer(pointer)                 .and_then` | [1264](../../src/context_projection.rs#L1264) | receiver-type-required |
| `epoch_open_reason` | `raw.pointer` | [1264](../../src/context_projection.rs#L1264) | receiver-type-required |
| `epoch_open_reason` | `field("/tools/digest").as_deref` | [1269](../../src/context_projection.rs#L1269) | receiver-type-required |
| `epoch_open_reason` | `field` | [1269](../../src/context_projection.rs#L1269), [1272](../../src/context_projection.rs#L1272) | external-constructor-callback-or-unresolved |
| `epoch_open_reason` | `field("/system/digest").as_deref` | [1272](../../src/context_projection.rs#L1272) | receiver-type-required |
| `append_tool_result_trim` | `ledger.projection().ok_or` | [1288](../../src/context_projection.rs#L1288) | receiver-type-required |
| `append_tool_result_trim` | `ledger.projection` | [1288](../../src/context_projection.rs#L1288) | receiver-type-required |
| `append_tool_result_trim` | `projection         .events         .iter()         .find(&#124;event&#124; event.seq() == trim.seq)         .ok_or` | [1289](../../src/context_projection.rs#L1289) | receiver-type-required |
| `append_tool_result_trim` | `projection         .events         .iter()         .find` | [1289](../../src/context_projection.rs#L1289) | receiver-type-required |
| `append_tool_result_trim` | `projection         .events         .iter` | [1289](../../src/context_projection.rs#L1289) | receiver-type-required |
| `append_tool_result_trim` | `event.seq` | [1292](../../src/context_projection.rs#L1292) | receiver-type-required |
| `append_tool_result_trim` | `serde_json::to_value` | [1294](../../src/context_projection.rs#L1294) | external-constructor-callback-or-unresolved |
| `append_tool_result_trim` | `original.raw` | [1294](../../src/context_projection.rs#L1294) | receiver-type-required |
| `append_tool_result_trim` | `raw.as_object().ok_or` | [1295](../../src/context_projection.rs#L1295) | receiver-type-required |
| `append_tool_result_trim` | `raw.as_object` | [1295](../../src/context_projection.rs#L1295) | receiver-type-required |
| `append_tool_result_trim` | `materialize_json` | [1300](../../src/context_projection.rs#L1300) | [tekes-worker::context_projection::materialize_json](../../src/context_projection.rs#L1156) |
| `append_tool_result_trim` | `object.get("content").ok_or` | [1302](../../src/context_projection.rs#L1302) | receiver-type-required |
| `append_tool_result_trim` | `object.get` | [1302](../../src/context_projection.rs#L1302), [1312](../../src/context_projection.rs#L1312) | receiver-type-required |
| `append_tool_result_trim` | `engine::trimmed_tool_result_content` | [1304](../../src/context_projection.rs#L1304) | [engine::context::trimmed_tool_result_content](../../../engine/src/context.rs#L502) |
| `append_tool_result_trim` | `replacement             .as_object_mut()             .expect("replacement object")             .insert` | [1313](../../src/context_projection.rs#L1313) | receiver-type-required |
| `append_tool_result_trim` | `replacement             .as_object_mut()             .expect` | [1313](../../src/context_projection.rs#L1313) | receiver-type-required |
| `append_tool_result_trim` | `replacement             .as_object_mut` | [1313](../../src/context_projection.rs#L1313) | receiver-type-required |
| `append_tool_result_trim` | `"meta".to_owned` | [1316](../../src/context_projection.rs#L1316) | receiver-type-required |
| `append_tool_result_trim` | `meta.clone` | [1316](../../src/context_projection.rs#L1316) | receiver-type-required |
| `append_tool_result_trim` | `ledger.append_contract` | [1318](../../src/context_projection.rs#L1318) | receiver-type-required |
| `append_tool_result_trim` | `make_event` | [1318](../../src/context_projection.rs#L1318) | external-constructor-callback-or-unresolved |
| `append_tool_result_trim` | `BarrierContext::default` | [1318](../../src/context_projection.rs#L1318) | external-constructor-callback-or-unresolved |
| `append_tool_result_trim` | `Ok` | [1319](../../src/context_projection.rs#L1319) | external-constructor-callback-or-unresolved |
| `append_provider_epoch` | `ledger.path().parent().ok_or` | [1336](../../src/context_projection.rs#L1336) | receiver-type-required |
| `append_provider_epoch` | `ledger.path().parent` | [1336](../../src/context_projection.rs#L1336) | receiver-type-required |
| `append_provider_epoch` | `ledger.path` | [1336](../../src/context_projection.rs#L1336) | receiver-type-required |
| `append_provider_epoch` | `store::AssetStore::new` | [1337](../../src/context_projection.rs#L1337) | [store::asset::AssetStore::new](../../../store/src/asset.rs#L27) |
| `append_provider_epoch` | `folder.join` | [1337](../../src/context_projection.rs#L1337) | receiver-type-required |
| `append_provider_epoch` | `profile.canonical_bytes` | [1338](../../src/context_projection.rs#L1338) | receiver-type-required |
| `append_provider_epoch` | `assets.publish` | [1339](../../src/context_projection.rs#L1339), [1343](../../src/context_projection.rs#L1343) | receiver-type-required |
| `append_provider_epoch` | `tools.canonical_bytes` | [1342](../../src/context_projection.rs#L1342) | receiver-type-required |
| `append_provider_epoch` | `ledger         .projection()         .map(&#124;projection&#124; {             let mut seqs = projection                 .lifecycle                 .live_inputs                 .iter()                 .copied()                 .filter(&#124;seq&#124; !pending.contains(seq))                 .collect::<Vec<_>>();             seqs.sort_unstable();             seqs.dedup();             seqs         })         .unwrap_or_default` | [1344](../../src/context_projection.rs#L1344) | receiver-type-required |
| `append_provider_epoch` | `ledger         .projection()         .map` | [1344](../../src/context_projection.rs#L1344) | receiver-type-required |
| `append_provider_epoch` | `ledger         .projection` | [1344](../../src/context_projection.rs#L1344) | receiver-type-required |
| `append_provider_epoch` | `projection                 .lifecycle                 .live_inputs                 .iter()                 .copied()                 .filter(&#124;seq&#124; !pending.contains(seq))                 .collect::<Vec<_>>` | [1347](../../src/context_projection.rs#L1347) | receiver-type-required |
| `append_provider_epoch` | `projection                 .lifecycle                 .live_inputs                 .iter()                 .copied()                 .filter` | [1347](../../src/context_projection.rs#L1347) | receiver-type-required |
| `append_provider_epoch` | `projection                 .lifecycle                 .live_inputs                 .iter()                 .copied` | [1347](../../src/context_projection.rs#L1347) | receiver-type-required |
| `append_provider_epoch` | `projection                 .lifecycle                 .live_inputs                 .iter` | [1347](../../src/context_projection.rs#L1347) | receiver-type-required |
| `append_provider_epoch` | `pending.contains` | [1352](../../src/context_projection.rs#L1352) | receiver-type-required |
| `append_provider_epoch` | `seqs.sort_unstable` | [1354](../../src/context_projection.rs#L1354) | receiver-type-required |
| `append_provider_epoch` | `seqs.dedup` | [1355](../../src/context_projection.rs#L1355) | receiver-type-required |
| `append_provider_epoch` | `make_event` | [1359](../../src/context_projection.rs#L1359) | external-constructor-callback-or-unresolved |
| `append_provider_epoch` | `ledger.append_contract` | [1379](../../src/context_projection.rs#L1379) | receiver-type-required |
| `append_provider_epoch` | `BarrierContext::default` | [1379](../../src/context_projection.rs#L1379) | external-constructor-callback-or-unresolved |
| `append_provider_epoch` | `Ok` | [1380](../../src/context_projection.rs#L1380) | external-constructor-callback-or-unresolved |
| `latest_compatible_epoch` | `ledger         .projection()?         .events         .iter()         .rev()         .find` | [1394](../../src/context_projection.rs#L1394) | receiver-type-required |
| `latest_compatible_epoch` | `ledger         .projection()?         .events         .iter()         .rev` | [1394](../../src/context_projection.rs#L1394) | receiver-type-required |
| `latest_compatible_epoch` | `ledger         .projection()?         .events         .iter` | [1394](../../src/context_projection.rs#L1394), [1400](../../src/context_projection.rs#L1400) | receiver-type-required |
| `latest_compatible_epoch` | `ledger         .projection` | [1394](../../src/context_projection.rs#L1394), [1400](../../src/context_projection.rs#L1400) | receiver-type-required |
| `latest_compatible_epoch` | `event.kind` | [1399](../../src/context_projection.rs#L1399) | receiver-type-required |
| `latest_compatible_epoch` | `ledger         .projection()?         .events         .iter()         .any` | [1400](../../src/context_projection.rs#L1400) | receiver-type-required |
| `latest_compatible_epoch` | `later.seq` | [1404](../../src/context_projection.rs#L1404) | receiver-type-required |
| `latest_compatible_epoch` | `event.seq` | [1404](../../src/context_projection.rs#L1404) | receiver-type-required |
| `latest_compatible_epoch` | `later.kind` | [1404](../../src/context_projection.rs#L1404) | receiver-type-required |
| `latest_compatible_epoch` | `serde_json::to_value(event.raw()).ok` | [1408](../../src/context_projection.rs#L1408) | receiver-type-required |
| `latest_compatible_epoch` | `serde_json::to_value` | [1408](../../src/context_projection.rs#L1408) | external-constructor-callback-or-unresolved |
| `latest_compatible_epoch` | `event.raw` | [1408](../../src/context_projection.rs#L1408) | receiver-type-required |
| `latest_compatible_epoch` | `(event.string_field("adapter") == Some(dialect.as_str())         && event.string_field("model") == Some(model)         && raw.pointer("/system/digest").and_then(Value::as_str) == Some(system_digest)         && raw.pointer("/tools/digest").and_then(Value::as_str) == Some(tools_digest)         && event.integer_field("renderer") == Some(renderer))     .then(&#124;&#124; event.string_field("id").map(str::to_owned))     .flatten` | [1409](../../src/context_projection.rs#L1409) | receiver-type-required |
| `latest_compatible_epoch` | `(event.string_field("adapter") == Some(dialect.as_str())         && event.string_field("model") == Some(model)         && raw.pointer("/system/digest").and_then(Value::as_str) == Some(system_digest)         && raw.pointer("/tools/digest").and_then(Value::as_str) == Some(tools_digest)         && event.integer_field("renderer") == Some(renderer))     .then` | [1409](../../src/context_projection.rs#L1409) | receiver-type-required |
| `latest_compatible_epoch` | `event.string_field` | [1409](../../src/context_projection.rs#L1409), [1410](../../src/context_projection.rs#L1410), [1414](../../src/context_projection.rs#L1414) | receiver-type-required |
| `latest_compatible_epoch` | `Some` | [1409](../../src/context_projection.rs#L1409), [1410](../../src/context_projection.rs#L1410), [1411](../../src/context_projection.rs#L1411), [1412](../../src/context_projection.rs#L1412), [1413](../../src/context_projection.rs#L1413) | external-constructor-callback-or-unresolved |
| `latest_compatible_epoch` | `dialect.as_str` | [1409](../../src/context_projection.rs#L1409) | receiver-type-required |
| `latest_compatible_epoch` | `raw.pointer("/system/digest").and_then` | [1411](../../src/context_projection.rs#L1411) | receiver-type-required |
| `latest_compatible_epoch` | `raw.pointer` | [1411](../../src/context_projection.rs#L1411), [1412](../../src/context_projection.rs#L1412) | receiver-type-required |
| `latest_compatible_epoch` | `raw.pointer("/tools/digest").and_then` | [1412](../../src/context_projection.rs#L1412) | receiver-type-required |
| `latest_compatible_epoch` | `event.integer_field` | [1413](../../src/context_projection.rs#L1413) | receiver-type-required |
| `latest_compatible_epoch` | `event.string_field("id").map` | [1414](../../src/context_projection.rs#L1414) | receiver-type-required |
| `ranges` | `Vec::new` | [1419](../../src/context_projection.rs#L1419) | external-constructor-callback-or-unresolved |
| `ranges` | `ranges.last_mut().and_then` | [1421](../../src/context_projection.rs#L1421) | receiver-type-required |
| `ranges` | `ranges.last_mut` | [1421](../../src/context_projection.rs#L1421) | receiver-type-required |
| `ranges` | `range.get("to").and_then` | [1423](../../src/context_projection.rs#L1423) | receiver-type-required |
| `ranges` | `range.get` | [1423](../../src/context_projection.rs#L1423) | receiver-type-required |
| `ranges` | `Some` | [1423](../../src/context_projection.rs#L1423) | external-constructor-callback-or-unresolved |
| `ranges` | `seq.saturating_sub` | [1423](../../src/context_projection.rs#L1423) | receiver-type-required |
| `ranges` | `range.insert` | [1425](../../src/context_projection.rs#L1425) | receiver-type-required |
| `ranges` | `"to".to_owned` | [1425](../../src/context_projection.rs#L1425) | receiver-type-required |
| `ranges` | `Value::from` | [1425](../../src/context_projection.rs#L1425) | external-constructor-callback-or-unresolved |
| `ranges` | `ranges.push` | [1427](../../src/context_projection.rs#L1427) | receiver-type-required |
