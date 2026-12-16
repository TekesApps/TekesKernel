# workspace-service — public/restricted declarations and direct callers

[Package atlas](index.md)

Includes pub, pub(crate), pub(super), and other restricted declarations; a pub method in a binary is not an importable library API. A missing direct caller is not evidence of dead code. Trait implementation methods are indexed in source pages even without a pub keyword.

| Declaration | Visibility | Direct caller functions (all indexed configurations) |
|---|---|---|
| [workspace-service::git::Query](../../src/git.rs#L15) | `pub` | not a function |
| [workspace-service::git::query](../../src/git.rs#L151) | `pub` | [workspace-service::main::dispatch_request](../../src/main.rs#L85) |
| [workspace-service::git::MutationAuthority](../../src/git.rs#L780) | `pub` | not a function |
| [workspace-service::git::mutate](../../src/git.rs#L845) | `pub` | [workspace-service::main::dispatch_request](../../src/main.rs#L85) |
| [workspace-service::Failure](../../src/lib.rs#L19) | `pub` | not a function |
| [workspace-service::FilesRequest](../../src/lib.rs#L46) | `pub` | not a function |
| [workspace-service::file_snapshot](../../src/lib.rs#L84) | `pub` | [tekes-supervisor::file_leases::SessionFileTransfer::prepare](../../../supervisor/src/file_leases.rs#L39) |
| [workspace-service::file_text_page](../../src/lib.rs#L129) | `pub` | [tekes-supervisor::process_host::ProductionProcessHost::client_file_page](../../../supervisor/src/process_host.rs#L1362) |
| [workspace-service::file_byte_page](../../src/lib.rs#L200) | `pub` | [tekes-supervisor::process_host::ProductionProcessHost::client_file_page](../../../supervisor/src/process_host.rs#L1362); [workspace-service::observation::FileObservations::register](../../src/observation.rs#L13); [workspace-service::observation::FileObservations::poll](../../src/observation.rs#L30) |
| [workspace-service::files](../../src/lib.rs#L296) | `pub` | [workspace-service::main::dispatch_request](../../src/main.rs#L85) |
| [workspace-service::observation::FileObservations](../../src/observation.rs#L8) | `pub` | not a function |
| [workspace-service::observation::FileObservations::register](../../src/observation.rs#L13) | `pub` | no resolved direct caller |
| [workspace-service::observation::FileObservations::poll](../../src/observation.rs#L30) | `pub` | no resolved direct caller |
| [workspace-service::process::invoke](../../src/process.rs#L95) | `pub` | [workspace-service::tests::process_files::cancelling_parent_request_terminates_descendant_process](../../tests/process_files.rs#L186); [workspace-service::tests::process_files::complete_file_crosses_preview_and_helper_output_limits](../../tests/process_files.rs#L236); [workspace-service::tests::process_files::parent_timeout_terminates_and_reaps_child](../../tests/process_files.rs#L26); [workspace-service::tests::process_files::parent_invocation_returns_child_result](../../tests/process_files.rs#L9); [workspace-service::tests::process_git::call](../../tests/process_git.rs#L20) |
| [workspace-service::process::invoke_with_authority](../../src/process.rs#L105) | `pub` | [tekes-worker::workspace_edits::WorkspaceEditRecorder::invoke](../../../worker/src/workspace_edits.rs#L103); [tekes-worker::workspace_edits::tests::actual_patch_helper_to_turn_ledger_round_trip](../../../worker/src/workspace_edits.rs#L214); [workspace-service::process::invoke](../../src/process.rs#L95); [workspace-service::tests::process_turn::call](../../tests/process_turn.rs#L17); [workspace-service::tests::process_write::parent_transports_four_megabyte_save_without_truncation](../../tests/process_write.rs#L104) |
| [workspace-service::process::PersistentWorkspaceService](../../src/process.rs#L168) | `pub` | not a function |
| [workspace-service::process::WorkspaceServiceSession](../../src/process.rs#L176) | `pub` | not a function |
| [workspace-service::process::PersistentWorkspaceService::spawn](../../src/process.rs#L186) | `pub` | [workspace-service::tests::process_serve::persistent_serve_timeout_and_drop_terminate_process_group](../../tests/process_serve.rs#L350) |
| [workspace-service::process::PersistentWorkspaceService::spawn_with_authority](../../src/process.rs#L190) | `pub` | [workspace-service::process::PersistentWorkspaceService::spawn](../../src/process.rs#L186); [workspace-service::tests::process_serve::persistent_serve_enforces_authority_and_session_stays_healthy](../../tests/process_serve.rs#L174); [workspace-service::tests::process_serve::persistent_serve_reuses_single_process_across_file_git_and_turn_rpcs](../../tests/process_serve.rs#L43) |
| [workspace-service::process::PersistentWorkspaceService::pid](../../src/process.rs#L214) | `pub` | no resolved direct caller |
| [workspace-service::process::PersistentWorkspaceService::call](../../src/process.rs#L218) | `pub` | no resolved direct caller |
| [workspace-service::process::PersistentWorkspaceService::shutdown](../../src/process.rs#L289) | `pub` | no resolved direct caller |
| [workspace-service::search::search_files](../../src/search.rs#L36) | `pub` | [workspace-service::files](../../src/lib.rs#L296) |
| [workspace-service::turn::Edit](../../src/turn.rs#L14) | `pub` | not a function |
| [workspace-service::turn::Request](../../src/turn.rs#L26) | `pub` | not a function |
| [workspace-service::turn::execute](../../src/turn.rs#L137) | `pub` | no resolved direct caller |
| [workspace-service::turn::execute_with_roots](../../src/turn.rs#L146) | `pub` | [workspace-service::main::dispatch_request](../../src/main.rs#L85); [workspace-service::turn::execute](../../src/turn.rs#L137) |
| [workspace-service::write::Request](../../src/write.rs#L16) | `pub` | not a function |
| [workspace-service::write::execute](../../src/write.rs#L31) | `pub` | [workspace-service::main::dispatch_request](../../src/main.rs#L85) |
