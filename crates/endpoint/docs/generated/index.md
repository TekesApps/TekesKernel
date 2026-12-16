# endpoint — generated atlas

[All packages](../../../../docs/architecture/generated/index.md) · [Maintained explanation](../README.md)

## Cargo targets

| Target | Kind | Entry |
|---|---|---|
| `endpoint` | lib | [crates/endpoint/src/lib.rs](../../src/lib.rs) |
| `automatic_title` | test | [crates/endpoint/tests/automatic_title.rs](../../tests/automatic_title.rs) |
| `endpoint_cache` | test | [crates/endpoint/tests/endpoint_cache.rs](../../tests/endpoint_cache.rs) |
| `legacy_replay` | test | [crates/endpoint/tests/legacy_replay.rs](../../tests/legacy_replay.rs) |
| `session_endpoint` | test | [crates/endpoint/tests/session_endpoint.rs](../../tests/session_endpoint.rs) |
| `session_notice` | test | [crates/endpoint/tests/session_notice.rs](../../tests/session_notice.rs) |
| `slice6_gates` | test | [crates/endpoint/tests/slice6_gates.rs](../../tests/slice6_gates.rs) |
| `slice9_lower_seam` | test | [crates/endpoint/tests/slice9_lower_seam.rs](../../tests/slice9_lower_seam.rs) |
| `submission_intent` | test | [crates/endpoint/tests/submission_intent.rs](../../tests/submission_intent.rs) |

## Direct workspace dependencies

| Dependency | Kind | Target cfg |
|---|---|---|
| `mcp` | normal | all |
| `profile` | normal | all |
| `schema` | normal | all |
| `store` | normal | all |
| `tools` | normal | all |
| `test-support` | dev | all |

[Public/restricted API and direct callers](api.md)

## Source files / lexical modules

`src` files have full symbol/call tables and partitioned function graphs. Integration tests and examples remain in the JSON inventory.
File-derived paths below are lexical navigation, not a compiler-resolved module tree; inline module declarations are listed separately.

| File | Symbols | Call sites | Detail |
|---|---:|---:|---|
| [crates/endpoint/src/all_session.rs](../../src/all_session.rs) | 23 | 149 | [Symbols and calls](src--all_session.md) |
| [crates/endpoint/src/approval_policy.rs](../../src/approval_policy.rs) | 9 | 6 | [Symbols and calls](src--approval_policy.md) |
| [crates/endpoint/src/attachment.rs](../../src/attachment.rs) | 92 | 911 | [Symbols and calls](src--attachment.md) |
| [crates/endpoint/src/carrier_adapter.rs](../../src/carrier_adapter.rs) | 40 | 225 | [Symbols and calls](src--carrier_adapter.md) |
| [crates/endpoint/src/client_wire.rs](../../src/client_wire.rs) | 8 | 22 | [Symbols and calls](src--client_wire.md) |
| [crates/endpoint/src/history.rs](../../src/history.rs) | 6 | 65 | [Symbols and calls](src--history.md) |
| [crates/endpoint/src/host.rs](../../src/host.rs) | 68 | 124 | [Symbols and calls](src--host.md) |
| [crates/endpoint/src/hub.rs](../../src/hub.rs) | 43 | 232 | [Symbols and calls](src--hub.md) |
| [crates/endpoint/src/idempotency.rs](../../src/idempotency.rs) | 45 | 551 | [Symbols and calls](src--idempotency.md) |
| [crates/endpoint/src/journal.rs](../../src/journal.rs) | 48 | 582 | [Symbols and calls](src--journal.md) |
| [crates/endpoint/src/lib.rs](../../src/lib.rs) | 0 | 0 | [Symbols and calls](src--lib.md) |
| [crates/endpoint/src/mux.rs](../../src/mux.rs) | 50 | 170 | [Symbols and calls](src--mux.md) |
| [crates/endpoint/src/projection.rs](../../src/projection.rs) | 66 | 1021 | [Symbols and calls](src--projection.md) |
| [crates/endpoint/src/requests.rs](../../src/requests.rs) | 17 | 74 | [Symbols and calls](src--requests.md) |
| [crates/endpoint/src/respond.rs](../../src/respond.rs) | 17 | 133 | [Symbols and calls](src--respond.md) |
| [crates/endpoint/src/rpc.rs](../../src/rpc.rs) | 25 | 72 | [Symbols and calls](src--rpc.md) |
| [crates/endpoint/src/service.rs](../../src/service.rs) | 76 | 711 | [Symbols and calls](src--service.md) |
| [crates/endpoint/src/session_event_registry_generated.rs](../../src/session_event_registry_generated.rs) | 8 | 7 | [Symbols and calls](src--session_event_registry_generated.md) |
| [crates/endpoint/src/session_operations.rs](../../src/session_operations.rs) | 108 | 1241 | [Symbols and calls](src--session_operations.md) |
| [crates/endpoint/src/stitch.rs](../../src/stitch.rs) | 4 | 36 | [Symbols and calls](src--stitch.md) |
| [crates/endpoint/src/stream_queue.rs](../../src/stream_queue.rs) | 11 | 57 | [Symbols and calls](src--stream_queue.md) |
| [crates/endpoint/src/types.rs](../../src/types.rs) | 11 | 55 | [Symbols and calls](src--types.md) |
| [crates/endpoint/tests/automatic_title.rs](../../tests/automatic_title.rs) | 5 | 48 | `inventory.json` |
| [crates/endpoint/tests/endpoint_cache.rs](../../tests/endpoint_cache.rs) | 7 | 207 | `inventory.json` |
| [crates/endpoint/tests/legacy_replay.rs](../../tests/legacy_replay.rs) | 2 | 126 | `inventory.json` |
| [crates/endpoint/tests/session_endpoint.rs](../../tests/session_endpoint.rs) | 10 | 100 | `inventory.json` |
| [crates/endpoint/tests/session_notice.rs](../../tests/session_notice.rs) | 4 | 40 | `inventory.json` |
| [crates/endpoint/tests/slice6_gates.rs](../../tests/slice6_gates.rs) | 13 | 375 | `inventory.json` |
| [crates/endpoint/tests/slice9_lower_seam.rs](../../tests/slice9_lower_seam.rs) | 47 | 574 | `inventory.json` |
| [crates/endpoint/tests/submission_intent.rs](../../tests/submission_intent.rs) | 2 | 107 | `inventory.json` |

## Cross-file direct calls

Source files stand in for out-of-line modules; see declarations for inline modules. Counts are syntactic call sites, not runtime frequency.

```mermaid
flowchart LR
  m0["all_session.rs"]
  m1["attachment.rs"]
  m2["carrier_adapter.rs"]
  m3["history.rs"]
  m4["host.rs"]
  m5["hub.rs"]
  m6["idempotency.rs"]
  m7["journal.rs"]
  m8["mux.rs"]
  m9["projection.rs"]
  m10["requests.rs"]
  m11["respond.rs"]
  m12["rpc.rs"]
  m13["service.rs"]
  m14["session_event_registry_generated.rs"]
  m15["session_operations.rs"]
  m16["stream_queue.rs"]
  m17["types.rs"]
  m0 -->|"5"| m4
  m1 -->|"2"| m7
  m1 -->|"4"| m17
  m2 -->|"1"| m4
  m2 -->|"1"| m11
  m4 -->|"1"| m6
  m5 -->|"3"| m17
  m6 -->|"3"| m12
  m8 -->|"1"| m3
  m8 -->|"2"| m17
  m9 -->|"1"| m14
  m10 -->|"2"| m17
  m13 -->|"1"| m3
  m13 -->|"13"| m7
  m13 -->|"2"| m9
  m13 -->|"11"| m17
  m15 -->|"1"| m7
  m15 -->|"1"| m13
  m15 -->|"13"| m17
  m16 -->|"2"| m4
  m17 -->|"2"| m14
```
