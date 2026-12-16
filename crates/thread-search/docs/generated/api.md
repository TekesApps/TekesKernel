# thread-search — public/restricted declarations and direct callers

[Package atlas](index.md)

Includes pub, pub(crate), pub(super), and other restricted declarations; a pub method in a binary is not an importable library API. A missing direct caller is not evidence of dead code. Trait implementation methods are indexed in source pages even without a pub keyword.

| Declaration | Visibility | Direct caller functions (all indexed configurations) |
|---|---|---|
| [thread-search::host::SessionSearchHit](../../src/host.rs#L6) | `pub` | not a function |
| [thread-search::host::SessionSearchResults](../../src/host.rs#L13) | `pub` | not a function |
| [thread-search::host::ThreadSearchAuthority::search_sessions](../../src/host.rs#L21) | `pub` | no resolved direct caller |
| [thread-search::MAX_PAGE_SIZE](../../src/lib.rs#L31) | `pub` | not a function |
| [thread-search::ArchiveVisibility](../../src/lib.rs#L35) | `pub` | not a function |
| [thread-search::SearchRequest](../../src/lib.rs#L42) | `pub` | not a function |
| [thread-search::ListThreadsRequest](../../src/lib.rs#L51) | `pub` | not a function |
| [thread-search::ThreadSummary](../../src/lib.rs#L60) | `pub` | not a function |
| [thread-search::ListThreadsPage](../../src/lib.rs#L71) | `pub` | not a function |
| [thread-search::list_threads](../../src/lib.rs#L78) | `pub` | [thread-search::tests::slice14d_gates::list_threads_orders_by_updated_at_desc_then_session_id_and_tracks_archive_and_renames](../../tests/slice14d_gates.rs#L813) |
| [thread-search::MatchClass](../../src/lib.rs#L87) | `pub` | not a function |
| [thread-search::SearchResult](../../src/lib.rs#L95) | `pub` | not a function |
| [thread-search::IndexUse](../../src/lib.rs#L107) | `pub` | not a function |
| [thread-search::SearchPage](../../src/lib.rs#L117) | `pub` | not a function |
| [thread-search::SearchMetrics](../../src/lib.rs#L127) | `pub` | not a function |
| [thread-search::ThreadSearchAuthority](../../src/lib.rs#L148) | `pub` | not a function |
| [thread-search::ThreadSearchAuthority::open](../../src/lib.rs#L155) | `pub` | [tekes-supervisor::client_extensions::ProductionClientExtensions::open](../../../supervisor/src/client_extensions.rs#L374); [thread-search::list_threads](../../src/lib.rs#L78); [thread-search::tests::slice14d_gates::slice14d_gate_107_rebuild_and_stale_corrupt_fallback](../../tests/slice14d_gates.rs#L235); [thread-search::tests::slice14d_gates::slice14d_gate_105_contract_oracle_and_stable_identity](../../tests/slice14d_gates.rs#L24); [thread-search::tests::slice14d_gates::slice14d_gate_108_fail_closed_and_semantic_non_mutation](../../tests/slice14d_gates.rs#L293); [thread-search::tests::slice14d_gates::host_search_matches_content_across_workspaces_and_archive](../../tests/slice14d_gates.rs#L530); [thread-search::tests::slice14d_gates::global_title_search_is_explicit_and_cursor_filters_cannot_be_widened](../../tests/slice14d_gates.rs#L577); [thread-search::tests::slice14d_gates::bench_164_search_work_counts](../../tests/slice14d_gates.rs#L614); [thread-search::tests::slice14d_gates::scan_cache_verifies_live_bytes_fails_closed_on_corruption_and_preserves_index_repairs](../../tests/slice14d_gates.rs#L709); [thread-search::tests::slice14d_gates::list_threads_orders_by_updated_at_desc_then_session_id_and_tracks_archive_and_renames](../../tests/slice14d_gates.rs#L813); [thread-search::tests::slice14d_gates::slice14d_gate_106_paging_archive_visibility_and_membership_lock](../../tests/slice14d_gates.rs#L83) |
| [thread-search::ThreadSearchAuthority::reset_metrics](../../src/lib.rs#L164) | `pub` | no resolved direct caller |
| [thread-search::ThreadSearchAuthority::metrics](../../src/lib.rs#L173) | `pub` | no resolved direct caller |
| [thread-search::ThreadSearchAuthority::search](../../src/lib.rs#L185) | `pub` | no resolved direct caller |
| [thread-search::ThreadSearchAuthority::list_threads](../../src/lib.rs#L256) | `pub` | no resolved direct caller |
| [thread-search::ThreadSearchAuthority::rebuild_index](../../src/lib.rs#L336) | `pub` | no resolved direct caller |
| [thread-search::skipped_sessions](../../src/lib.rs#L608) | `pub` | [thread-search::tests::slice14d_gates::slice14d_gate_108_fail_closed_and_semantic_non_mutation](../../tests/slice14d_gates.rs#L293) |
| [thread-search::SearchError](../../src/lib.rs#L948) | `pub` | not a function |
