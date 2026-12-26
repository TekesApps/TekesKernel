# endpoint::client_wire

[Package atlas](index.md) · [Source](../../src/client_wire.rs)

## Declarations

Visibility is the declaration spelling; trait members and reexports require their enclosing interface. `cfg` is not evaluated.

| Symbol | Kind | Visibility | Test / cfg |
|---|---|---|---|
| [endpoint::client_wire::workspace](../../src/client_wire.rs#L6) | function_item | `private` |  |
| [endpoint::client_wire::queue](../../src/client_wire.rs#L10) | function_item | `private` |  |
| [endpoint::client_wire::jobs](../../src/client_wire.rs#L13) | function_item | `private` |  |
| [endpoint::client_wire::projection](../../src/client_wire.rs#L16) | function_item | `private` |  |
| [endpoint::client_wire::client_sync_frames](../../src/client_wire.rs#L20) | function_item | `pub` |  |
| [endpoint::client_wire::client_mux_frames](../../src/client_wire.rs#L108) | function_item | `pub` |  |
| [endpoint::client_wire::tests::control_replacements_keep_empty_arrays_to_clear_client_state](../../src/client_wire.rs#L131) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::client_wire::tests::actionable_resolution_preserves_zero_revision_and_public_identity](../../src/client_wire.rs#L158) | function_item | `private` | test; #[cfg(test)] |
| [endpoint::client_wire::tests::journal_snapshot_carries_projection_version_as_history_revision](../../src/client_wire.rs#L173) | function_item | `private` | test; #[cfg(test)] |

## Imports / reexports

| Local name | Source path | Visibility |
|---|---|---|
| `SessionControlItem` | `crate::SessionControlItem` | `private` |
| `SessionMuxServerFrame` | `crate::SessionMuxServerFrame` | `private` |
| `SessionSyncFrame` | `crate::SessionSyncFrame` | `private` |
| `WorkspaceSummary` | `crate::WorkspaceSummary` | `private` |
| `Value` | `serde_json::Value` | `private` |
| `json` | `serde_json::json` | `private` |
| `*` | `super::*` | `private` |
| `IJsonValue` | `schema::IJsonValue` | `private` |

## Module declarations

| Module | Visibility | Attributes |
|---|---|---|
| `endpoint::client_wire::tests` | `private` | #[cfg(test)] |

## Function call graphs

Edges below are syntactically resolved calls only, including private functions. Graphs partition callers into groups of 20; they are not execution order. All unresolved sites are listed below and in the JSON inventory.

<details><summary>Functions 1–6: 1 direct edges</summary>

```mermaid
flowchart TD
  n0["endpoint::client_wire::client_mux_frames"]
  n1["endpoint::client_wire::queue"]
  n2["endpoint::client_wire::jobs"]
  n3["endpoint::client_wire::projection"]
  n4["endpoint::client_wire::client_sync_frames"]
  n5["endpoint::client_wire::workspace"]
  n0 --> n4
```

</details>

## Call sites

Includes test functions (marked in declarations). Receiver-type-required sites need type analysis/manual tracing. Calls in closures are attributed to their enclosing function; their occurrence here does not mean the closure executes immediately.

| Caller | Callee expression | Source lines | Target / classification |
|---|---|---|---|
| `client_sync_frames` | `frame.generation().to_string` | [22](../../src/client_wire.rs#L22) | receiver-type-required |
| `client_sync_frames` | `frame.generation` | [22](../../src/client_wire.rs#L22) | receiver-type-required |
| `client_sync_frames` | `values.extend` | [85](../../src/client_wire.rs#L85) | receiver-type-required |
| `client_sync_frames` | `items                     .iter()                     .map` | [86](../../src/client_wire.rs#L86) | receiver-type-required |
| `client_sync_frames` | `items                     .iter` | [86](../../src/client_wire.rs#L86) | receiver-type-required |
| `client_sync_frames` | `frames         .into_iter()         .map(&#124;mut frame&#124; {             frame["generation"] = json!(generation);             frame         })         .collect` | [99](../../src/client_wire.rs#L99) | receiver-type-required |
| `client_sync_frames` | `frames         .into_iter()         .map` | [99](../../src/client_wire.rs#L99) | receiver-type-required |
| `client_sync_frames` | `frames         .into_iter` | [99](../../src/client_wire.rs#L99) | receiver-type-required |
| `client_mux_frames` | `Ok` | [110](../../src/client_wire.rs#L110), [114](../../src/client_wire.rs#L114), [118](../../src/client_wire.rs#L118), [121](../../src/client_wire.rs#L121) | external-constructor-callback-or-unresolved |
| `client_mux_frames` | `client_sync_frames(frame)             .into_iter()             .map(&#124;frame&#124; json!({"type":"stream","streamId":stream_id,"frame":frame}))             .collect` | [110](../../src/client_wire.rs#L110) | receiver-type-required |
| `client_mux_frames` | `client_sync_frames(frame)             .into_iter()             .map` | [110](../../src/client_wire.rs#L110) | receiver-type-required |
| `client_mux_frames` | `client_sync_frames(frame)             .into_iter` | [110](../../src/client_wire.rs#L110) | receiver-type-required |
| `client_mux_frames` | `client_sync_frames` | [110](../../src/client_wire.rs#L110) | [endpoint::client_wire::client_sync_frames](../../src/client_wire.rs#L20) |
| `control_replacements_keep_empty_arrays_to_clear_client_state` | `"session".into` | [135](../../src/client_wire.rs#L135) | receiver-type-required |
| `control_replacements_keep_empty_arrays_to_clear_client_state` | `IJsonValue::parse(br#"{}"#).unwrap` | [138](../../src/client_wire.rs#L138) | receiver-type-required |
| `control_replacements_keep_empty_arrays_to_clear_client_state` | `IJsonValue::parse` | [138](../../src/client_wire.rs#L138) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `control_replacements_keep_empty_arrays_to_clear_client_state` | `client_sync_frames` | [141](../../src/client_wire.rs#L141) | external-constructor-callback-or-unresolved |
| `actionable_resolution_preserves_zero_revision_and_public_identity` | `client_sync_frames` | [159](../../src/client_wire.rs#L159) | external-constructor-callback-or-unresolved |
| `actionable_resolution_preserves_zero_revision_and_public_identity` | `"approval".into` | [161](../../src/client_wire.rs#L161) | receiver-type-required |
| `journal_snapshot_carries_projection_version_as_history_revision` | `"s1".into` | [179](../../src/client_wire.rs#L179) | receiver-type-required |
| `journal_snapshot_carries_projection_version_as_history_revision` | `IJsonValue::parse(br#"{"asOfSeq":0,"values":{}}"#).unwrap` | [184](../../src/client_wire.rs#L184) | receiver-type-required |
| `journal_snapshot_carries_projection_version_as_history_revision` | `IJsonValue::parse` | [184](../../src/client_wire.rs#L184) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `journal_snapshot_carries_projection_version_as_history_revision` | `client_sync_frames` | [188](../../src/client_wire.rs#L188) | external-constructor-callback-or-unresolved |
| `journal_snapshot_carries_projection_version_as_history_revision` | `client_mux_frames(&SessionMuxServerFrame::Stream {             stream_id: "journal:s1".into(),             frame,         })         .expect` | [196](../../src/client_wire.rs#L196) | receiver-type-required |
| `journal_snapshot_carries_projection_version_as_history_revision` | `client_mux_frames` | [196](../../src/client_wire.rs#L196) | external-constructor-callback-or-unresolved |
| `journal_snapshot_carries_projection_version_as_history_revision` | `"journal:s1".into` | [197](../../src/client_wire.rs#L197) | receiver-type-required |
