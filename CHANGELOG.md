# Changelog

Notable changes per release. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow the
workspace version in `Cargo.toml`.

## Unreleased

## 0.10.0 - 2027-01-01

- Project conversation history for the selected provider when switching API dialects, preserving the session ledger and compatible tool history.
- Expand Google model capabilities and handle partial tool calls consistently for Google Generation and Interactions. Session Endpoint Protocol remains at v4.

## 0.9.27 - 2026-12-26

### Fixed

- Report provider authentication failures without exposing upstream response bodies. Rebuild older projection journals atomically on first open while preserving the source event ledger (Refs #188).

## 0.9.26 - 2026-12-17

### Changed

- Gemini 4 / 3.x model capabilities, Interactions protocol recovery, and latest features (#183, #184, #185, #186):
  - Catalog `gemini-4-neon`, `gemini-4-hydrogen` (`default: "high"`, `max_output_tokens: 65536`), `gemini-3.5-flash-lite`, and `google_interactions_v1` parity (`gemini-2.5-pro`, `gemini-2.5-flash-lite` scoped to `["high"]`, `gemini-3.1-pro-preview`, `gemini-3.6-flash`), with safe `GoogleLevel` fallback for unlisted `gemini-3*`/`4*` SKUs and `GoogleBudget` for unlisted `gemini-2.5*`.
  - Normalize Interactions top-level `thought` steps, align `sealed_from_normalized()`, add `completed_fragments()` recovery, accept `interaction.start`/`content.*`/`interaction.complete` SSE aliases, normalize `status: "incomplete"` with `continuation_token` as `FinishReason::Length`, recognize Google HTTP 400 `INVALID_ARGUMENT` / Interactions `invalid_request` context-overflow errors as `FinishReason::ContextOverflow`, and emit `includeThoughts: true` / `thinking_summaries: "auto"` when `reasoning_effort` is omitted.
  - Add multimodal `tool_result` parts (`functionResponse.parts` / `function_result.result`), `media_resolution` controls (per-part `resolution` propagation on `google_interactions_v1` and `generationConfig.mediaResolution` + per-part `mediaResolution.level` on `google_generation_v1`), automatic thread title support on eligible Google models, `background: true` polling (`prepare_interaction_poll` / `HttpRuntime::poll_interaction`), opt-in built-in tools (`google_search`, `url_context`, `code_execution`, automatically setting `toolConfig.includeServerSideToolInvocations` alongside `functionDeclarations`), `response_json_schema`, and empty `systemInstruction` omission.
- Workspace service batching/pruning/`--serve` (#180), endpoint incremental projection cache and first-line journal retirement (#181), and schema/supervisor/`thread.list` contract improvements (#182).

## 0.9.25 - 2026-12-13

### Fixed

- Launch sandboxed tools on macOS when the Kernel binary directory is reached through a symlink, preserving the same filesystem policy (#177).
- Keep V4 inventory updates that arrive while the initial snapshot is being built, so clients see workers settle even during startup (#176).
- Update only the affected inventory row for targeted notifications, avoiding a full copy and comparison of all thread summaries on every worker status change (#175).

## 0.9.24 - 2026-11-27

### Fixed

- Submission receipts, cancellation teardown, and legacy ledger reconciliation (#169, resolving #166, #167, #173): ensure saturated-lease or dropped-receipt retries never contradict durable execution or poison archived sessions, tear down shell/helper/descendant process groups cleanly on `session.cancel` or bootstrap EOF with no late writes after stop or re-run on recover, reconcile legacy `session.prompt` `Complete(internal)` records strictly read-only on `main.jsonl` behind real sync barriers, and roll back / fail closed on unsynced receipt carriers until `full_sync` succeeds.
- Runtime semantics, steering, V4 contract, and automatic titles (#170, resolving #147, #148, #160, #161, #168): preserve `supervisor_lost` attribution distinct from unknown upstream outcomes and provider rejections, reject invalid `steer` on idle/settled sessions and remove admitted steers from pending queues after delivery while preserving one journal message and post-settle model selection, align built-in bootstrap v1 and V4 HTTP/WebSocket capabilities and retired routes, and gate automatic title generation cleanly.
- Endpoint durability barriers and dynamic MCP recovery (#172, resolving #158, #159): enforce deduplicated sync barriers across store/worker/supervisor paths and recover cleanly from dynamic MCP server crashes and catalog changes.

### Changed

- Supervisor and store overhead reductions (#171, resolving #162, #163, #164, #165): eliminate idle poll, projection, search, and validation overhead with catalog-backed listing and verified endpoint journal checksums.

## 0.9.23 - 2026-11-18

### Changed

- DeepSeek, GLM, and Kimi adapters (#135): add `image` input support on `deepseek_chat_v1`, `glm_chat_v1`, `kimi_chat_v1`, and `deepseek_anthropic_v1`, group assistant `[reasoning, text, tool_call*]` into a single Chat message, enable `cache_control` breakpoints and `ThinkingWire::DeepseekAnthropic` (`deepseek-flash`, `deepseek-v4-pro`, `max_tokens: 64000`, `reasoning_disabled`, `title_max_output_tokens`) on `deepseek_anthropic_v1`, extend worker quoted-null repair to `deepseek_chat_v1` and `deepseek_anthropic_v1`, use `ToolChoice::Auto` in compaction summaries for non-forcing thinking profiles, and catalog GLM-5/5.1/5.3* plus Kimi K3.1 Pro SKUs.
- OpenAI Responses and Anthropic Messages alignment (#136): normalize `turn_limit` / `pause_turn` / `content_filter` / overflow `incomplete` terminals, `failed` structured errors, `refusal` parts/deltas (`content_filter` + `stop_details`), SSE `error` frames, `cache_write_tokens`, and `input_transformations` on Responses; scope `thinking.block_binding` + `thinking-binding-controls-2026-08-01` strictly to native Anthropic routes, scale `ThinkingWire::Budget` effort budgets with `max_tokens >= budget_tokens + 4096`, degrade forced `tool_choice` to `auto` when `thinking.type == "enabled"`, handle `model_context_window_exceeded` / `stop_sequence` / SSE `error`, and route `cloudflare-native-openai` Gateway requests with `cf-aig-authorization`.
- Gemini Generation and Interactions upgrades (#137): distinguish `ThinkingWire::GoogleBudget` (Gemini 2.5) from `ThinkingWire::GoogleLevel` (Gemini 3.x / 4.x) with `includeThoughts: true`, add Gemini 2.5/3.1/4 SKUs (`gemini-2.5-pro`, `gemini-2.5-flash-lite`, `gemini-3.1-pro-preview`, `gemini-4-argon`, `gemini-4-carbon`, `gemini-4-hydrogen`), fix camelCase `fileData` and adjacent `user`/`tool` merging, support deterministic `gemini_call_{index}` IDs when `GoogleGenerationV1` omits optional `functionCall.id`, retain streamed `completed_fragments`, tolerate trailing metadata-only SSE chunks, normalize empty-candidate `promptFeedback`, Gemini `finishReason` codes, and `totalThoughtTokens`, align `google_interactions_v1` with `user_input` / `thought` / `thinking_summaries: "auto"` / media inputs / explicit `tool_choice`, and support `cloudflare-native-google` Gateway authentication.

## 0.9.22 - 2026-11-08

### Fixed

- Return only verified and released sessions in `sessions.recover` receipts. Quarantined or unreadable sessions are no longer incorrectly reported as recovered; healthy sessions in the same request continue to recover.

## 0.9.21 - 2026-11-08

### Fixed

- Preserve a durable user Stop through recovery settlement so Session Endpoint consumers observe `aborted`, including interrupted provider and reconcile-only adopted responses.
- Preserve Stop delivery while reading remote-task cancellation replies, avoiding a repeated deferred Stop in the reply iterator.

## 0.9.20 — 2026-11-05

### Fixed

- Publish durable buffered-provider tool calls and results before a subsequent model request, including approval parking. Connected consumers can deliver completed tool output without waiting for that request; eager dispatch, journal ordering and protocol versions remain unchanged.

## 0.9.18 — 2026-10-29

### Changed

- Journal follow and page reads load their validated endpoint journal without computing an unused actionable-request list. Mux registration retains its complete actionable loading; verification, reconciliation, frozen cuts, historical submission hydration, and quarantined-history fallback are unchanged.

## 0.9.17 — 2026-10-28

### Fixed

- Rebuild version-5 derived endpoint caches before replaying the changed user-stop projection, preventing an immutable-slot identity conflict after upgrade. Only the existing derived-cache retirement path is used; semantic ledger bytes, configuration, and pending input are not rewritten. Clients re-baseline through the existing journal-generation contract.

## 0.9.16 — 2026-10-28

### Fixed

- Describe the exact known `transport` / `user_stop` response as a user-requested stop. Preserve the public error classification and shape; unknown details remain sanitized and existing history is not rewritten.

## 0.9.15 — 2026-10-28

### Fixed

- Hand off an interrupted queue transaction once after its worker has conclusively exited, preserving the original transaction identity and startup ordering. A still-running worker retains its failure, so cancelling a run and immediately removing a pending message cannot introduce a second ledger writer.

## 0.9.14 — 2026-10-28

### Fixed

- Preserve the target input’s sealed submission snapshot when editing or steering queued input, including durable retries, so live messages and reopened history retain identical metadata. Legacy inputs without a snapshot remain unchanged.

## 0.9.13 — 2026-10-27

### Fixed

- Receipt public queue transactions while a provider request is still active, preserving startup protocol ordering and the existing single-writer transaction ledger.
- Publish durable turn-open notifications before provider dispatch so consumed inputs retire from connected consumers' queue projections.

## 0.9.9 — 2026-10-26

### Fixed

- Route approved `context archive` calls through the existing session admission gate and idempotent management journal. Notify connected SessionEndpoint consumers when the archived session leaves the active list, preserving tool result and archive safety contracts.

## 0.9.2 — 2026-10-19

### Fixed

- Align Full Access approval mode with foreground shell/helper execution and
  newly started background jobs. The trusted session grant removes Kernel
  filesystem/network sandbox ceilings; OS permissions continue to apply.
- Re-read permission selections for subsequent tool batches and job starts,
  including revocation back to Workspace Write, without restarting a session.
- Preserve restricted-mode fail-closed sandbox checks and private validator
  isolation. Bind background job policy and launcher authority to the same mode.
- Permit native host file paths under Full Access while keeping workspace undo
  history scoped to workspace edits. Clarify the advertised permission description.

## 0.9.1 — 2026-10-18

- Add authenticated, read-only bounded child history with verified root/child ownership,
  frozen endpoint cuts, prefix revisions and effective task-source context.
- Reuse the endpoint projector in memory without activating workers, repairing ledgers
  or creating endpoint journals. Bounded child control remains unavailable.
- Refresh the generated architecture atlas for the added public API.

## 0.9.0 — 2026-10-17

### Session execution boundary

- Session creation accepts an immutable `ExecutionConfig` value, without named
  Environment, workspace or Folder catalog dependencies. Genesis records only
  Session identity and execution authority; its ledger reader floor is 5.
- Separate Session operation recovery from retired management journals; use
  recorded cwd for inventory and explicit `session.archive` / `session.unarchive`.
- Remove workspace create/rename/relocate from the public base route table and
  Environment/Folder/workspace policy administration from application bootstrap.
- Keep MCP HTTP and host-owned stdio connections/invocation in Kernel, selected
  explicitly by each Session. Bind HTTP grants to their purpose and destination;
  recheck credential generations and original reconnect contracts.
- Move local MCP startup/environment/reaping to an independent CLI host, without
  Tekes or ClientKit dependencies. App hosts supply the same stream interface.
- Delete old management implementations and remove MCP registry/OAuth, plugin
  administration, directory management and scheduling from Kernel assembly.
  Project skills/hooks are no longer enabled by Folder trust.
- Keep project AGENTS text under explicit execution roots while excluding
  ambient project skills/hooks. The CLI relay observes disconnects even when
  an MCP server stops reading stdin, and reaps the blocked child.
- No compatibility with 0.8 or 0.7 is provided. App hosts must supply immutable
  execution values, private bootstrap v1 and Session Endpoint protocol v4. New
  Session ledgers require reader version 5. Preserve older storage separately;
  this release does not migrate it.
- The standalone CLI owns local MCP process preparation and reaping; Kernel
  connects HTTP or supplied stdio channels and performs Session-scoped calls.

## 0.8.0 — 2026-10-16

Sessions own their environment and Folder scope; workspace routes remain a
compatibility layer. Folder trust requires explicit local host approval, and
MCP ownership follows trusted User, Folder and verified Plugin identities.
Built-in hosts must use private bootstrap v1 with Session Endpoint protocol v3.
New ledgers require reader version 3 and are read-only to 0.7 readers.


- Folder edits now stage catalog changes behind the session ledger commit,
  recover interrupted publications, and leave the catalog unchanged on a
  rejected configuration or uncommitted append.
- MCP stdio shutdown reaps an already exited group leader before retrying
  Darwin's zombie-group EPERM; signal errors no longer bypass child/stderr
  cleanup, and persistent permission failures remain errors.
- Clarify that preset model availability is checked only for the winning
  `defaults`; overridden defaults are shape-checked and omitted from the
  frozen preset and its digest.

- Host-wide cross-session context reads/messages,
  explicit `context.search {scope:"all"}`, and optional workspace filtering
  for thread title search. State controls retain the acting session's
  approval policy; delivered content retains the receiver's permissions.

- Optional `environments.v1` list/save administration
  and `session.create {environment}` select a named launch-time reference.
  Saves use revision CAS and durable retries; running snapshots stay fixed.
  ClientKit environment integration remains separate; legacy create defaults to `local`.

### Added
- `session.create {cwd}` registers a `cwd` that no workspace folder matches,
  exactly as `workspace.create` would (seeded policy, metadata), instead of
  failing with `workspace-invalid-path`. The title is the folder name, or the
  first free `name (n)`. The registration is its own durable workspace
  operation keyed by an id derived from the request's rpc id, so a retried
  create resumes it. The response is unchanged.
- `config/environments.json`: named environments sessions run in, with the
  built-in `local` (network on, no toolchains, no wall cap). A session
  resolves in its genesis environment (unknown fails closed). While
  workspaces exist an environment meets the workspace policy: it can switch
  the network off, lower the wall-time cap and add read-only toolchain roots,
  never writable roots. `local` leaves the workspace policy as it is.
- Genesis `environment` and `folders`: `session.create` records the
  environment (requested ID, default `local`) and the stable ids of the session's folders. They are
  references resolved at launch (relocation is followed), not frozen paths.
  Sessions without them read as `local` with every workspace folder
  (`profile::SessionScope::environment` / `folders`).

### Changed
- Session inventory derives each cwd from its own genesis and stable folder
  binding, including relocation, instead of the workspace's first folder.
  `folders.v1` adds path-based grouping and recoverable folder relocation;
  old workspace routes remain compatible and relocation never grants trust.
  Both relocation routes notify existing inventory subscribers. Legacy thread
  cards retain the derived cwd without repeated genesis decoding. Plugin store
  installation and recovery now serialize across independent handles, so MCP
  background admission cannot collect another install's active staging files.
- Folder trust now requires local host approval, with closed request/status/revoke
  RPCs, durable identity/revision checks, and execution-time hook/skill admission.
  Revocation rejects queued work and invalidates frozen resources and MCP peers.
- MCP pools use canonical global User, Folder and verified Plugin owners, with
  effective configuration, trust and credential generations in their keys.
  Equivalent aliases share one retained process; conflicts have no chosen winner.
  Session scopes and resource reads use the same owner/trust resolver.
- Built-in launch credentials now use a private, bounded stdin bootstrap frame.
  Legacy endpoint/selected credential environments and the unauthenticated
  optional Web Client are rejected. ClientKit adapts this launch contract in
  [`b386170`](https://github.com/TekesApps/TekesClientKit/commit/b386170);
  consumers must include that adaptation before bundling 0.8.0. The endpoint
  bearer and provider credential lookup semantics are unchanged.
- Shared user instructions are permanently write-protected alongside Kernel
  storage: launch snapshots freeze the actual host-selected directory for
  worker file guards, command sandboxes and detached jobs. The default
  `~/.agents` and missing-path aliases are protected too; Linux refuses a
  writable ancestor when a required protected mount does not exist.
- A session's recorded `folders` are its folders: its cwd list, instruction
  capture and writable roots come from them only. `workspace.addFolder`
  reaches sessions created afterwards and no longer widens existing ones.
  `workspace.removeFolder` refuses a folder a session records, as it already
  refused one a session is bound to.
- Ledger reader version 3: a genesis that records `folders` sets
  `min_reader` 3 (fork and `context` start included), so a reader that
  predates the field opens the session read-only instead of widening it to
  every workspace folder. Sessions created by this build are read-only to
  0.7 builds.
- `session.create` freezes the snapshot it resolves in the environment and
  folders it records, and the worker launch resolves in the ledger's own
  genesis scope.
- Sessions derived from another (fork, `context` start) copy one closed set
  of genesis fields (`schema::GENESIS_INHERITED_FIELDS`); fork builds that
  part of its genesis from the list, so a new field cannot be dropped
  silently.
- One resolver for a session's configuration scope (`profile::SessionScope`):
  the workspace and folder binding come only from the session's genesis, and
  every capture of instructions uses the same three inputs (the service
  user's `~/.agents`, the workspace data directory
  `<storage-root>/workspaces/<id>`, and the bound folders). It replaces copies
  in the endpoint config snapshot, fork preset resolution, worker launch, and
  the file, root, resource and tool catalog reads.

### Fixed
- A session started by the `context` tool dropped the caller's
  `folder_binding`, `identity_profile` and `preset`. In a multi-folder
  workspace it could not resolve its configuration at all, and it lost the
  caller's preset. It now inherits the same fields as a fork.
- `session.create` and `session.fork {preset}` validated a preset's `skills`
  against instructions read from `<home>/.agents` and
  `<home>/.agents/workspaces/<id>` (with `<home>` the storage root), while the
  worker launch reads the service user's `~/.agents` and
  `<storage-root>/workspaces/<id>`. A skill could be accepted at create and
  missing at launch, or the reverse. `session.presets.resolve` used a third
  directory. All now read what the launch reads, and
  [instruction-snapshot](spec/instruction-snapshot.md) names that directory
  (it previously named `~/.agents/workspaces/<id>`, which no launch read).
- `tools/list` and `tools/resolve` with a `sessionId` from another workspace
  resolved one workspace's configuration under the other session's folder
  binding; the mismatch is now refused.

### Security
- Kernel-owned directories (the storage root and the platform credential
  store) are never writable by a session, even beneath a writable folder such
  as the home directory. Sandbox policies gain `protected_roots`, omitted when
  empty so existing policy bytes and digests are unchanged:
  - Seatbelt denies writes beneath each protected root and to each of its
    ancestors within a write root, so renaming an ancestor cannot move the
    protected tree out from under the rule.
  - Bubblewrap binds each protected root read-only inside the writable bind.
  - Landlock cannot carve out a subtree, so it refuses such a policy and the
    session needs bubblewrap.
  - A job's own state directory beneath the storage root stays writable.
  - `write`/`edit`/`apply_patch` targets and `shell`/`job` writable paths
    inside a Kernel-owned directory, including through a symlink, are refused
    before a policy is derived.
- Folder entry (`workspace.create`, `workspace.addFolder`,
  `workspace.relocate` and the registration above) refuses `/`, a
  non-directory, and a Kernel-owned directory or any path inside one, with
  `workspace-invalid-path`. A folder that contains them, such as the home
  directory, is allowed.

## 0.7.3 — 2026-10-15

Session presets can set the model a session starts with (`defaults`), the
named task input rules gain focused unit tests, and closing a mux stream no
longer ends the whole connection.

### Added
- Session preset `defaults {provider, model, reasoningEffort?}` (top level or
  inline layer): the model a session starts with. It is checked exactly as
  `session.selectModel` checks a model (`unknown-model` otherwise), frozen in
  the genesis preset, and written as the session's settings at
  `session.create` (and for a `session.fork {preset}` destination). The top
  level wins over layers, and a later layer over an earlier one.
  `session.presets.resolve` returns the resolved `defaults`.
- Unit tests pinning named task input resolution: mappings only from earlier
  completed tasks, typed recoverable rejections, unchanged direct paths, the
  latest preceding delegation on re-execution, and seeds resuming unchanged
  (#65).

### Fixed
- `remote.mux`: frames already queued for a stream the client closed ended the
  whole connection with `protocol-error` ("semantic stream violated baseline
  or sequence"), failing every other stream and pending request on it. Each
  `open` now gets its own token, and queued frames whose stream was closed (or
  reopened under the same id) are dropped before validation; frames of open
  streams are validated exactly as before. Reported, diagnosed and fixed with
  a regression test by the ClientKit integration.

## 0.7.2 — 2026-10-15

A session preset's `skills` now resolve by package name end to end; automatic
identity selection no longer reads a screenplay request as coding; consumer
specific test data and the consumer live scenario are removed from the
repository.

### Fixed
- A session preset's `skills` were validated against the instruction
  snapshot's per-file resource keys (`<package>/SKILL.md`) while the worker
  narrows its skill catalog by package name, so a preset naming a package was
  refused as `unknown-skill`, and one naming its `SKILL.md` path passed
  creation but lost the package at launch without a notice. `session.create`,
  `session.presets.resolve` and the launch's `preset_skill` notice now all use
  package names (`ResourceCatalog::skill_package_names`), as the spec states.

### Changed
- Automatic identity selection treats `script`/`脚本` as a code signal only when
  the first request carries no creative-writing signal (screenplay, episode,
  scene, character, dialogue, 剧本, 剧情, 分集, 角色, 台词, ...), and a
  creative-writing signal alone now selects `general`. A request to write a
  screenplay that mentions a shooting script no longer opens as coding. Explicit
  `identityProfile` and presets are unaffected.

## 0.7.1 — 2026-10-15

Session preset conveniences for clients aligning to 0.7.0. Additive only:
no existing field changes meaning.

### Added
- `session.presets.describe` publishes `selectableTools`, the fixed tools a
  preset's `tools` may name.
- `session.presets.resolve` reports `mcpReadiness` for each MCP reference
  against the catalog a launch would bind now (`ready`, `incomplete` with
  `missingTools`/`refusedTools`, `failed`, `unavailable`), so a client's CI
  catches a misspelled or removed MCP tool before a session launches. Advisory
  only; the result digest is unchanged.
- A launch whose preset selects a skill the instruction snapshot no longer has
  records one `preset_skill` warning notice naming it (the skill was already
  absent from the run; now the session learns why).
- Tests for the delegated child inheriting its parent's preset or identity.

## 0.7.0 — 2026-10-15

Session presets: a session opens with the workspace base plus ordered domain
layers, and may select its own fixed tools, MCP servers (by name) and skills.
The preset is resolved once at `session.create` (or `session.fork`), frozen in
genesis and enforced by the protocol: a closed refusal set (`preset-invalid`),
a byte-exact render oracle and the dry run `session.presets.resolve`. Sessions
without a preset render and behave exactly as in 0.6.0. The ledger reader
version is 2; an older Kernel opens a preset session read-only.

### Added
- Session presets (`session.create {preset}`): the workspace base (`general`,
  the default, or `blank` via `WorkspacePolicy.base`) plus ordered layers,
  either Kernel layers (`coding`) or inline layers with their own identity line
  and duty text. The resolved preset is frozen in genesis, copied by forks and
  delegated children, and reported in inventory as `preset {base, layers,
  digest}`. Contract: `spec/session-endpoint.md` ("Session presets").
  - New capability `sessionPresets.v1`: `session.presets.describe` publishes
    bases, Kernel layers, limits and refusal reasons;
    `session.presets.resolve {workspaceId, preset}` is a read-only dry run that
    returns the rendered preset text and digest.
  - New closed error `preset-invalid {reason, layer?, field?}` on
    `session.create`. Members that carry MCP definitions or credentials are
    refused as `secret-in-preset`; layer `defaults` is reserved
    (`unsupported-field`).
  - Session-level selection: `tools` (fixed tools), `mcp` (registered servers
    by name plus tool names; the definition stays in `mcp.v1`) and `skills`.
    The selection replaces the workspace `allowed_tools` for that session at
    every launch and is still met by the instruction policy; `skills` narrows
    what `skill_explorer` and `skill` see. A server removed after creation
    fails the launch (`invalid_reference`) instead of silently dropping its
    tools.
  - `session.fork {preset?}`: a fork copies the source's opening unless the
    request carries a preset, which is resolved under the source workspace and
    replaces it in the destination. `session.fork` may now return
    `bad-request` and `preset-invalid`.
  - Preset and MCP definition digests are written `sha256:<hex>`. The asset
    form `sha256-<hex>` made ledger rewrites (fork, redact) look for a
    nonexistent asset, so forking a preset session failed.
  - `identityProfile` stays as sugar and renders byte-for-byte as before;
    sessions without a preset keep their identity-profile genesis.

### Changed
- The ledger reader version is 2 (`schema::READER_VERSION`). A genesis that
  carries a preset sets `min_reader` 2, so an older Kernel opens such a session
  read-only instead of rendering it with the wrong prompt. Ledgers with
  `min_reader` 1 read and write exactly as before.

## 0.6.0 — 2026-10-14

The system prompt is now an identity line, shared general efficiency rules and
profile-specific rules. General sessions gain the two domain-neutral rules
(stop when done, be concise); on deepseek-flash a non-coding general session
costs 27% less, and coding cost is unchanged. `session.initialPresets` keeps its
shape, but `configurationText` is now the composed profile text, and the
guidance fixture moves to format 5.

### Changed
- The root system prompt splits each profile into an identity line, shared
  general efficiency rules, and profile-specific rules. The two domain-neutral
  coding rules (stop and report when the requested work is done; be concise, no
  narration before each tool call) now apply to `general` sessions too; the
  coding-only rules (done when the requested tests pass, no extra fuzz scripts,
  check results by running tests) stay in `coding`. The identity line stays
  first. Contract: `spec/builtin-tools.md` ("Model-facing tool guidance").
  Measured on deepseek-flash (6 vs 6 runs per corpus): a non-coding general
  session costs 27% less (p = 0.0065); coding cost shows no significant change
  (`docs/benchmarks/general-rules-2026-10.md`).
  - Prompt files under `crates/tools/prompts/` are now `general-identity.md`,
    `general-rules.md`, `coding-identity.md` and `coding-rules.md`;
    `fixtures/tools/builtin-tool-guidance.canonical.json` moves to format 5 with
    one key per file. The new digest opens a `system_change` epoch for existing
    sessions.
  - `session.initialPresets` `configurationText` is now the composed profile
    text (`IdentityProfile::profile_text`), still with `{model}` unresolved; it
    is no longer the raw content of a single file.
  - `tools::CODING_PROFILE` and `tools::GENERAL_PROFILE` are replaced by
    `CODING_IDENTITY`, `CODING_RULES`, `GENERAL_IDENTITY`, `GENERAL_RULES` and
    `IdentityProfile::profile_text`.

### Added
- `scripts/bench/run_ab.sh`: interleaved Kernel-vs-Kernel A/B runs of two
  checkouts through the recording proxy (`scripts/bench/README.md`).
- `research-brief` live corpus: a three-turn non-coding task with a hidden
  acceptance check (`scripts/research_brief_acceptance.py`), and
  `run-public-flow.py --identity-profile` to run a corpus under a chosen profile.

## 0.5.0 — 2026-10-14

Toolchain moves to Rust 1.95.0. The MCP client additionally speaks the tasks
extension (SEP-2663) used by the official Rust SDK; every handshake now
declares it. No existing wire field changes meaning; SEP-1686 servers are
unaffected.

### Changed
- The pinned Rust toolchain moves from 1.85.1 to 1.95.0 (`rust-toolchain.toml`,
  workspace `rust-version`). Behavior is unchanged; the new compiler's lints are
  fixed in place (let chains for collapsible `if`s, a few rewrites, and
  `#[allow]`s with a stated reason where reshaping a public type or giving up a
  deliberate non-short-circuit would change behavior). `Cargo.lock` gains only
  the dev-dependency tree of the official Rust MCP SDK (see "Added").

### Added
- MCP tasks extension (SEP-2663, `io.modelcontextprotocol/tasks`), as implemented
  by the official Rust SDK `rmcp` 3.x, alongside the existing SEP-1686 support
  (no change for SEP-1686 servers). Contract: `spec/mcp-runtime.md` ("Tasks
  extension shapes").
  - Every MCP client handshake now declares
    `extensions["io.modelcontextprotocol/tasks"]: {}` (`initialize`
    capabilities, and the `clientCapabilities` request metadata of modern
    peers). A server that creates tasks only for declaring clients, such as
    `rmcp`, now returns them; before, such a server never created a task and
    answered `-32021` to task methods.
  - A flat `resultType:"task"` `tools/call` result becomes the Kernel creation
    shape `{"task":{...}}` and binds the durable continuation exactly like a
    SEP-1686 task. Flat `tasks/get` payloads (`ttlMs`, `pollIntervalMs`, inline
    `result`, `error`, `inputRequests`) are accepted; `tasks/result` is sent only
    to peers advertising the top-level `tasks` capability.
  - Task augmentation does not require `execution.taskSupport`: a peer that
    advertises only the extension has no request-side `task` member (the server
    decides per call), and any non-terminal task answer binds a continuation. A
    task from a peer that advertised no task capability fails closed
    (`unknown_effect`). `-32021` from a server that lost the declaration is a
    typed remote error and is not retried.
  - Fixtures `fixtures/mcp-runtime/tasks-extension-*.jsonl` (replayed byte for
    byte), and `crates/mcp/tests/rmcp_interop.rs`, which runs a real `rmcp`
    3.5.1 server (dev-dependency) over stdio in the legacy and modern protocols.

## 0.4.6 — 2026-10-13

Additive wire changes only (see "Wire" below); no existing field changes meaning.

### Fixed
- One MCP tool whose schema the dynamic-schema contract refuses (for example a
  `maxProperties` or `minProperties` keyword) no longer takes its whole server
  down. The tool is excluded alone; the server's other tools project, route and
  stay available, and the server stays `ready`. Before, preparation dropped the
  server (`mcp-server-projection-failed`), the policy naming its tools then
  failed, and the client saw only "Workspace policy exceeds an authority
  ceiling". Present since 0.2.0.
  - Per tool: a schema, description, projected name or external-effect
    declaration the launch validator refuses, and an effectful tool whose
    reconcile tool was refused. Per server (unchanged): spawn, handshake and
    `tools/list` failures, duplicate tool names in one listing, and route or
    pool collisions.
  - Each refusal is a bounded diagnostic (`server`, `tool`, `name`, `code`,
    JSON `pointer`, `keyword`, `reason`) in supervisor.log
    (`mcp-tool-projection-refused`), in an `mcp_tool` session notice per server
    at worker launch, and in `mcp.list`.
  - `workspace.policy.set` accepts a policy that names a refused tool, stores it
    as sent and reports it in `unavailableTools`; the tool is not in
    `tools/list`, `tools/resolve` answers `tool-not-found`, and it is not
    callable. An unknown name, an unavailable server and every ceiling are
    refused as before. The worker launch honours the same rule through the
    launch binding's optional `unavailable_tools`.
  - A refusal reports a projected `name` only when it is a valid launch tool name
    (at most 128 bytes, no ASCII control). A refused tool whose projected name is
    longer is an unknown tool at `workspace.policy.set` (`tool-not-installed`), and
    a refusal whose projected name is also an executable tool's (server `a` tool
    `b__c` against server `a__b` tool `c`) is not reported as unavailable. A policy
    that `set` accepts therefore always yields a valid launch binding, `tools/list`
    and worker launch.
  - The `mcp_tool` notice names at most eight skipped tools, those the workspace
    policy names first, and counts the rest.
  - A route reconnect re-projects the catalog per tool, so a sibling that stays
    refused is not reported as drift of an effectful route.
- `workspace.policy.set` failures say what failed. `policy-escalation` stays the
  code for everything that exceeds what is installed or granted, but `message`
  now differs by cause and `details.cause` is one of `authority-ceiling`,
  `tool-not-installed`, `mcp-server-unavailable`; `details.reason` is as
  precise as before and now lists the offending tool or server names. A policy
  that could not be judged because configuration, instructions or MCP
  preparation failed is reported as `internal` with
  `details.cause = "catalog-unavailable"` instead of as an escalation.

### Wire
- `workspace.policy.set` result: optional `unavailableTools` (at most 32 entries)
  and `unavailableToolCount`, present only when the policy names a refused tool.
- `workspace.policy.set` failure `details`: new `cause`.
- `mcp.list` row `readiness` for a ready server: optional `refusedToolCount` and
  `refusedTools` (at most 32 entries).
- Launch bindings v1: optional `unavailable_tools` (absent when empty, so bytes
  of a launch without refusals are unchanged). Host to worker only.
- New session notice classification `mcp_tool`.
- `mcp` crate: `project_catalog_partial`, `McpToolRefusal`; `project_catalog`
  keeps its all-or-nothing behavior. `profile` crate:
  `LaunchBindings::bind_with_unavailable`, `SchemaRefusal`.

### Known behavior changes
- Host and worker must come from the same release. An older worker refuses a
  launch whose bindings carry `unavailable_tools` (it rejects unknown fields);
  that only happens when a launch has refused tools, which 0.4.5 would have
  answered by dropping the whole server.
- An explicit empty `unavailable_tools` in launch bindings is rejected on decode
  (the host never emits it).
- A server whose only defect is a refused tool is now `ready` with zero or more
  tools instead of `refresh-failed`/`projection-failed`, and a policy naming
  only its refused tools is accepted instead of failing the whole policy.
- The `message` of `policy-escalation` is no longer always "Workspace policy
  exceeds an authority ceiling"; clients should match on `code` and
  `details.cause`.

## 0.4.5 — 2026-10-13

No wire-format change.

### Fixed
- A root could become unbootable: the endpoint exited with status 74 before
  ready, on every launch, with "workspace publication does not match prepared
  revision". The 30 s management-recovery tick staged a synthetic
  `workspace.rename` to repair workspace metadata; a `workspace.policy.set`
  published between that snapshot and its Carriers check, leaving the record
  stuck in `carriers`. `workspace.policy.set` racing `workspace.relocate`
  corrupted the same way. Present since 0.2.0.
  - The tick now heals workspace metadata in place under the management lock and
    stages no operation.
  - `workspace.policy.set` (and the replay of a journaled policy intent) publish
    under the management lock, held only around the publication. Lock order is
    management, then `config/.lock`.
  - A workspace operation that can never complete (`CorruptOperation`) is moved,
    with its payload, to `endpoint-management/quarantine/<digest>/` (`record.json`,
    `payload-root/`, `reason.txt`) and logged as `management-operation-quarantined`;
    recovery and boot continue. A record written by another record version (for
    example a newer Kernel's after a downgrade) is logged and left in place.
  - One failing record no longer stops recovery of the remaining records; the
    first failure is still returned afterwards.

### Known behavior changes
- `workspace.policy.set` can now wait behind a running workspace operation
  (create, rename, relocate, folder edit) for the management lock. If that
  operation changed the workspace meanwhile, the call fails as `stale-revision`.
- A root that is already stuck boots on its first 0.4.5 launch: the stuck record
  moves to `endpoint-management/quarantine/<digest>/` with its payload and
  reason, and boot continues. The interrupted operation (a synthetic rename) is
  not replayed; the workspace metadata is healed instead. No manual repair is
  needed.

## 0.4.4 — 2026-10-13

### Fixed
- Linux Landlock sandbox launches now require ABI 3 so truncation cannot modify
  files outside writable roots. Network-denied tools cannot redirect Unix
  socketpairs to outside endpoints, and seccomp refuses metadata mutations
  that Landlock does not mediate (also within writable roots).

### Added
- Linux bubblewrap/seccomp sandbox backend, requiring bubblewrap 0.4.0 or
  later and unprivileged namespaces but no Landlock support. Automatic
  selection probes bubblewrap first, falls back to Landlock when unavailable,
  and refuses execution when neither can confine the tool. The namespace
  backend permits filesystem metadata changes inside writable roots and
  isolates the network namespace for network-denied tools.
- Detached jobs authenticate their sandboxed runner and retain private host
  launch receipts for reconnecting and stopping. Bubblewrap jobs use verified
  pidfds to terminate the complete PID namespace. Running jobs from older
  versions without a private receipt fail verification after an upgrade;
  finish or stop them before upgrading.
- Native x86_64 and aarch64 Linux sandbox CI gates, including public job-launcher
  tests for filesystem and network isolation, descendants, and failed launches.
  Both backends are tested explicitly before automatic selection, preventing
  fallback from hiding a failed implementation.

## 0.4.3 — 2026-10-13

### Fixed
- DeepSeek Responses now accepts image inputs supported by its API. The dialect capability
  declaration previously rejected an image locally before the request could be sent. Historical
  images are also preserved when a later annotation or text input replays the conversation.
  Non-image file inputs remain unsupported by this dialect.
- This release builds on 0.4.2 and retains its steering, cancellation receipt, context projection
  replay, quarantine locking, and request publication fixes.

### Client compatibility
- Input-bubble image display is fixed separately in TekesClientKit: Kernel image asset references
  now resolve through the existing session-authorized attachment API, including historical inputs.


## 0.4.2 — 2026-10-13

### Fixed
- **Steering while a `subagent` or `task` runs no longer fails the turn (F146-D2).** A steer is
  delivered at the child-wait yield point, so it sat between the spawning call and its
  `child_result` and the provider-context projection rendered it between the `function_call` and
  its output (DeepSeek `http_400 ... No tool output found`; the turn failed and the steer was
  dropped). The projection now re-anchors a steer that falls inside an open call-to-result span
  to just after the last result of that batch (also for a mixed batch of a spawned call and
  ordinary calls); several steers keep their order and a steer outside a span keeps its place.
  The ledger is unchanged, so existing threads heal on their next request. Tests: the 0.4.1 fake
  DeepSeek pairing rule for `subagent`, `task`, a multi-call batch (the ordinary result before and
  after the steer), several steers, a later turn, and a control.
- **`session.cancel` no longer returns `internal` after a successful stop (D6).** When the worker
  had exited at the end of its turn, the stop write hit EPIPE and the route returned the I/O error,
  although the stop was durable. `cancel` now confirms the worker's exit (within a second, like the
  prompt, compact and respond paths) and returns the durable receipt of the locked author; a worker
  that is still running keeps the error. The failure message now carries the stage (`stop-write`,
  `receipt`, `cascade`) and the elapsed milliseconds, so `endpoint-route-error-folded` shows where a
  stop failed, and a `session-cancel-worker-exited` line records the fallback.
- **A thread reopened after a config change shows its new context usage (N1).** The journal
  snapshot labels its projections with `asOfSeq` clamped to the cut, which a client holding the newer
  control baseline does not take as an update. The open now follows the snapshot with
  `contextDetails` then `contextUsage` projection frames carrying their true clock sequence when it
  is beyond the cut (ClientKit 0.1.97 accepts and merges them; the client contract script decodes
  and validates them from a real process). `spec/session-endpoint.md` §session-journal is updated.
  This supersedes the 0.4.0 note that a reopened thread was not guaranteed to show a changed usage.
- **Quarantine decisions no longer rest on two unlocked reads 25 ms apart (O-final m3, n3).** A
  ledger whose unlocked read shows a complete invalid record is judged on a read under a
  non-blocking exclusive lock of the line: a free lock gives an authoritative read, a busy lock means
  a live holder owns the line and the decision is deferred. This covers the main-ledger fold, child
  lines and thread hydration.
- **A request frame refused at the 256-session limit is retried (O-final n4).** The published set is
  restored when the frame fails to go out, so the next reconcile announces it.

### Changed
- The actionables baseline no longer byte-reads unchanged child ledgers on every recompute (O-final
  n2): the prefilter answer is cached against the names and lengths of the child files.
  Threads whose child ledger holds a historical `approval_request` are still folded per recompute.

### Behaviour notes
- After a journal snapshot, clients now receive `contextDetails` and `contextUsage` projection
  frames at their true clock sequence when it is beyond the snapshot's cut (see N1 above); an older
  client treats them as ordinary live projection frames.

### Known issues
- A steer that a turn which failed under 0.4.0 or 0.4.1 already dropped from the model's context
  is not replayed later; only steers delivered with 0.4.2 are re-anchored (L1).
- A child hold written with no doorbell (a child worker dying between its durable append and its
  message) is still seen only through the child-file prefilter, after the next main-line fold (L2).
- Holding a ledger's lock to decide on damage can, for an instant, make a starting worker's
  non-blocking acquire fail with `Busy` (as `probe_line_lock` already does).
- The worker test `permission_mode_file_change_applies_to_the_next_tool_batch` remains
  environment-dependent (see 0.4.1).

## 0.4.1 — 2026-10-13

### Fixed
- **A completed `subagent`/`task` child no longer breaks the parent's next provider request.**
  The parent's durable `state{subkind:"delegation"}` record is model-visible by default and is
  written between the spawning `tool_call` and its `child_result`, so the provider-context
  projection rendered it as a user message between the call and its output. DeepSeek rejects
  that with `http_400 invalid_request_error: No tool output found for tool call <id>`, and the
  thread then failed every turn because each attempt re-rendered the same history. The
  projection now skips `delegation` state rows when it builds the parent's provider context.
  The child still receives its assignment from its seed snapshot (`seed_provider_items`), the
  ledger format and writer are unchanged, and threads already stuck on this shape recover on
  their next request because the context is rebuilt from the ledger. Present since 0.3.0.
  Tests: a fake DeepSeek pairing rule over the real spawn transaction for both `subagent` and
  `task`, a ledger already in the broken state, and an adjacency assertion in
  `production_task_creates_launches_waits_and_pairs_child_once`.

### Behaviour note
- The parent model no longer sees the host-resolved inputs (`resolved_inputs`) or any
  hook-rewritten effective invocation of a spawned `subagent`/`task` call, because the
  delegation record is no longer rendered in the parent's context. It keeps its own call
  arguments and the `child_result`. The child still receives its assignment, including the
  resolved inputs and the effective invocation, from its seed snapshot.

### Known issues
- If the user steers a queued message (the composer's Steer, or auto-steer) while a `subagent`
  or `task` runs, that turn can fail with the same `No tool output found for tool call <id>`
  400, because the steer input is rendered between the spawning call and its `child_result`.
  The thread recovers on the next turn, but the steer text is dropped from the model's context.
  This predates 0.4.1 (a separate cause from the delegation record) and is tracked for 0.4.2.
- The worker test `permission_mode_file_change_applies_to_the_next_tool_batch` depends on how the
  test binary is built: it fails under `cargo test -p tekes-worker` ("fixed tool is not
  available in this launch profile: shell"), also on v0.4.0, and passes in the
  `cargo test --workspace` run.

## 0.4.0 — 2026-10-12

### Changed
- **Lazy boot.** `ready` no longer reads any thread. The boot-time sweep that decoded every
  ledger and journal, repaired every tail, removed ephemeral threads and validated the
  endpoint journals is gone from the readiness path; on a 60-thread, 25 MB root `ready`
  drops from 7 s to about 1 s (Release) and from 47 s to about 4 s (Debug) and no longer
  grows with the number of threads (measured flat to 600). The 256-active-session check no
  longer runs at open: a root with more than 256 active folders boots, and every baseline
  lists all of them. A thread is verified (a torn tail repaired when no line lock is held,
  its ledger folded once, its journal projected) when something needs it: a baseline waits
  at most two seconds and lists the rest as placeholder rows followed by inventory upserts;
  opening a `session-journal` stream, answering a request and spawning a worker verify their
  thread first. Ephemeral-thread and tombstone cleanup, the schedule timer and a background
  card/upgrade pass run after `ready`. Sessions that existed before the process started stay
  deferred (no worker is started for them) until `sessions.recover`; a thread created, forked
  or unarchived by this process is admitted at once.
- **Inventory, workspace, control and actionables baselines** come from thread cards,
  persisted context projections and the request holds on the cards instead of folding ledgers.
- **All-session streams attach lazily.** A new `events.mux` generation attaches no session.
  A session is attached when it is created, forked or unarchived, or the first time a frame is
  published for it; `session/subscribed` is emitted at that attachment. Idle sessions are
  released least-recently-touched first beyond 256 attachments. Clients using only the
  `session-journal`, `session-control`, `actionables`, `session-inventory` and `workspace`
  streams are unaffected.
- Responding to a request finds it through an index (cards, then a byte prefilter of threads
  without a card and of the archive) and reads one thread. The actionables baseline lists pending
  requests of child lines too (verification folds the child lines; a doorbell fold marks them
  unverified and their bytes are prefiltered; live child requests come from the published set). Respond, actionables and
  registration reads use the valid prefix of a ledger instead of failing on a torn tail.
- A journal snapshot carries the thread's current `contextUsage`/`contextDetails` values, with
  `projections.asOfSeq` clamped to the snapshot's `throughSequence` (a label, not the context
  projection clock; ClientKit rejects a projection beyond the cut). The current value is not
  re-sent as a frame, and a client that already holds a higher sequence for the projection (from
  its control baseline) keeps its own value, so a reopened thread is not guaranteed to show a usage
  that changed while it was idle (no worse than before; it never shows a wrong value).
- `thread.search` skips a quarantined thread instead of failing the query; `usage` tolerates a
  torn tail; workspace-membership checks read the genesis line only; the management recovery
  retry runs every 30 s on its own thread and takes the management lock per record.

### Added
- `thread-card.json` in each active thread folder: a derived, content-checked summary of the
  verified ledger prefix (see `spec/session-endpoint.md` §Thread cards and lazy verification).
  Never authority; deleting every card is safe and an older Kernel ignores them. Written
  atomically by a paced background writer (8 fsyncs/s by default, `TEKES_KERNEL_CARD_MAX_PER_SEC`).
- Quarantine: a ledger with no valid genesis or a complete invalid record in the main or any
  child line keeps its inventory row; opening it fails with stream error
  `internal / stream-open-failed {"reason":"quarantined"}`, and it is never rewritten.
- `active-session-limit {limit:256}` as a stream error (`conflict`) when 256 pinned sessions
  already hold the live-event registrations.
- Diagnostics: `TEKES_KERNEL_BOOT_TRACE=1` (phase times and ledger/journal work counters on
  stderr), `TEKES_KERNEL_BOOT_PROGRESS=1` (opt-in `{"type":"boot"}` records before `ready`),
  `TEKES_KERNEL_LIST_COLD_WAIT_MS` (baseline verification budget, default 2000),
  `TEKES_KERNEL_CARD_DEBOUNCE_MS`, `TEKES_KERNEL_CARD_MAX_PER_SEC`.

### Removed
- `ManagementStore::open` / `open_at` from the public API (use `open_light` for requests and
  `open_at_with_queue_driver` for the recovering open at boot).
- The runtime provider route allow-list. The proof registry
  (`fixtures/provider-dialects/profiles.canonical.json`) is no longer compiled
  into the Kernel: a configured provider on a supported dialect runs with the
  endpoint, gateway and model it is given, and an upstream that rejects the
  route fails at request time. Credential headers come from the dialect, and
  the configured endpoint is no longer completed from a proved URL. Readiness
  drops `dialect-unproved` (an unknown dialect is `misconfigured`).
  `--models-available` now prints `[{dialect_id, protocol_family}]` instead of
  proof rows. Removed from the `provider` crate: `AdvertisedDialectProof`,
  `advertised_dialect_proofs`, `configured_route_is_verified`,
  `validate_endpoint`, and `ResolvedDialectProfile::{proof_verified,
  proved_endpoint}`; added `supported_dialects` and `validate_provider`.
  `scripts/add-provider-model-proof-alias.py` is removed.

## 0.3.0 — 2026-10-08

### Removed
- The launchd deployment. The host application launches the Kernel and
  supplies its endpoint token and credentials through the environment, as in
  [Application-owned launch](docs/builtin-launch.md). Removed: the `selector`,
  `product-installer` and `deployment-tests` crates, the signed release and UAT
  packaging, the deployment fixtures and `ci-slice10.sh`; and from
  `tekes-supervisor` the `--install-root` daemon mode, `support-bundle`,
  `--web-launch-url`, `--describe-web-client`, and the operational metrics,
  access log and support bundle that only the daemon wrote.
  `--describe-build` no longer reports `authority_registry_sha256`, and the
  storage preflight no longer creates `credential-state/`
  ([#28](https://github.com/TekesApps/TekesKernel/issues/28)).
- The `providerAdmin.v1` client-extension group (`providers.list`,
  `providers.verify`, `providers.connections`, `providers.connection.*` and
  `providers.profile*`). The launching application owns provider
  configuration; abandoned provider and settings operation records are ignored
  on recovery. The client-extension fixtures drop the group's catalog entry,
  method and negative cases, error codes and readiness value cases.

### Added
- `workspaceFolders.v1` client extension: `workspace.listFolders`,
  `workspace.addFolder` and `workspace.removeFolder` edit a workspace's
  ordered folder list through recoverable endpoint management operations.
  Removal refuses the last folder, a folder any session is bound to, and a
  running workspace; a second folder is refused while unbound legacy sessions
  exist. `workspace.create` now rejects a path that is already another
  workspace's folder. See [client extensions](spec/client-extensions.md#workspace-administration).
- Linux tool sandbox. The `linux-landlock-seccomp` backend now applies its
  plan: Landlock confines the filesystem to the policy roots and seccomp
  refuses sockets under `deny` network, process creation without
  `allow_process`, and namespace, mount, keyring, `io_uring` and
  terminal-injection interfaces. Shell, edit and job tools therefore run on
  Linux instead of being refused. `loopback` network is refused on Linux
  because neither mechanism can enforce it
  ([#25](https://github.com/TekesApps/TekesKernel/issues/25)).
- `web_listen` in the built-in launch document starts the browser Web Client on
  a loopback address and adds `webUrl` to the readiness record. It is off when
  omitted.

### Fixed
- Built-in launch now starts on Linux. The storage preflight required APFS on
  every platform; outside macOS it now relies on the local-filesystem probe.

## 0.2.2 — 2026-10-06

### Added
- Release builds record their Git commit. With `TEKES_SOURCE_REVISION` set at
  compile time, `tekes-supervisor --describe-build` adds `source_revision`.
  `build-signed-release.sh` requires `--source-revision` and rejects a
  supervisor that reports another commit; `scripts/ci-slice10.sh` refuses a
  tree with local changes ([#5](https://github.com/TekesApps/TekesKernel/issues/5)).
- `tekes-selector prune` removes published versions that are neither the
  current nor the previous selection, with their observations, so old
  development versions do not accumulate and a pruned version can be staged
  again ([#4](https://github.com/TekesApps/TekesKernel/issues/4)).

### Fixed
- The workspace-service `process_files` tests no longer fail intermittently on
  Linux with ETXTBSY ("Text file busy"); the fixture warm-up exec now retries.

## 0.2.1 — 2026-10-05

### Added
- Optional native context composition projections use the actual prepared request,
  safe tool inventories and independent byte bounds. Usage/details share a clock;
  model changes and compaction invalidate stale request readings.

### Changed
- `tekes-selector stage` of a different build under an already published
  version returns `invalid-state` with state `version-already-published`
  instead of `invalid-bundle`. Each build needs its own version; see
  `packaging/README.md` ([#4](https://github.com/TekesApps/TekesKernel/issues/4)).

### Fixed
- Private data roots open inside the macOS App Sandbox. When the sandbox denies
  the descriptor walk from `/`, the profile opens the canonical path and still
  rejects a path that traverses a symlink.
- The job sandbox error names the probe failure class and detail.
- The test suite builds and passes on Linux; CI now requires the Linux job.

## 0.2.0 — 2026-10-05

First public release. It also contains everything in 0.1.4.

Versions 0.1.1 to 0.1.4 were released from the earlier closed-source history;
their tags are not in this repository. Version 0.1.3 was skipped.

### Added
- `scripts/ci.sh`, the single hermetic check entry point, and a GitHub Actions
  workflow that runs it on macOS.
- `session.discard` transport contract example and its error codes in the
  endpoint fixture checker.
- Contributor documentation: `CONTRIBUTING.md`, `SECURITY.md`,
  `CODE_OF_CONDUCT.md`, `scripts/README.md`.
- Cost benchmark report against pi 1.0 on DeepSeek Flash
  (`docs/benchmarks/deepseek-cost-2026-10.md`) and its reproduction kit
  (`scripts/bench/`); the pi runner gains `--no-skills`.
- `docs/glossary.md`.

### Changed
- Live and benchmark scripts read `TEKES_PROVIDERS_CONFIG` and
  `TEKES_LIVE_KEYS_FILE` (or explicit flags) instead of fixed home-directory
  paths; `run-public-flow.py` needs no key file when `TEKES_KERNEL_LIVE_KEY`
  is set.
- Deployment-specific provider aliases are no longer shipped as proof rows;
  supply them in the runtime provider configuration. Unlisted DeepSeek
  Responses models now inherit the dialect's uniform reasoning levels.
- No crate is published to crates.io (`publish = false`).
- The 29 MB machine-readable architecture inventory
  (`docs/architecture/generated/inventory.json`) is no longer tracked; run
  `scripts/code-architecture.py` to write it locally. The generated Markdown
  atlas stays in the repository.
- The whole workspace is formatted with `cargo fmt` and passes
  `clippy -D warnings`.

### Fixed
- A supervisor test mutated the process environment while other tests ran.
- workspace-service tests failed intermittently under a full parallel run
  because macOS serializes the first execution of new executables.
- Two fixture checks and the management gate did not know `initialPresets.v1`
  and `session.discard`.

## 0.1.4 — 2026-10-05

### Added
- Session model catalogs expose the configured effective context window.
- A `contextUsage` control projection distinguishes conservative request bounds
  from unknown occupancy, independently of cumulative billing usage.
- Context refresh on ledger append, configuration changes, and control reconnect;
  publication sequence persistence prevents restart from replaying an older value.

### Changed
- Compaction, route/policy changes, opaque media and remote continuation state
  invalidate occupancy until a compatible request can be measured conservatively.

## 0.1.2 — 2026-10-04

### Added
- Built-in `coding` and `general` session profiles
  (`crates/tools/prompts/`). The coding profile adds four behavior rules that
  stop unrequested verification loops.
- Native initial-preset catalog (`session.initialPresets`).
- `deepseek-flash` model capability for the DeepSeek Responses dialect.

### Changed
- Automatic title requests always disable reasoning and cap output at 64
  tokens.
- Clients are never offered a `none` reasoning effort; the lowest is `low`.

## 0.1.1 — 2026-10-04

First tagged release.
