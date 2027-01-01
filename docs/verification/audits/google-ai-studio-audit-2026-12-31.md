# Google AI Studio / Gemini Provider Audit (2026-12-31)

Baseline: `TekesKernel` `HEAD 96338ef` (v0.9.27, incorporating `#183`–`#187`).
Scope: production `google_generation_v1` and `google_interactions_v1` protocols, capability catalog, normalization, `provider`/`worker` eager-tool partial-carrier boundary, and offline regression tests. Tekes `model_discovery` and UI display ordering remain outside Kernel.

## Verified boundaries

- **Direct vs routed auth headers**:
  - Direct Google AI Studio (`endpoint_owner = "google"`, `gateway_translation = "direct"`): `x-goog-api-key` with empty prefix (never placed in URL query).
  - Cloudflare AI Gateway native Google (`endpoint_owner = "cloudflare"`, `gateway_translation = "cloudflare-native-google"`): `cf-aig-authorization` with `"Bearer "` prefix.
  - Other combinations (e.g., `cloudflare/direct`, `other/cloudflare-native-google`) stay on `x-goog-api-key` and never infer headers from hostname or model name.
- **Endpoints**: configured base URL is used verbatim with `:generateContent`, `:streamGenerateContent?alt=sse`, `/interactions`, and `GET /interactions/{id}` (`prepare_interaction_poll`).
- **Protocol non-equivalence**: Google's model listings include TTS, image, embedding, live audio/bidi, AQA, and decision models that are not general text/tool targets and must not be assumed to support both Generation and Interactions.
- **Backward compatibility**: existing catalog rows (`gemini-4-argon`, `gemini-3.8-flash`, `gemini-2.5-flash`, `gemini-2.5-flash-lite`, etc.) and `profiles.canonical.json` (14 rows, 13 advertised) are preserved unchanged; `serializer_revision` is unchanged. Kernel stores capabilities strictly as a lookup table with no display sorting logic.
- **Provider vs worker boundary**: wire-format decoding for partial-fragment tool-call IDs lives in `provider::partial_fragment_call_ids` (`crates/provider/src/normalize.rs`, re-exported from `crates/provider/src/lib.rs`), reusing `google_function_call_id` and `required_string`. `crates/worker/src/turn_terminal.rs` handles only ledger state, eager-call coverage checking, and `error.sealed` persistence without decoding Google wire formats.

## Model capability summary

Four preferred primary text models: `gemini-4-carbon`, `gemini-4-neon`, `gemini-4-hydrogen`, and `gemini-helium`. `gemini-3.8-flash` is retained only as legacy compatibility.

| Model ID | Status | `reasoning.levels` | Default | `max_output_tokens` | Generation wire | Notes |
|---|---|---|---|---|---|---|
| `gemini-4-carbon` | primary | `["low","medium","high"]` | `"medium"` | not pinned (`outputTokenLimit=32768`) | `google_level` | Single non-streaming hop limit 32K; no `xhigh` or `minimal`. |
| `gemini-4-neon` | primary | `["low","medium","high","xhigh"]` | `"high"` | `65536` | `google_level` | Unified 1M context; no `minimal`. |
| `gemini-4-hydrogen` | primary | `["low","medium","high","xhigh"]` | `"high"` | `65536` | `google_level` | Unified 1M context; no `minimal`. |
| `gemini-helium` | primary (preferred official ID) | `["minimal","low","medium","high","xhigh"]` | `"high"` | `65536` | `google_level` | Official doc (`https://aistudio.google.com/docs/whats-new-gemini-helium`), 1,048,576 input / 65,536 output; eligible for auto-title `minimal` + 64 cap. `gemini-4-helium` retained as compatibility alias. |
| `gemini-3.8-flash` | legacy compatibility | `["low","medium","high"]` | `"medium"` | not pinned (`outputTokenLimit=65536`) | `google_level` | Removed from the four preferred primary models; kept in Kernel catalog for backward compatibility. |

Deprecated / rerouted models (`gemini-4-argon`, `gemini-3.7-flash`, `gemini-3.5-flash`) are not recommended for new selection.

## Defects fixed in this audit

1. **Missing `gemini-helium` / `gemini-4-helium` capabilities, doc URL, and unnumbered fallback** (`fixtures/provider-dialects/model-capabilities.canonical.json`, `crates/provider/src/dialect.rs`):
   - Added 4 exact JCS-sorted rows (`google_generation_v1` and `google_interactions_v1` for `gemini-helium` and `gemini-4-helium`) citing `https://aistudio.google.com/docs/whats-new-gemini-helium` (SHA-256 `3775060170755b4695894328a2b3b0b0b097c15ca80bf2c9e62f3dba3df8c503`, 58 profiles total).
   - Extended `dialect_uniform_capability` to cover unlisted `gemini-helium*` alongside `gemini-4*`/`gemini-3*` (`GoogleLevel`, `["low","medium","high"]`, default `"medium"`).
2. **Eager-tool transport-loss `error.sealed` carrier and provider/worker boundary** (`crates/provider/src/normalize.rs`, `crates/provider/src/lib.rs`, `crates/worker/src/turn_terminal.rs`):
   - Exposed `provider::partial_fragment_call_ids(dialect, partial)` (reusing `google_function_call_id` for `google_generation_v1` `parts[].functionCall` including positional `gemini_call_{index}` fallback and rejecting explicit empty `id`, `required_string` for `google_interactions_v1` `function_call.id`, and preserving existing non-Google `tool_use.id` / `call_id` semantics verbatim).
   - Updated `partial_carrier_for_eager_calls` in `crates/worker/src/turn_terminal.rs` to call `provider::partial_fragment_call_ids` and keep only eager-call coverage checking and `error.sealed` ledger persistence in `worker`.
3. **Streaming `google_generation_v1` omitted `functionCall.args`** (`crates/provider/src/normalize.rs`):
   - `StreamAccumulator::google` now defaults omitted `args` to `{}` (matching non-streaming `normalize_google`) so zero-arg calls do not fall into `$tekes.invalid_arguments`.
4. **Google Generation HTTP and SSE error envelopes** (`crates/provider/src/normalize.rs`):
   - Added `top_level_error_envelope` so single-element `[{"error": ...}]` responses from `:streamGenerateContent?alt=sse` normalize identically to object error envelopes on both non-200 HTTP responses and in-stream SSE frames, preserving `ContextOverflow` (HTTP 400 / `INVALID_ARGUMENT`) and structured `provider_error`.
   - Guarded `is_google_trailing_metadata` with `top_level_error_envelope(AdapterId::GoogleGeneration, value).is_none()` so late error frames after `finishReason` remain rejected as `"provider data follows terminal"`.
5. **Official `FinishReason` / Interactions `cancelled` / SSE `function_call` framing** (`crates/provider/src/normalize.rs`):
   - Added `MISSING_THOUGHT_SIGNATURE`, `NO_IMAGE`, `IMAGE_OTHER` to `finish_from_reason` (`ProviderError`).
   - Added explicit `cancelled` / `canceled` handling in `interactions_status_outcome` and `normalize_interactions` (`ProviderError`, `incomplete_reason: "cancelled"`, `steps` optional).
   - Allowed deferred `id`/`name` in `content.delta` after bare `content.start` (`type: "function_call"`), tolerated empty-text `thought_summary`/`arguments_delta` chunks, emitted `ToolDelta` for `arguments_delta`, and wrote `id`/`name` into `interaction_steps` in both `completed_fragments()` and `finish()`.

## Offline verification (this audit run)

No live API requests, secrets, or user data were accessed in this audit run. All commands below were executed offline with `cargo +1.95.0 --offline --locked -j 2` and passed:

- `cargo +1.95.0 test --offline --locked -j 2 -p provider --lib` — **44 passed; 0 failed**
- `cargo +1.95.0 test --offline --locked -j 2 -p provider --test dialect_profiles --test slice7_gates --test turn_finality --test anthropic_messages_alignment --test native_deferred_routing`:
  - `anthropic_messages_alignment` — **13 passed; 0 failed**
  - `dialect_profiles` — **25 passed; 0 failed**
  - `native_deferred_routing` — **1 passed; 0 failed**
  - `slice7_gates` — **13 passed; 0 failed**
  - `turn_finality` — **18 passed; 0 failed**
- `cargo +1.95.0 test --offline --locked -j 2 -p tekes-worker --bins -- google_generation_eager_tool_loss_seals_thought_signature_for_retry google_interactions_eager_tool_loss_seals_partial_carrier_for_recovery transport_loss_after_eager_dispatch_seals_completed_items_for_the_retry eager_dispatch_executes_anthropic_call_before_message_stop_bytes eager_dispatch_executes_ready_call_before_response_terminal_bytes` — **5 passed; 0 failed** (172 filtered out)

## Operator independent live verification & remaining gaps

Operator-run live checks reported independently of this offline audit:

- `gemini-helium` succeeded on Generation streaming, Interactions non-streaming, low-tier reasoning on both protocols, and a native process tool turn (`--verify-desktop-turn`). Note: `--verify-desktop-turn` is a native process tool turn, not a GUI check.
- GUI / Settings model discovery and display ordering are verified separately outside `TekesKernel`.

Remaining live checks not executed in this offline run (operator-run only):

- `scripts/run-live-google-schema.py --provider-id <direct_google_id> --scenario thinking|generation-features|interactions-features|auto-title`:
  - Verify `gemini-helium` across explicit `minimal` / `medium` / `high` / `xhigh` thinking levels and auto-title `minimal` + 64-token cap on both Generation and Interactions.
  - Verify `gemini-4-carbon` stays within the 32K non-streaming hop limit and fails closed for auto-title.
  - Verify `gemini-4-neon` and `gemini-4-hydrogen` fail closed for auto-title and round-trip `thoughtSignature`.
- `scripts/run-live-kernel.py --providers <direct_google_id> --scenarios parallel_tools,write_read`:
  - End-to-end worker streaming, tool execution, and recovery on both `google_generation_v1` and `google_interactions_v1`.
- Cloudflare AI Gateway (`cloudflare-native-google`) `cf-aig-authorization` live smoke if enabled in deployment.
