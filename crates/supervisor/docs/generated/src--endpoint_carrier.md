# tekes-supervisor::endpoint_carrier

[Package atlas](index.md) · [Source](../../src/endpoint_carrier.rs)

## Declarations

Visibility is the declaration spelling; trait members and reexports require their enclosing interface. `cfg` is not evaluated.

| Symbol | Kind | Visibility | Test / cfg |
|---|---|---|---|
| [tekes-supervisor::endpoint_carrier::HOST_STREAM_MAX_FRAMES](../../src/endpoint_carrier.rs#L48) | const_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::HOST_STREAM_MAX_BYTES](../../src/endpoint_carrier.rs#L49) | const_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::SupervisorSessionAuthority](../../src/endpoint_carrier.rs#L63) | trait_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::SupervisorSessionAuthority::live_sessions](../../src/endpoint_carrier.rs#L65) | function_signature_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::SupervisorSessionAuthority::reconcile_projection](../../src/endpoint_carrier.rs#L70) | function_signature_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::SupervisorSessionAuthority::verify_journal_for_page](../../src/endpoint_carrier.rs#L75) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::SupervisorSessionAuthority::inventory_items](../../src/endpoint_carrier.rs#L82) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::SupervisorSessionAuthority::inventory_item](../../src/endpoint_carrier.rs#L90) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::SupervisorSessionAuthority::ensure_verified](../../src/endpoint_carrier.rs#L99) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::SupervisorSessionAuthority::has_catalog](../../src/endpoint_carrier.rs#L105) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::SupervisorSessionAuthority::hold_catalog](../../src/endpoint_carrier.rs#L111) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::SessionGateError](../../src/endpoint_carrier.rs#L118) | enum_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::HoldRef](../../src/endpoint_carrier.rs#L127) | struct_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::VerifiedHolds](../../src/endpoint_carrier.rs#L136) | struct_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::HoldCatalog](../../src/endpoint_carrier.rs#L145) | struct_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::LiveRespondAuthority](../../src/endpoint_carrier.rs#L159) | trait_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::LiveRespondAuthority::deliver_if_live](../../src/endpoint_carrier.rs#L160) | function_signature_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::LiveRespondAuthority::ensure_after_locked_append](../../src/endpoint_carrier.rs#L169) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::CarrierClock](../../src/endpoint_carrier.rs#L174) | type_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionRespondAuthority](../../src/endpoint_carrier.rs#L176) | struct_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::open](../../src/endpoint_carrier.rs#L191) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::open_with_clock](../../src/endpoint_carrier.rs#L199) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::with_streams](../../src/endpoint_carrier.rs#L222) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::reconcile_after_response](../../src/endpoint_carrier.rs#L233) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::locate_once](../../src/endpoint_carrier.rs#L251) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::locate_indexed](../../src/endpoint_carrier.rs#L273) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::locate_by_scan](../../src/endpoint_carrier.rs#L299) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::locate_in_folder](../../src/endpoint_carrier.rs#L328) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::worker_message](../../src/endpoint_carrier.rs#L369) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::live_delivery](../../src/endpoint_carrier.rs#L385) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::locked_append](../../src/endpoint_carrier.rs#L408) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::locate](../../src/endpoint_carrier.rs#L481) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::author](../../src/endpoint_carrier.rs#L485) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::SyncedPrefixMap](../../src/endpoint_carrier.rs#L542) | type_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::LedgerSyncGate](../../src/endpoint_carrier.rs#L545) | struct_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::LedgerSyncGate::new](../../src/endpoint_carrier.rs#L551) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::LedgerSyncGate::system](../../src/endpoint_carrier.rs#L558) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::LedgerSyncGate::is_unsynced](../../src/endpoint_carrier.rs#L562) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::LedgerSyncGate::ensure_durable_bytes](../../src/endpoint_carrier.rs#L579) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::LedgerSyncGate::ensure_durable_bytes_with_identity](../../src/endpoint_carrier.rs#L584) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::LedgerSyncGate::read_durable_prefix](../../src/endpoint_carrier.rs#L634) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams](../../src/endpoint_carrier.rs#L668) | struct_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::CarrierStreamsInner](../../src/endpoint_carrier.rs#L672) | struct_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::Attachments](../../src/endpoint_carrier.rs#L696) | struct_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::SavedQueueProjection](../../src/endpoint_carrier.rs#L707) | struct_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::read_queue_projection](../../src/endpoint_carrier.rs#L714) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::queue_projection_is_older_than](../../src/endpoint_carrier.rs#L721) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::public_queue_items](../../src/endpoint_carrier.rs#L729) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::public_queue_projection_tests::projection](../../src/endpoint_carrier.rs#L775) | function_item | `private` | test; #[cfg(test)] |
| [tekes-supervisor::endpoint_carrier::public_queue_projection_tests::ledger_recovery_starts_a_new_queue_generation](../../src/endpoint_carrier.rs#L811) | function_item | `private` | test; #[cfg(test)] |
| [tekes-supervisor::endpoint_carrier::public_queue_projection_tests::queue_snapshot_uses_only_live_inputs_and_preserves_public_message_source](../../src/endpoint_carrier.rs#L824) | function_item | `private` | test; #[cfg(test)] |
| [tekes-supervisor::endpoint_carrier::JournalLease](../../src/endpoint_carrier.rs#L859) | struct_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::JournalLease::drop](../../src/endpoint_carrier.rs#L865) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::PublishedActionables](../../src/endpoint_carrier.rs#L890) | type_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::StreamGenerations](../../src/endpoint_carrier.rs#L893) | struct_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::TrackedMux](../../src/endpoint_carrier.rs#L898) | struct_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::TrackedHost](../../src/endpoint_carrier.rs#L903) | struct_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProjectionReplay](../../src/endpoint_carrier.rs#L909) | struct_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::recover_actionables](../../src/endpoint_carrier.rs#L916) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::reconcile_actionables](../../src/endpoint_carrier.rs#L953) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::reconcile_actionables_main](../../src/endpoint_carrier.rs#L967) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::reconcile_actionables_from](../../src/endpoint_carrier.rs#L982) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::note_pending_line](../../src/endpoint_carrier.rs#L1058) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::forget_session](../../src/endpoint_carrier.rs#L1075) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::actionable_ids_for_test](../../src/endpoint_carrier.rs#L1093) | function_item | `pub(crate)` | test; #[cfg(test)] #[cfg_attr(not(target_os = "macos"), allow(dead_code))] |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::published_pending_for_test](../../src/endpoint_carrier.rs#L1105) | function_item | `pub(crate)` | test; #[cfg(test)] #[cfg_attr(not(target_os = "macos"), allow(dead_code))] |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::new](../../src/endpoint_carrier.rs#L1120) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::with_description](../../src/endpoint_carrier.rs#L1141) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::attach_sync_gate](../../src/endpoint_carrier.rs#L1163) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::attach_user_agent_dir](../../src/endpoint_carrier.rs#L1171) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::sync_gate](../../src/endpoint_carrier.rs#L1179) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::attach_session_authority](../../src/endpoint_carrier.rs#L1191) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::attach_session_admission](../../src/endpoint_carrier.rs#L1199) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::archive_session](../../src/endpoint_carrier.rs#L1209) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::session_authority](../../src/endpoint_carrier.rs#L1242) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::live_sessions](../../src/endpoint_carrier.rs#L1251) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_session_status](../../src/endpoint_carrier.rs#L1261) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_workspace_changed](../../src/endpoint_carrier.rs#L1276) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::attach_session](../../src/endpoint_carrier.rs#L1288) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::attach_everywhere](../../src/endpoint_carrier.rs#L1313) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::attach_everywhere_with](../../src/endpoint_carrier.rs#L1318) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::lacks_registration](../../src/endpoint_carrier.rs#L1414) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::touch](../../src/endpoint_carrier.rs#L1427) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::pinned_sessions](../../src/endpoint_carrier.rs#L1440) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::claim_journal](../../src/endpoint_carrier.rs#L1459) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::detach_for_archive](../../src/endpoint_carrier.rs#L1480) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_host_frame](../../src/endpoint_carrier.rs#L1503) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_session_frame](../../src/endpoint_carrier.rs#L1532) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_queue_snapshot](../../src/endpoint_carrier.rs#L1548) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_queue_projection_for_delivery](../../src/endpoint_carrier.rs#L1575) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::attach_for_publish](../../src/endpoint_carrier.rs#L1639) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::update_control_cache](../../src/endpoint_carrier.rs#L1650) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::update_control_frames](../../src/endpoint_carrier.rs#L1657) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_durable_session_event](../../src/endpoint_carrier.rs#L1703) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_durable_session_event_from_journal](../../src/endpoint_carrier.rs#L1716) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::close_mux_generations](../../src/endpoint_carrier.rs#L1732) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::open_legacy_mux](../../src/endpoint_carrier.rs#L1743) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::open_host](../../src/endpoint_carrier.rs#L1762) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::next_rpc_id](../../src/endpoint_carrier.rs#L1781) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::refresh_all_context_projections](../../src/endpoint_carrier.rs#L1790) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::refresh_context_projection](../../src/endpoint_carrier.rs#L1829) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::refresh_context_projection_shared](../../src/endpoint_carrier.rs#L1850) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::refresh_context_projection_locked](../../src/endpoint_carrier.rs#L1866) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::session_items](../../src/endpoint_carrier.rs#L1934) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::inventory_baseline](../../src/endpoint_carrier.rs#L1951) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::inventory_row](../../src/endpoint_carrier.rs#L1977) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::control_baseline](../../src/endpoint_carrier.rs#L1995) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::actionables_baseline](../../src/endpoint_carrier.rs#L2131) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::index_holds](../../src/endpoint_carrier.rs#L2211) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::sessions_with_published_requests](../../src/endpoint_carrier.rs#L2225) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::requests](../../src/endpoint_carrier.rs#L2241) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::index_catalog_holds](../../src/endpoint_carrier.rs#L2247) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::index_unverified_and_archived](../../src/endpoint_carrier.rs#L2258) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::examine](../../src/endpoint_carrier.rs#L2303) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::fold_into_index](../../src/endpoint_carrier.rs#L2329) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::verify_session_carrier](../../src/endpoint_carrier.rs#L2353) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::verify_session](../../src/endpoint_carrier.rs#L2372) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::open_mux_journal](../../src/endpoint_carrier.rs#L2377) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::snapshot_projections](../../src/endpoint_carrier.rs#L2480) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::open_mux](../../src/endpoint_carrier.rs#L2535) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::mux_journal_page](../../src/endpoint_carrier.rs#L2607) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::ProductionStreamKind](../../src/endpoint_carrier.rs#L2658) | enum_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionStream](../../src/endpoint_carrier.rs#L2670) | struct_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionStream::map_source](../../src/endpoint_carrier.rs#L2681) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionStream::recv](../../src/endpoint_carrier.rs#L2884) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::open_stream](../../src/endpoint_carrier.rs#L2911) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::stream_error](../../src/endpoint_carrier.rs#L2921) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::mux_description](../../src/endpoint_carrier.rs#L2948) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::open_mux_stream](../../src/endpoint_carrier.rs#L2955) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::journal_page](../../src/endpoint_carrier.rs#L2965) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::LeasedStream](../../src/endpoint_carrier.rs#L2975) | struct_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::StreamDrop](../../src/endpoint_carrier.rs#L2982) | enum_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::LeasedStream::recv](../../src/endpoint_carrier.rs#L2988) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::LeasedStream::drop](../../src/endpoint_carrier.rs#L2994) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::LifecycleCarrierHost](../../src/endpoint_carrier.rs#L3006) | struct_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::LifecycleCarrierHost::new](../../src/endpoint_carrier.rs#L3013) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::LifecycleCarrierHost::capabilities](../../src/endpoint_carrier.rs#L3019) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::LifecycleCarrierHost::extension_capabilities](../../src/endpoint_carrier.rs#L3023) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::LifecycleCarrierHost::method_class](../../src/endpoint_carrier.rs#L3027) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::LifecycleCarrierHost::validate_request](../../src/endpoint_carrier.rs#L3031) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::LifecycleCarrierHost::reconcile_legacy_internal_prompt](../../src/endpoint_carrier.rs#L3035) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::LifecycleCarrierHost::call](../../src/endpoint_carrier.rs#L3043) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::LifecycleTarget](../../src/endpoint_carrier.rs#L3081) | enum_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::lifecycle_target](../../src/endpoint_carrier.rs#L3087) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierHost](../../src/endpoint_carrier.rs#L3098) | type_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierAssembly](../../src/endpoint_carrier.rs#L3104) | struct_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierAssembly::assemble](../../src/endpoint_carrier.rs#L3111) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierAssembly::host](../../src/endpoint_carrier.rs#L3148) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierAssembly::with_file_changes](../../src/endpoint_carrier.rs#L3152) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierAssembly::streams](../../src/endpoint_carrier.rs#L3158) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierAssembly::server](../../src/endpoint_carrier.rs#L3163) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierAssembly::into_server](../../src/endpoint_carrier.rs#L3168) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierAssembly::mark_ready](../../src/endpoint_carrier.rs#L3175) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierAssembly::finish_recovery](../../src/endpoint_carrier.rs#L3180) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierAssembly::begin_drain](../../src/endpoint_carrier.rs#L3185) | function_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::MuxSession](../../src/endpoint_carrier.rs#L3191) | struct_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::active_session_ids](../../src/endpoint_carrier.rs#L3197) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::load_mux_journal](../../src/endpoint_carrier.rs#L3210) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::load_mux_session](../../src/endpoint_carrier.rs#L3221) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::inventory_row](../../src/endpoint_carrier.rs#L3235) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::folder_inventory_tests::SettlingCatalog](../../src/endpoint_carrier.rs#L3278) | struct_item | `private` | test; #[cfg(test)] |
| [tekes-supervisor::endpoint_carrier::folder_inventory_tests::SettlingCatalog::live_sessions](../../src/endpoint_carrier.rs#L3281) | function_item | `private` | test; #[cfg(test)] |
| [tekes-supervisor::endpoint_carrier::folder_inventory_tests::SettlingCatalog::reconcile_projection](../../src/endpoint_carrier.rs#L3284) | function_item | `private` | test; #[cfg(test)] |
| [tekes-supervisor::endpoint_carrier::folder_inventory_tests::SettlingCatalog::inventory_items](../../src/endpoint_carrier.rs#L3287) | function_item | `private` | test; #[cfg(test)] |
| [tekes-supervisor::endpoint_carrier::folder_inventory_tests::SettlingCatalog::inventory_item](../../src/endpoint_carrier.rs#L3299) | function_item | `private` | test; #[cfg(test)] |
| [tekes-supervisor::endpoint_carrier::folder_inventory_tests::inventory_keeps_worker_exit_during_snapshot_and_coalesces_repeated_status](../../src/endpoint_carrier.rs#L3309) | function_item | `private` | test; #[cfg(test)] |
| [tekes-supervisor::endpoint_carrier::folder_inventory_tests::session_item](../../src/endpoint_carrier.rs#L3348) | function_item | `private` | test; #[cfg(test)] |
| [tekes-supervisor::endpoint_carrier::folder_inventory_tests::inventory_uses_only_its_own_recorded_execution_cwd](../../src/endpoint_carrier.rs#L3383) | function_item | `private` | test; #[cfg(test)] |
| [tekes-supervisor::endpoint_carrier::semantic_projection_with_gate](../../src/endpoint_carrier.rs#L3393) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::semantic_line_projection_mode](../../src/endpoint_carrier.rs#L3404) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::semantic_line_projection_with_gate](../../src/endpoint_carrier.rs#L3412) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::line_requests](../../src/endpoint_carrier.rs#L3449) | function_item | `pub(crate)` |  |
| [tekes-supervisor::endpoint_carrier::session_requests_mode](../../src/endpoint_carrier.rs#L3552) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::pending_session_requests_mode](../../src/endpoint_carrier.rs#L3593) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::actionable_projection](../../src/endpoint_carrier.rs#L3607) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::actionable_projection_mode](../../src/endpoint_carrier.rs#L3615) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::validate_request_binding](../../src/endpoint_carrier.rs#L3678) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::unresolved_hold_turn](../../src/endpoint_carrier.rs#L3712) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::payload_session_id](../../src/endpoint_carrier.rs#L3737) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::result_session_id](../../src/endpoint_carrier.rs#L3745) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::route_failure](../../src/endpoint_carrier.rs#L3753) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::public_question](../../src/endpoint_carrier.rs#L3765) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::internal](../../src/endpoint_carrier.rs#L3789) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::carrier_failure](../../src/endpoint_carrier.rs#L3794) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::internal_carrier](../../src/endpoint_carrier.rs#L3804) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::poisoned](../../src/endpoint_carrier.rs#L3808) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::system_timestamp](../../src/endpoint_carrier.rs#L3812) | function_item | `private` |  |
| [tekes-supervisor::endpoint_carrier::ProductionCarrierError](../../src/endpoint_carrier.rs#L3844) | enum_item | `pub` |  |
| [tekes-supervisor::endpoint_carrier::question_cancellation_tests::question_denial_projects_as_cancelled_and_answer_as_answered](../../src/endpoint_carrier.rs#L3884) | function_item | `private` | test; #[cfg(test)] |
| [tekes-supervisor::endpoint_carrier::lazy_registration_tests::TS](../../src/endpoint_carrier.rs#L3939) | const_item | `private` | test; #[cfg(test)] |
| [tekes-supervisor::endpoint_carrier::lazy_registration_tests::blank_thread](../../src/endpoint_carrier.rs#L3941) | function_item | `private` | test; #[cfg(test)] |
| [tekes-supervisor::endpoint_carrier::lazy_registration_tests::id](../../src/endpoint_carrier.rs#L3951) | function_item | `private` | test; #[cfg(test)] |
| [tekes-supervisor::endpoint_carrier::lazy_registration_tests::registered](../../src/endpoint_carrier.rs#L3955) | function_item | `private` | test; #[cfg(test)] |
| [tekes-supervisor::endpoint_carrier::lazy_registration_tests::first_touches_load_in_parallel_and_do_not_hold_up_live_frames](../../src/endpoint_carrier.rs#L3972) | function_item | `private` | test; #[cfg(test)] |
| [tekes-supervisor::endpoint_carrier::lazy_registration_tests::a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session](../../src/endpoint_carrier.rs#L4053) | function_item | `private` | test; #[cfg(test)] |
| [tekes-supervisor::endpoint_carrier::lazy_registration_tests::refresh_context_projection_matches_launch_user_agent_dir_digest](../../src/endpoint_carrier.rs#L4091) | function_item | `private` | test; #[cfg(test)] |

## Imports / reexports

| Local name | Source path | Visibility |
|---|---|---|
| `BTreeMap` | `std::collections::BTreeMap` | `private` |
| `BTreeSet` | `std::collections::BTreeSet` | `private` |
| `HashMap` | `std::collections::HashMap` | `private` |
| `HashSet` | `std::collections::HashSet` | `private` |
| `VecDeque` | `std::collections::VecDeque` | `private` |
| `fs` | `std::fs` | `private` |
| `io` | `std::io` | `private` |
| `Read` | `std::io::Read` | `private` |
| `MetadataExt` | `std::os::unix::fs::MetadataExt` | `private` |
| `Path` | `std::path::Path` | `private` |
| `PathBuf` | `std::path::PathBuf` | `private` |
| `AtomicU64` | `std::sync::atomic::AtomicU64` | `private` |
| `Ordering` | `std::sync::atomic::Ordering` | `private` |
| `Arc` | `std::sync::Arc` | `private` |
| `Mutex` | `std::sync::Mutex` | `private` |
| `Weak` | `std::sync::Weak` | `private` |
| `SystemTime` | `std::time::SystemTime` | `private` |
| `UNIX_EPOCH` | `std::time::UNIX_EPOCH` | `private` |
| `AllSessionMux` | `endpoint::AllSessionMux` | `private` |
| `AllSessionMuxHandle` | `endpoint::AllSessionMuxHandle` | `private` |
| `CarrierHostFuture` | `endpoint::CarrierHostFuture` | `private` |
| `CarrierStreamHandler` | `endpoint::CarrierStreamHandler` | `private` |
| `ComposedEndpointCarrierHost` | `endpoint::ComposedEndpointCarrierHost` | `private` |
| `EndpointCarrierHost` | `endpoint::EndpointCarrierHost` | `private` |
| `EndpointFrameQueue` | `endpoint::EndpointFrameQueue` | `private` |
| `EndpointHost` | `endpoint::EndpointHost` | `private` |
| `EndpointHostCall` | `endpoint::EndpointHostCall` | `private` |
| `EndpointHostFuture` | `endpoint::EndpointHostFuture` | `private` |
| `EndpointJournal` | `endpoint::EndpointJournal` | `private` |
| `EndpointStream` | `endpoint::EndpointStream` | `private` |
| `EndpointStreamReceiver` | `endpoint::EndpointStreamReceiver` | `private` |
| `EndpointSubscriptionHub` | `endpoint::EndpointSubscriptionHub` | `private` |
| `HostFailure` | `endpoint::HostFailure` | `private` |
| `HostFrame` | `endpoint::HostFrame` | `private` |
| `HostFrameKind` | `endpoint::HostFrameKind` | `private` |
| `HostReadiness` | `endpoint::HostReadiness` | `private` |
| `JournalRespondHandler` | `endpoint::JournalRespondHandler` | `private` |
| `LocatedRespond` | `endpoint::LocatedRespond` | `private` |
| `MuxHostDescription` | `endpoint::MuxHostDescription` | `private` |
| `PendingRequest` | `endpoint::PendingRequest` | `private` |
| `RequestFrameType` | `endpoint::RequestFrameType` | `private` |
| `RequestState` | `endpoint::RequestState` | `private` |
| `RespondAuthorReceipt` | `endpoint::RespondAuthorReceipt` | `private` |
| `RespondAuthority` | `endpoint::RespondAuthority` | `private` |
| `RespondAuthorization` | `endpoint::RespondAuthorization` | `private` |
| `RespondDelivery` | `endpoint::RespondDelivery` | `private` |
| `RespondPrepareContext` | `endpoint::RespondPrepareContext` | `private` |
| `RpcRegistry` | `endpoint::RpcRegistry` | `private` |
| `ServerRequest` | `endpoint::ServerRequest` | `private` |
| `SessionActionable` | `endpoint::SessionActionable` | `private` |
| `SessionActionableKind` | `endpoint::SessionActionableKind` | `private` |
| `SessionAddress` | `endpoint::SessionAddress` | `private` |
| `SessionControlItem` | `endpoint::SessionControlItem` | `private` |
| `SessionJournalPage` | `endpoint::SessionJournalPage` | `private` |
| `SessionJournalSnapshot` | `endpoint::SessionJournalSnapshot` | `private` |
| `SessionMuxClientFrame` | `endpoint::SessionMuxClientFrame` | `private` |
| `SessionStream` | `endpoint::SessionStream` | `private` |
| `SessionStreamReceiver` | `endpoint::SessionStreamReceiver` | `private` |
| `SessionStreamTarget` | `endpoint::SessionStreamTarget` | `private` |
| `SessionSummary` | `endpoint::SessionSummary` | `private` |
| `SessionSyncFrame` | `endpoint::SessionSyncFrame` | `private` |
| `StreamChannel` | `endpoint::StreamChannel` | `private` |
| `StreamErrorCode` | `endpoint::StreamErrorCode` | `private` |
| `StreamFailure` | `endpoint::StreamFailure` | `private` |
| `LockFacts` | `engine::LockFacts` | `private` |
| `classify` | `engine::classify` | `private` |
| `Event` | `schema::Event` | `private` |
| `EventKind` | `schema::EventKind` | `private` |
| `IJsonValue` | `schema::IJsonValue` | `private` |
| `OriginTuple` | `schema::OriginTuple` | `private` |
| `Value` | `serde_json::Value` | `private` |
| `json` | `serde_json::json` | `private` |
| `AtomicPublisher` | `store::AtomicPublisher` | `private` |
| `NamedLock` | `store::NamedLock` | `private` |
| `StoreError` | `store::StoreError` | `private` |
| `ThreadStore` | `store::ThreadStore` | `private` |
| `scan_valid_prefix` | `store::scan_valid_prefix` | `private` |
| `Error` | `thiserror::Error` | `private` |
| `TransportConfig` | `transport::TransportConfig` | `private` |
| `TransportConfigError` | `transport::TransportConfigError` | `private` |
| `TransportServer` | `transport::TransportServer` | `private` |
| `ApprovalResponse` | `worker_control::ApprovalResponse` | `private` |
| `Receipt` | `worker_control::Receipt` | `private` |
| `ProductionEndpointHost` | `crate::endpoint_host::ProductionEndpointHost` | `private` |
| `ProductionRouteFailure` | `crate::endpoint_host::ProductionRouteFailure` | `private` |
| `SessionAdmissionGates` | `crate::endpoint_host::SessionAdmissionGates` | `private` |
| `SessionInputAdmissionAuthority` | `crate::endpoint_host::SessionInputAdmissionAuthority` | `private` |
| `RequestIndex` | `crate::request_index::RequestIndex` | `private` |
| `children_may_hold_requests` | `crate::request_index::children_may_hold_requests` | `private` |
| `ledger_signature` | `crate::request_index::ledger_signature` | `private` |
| `may_hold_requests` | `crate::request_index::may_hold_requests` | `private` |
| `FrozenLegacyHistory` | `legacy_history::FrozenLegacyHistory` | `private` |
| `*` | `super::*` | `private` |
| `*` | `super::*` | `private` |
| `*` | `super::*` | `private` |
| `*` | `super::*` | `private` |
| `AtomicBool` | `std::sync::atomic::AtomicBool` | `private` |

## Module declarations

| Module | Visibility | Attributes |
|---|---|---|
| `tekes-supervisor::endpoint_carrier::legacy_history` | `private` |  |
| `tekes-supervisor::endpoint_carrier::public_queue_projection_tests` | `private` | #[cfg(test)] |
| `tekes-supervisor::endpoint_carrier::folder_inventory_tests` | `private` | #[cfg(test)] |
| `tekes-supervisor::endpoint_carrier::question_cancellation_tests` | `private` | #[cfg(test)] |
| `tekes-supervisor::endpoint_carrier::lazy_registration_tests` | `private` | #[cfg(test)] |

## Function call graphs

Edges below are syntactically resolved calls only, including private functions. Graphs partition callers into groups of 20; they are not execution order. All unresolved sites are listed below and in the JSON inventory.

<details><summary>Functions 1–20: 18 direct edges</summary>

```mermaid
flowchart TD
  n0["endpoint::types::validate_session_id"]
  n1["schema::event::Event::decode_canonical"]
  n2["store::folder::ThreadStore::open"]
  n3["tekes-supervisor::endpoint_carrier::SupervisorSessionAuthority::has_catalog"]
  n4["tekes-supervisor::endpoint_carrier::SupervisorSessionAuthority::hold_catalog"]
  n5["tekes-supervisor::endpoint_carrier::LiveRespondAuthority::ensure_after_locked_append"]
  n6["tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::open"]
  n7["tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::open_with_clock"]
  n8["tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::with_streams"]
  n9["tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::reconcile_after_response"]
  n10["tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::locate_once"]
  n11["tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::locate_indexed"]
  n12["tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::locate_by_scan"]
  n13["tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::locate_in_folder"]
  n14["tekes-supervisor::endpoint_carrier::session_requests_mode"]
  n15["tekes-supervisor::endpoint_carrier::actionable_projection_mode"]
  n16["tekes-supervisor::endpoint_carrier::validate_request_binding"]
  n17["tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::worker_message"]
  n18["tekes-supervisor::endpoint_carrier::unresolved_hold_turn"]
  n19["tekes-supervisor::endpoint_carrier::internal"]
  n20["tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::live_delivery"]
  n21["tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::locked_append"]
  n22["tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::locate"]
  n23["tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::author"]
  n24["tekes-supervisor::endpoint_carrier::SupervisorSessionAuthority::verify_journal_for_page"]
  n25["tekes-supervisor::endpoint_carrier::SupervisorSessionAuthority::inventory_items"]
  n26["tekes-supervisor::endpoint_carrier::SupervisorSessionAuthority::inventory_item"]
  n27["tekes-supervisor::endpoint_carrier::SupervisorSessionAuthority::ensure_verified"]
  n6 --> n7
  n7 --> n2
  n10 --> n11
  n10 --> n12
  n11 --> n13
  n12 --> n0
  n12 --> n13
  n13 --> n14
  n13 --> n15
  n13 --> n16
  n21 --> n1
  n21 --> n18
  n21 --> n19
  n21 --> n20
  n23 --> n14
  n23 --> n15
  n23 --> n16
  n23 --> n19
```

</details>

<details><summary>Functions 21–40: 18 direct edges</summary>

```mermaid
flowchart TD
  n0["endpoint::mux::SessionEndpointCapability::required"]
  n1["endpoint::types::validate_session_id"]
  n2["schema::ijson::IJsonValue::parse"]
  n3["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::note_pending_line"]
  n4["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::forget_session"]
  n5["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::new"]
  n6["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::with_description"]
  n7["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::attach_sync_gate"]
  n8["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::attach_user_agent_dir"]
  n9["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_session_frame"]
  n10["tekes-supervisor::endpoint_carrier::line_requests"]
  n11["tekes-supervisor::endpoint_carrier::actionable_projection"]
  n12["tekes-supervisor::endpoint_carrier::actionable_projection_mode"]
  n13["tekes-supervisor::endpoint_carrier::internal_carrier"]
  n14["tekes-supervisor::endpoint_carrier::LedgerSyncGate::new"]
  n15["tekes-supervisor::endpoint_carrier::LedgerSyncGate::system"]
  n16["tekes-supervisor::endpoint_carrier::LedgerSyncGate::is_unsynced"]
  n17["tekes-supervisor::endpoint_carrier::LedgerSyncGate::ensure_durable_bytes"]
  n18["tekes-supervisor::endpoint_carrier::LedgerSyncGate::ensure_durable_bytes_with_identity"]
  n19["tekes-supervisor::endpoint_carrier::LedgerSyncGate::read_durable_prefix"]
  n20["tekes-supervisor::endpoint_carrier::read_queue_projection"]
  n21["tekes-supervisor::endpoint_carrier::queue_projection_is_older_than"]
  n22["tekes-supervisor::endpoint_carrier::public_queue_items"]
  n23["tekes-supervisor::endpoint_carrier::JournalLease::drop"]
  n24["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::recover_actionables"]
  n25["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::reconcile_actionables"]
  n26["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::reconcile_actionables_main"]
  n27["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::reconcile_actionables_from"]
  n5 --> n0
  n5 --> n6
  n6 --> n15
  n15 --> n14
  n17 --> n18
  n19 --> n17
  n22 --> n2
  n24 --> n1
  n24 --> n12
  n24 --> n13
  n24 --> n27
  n25 --> n11
  n25 --> n27
  n26 --> n13
  n26 --> n27
  n27 --> n3
  n27 --> n9
  n27 --> n10
```

</details>

<details><summary>Functions 41–60: 45 direct edges</summary>

```mermaid
flowchart TD
  n0["endpoint::hub::HostFrame::new"]
  n1["endpoint::session_operations::SessionOperations::open_sessions"]
  n2["schema::ijson::IJsonValue::parse"]
  n3["schema::ijson::IJsonValue::parse_str"]
  n4["store::atomic::AtomicPublisher::replace"]
  n5["store::platform::NamedLock::exclusive"]
  n6["store::tail::scan_valid_prefix"]
  n7["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::sync_gate"]
  n8["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::attach_session_authority"]
  n9["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::attach_session_admission"]
  n10["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::archive_session"]
  n11["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::session_authority"]
  n12["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::live_sessions"]
  n13["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_session_status"]
  n14["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_workspace_changed"]
  n15["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::attach_session"]
  n16["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::attach_everywhere"]
  n17["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::attach_everywhere_with"]
  n18["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::lacks_registration"]
  n19["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::touch"]
  n20["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::pinned_sessions"]
  n21["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::claim_journal"]
  n22["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::detach_for_archive"]
  n23["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_host_frame"]
  n24["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_session_frame"]
  n25["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_queue_snapshot"]
  n26["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_queue_projection_for_delivery"]
  n27["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::attach_for_publish"]
  n28["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::update_control_cache"]
  n29["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::next_rpc_id"]
  n30["tekes-supervisor::endpoint_carrier::load_mux_session"]
  n31["tekes-supervisor::endpoint_carrier::semantic_line_projection_mode"]
  n32["tekes-supervisor::endpoint_carrier::poisoned"]
  n33["tekes-supervisor::endpoint_carrier::read_queue_projection"]
  n34["tekes-supervisor::endpoint_carrier::queue_projection_is_older_than"]
  n35["tekes-supervisor::endpoint_carrier::public_queue_items"]
  n10 --> n1
  n10 --> n22
  n10 --> n32
  n12 --> n11
  n13 --> n0
  n13 --> n2
  n13 --> n23
  n14 --> n0
  n14 --> n2
  n14 --> n23
  n15 --> n0
  n15 --> n2
  n15 --> n16
  n15 --> n23
  n15 --> n31
  n16 --> n17
  n17 --> n18
  n17 --> n19
  n17 --> n20
  n17 --> n29
  n17 --> n30
  n17 --> n32
  n18 --> n32
  n20 --> n12
  n21 --> n20
  n21 --> n32
  n22 --> n0
  n22 --> n2
  n22 --> n3
  n22 --> n23
  n22 --> n32
  n23 --> n29
  n23 --> n32
  n24 --> n27
  n24 --> n28
  n24 --> n29
  n25 --> n6
  n25 --> n7
  n25 --> n26
  n26 --> n4
  n26 --> n5
  n26 --> n24
  n26 --> n33
  n26 --> n34
  n26 --> n35
```

</details>

<details><summary>Functions 61–80: 60 direct edges</summary>

```mermaid
flowchart TD
  n0["endpoint::all_session::AllSessionMux::open_with_replay"]
  n1["endpoint::journal::EndpointJournal::open"]
  n2["endpoint::service::NativeEndpoint::open"]
  n3["endpoint::session_operations::SessionOperations::open_sessions"]
  n4["endpoint::stream_queue::EndpointFrameQueue::new"]
  n5["endpoint::types::validate_session_id"]
  n6["schema::ijson::IJsonValue::parse"]
  n7["schema::ijson::IJsonValue::parse_str"]
  n8["store::tail::scan_valid_prefix"]
  n9["tekes-supervisor::context_usage::sample"]
  n10["tekes-supervisor::context_usage::publish"]
  n11["tekes-supervisor::context_usage::saved_control_item"]
  n12["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::sync_gate"]
  n13["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::session_authority"]
  n14["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::live_sessions"]
  n15["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::attach_everywhere"]
  n16["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::pinned_sessions"]
  n17["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_queue_snapshot"]
  n18["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::attach_for_publish"]
  n19["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::update_control_cache"]
  n20["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::update_control_frames"]
  n21["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_durable_session_event"]
  n22["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_durable_session_event_from_journal"]
  n23["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::close_mux_generations"]
  n24["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::open_legacy_mux"]
  n25["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::open_host"]
  n26["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::next_rpc_id"]
  n27["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::refresh_all_context_projections"]
  n28["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::refresh_context_projection"]
  n29["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::refresh_context_projection_shared"]
  n30["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::refresh_context_projection_locked"]
  n31["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::session_items"]
  n32["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::inventory_baseline"]
  n33["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::inventory_row"]
  n34["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::control_baseline"]
  n35["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::actionables_baseline"]
  n36["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::index_holds"]
  n37["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::sessions_with_published_requests"]
  n38["tekes-supervisor::endpoint_carrier::active_session_ids"]
  n39["tekes-supervisor::endpoint_carrier::inventory_row"]
  n40["tekes-supervisor::endpoint_carrier::semantic_projection_with_gate"]
  n41["tekes-supervisor::endpoint_carrier::pending_session_requests_mode"]
  n42["tekes-supervisor::endpoint_carrier::poisoned"]
  n43["tekes-supervisor::endpoint_carrier::read_queue_projection"]
  n44["tekes-supervisor::endpoint_carrier::public_queue_items"]
  n45["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::recover_actionables"]
  n46["tekes-supervisor::request_index::may_hold_requests"]
  n18 --> n15
  n19 --> n20
  n20 --> n6
  n20 --> n7
  n20 --> n42
  n21 --> n1
  n21 --> n22
  n22 --> n26
  n23 --> n42
  n24 --> n0
  n24 --> n42
  n25 --> n4
  n25 --> n42
  n27 --> n16
  n27 --> n28
  n27 --> n38
  n27 --> n42
  n28 --> n1
  n28 --> n5
  n28 --> n12
  n28 --> n30
  n28 --> n40
  n28 --> n42
  n29 --> n5
  n29 --> n30
  n29 --> n42
  n30 --> n2
  n30 --> n6
  n30 --> n9
  n30 --> n10
  n30 --> n20
  n30 --> n26
  n30 --> n42
  n31 --> n2
  n31 --> n13
  n31 --> n14
  n32 --> n3
  n32 --> n31
  n32 --> n39
  n33 --> n3
  n33 --> n13
  n33 --> n39
  n34 --> n7
  n34 --> n8
  n34 --> n11
  n34 --> n12
  n34 --> n13
  n34 --> n17
  n34 --> n28
  n34 --> n38
  n34 --> n42
  n34 --> n43
  n34 --> n44
  n35 --> n13
  n35 --> n36
  n35 --> n37
  n35 --> n38
  n35 --> n41
  n35 --> n45
  n35 --> n46
```

</details>

<details><summary>Functions 81–100: 39 direct edges</summary>

```mermaid
flowchart TD
  n0["endpoint::all_session::AllSessionMux::open"]
  n1["endpoint::host::StreamFailure::internal"]
  n2["endpoint::mux::frozen_history_page"]
  n3["endpoint::service::NativeEndpoint::open"]
  n4["endpoint::types::validate_session_id"]
  n5["schema::ijson::IJsonValue::parse"]
  n6["tekes-supervisor::context_usage::saved_control_item"]
  n7["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::session_authority"]
  n8["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::claim_journal"]
  n9["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::open_legacy_mux"]
  n10["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::open_host"]
  n11["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::next_rpc_id"]
  n12["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::inventory_baseline"]
  n13["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::control_baseline"]
  n14["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::actionables_baseline"]
  n15["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::index_holds"]
  n16["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::requests"]
  n17["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::index_catalog_holds"]
  n18["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::index_unverified_and_archived"]
  n19["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::examine"]
  n20["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::fold_into_index"]
  n21["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::verify_session_carrier"]
  n22["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::verify_session"]
  n23["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::open_mux_journal"]
  n24["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::snapshot_projections"]
  n25["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::open_mux"]
  n26["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::mux_journal_page"]
  n27["tekes-supervisor::endpoint_carrier::ProductionStream::map_source"]
  n28["tekes-supervisor::endpoint_carrier::ProductionStream::recv"]
  n29["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::open_stream"]
  n30["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::stream_error"]
  n31["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::mux_description"]
  n32["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::open_mux_stream"]
  n33["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::journal_page"]
  n34["tekes-supervisor::endpoint_carrier::LeasedStream::recv"]
  n35["tekes-supervisor::endpoint_carrier::LeasedStream::drop"]
  n36["tekes-supervisor::endpoint_carrier::active_session_ids"]
  n37["tekes-supervisor::endpoint_carrier::load_mux_journal"]
  n38["tekes-supervisor::endpoint_carrier::session_requests_mode"]
  n39["tekes-supervisor::endpoint_carrier::poisoned"]
  n40["tekes-supervisor::request_index::ledger_signature"]
  n41["tekes-supervisor::request_index::children_may_hold_requests"]
  n42["tekes-supervisor::request_index::may_hold_requests"]
  n17 --> n7
  n17 --> n15
  n18 --> n4
  n18 --> n7
  n18 --> n19
  n18 --> n36
  n19 --> n20
  n19 --> n40
  n19 --> n41
  n19 --> n42
  n20 --> n38
  n21 --> n7
  n22 --> n21
  n23 --> n0
  n23 --> n2
  n23 --> n3
  n23 --> n7
  n23 --> n8
  n23 --> n11
  n23 --> n21
  n23 --> n24
  n23 --> n37
  n24 --> n5
  n24 --> n6
  n24 --> n39
  n25 --> n9
  n25 --> n10
  n25 --> n12
  n25 --> n13
  n25 --> n14
  n25 --> n23
  n26 --> n2
  n26 --> n3
  n26 --> n7
  n26 --> n21
  n26 --> n37
  n27 --> n39
  n28 --> n1
  n30 --> n5
```

</details>

<details><summary>Functions 101–120: 16 direct edges</summary>

```mermaid
flowchart TD
  n0["endpoint::carrier_adapter::JournalRespondHandler::new"]
  n1["endpoint::carrier_adapter::ComposedEndpointCarrierHost::new"]
  n2["endpoint::idempotency::RpcRegistry::open"]
  n3["endpoint::journal::EndpointJournal::open"]
  n4["endpoint::types::validate_session_id"]
  n5["tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::with_description"]
  n6["tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::open"]
  n7["tekes-supervisor::endpoint_carrier::LifecycleCarrierHost::new"]
  n8["tekes-supervisor::endpoint_carrier::LifecycleCarrierHost::capabilities"]
  n9["tekes-supervisor::endpoint_carrier::LifecycleCarrierHost::extension_capabilities"]
  n10["tekes-supervisor::endpoint_carrier::LifecycleCarrierHost::method_class"]
  n11["tekes-supervisor::endpoint_carrier::LifecycleCarrierHost::validate_request"]
  n12["tekes-supervisor::endpoint_carrier::LifecycleCarrierHost::reconcile_legacy_internal_prompt"]
  n13["tekes-supervisor::endpoint_carrier::LifecycleCarrierHost::call"]
  n14["tekes-supervisor::endpoint_carrier::lifecycle_target"]
  n15["tekes-supervisor::endpoint_carrier::ProductionCarrierAssembly::assemble"]
  n16["tekes-supervisor::endpoint_carrier::ProductionCarrierAssembly::host"]
  n17["tekes-supervisor::endpoint_carrier::ProductionCarrierAssembly::with_file_changes"]
  n18["tekes-supervisor::endpoint_carrier::ProductionCarrierAssembly::streams"]
  n19["tekes-supervisor::endpoint_carrier::ProductionCarrierAssembly::server"]
  n20["tekes-supervisor::endpoint_carrier::ProductionCarrierAssembly::into_server"]
  n21["tekes-supervisor::endpoint_carrier::ProductionCarrierAssembly::mark_ready"]
  n22["tekes-supervisor::endpoint_carrier::ProductionCarrierAssembly::finish_recovery"]
  n23["tekes-supervisor::endpoint_carrier::ProductionCarrierAssembly::begin_drain"]
  n24["tekes-supervisor::endpoint_carrier::active_session_ids"]
  n25["tekes-supervisor::endpoint_carrier::load_mux_journal"]
  n26["tekes-supervisor::endpoint_carrier::load_mux_session"]
  n27["tekes-supervisor::endpoint_carrier::pending_session_requests_mode"]
  n28["tekes-supervisor::endpoint_carrier::payload_session_id"]
  n29["tekes-supervisor::file_leases::SessionFileTransfer::open"]
  n30["transport::server::TransportServer::new"]
  n13 --> n14
  n14 --> n28
  n15 --> n0
  n15 --> n1
  n15 --> n2
  n15 --> n5
  n15 --> n6
  n15 --> n7
  n15 --> n29
  n15 --> n30
  n22 --> n21
  n24 --> n4
  n25 --> n3
  n25 --> n4
  n26 --> n25
  n26 --> n27
```

</details>

<details><summary>Functions 121–140: 22 direct edges</summary>

```mermaid
flowchart TD
  n0["endpoint::requests::PendingRequest::derive"]
  n1["endpoint::requests::RequestState::resolved"]
  n2["endpoint::types::validate_session_id"]
  n3["engine::lifecycle::classify"]
  n4["schema::ijson::IJsonValue::parse"]
  n5["store::tail::scan_valid_prefix"]
  n6["tekes-supervisor::endpoint_carrier::inventory_row"]
  n7["tekes-supervisor::endpoint_carrier::semantic_projection_with_gate"]
  n8["tekes-supervisor::endpoint_carrier::semantic_line_projection_mode"]
  n9["tekes-supervisor::endpoint_carrier::semantic_line_projection_with_gate"]
  n10["tekes-supervisor::endpoint_carrier::line_requests"]
  n11["tekes-supervisor::endpoint_carrier::session_requests_mode"]
  n12["tekes-supervisor::endpoint_carrier::pending_session_requests_mode"]
  n13["tekes-supervisor::endpoint_carrier::actionable_projection"]
  n14["tekes-supervisor::endpoint_carrier::actionable_projection_mode"]
  n15["tekes-supervisor::endpoint_carrier::validate_request_binding"]
  n16["tekes-supervisor::endpoint_carrier::unresolved_hold_turn"]
  n17["tekes-supervisor::endpoint_carrier::payload_session_id"]
  n18["tekes-supervisor::endpoint_carrier::result_session_id"]
  n19["tekes-supervisor::endpoint_carrier::route_failure"]
  n20["tekes-supervisor::endpoint_carrier::public_question"]
  n21["tekes-supervisor::endpoint_carrier::internal"]
  n22["tekes-supervisor::endpoint_carrier::carrier_failure"]
  n23["tekes-supervisor::endpoint_carrier::internal_carrier"]
  n24["tekes-supervisor::endpoint_carrier::poisoned"]
  n25["tekes-supervisor::endpoint_carrier::system_timestamp"]
  n6 --> n3
  n6 --> n4
  n7 --> n9
  n8 --> n9
  n9 --> n2
  n9 --> n5
  n9 --> n21
  n10 --> n0
  n10 --> n1
  n10 --> n4
  n10 --> n21
  n11 --> n2
  n11 --> n8
  n11 --> n10
  n11 --> n21
  n12 --> n11
  n13 --> n14
  n14 --> n8
  n14 --> n21
  n20 --> n4
  n20 --> n21
  n22 --> n21
```

</details>

## Call sites

Includes test functions (marked in declarations). Receiver-type-required sites need type analysis/manual tracing. Calls in closures are attributed to their enclosing function; their occurrence here does not mean the closure executes immediately.

| Caller | Callee expression | Source lines | Target / classification |
|---|---|---|---|
| `verify_journal_for_page` | `self.reconcile_projection` | [76](../../src/endpoint_carrier.rs#L76) | receiver-type-required |
| `ensure_verified` | `Ok` | [100](../../src/endpoint_carrier.rs#L100) | external-constructor-callback-or-unresolved |
| `ensure_after_locked_append` | `Ok` | [170](../../src/endpoint_carrier.rs#L170) | external-constructor-callback-or-unresolved |
| `open` | `Self::open_with_clock` | [196](../../src/endpoint_carrier.rs#L196) | [tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::open_with_clock](../../src/endpoint_carrier.rs#L199) |
| `open` | `Arc::new` | [196](../../src/endpoint_carrier.rs#L196) | external-constructor-callback-or-unresolved |
| `open_with_clock` | `root.as_ref().to_path_buf` | [205](../../src/endpoint_carrier.rs#L205) | receiver-type-required |
| `open_with_clock` | `root.as_ref` | [205](../../src/endpoint_carrier.rs#L205) | receiver-type-required |
| `open_with_clock` | `Ok` | [209](../../src/endpoint_carrier.rs#L209) | external-constructor-callback-or-unresolved |
| `open_with_clock` | `ThreadStore::open` | [210](../../src/endpoint_carrier.rs#L210) | [store::folder::ThreadStore::open](../../../store/src/folder.rs#L48) |
| `with_streams` | `Some` | [223](../../src/endpoint_carrier.rs#L223) | external-constructor-callback-or-unresolved |
| `reconcile_after_response` | `session_key             .split_once(':')             .map_or` | [237](../../src/endpoint_carrier.rs#L237) | receiver-type-required |
| `reconcile_after_response` | `session_key             .split_once` | [237](../../src/endpoint_carrier.rs#L237) | receiver-type-required |
| `reconcile_after_response` | `Some` | [240](../../src/endpoint_carrier.rs#L240) | external-constructor-callback-or-unresolved |
| `reconcile_after_response` | `streams.reconcile_actionables` | [242](../../src/endpoint_carrier.rs#L242) | receiver-type-required |
| `reconcile_after_response` | `line.as_deref` | [242](../../src/endpoint_carrier.rs#L242) | receiver-type-required |
| `locate_once` | `self.streams.as_ref` | [252](../../src/endpoint_carrier.rs#L252) | receiver-type-required |
| `locate_once` | `self.locate_by_scan` | [253](../../src/endpoint_carrier.rs#L253) | [tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::locate_by_scan](../../src/endpoint_carrier.rs#L299) |
| `locate_once` | `self.locate_indexed` | [255](../../src/endpoint_carrier.rs#L255), [262](../../src/endpoint_carrier.rs#L262), [266](../../src/endpoint_carrier.rs#L266) | [tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::locate_indexed](../../src/endpoint_carrier.rs#L273) |
| `locate_once` | `Ok` | [256](../../src/endpoint_carrier.rs#L256), [259](../../src/endpoint_carrier.rs#L259), [263](../../src/endpoint_carrier.rs#L263), [267](../../src/endpoint_carrier.rs#L267), [270](../../src/endpoint_carrier.rs#L270) | external-constructor-callback-or-unresolved |
| `locate_once` | `Some` | [256](../../src/endpoint_carrier.rs#L256), [263](../../src/endpoint_carrier.rs#L263), [267](../../src/endpoint_carrier.rs#L267) | external-constructor-callback-or-unresolved |
| `locate_once` | `streams.requests().is_known_missing` | [258](../../src/endpoint_carrier.rs#L258) | receiver-type-required |
| `locate_once` | `streams.requests` | [258](../../src/endpoint_carrier.rs#L258), [269](../../src/endpoint_carrier.rs#L269) | receiver-type-required |
| `locate_once` | `streams.index_catalog_holds` | [261](../../src/endpoint_carrier.rs#L261) | receiver-type-required |
| `locate_once` | `streams.index_unverified_and_archived` | [265](../../src/endpoint_carrier.rs#L265) | receiver-type-required |
| `locate_once` | `streams.requests().note_missing` | [269](../../src/endpoint_carrier.rs#L269) | receiver-type-required |
| `locate_indexed` | `streams.requests().lookup` | [278](../../src/endpoint_carrier.rs#L278) | receiver-type-required |
| `locate_indexed` | `streams.requests` | [278](../../src/endpoint_carrier.rs#L278), [292](../../src/endpoint_carrier.rs#L292) | receiver-type-required |
| `locate_indexed` | `Ok` | [279](../../src/endpoint_carrier.rs#L279), [294](../../src/endpoint_carrier.rs#L294) | external-constructor-callback-or-unresolved |
| `locate_indexed` | `streams.verify_session` | [282](../../src/endpoint_carrier.rs#L282) | receiver-type-required |
| `locate_indexed` | `self.root.join(area).join` | [285](../../src/endpoint_carrier.rs#L285) | receiver-type-required |
| `locate_indexed` | `self.root.join` | [285](../../src/endpoint_carrier.rs#L285) | receiver-type-required |
| `locate_indexed` | `folder.is_dir` | [286](../../src/endpoint_carrier.rs#L286) | receiver-type-required |
| `locate_indexed` | `self.locate_in_folder` | [287](../../src/endpoint_carrier.rs#L287) | [tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::locate_in_folder](../../src/endpoint_carrier.rs#L328) |
| `locate_indexed` | `located.is_none` | [291](../../src/endpoint_carrier.rs#L291) | receiver-type-required |
| `locate_indexed` | `streams.requests().remove` | [292](../../src/endpoint_carrier.rs#L292) | receiver-type-required |
| `locate_by_scan` | `fs::read_dir(self.root.join(area))                 .map_err(internal)?                 .collect::<Result<Vec<_>, _>>()                 .map_err` | [301](../../src/endpoint_carrier.rs#L301) | receiver-type-required |
| `locate_by_scan` | `fs::read_dir(self.root.join(area))                 .map_err(internal)?                 .collect::<Result<Vec<_>, _>>` | [301](../../src/endpoint_carrier.rs#L301) | receiver-type-required |
| `locate_by_scan` | `fs::read_dir(self.root.join(area))                 .map_err` | [301](../../src/endpoint_carrier.rs#L301) | receiver-type-required |
| `locate_by_scan` | `fs::read_dir` | [301](../../src/endpoint_carrier.rs#L301) | external-constructor-callback-or-unresolved |
| `locate_by_scan` | `self.root.join` | [301](../../src/endpoint_carrier.rs#L301) | receiver-type-required |
| `locate_by_scan` | `folders.sort_by_key` | [305](../../src/endpoint_carrier.rs#L305) | receiver-type-required |
| `locate_by_scan` | `entry.file_type().map_err(internal)?.is_dir` | [307](../../src/endpoint_carrier.rs#L307) | receiver-type-required |
| `locate_by_scan` | `entry.file_type().map_err` | [307](../../src/endpoint_carrier.rs#L307) | receiver-type-required |
| `locate_by_scan` | `entry.file_type` | [307](../../src/endpoint_carrier.rs#L307) | receiver-type-required |
| `locate_by_scan` | `entry.file_name().to_string_lossy().into_owned` | [310](../../src/endpoint_carrier.rs#L310) | receiver-type-required |
| `locate_by_scan` | `entry.file_name().to_string_lossy` | [310](../../src/endpoint_carrier.rs#L310) | receiver-type-required |
| `locate_by_scan` | `entry.file_name` | [310](../../src/endpoint_carrier.rs#L310) | receiver-type-required |
| `locate_by_scan` | `endpoint::validate_session_id(&session).is_err` | [311](../../src/endpoint_carrier.rs#L311) | receiver-type-required |
| `locate_by_scan` | `endpoint::validate_session_id` | [311](../../src/endpoint_carrier.rs#L311) | [endpoint::types::validate_session_id](../../../endpoint/src/types.rs#L130) |
| `locate_by_scan` | `self.locate_in_folder` | [314](../../src/endpoint_carrier.rs#L314) | [tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::locate_in_folder](../../src/endpoint_carrier.rs#L328) |
| `locate_by_scan` | `entry.path` | [314](../../src/endpoint_carrier.rs#L314) | receiver-type-required |
| `locate_by_scan` | `Ok` | [315](../../src/endpoint_carrier.rs#L315), [323](../../src/endpoint_carrier.rs#L323) | external-constructor-callback-or-unresolved |
| `locate_by_scan` | `Some` | [315](../../src/endpoint_carrier.rs#L315) | external-constructor-callback-or-unresolved |
| `locate_in_folder` | `session_requests_mode(folder, session, true)?             .into_iter()             .find` | [335](../../src/endpoint_carrier.rs#L335) | receiver-type-required |
| `locate_in_folder` | `session_requests_mode(folder, session, true)?             .into_iter` | [335](../../src/endpoint_carrier.rs#L335) | receiver-type-required |
| `locate_in_folder` | `session_requests_mode` | [335](../../src/endpoint_carrier.rs#L335) | [tekes-supervisor::endpoint_carrier::session_requests_mode](../../src/endpoint_carrier.rs#L3552) |
| `locate_in_folder` | `Ok` | [339](../../src/endpoint_carrier.rs#L339), [357](../../src/endpoint_carrier.rs#L357) | external-constructor-callback-or-unresolved |
| `locate_in_folder` | `actionable_projection_mode` | [341](../../src/endpoint_carrier.rs#L341) | [tekes-supervisor::endpoint_carrier::actionable_projection_mode](../../src/endpoint_carrier.rs#L3615) |
| `locate_in_folder` | `state.request.source_line.as_deref` | [344](../../src/endpoint_carrier.rs#L344) | receiver-type-required |
| `locate_in_folder` | `validate_request_binding` | [347](../../src/endpoint_carrier.rs#L347) | [tekes-supervisor::endpoint_carrier::validate_request_binding](../../src/endpoint_carrier.rs#L3678) |
| `locate_in_folder` | `self             .admission             .gate(&state.request.session_id)             .map_err` | [353](../../src/endpoint_carrier.rs#L353) | receiver-type-required |
| `locate_in_folder` | `self             .admission             .gate` | [353](../../src/endpoint_carrier.rs#L353) | receiver-type-required |
| `locate_in_folder` | `Some` | [357](../../src/endpoint_carrier.rs#L357) | external-constructor-callback-or-unresolved |
| `locate_in_folder` | `folder.to_path_buf` | [358](../../src/endpoint_carrier.rs#L358) | receiver-type-required |
| `worker_message` | `authorization.origin_key.clone` | [371](../../src/endpoint_carrier.rs#L371), [377](../../src/endpoint_carrier.rs#L377) | receiver-type-required |
| `worker_message` | `self.principal.clone` | [373](../../src/endpoint_carrier.rs#L373) | receiver-type-required |
| `worker_message` | `endpoint::ORIGIN_CLIENT.to_owned` | [374](../../src/endpoint_carrier.rs#L374) | receiver-type-required |
| `worker_message` | `authorization.session_id.clone` | [375](../../src/endpoint_carrier.rs#L375) | receiver-type-required |
| `worker_message` | `"respond".to_owned` | [376](../../src/endpoint_carrier.rs#L376) | receiver-type-required |
| `worker_message` | `authorization.call.clone` | [379](../../src/endpoint_carrier.rs#L379) | receiver-type-required |
| `worker_message` | `authorization.answer.clone` | [381](../../src/endpoint_carrier.rs#L381) | receiver-type-required |
| `live_delivery` | `self             .live             .deliver_if_live(&authorization.session_id, message)             .map_err` | [390](../../src/endpoint_carrier.rs#L390) | receiver-type-required |
| `live_delivery` | `self             .live             .deliver_if_live` | [390](../../src/endpoint_carrier.rs#L390) | receiver-type-required |
| `live_delivery` | `Ok` | [395](../../src/endpoint_carrier.rs#L395), [402](../../src/endpoint_carrier.rs#L402) | external-constructor-callback-or-unresolved |
| `live_delivery` | `Err` | [398](../../src/endpoint_carrier.rs#L398) | external-constructor-callback-or-unresolved |
| `live_delivery` | `HostFailure::Internal` | [398](../../src/endpoint_carrier.rs#L398) | external-constructor-callback-or-unresolved |
| `live_delivery` | `"live respond returned an invalid durable receipt".to_owned` | [399](../../src/endpoint_carrier.rs#L399) | receiver-type-required |
| `live_delivery` | `Some` | [402](../../src/endpoint_carrier.rs#L402) | external-constructor-callback-or-unresolved |
| `locked_append` | `(self.clock)` | [413](../../src/endpoint_carrier.rs#L413) | external-constructor-callback-or-unresolved |
| `locked_append` | `authorization.session_id.split_once(':').map_or` | [416](../../src/endpoint_carrier.rs#L416) | receiver-type-required |
| `locked_append` | `authorization.session_id.split_once` | [416](../../src/endpoint_carrier.rs#L416) | receiver-type-required |
| `locked_append` | `authorization.session_id.as_str` | [417](../../src/endpoint_carrier.rs#L417) | receiver-type-required |
| `locked_append` | `Some` | [418](../../src/endpoint_carrier.rs#L418) | external-constructor-callback-or-unresolved |
| `locked_append` | `line.map_or_else` | [421](../../src/endpoint_carrier.rs#L421) | receiver-type-required |
| `locked_append` | `"main.jsonl".to_owned` | [421](../../src/endpoint_carrier.rs#L421) | receiver-type-required |
| `locked_append` | `self.store.append_line_keyed_with_projection_if` | [422](../../src/endpoint_carrier.rs#L422) | receiver-type-required |
| `locked_append` | `Err` | [428](../../src/endpoint_carrier.rs#L428), [469](../../src/endpoint_carrier.rs#L469), [475](../../src/endpoint_carrier.rs#L475) | external-constructor-callback-or-unresolved |
| `locked_append` | `StoreError::Corruption` | [428](../../src/endpoint_carrier.rs#L428), [449](../../src/endpoint_carrier.rs#L449), [453](../../src/endpoint_carrier.rs#L453) | external-constructor-callback-or-unresolved |
| `locked_append` | `"stop became active before respond append".to_owned` | [429](../../src/endpoint_carrier.rs#L429) | receiver-type-required |
| `locked_append` | `unresolved_hold_turn` | [432](../../src/endpoint_carrier.rs#L432) | [tekes-supervisor::endpoint_carrier::unresolved_hold_turn](../../src/endpoint_carrier.rs#L3712) |
| `locked_append` | `value.as_object().expect("literal is object").clone` | [444](../../src/endpoint_carrier.rs#L444) | receiver-type-required |
| `locked_append` | `value.as_object().expect` | [444](../../src/endpoint_carrier.rs#L444) | receiver-type-required |
| `locked_append` | `value.as_object` | [444](../../src/endpoint_carrier.rs#L444) | receiver-type-required |
| `locked_append` | `authorization.answer.as_ref` | [445](../../src/endpoint_carrier.rs#L445) | receiver-type-required |
| `locked_append` | `object.insert` | [446](../../src/endpoint_carrier.rs#L446) | receiver-type-required |
| `locked_append` | `"answer".to_owned` | [447](../../src/endpoint_carrier.rs#L447) | receiver-type-required |
| `locked_append` | `serde_json::from_slice(&answer.canonical_bytes()?)                             .map_err` | [448](../../src/endpoint_carrier.rs#L448) | receiver-type-required |
| `locked_append` | `serde_json::from_slice` | [448](../../src/endpoint_carrier.rs#L448) | external-constructor-callback-or-unresolved |
| `locked_append` | `answer.canonical_bytes` | [448](../../src/endpoint_carrier.rs#L448) | receiver-type-required |
| `locked_append` | `error.to_string` | [449](../../src/endpoint_carrier.rs#L449), [453](../../src/endpoint_carrier.rs#L453) | receiver-type-required |
| `locked_append` | `serde_json_canonicalizer::to_vec(&Value::Object(object))                     .map_err` | [452](../../src/endpoint_carrier.rs#L452) | receiver-type-required |
| `locked_append` | `serde_json_canonicalizer::to_vec` | [452](../../src/endpoint_carrier.rs#L452) | external-constructor-callback-or-unresolved |
| `locked_append` | `Value::Object` | [452](../../src/endpoint_carrier.rs#L452) | external-constructor-callback-or-unresolved |
| `locked_append` | `Event::decode_canonical(&bytes)                     .map(Some)                     .map_err` | [454](../../src/endpoint_carrier.rs#L454) | receiver-type-required |
| `locked_append` | `Event::decode_canonical(&bytes)                     .map` | [454](../../src/endpoint_carrier.rs#L454) | receiver-type-required |
| `locked_append` | `Event::decode_canonical` | [454](../../src/endpoint_carrier.rs#L454) | [schema::event::Event::decode_canonical](../../../schema/src/event.rs#L171) |
| `locked_append` | `self.live                     .ensure_after_locked_append(&authorization.session_id)                     .map_err` | [461](../../src/endpoint_carrier.rs#L461) | receiver-type-required |
| `locked_append` | `self.live                     .ensure_after_locked_append` | [461](../../src/endpoint_carrier.rs#L461) | receiver-type-required |
| `locked_append` | `Ok` | [464](../../src/endpoint_carrier.rs#L464) | external-constructor-callback-or-unresolved |
| `locked_append` | `HostFailure::Internal` | [469](../../src/endpoint_carrier.rs#L469) | external-constructor-callback-or-unresolved |
| `locked_append` | `"approval append unexpectedly skipped".to_owned` | [470](../../src/endpoint_carrier.rs#L470) | receiver-type-required |
| `locked_append` | `self                 .live_delivery(authorization, message)?                 .ok_or` | [472](../../src/endpoint_carrier.rs#L472) | receiver-type-required |
| `locked_append` | `self                 .live_delivery` | [472](../../src/endpoint_carrier.rs#L472) | [tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::live_delivery](../../src/endpoint_carrier.rs#L385) |
| `locked_append` | `internal` | [475](../../src/endpoint_carrier.rs#L475) | [tekes-supervisor::endpoint_carrier::internal](../../src/endpoint_carrier.rs#L3789) |
| `locate` | `self.locate_once` | [482](../../src/endpoint_carrier.rs#L482) | receiver-type-required |
| `author` | `authorization.session_id.contains` | [491](../../src/endpoint_carrier.rs#L491) | receiver-type-required |
| `author` | `self.root.join("threads").join` | [492](../../src/endpoint_carrier.rs#L492) | receiver-type-required |
| `author` | `self.root.join` | [492](../../src/endpoint_carrier.rs#L492) | receiver-type-required |
| `author` | `session_requests_mode(&folder, &authorization.session_id, true)?                 .into_iter()                 .find` | [493](../../src/endpoint_carrier.rs#L493) | receiver-type-required |
| `author` | `session_requests_mode(&folder, &authorization.session_id, true)?                 .into_iter` | [493](../../src/endpoint_carrier.rs#L493) | receiver-type-required |
| `author` | `session_requests_mode` | [493](../../src/endpoint_carrier.rs#L493) | [tekes-supervisor::endpoint_carrier::session_requests_mode](../../src/endpoint_carrier.rs#L3552) |
| `author` | `state.request.source_line.as_deref` | [497](../../src/endpoint_carrier.rs#L497) | receiver-type-required |
| `author` | `actionable_projection_mode` | [499](../../src/endpoint_carrier.rs#L499) | [tekes-supervisor::endpoint_carrier::actionable_projection_mode](../../src/endpoint_carrier.rs#L3615) |
| `author` | `Some` | [502](../../src/endpoint_carrier.rs#L502), [520](../../src/endpoint_carrier.rs#L520) | external-constructor-callback-or-unresolved |
| `author` | `Err` | [506](../../src/endpoint_carrier.rs#L506), [522](../../src/endpoint_carrier.rs#L522) | external-constructor-callback-or-unresolved |
| `author` | `internal` | [506](../../src/endpoint_carrier.rs#L506), [518](../../src/endpoint_carrier.rs#L518), [522](../../src/endpoint_carrier.rs#L522) | [tekes-supervisor::endpoint_carrier::internal](../../src/endpoint_carrier.rs#L3789) |
| `author` | `validate_request_binding` | [508](../../src/endpoint_carrier.rs#L508) | [tekes-supervisor::endpoint_carrier::validate_request_binding](../../src/endpoint_carrier.rs#L3678) |
| `author` | `projection                     .events                     .iter()                     .find(&#124;e&#124; e.seq() == state.request.causal_kernel_seq)                     .ok_or_else` | [514](../../src/endpoint_carrier.rs#L514) | receiver-type-required |
| `author` | `projection                     .events                     .iter()                     .find` | [514](../../src/endpoint_carrier.rs#L514) | receiver-type-required |
| `author` | `projection                     .events                     .iter` | [514](../../src/endpoint_carrier.rs#L514) | receiver-type-required |
| `author` | `e.seq` | [517](../../src/endpoint_carrier.rs#L517) | receiver-type-required |
| `author` | `held.string_field` | [520](../../src/endpoint_carrier.rs#L520) | receiver-type-required |
| `author` | `authorization.call.as_str` | [520](../../src/endpoint_carrier.rs#L520) | receiver-type-required |
| `author` | `self.worker_message` | [532](../../src/endpoint_carrier.rs#L532) | receiver-type-required |
| `author` | `self.live_delivery` | [533](../../src/endpoint_carrier.rs#L533) | receiver-type-required |
| `author` | `self.locked_append` | [535](../../src/endpoint_carrier.rs#L535) | receiver-type-required |
| `author` | `self.reconcile_after_response` | [537](../../src/endpoint_carrier.rs#L537) | receiver-type-required |
| `author` | `Ok` | [538](../../src/endpoint_carrier.rs#L538) | external-constructor-callback-or-unresolved |
| `new` | `Arc::new` | [554](../../src/endpoint_carrier.rs#L554) | external-constructor-callback-or-unresolved |
| `new` | `Mutex::new` | [554](../../src/endpoint_carrier.rs#L554) | external-constructor-callback-or-unresolved |
| `new` | `HashMap::new` | [554](../../src/endpoint_carrier.rs#L554) | external-constructor-callback-or-unresolved |
| `system` | `Arc::new` | [559](../../src/endpoint_carrier.rs#L559) | external-constructor-callback-or-unresolved |
| `system` | `Self::new` | [559](../../src/endpoint_carrier.rs#L559) | [tekes-supervisor::endpoint_carrier::LedgerSyncGate::new](../../src/endpoint_carrier.rs#L551) |
| `is_unsynced` | `fs::metadata` | [563](../../src/endpoint_carrier.rs#L563) | external-constructor-callback-or-unresolved |
| `is_unsynced` | `metadata.dev` | [566](../../src/endpoint_carrier.rs#L566) | receiver-type-required |
| `is_unsynced` | `metadata.ino` | [567](../../src/endpoint_carrier.rs#L567) | receiver-type-required |
| `is_unsynced` | `metadata.len` | [568](../../src/endpoint_carrier.rs#L568) | receiver-type-required |
| `is_unsynced` | `self.synced             .lock()             .unwrap_or_else(std::sync::PoisonError::into_inner)             .get(path)             .copied()             .is_none_or` | [569](../../src/endpoint_carrier.rs#L569) | receiver-type-required |
| `is_unsynced` | `self.synced             .lock()             .unwrap_or_else(std::sync::PoisonError::into_inner)             .get(path)             .copied` | [569](../../src/endpoint_carrier.rs#L569) | receiver-type-required |
| `is_unsynced` | `self.synced             .lock()             .unwrap_or_else(std::sync::PoisonError::into_inner)             .get` | [569](../../src/endpoint_carrier.rs#L569) | receiver-type-required |
| `is_unsynced` | `self.synced             .lock()             .unwrap_or_else` | [569](../../src/endpoint_carrier.rs#L569) | receiver-type-required |
| `is_unsynced` | `self.synced             .lock` | [569](../../src/endpoint_carrier.rs#L569) | receiver-type-required |
| `ensure_durable_bytes` | `self.ensure_durable_bytes_with_identity(path)             .map` | [580](../../src/endpoint_carrier.rs#L580) | receiver-type-required |
| `ensure_durable_bytes` | `self.ensure_durable_bytes_with_identity` | [580](../../src/endpoint_carrier.rs#L580) | [tekes-supervisor::endpoint_carrier::LedgerSyncGate::ensure_durable_bytes_with_identity](../../src/endpoint_carrier.rs#L584) |
| `ensure_durable_bytes_with_identity` | `fs::File::open` | [588](../../src/endpoint_carrier.rs#L588) | external-constructor-callback-or-unresolved |
| `ensure_durable_bytes_with_identity` | `file.metadata` | [589](../../src/endpoint_carrier.rs#L589) | receiver-type-required |
| `ensure_durable_bytes_with_identity` | `file_meta.dev` | [590](../../src/endpoint_carrier.rs#L590) | receiver-type-required |
| `ensure_durable_bytes_with_identity` | `file_meta.ino` | [591](../../src/endpoint_carrier.rs#L591) | receiver-type-required |
| `ensure_durable_bytes_with_identity` | `Vec::new` | [592](../../src/endpoint_carrier.rs#L592) | external-constructor-callback-or-unresolved |
| `ensure_durable_bytes_with_identity` | `file.read_to_end` | [593](../../src/endpoint_carrier.rs#L593) | receiver-type-required |
| `ensure_durable_bytes_with_identity` | `bytes.len` | [594](../../src/endpoint_carrier.rs#L594) | receiver-type-required |
| `ensure_durable_bytes_with_identity` | `self             .synced             .lock()             .unwrap_or_else(std::sync::PoisonError::into_inner)             .get(path)             .copied` | [595](../../src/endpoint_carrier.rs#L595) | receiver-type-required |
| `ensure_durable_bytes_with_identity` | `self             .synced             .lock()             .unwrap_or_else(std::sync::PoisonError::into_inner)             .get` | [595](../../src/endpoint_carrier.rs#L595) | receiver-type-required |
| `ensure_durable_bytes_with_identity` | `self             .synced             .lock()             .unwrap_or_else` | [595](../../src/endpoint_carrier.rs#L595), [618](../../src/endpoint_carrier.rs#L618) | receiver-type-required |
| `ensure_durable_bytes_with_identity` | `self             .synced             .lock` | [595](../../src/endpoint_carrier.rs#L595), [618](../../src/endpoint_carrier.rs#L618) | receiver-type-required |
| `ensure_durable_bytes_with_identity` | `self                     .synced                     .lock()                     .unwrap_or_else` | [607](../../src/endpoint_carrier.rs#L607) | receiver-type-required |
| `ensure_durable_bytes_with_identity` | `self                     .synced                     .lock` | [607](../../src/endpoint_carrier.rs#L607) | receiver-type-required |
| `ensure_durable_bytes_with_identity` | `guard.get(path).copied` | [611](../../src/endpoint_carrier.rs#L611), [622](../../src/endpoint_carrier.rs#L622) | receiver-type-required |
| `ensure_durable_bytes_with_identity` | `guard.get` | [611](../../src/endpoint_carrier.rs#L611), [622](../../src/endpoint_carrier.rs#L622) | receiver-type-required |
| `ensure_durable_bytes_with_identity` | `Some` | [611](../../src/endpoint_carrier.rs#L611) | external-constructor-callback-or-unresolved |
| `ensure_durable_bytes_with_identity` | `guard.insert` | [612](../../src/endpoint_carrier.rs#L612), [630](../../src/endpoint_carrier.rs#L630) | receiver-type-required |
| `ensure_durable_bytes_with_identity` | `path.to_path_buf` | [612](../../src/endpoint_carrier.rs#L612), [630](../../src/endpoint_carrier.rs#L630) | receiver-type-required |
| `ensure_durable_bytes_with_identity` | `Ok` | [615](../../src/endpoint_carrier.rs#L615), [631](../../src/endpoint_carrier.rs#L631) | external-constructor-callback-or-unresolved |
| `ensure_durable_bytes_with_identity` | `self.sync.full_sync` | [617](../../src/endpoint_carrier.rs#L617) | receiver-type-required |
| `ensure_durable_bytes_with_identity` | `cached_len.max` | [626](../../src/endpoint_carrier.rs#L626) | receiver-type-required |
| `read_durable_prefix` | `self.ensure_durable_bytes` | [635](../../src/endpoint_carrier.rs#L635) | [tekes-supervisor::endpoint_carrier::LedgerSyncGate::ensure_durable_bytes](../../src/endpoint_carrier.rs#L579) |
| `read_durable_prefix` | `Ok` | [636](../../src/endpoint_carrier.rs#L636), [658](../../src/endpoint_carrier.rs#L658) | external-constructor-callback-or-unresolved |
| `read_durable_prefix` | `fs::metadata` | [638](../../src/endpoint_carrier.rs#L638) | external-constructor-callback-or-unresolved |
| `read_durable_prefix` | `metadata.dev` | [639](../../src/endpoint_carrier.rs#L639) | receiver-type-required |
| `read_durable_prefix` | `metadata.ino` | [640](../../src/endpoint_carrier.rs#L640) | receiver-type-required |
| `read_durable_prefix` | `metadata.len` | [641](../../src/endpoint_carrier.rs#L641) | receiver-type-required |
| `read_durable_prefix` | `self                     .synced                     .lock()                     .unwrap_or_else(std::sync::PoisonError::into_inner)                     .get(path)                     .copied` | [642](../../src/endpoint_carrier.rs#L642) | receiver-type-required |
| `read_durable_prefix` | `self                     .synced                     .lock()                     .unwrap_or_else(std::sync::PoisonError::into_inner)                     .get` | [642](../../src/endpoint_carrier.rs#L642) | receiver-type-required |
| `read_durable_prefix` | `self                     .synced                     .lock()                     .unwrap_or_else` | [642](../../src/endpoint_carrier.rs#L642) | receiver-type-required |
| `read_durable_prefix` | `self                     .synced                     .lock` | [642](../../src/endpoint_carrier.rs#L642) | receiver-type-required |
| `read_durable_prefix` | `fs::File::open` | [653](../../src/endpoint_carrier.rs#L653) | external-constructor-callback-or-unresolved |
| `read_durable_prefix` | `file.metadata` | [654](../../src/endpoint_carrier.rs#L654) | receiver-type-required |
| `read_durable_prefix` | `file_meta.dev` | [655](../../src/endpoint_carrier.rs#L655) | receiver-type-required |
| `read_durable_prefix` | `file_meta.ino` | [655](../../src/endpoint_carrier.rs#L655) | receiver-type-required |
| `read_durable_prefix` | `Vec::new` | [656](../../src/endpoint_carrier.rs#L656) | external-constructor-callback-or-unresolved |
| `read_durable_prefix` | `file.take(cached_len).read_to_end` | [657](../../src/endpoint_carrier.rs#L657) | receiver-type-required |
| `read_durable_prefix` | `file.take` | [657](../../src/endpoint_carrier.rs#L657) | receiver-type-required |
| `read_durable_prefix` | `Err` | [661](../../src/endpoint_carrier.rs#L661) | external-constructor-callback-or-unresolved |
| `read_queue_projection` | `serde_json::from_slice(&fs::read(folder.join("session-queue.projection.json")).ok()?)             .ok` | [716](../../src/endpoint_carrier.rs#L716) | receiver-type-required |
| `read_queue_projection` | `serde_json::from_slice` | [716](../../src/endpoint_carrier.rs#L716) | external-constructor-callback-or-unresolved |
| `read_queue_projection` | `fs::read(folder.join("session-queue.projection.json")).ok` | [716](../../src/endpoint_carrier.rs#L716) | receiver-type-required |
| `read_queue_projection` | `fs::read` | [716](../../src/endpoint_carrier.rs#L716) | external-constructor-callback-or-unresolved |
| `read_queue_projection` | `folder.join` | [716](../../src/endpoint_carrier.rs#L716) | receiver-type-required |
| `read_queue_projection` | `(saved.format == 1).then_some` | [718](../../src/endpoint_carrier.rs#L718) | receiver-type-required |
| `public_queue_items` | `projection         .lifecycle         .live_inputs         .iter()         .copied()         .collect::<BTreeSet<_>>` | [732](../../src/endpoint_carrier.rs#L732) | receiver-type-required |
| `public_queue_items` | `projection         .lifecycle         .live_inputs         .iter()         .copied` | [732](../../src/endpoint_carrier.rs#L732) | receiver-type-required |
| `public_queue_items` | `projection         .lifecycle         .live_inputs         .iter` | [732](../../src/endpoint_carrier.rs#L732) | receiver-type-required |
| `public_queue_items` | `Vec::with_capacity` | [738](../../src/endpoint_carrier.rs#L738) | external-constructor-callback-or-unresolved |
| `public_queue_items` | `live.len` | [738](../../src/endpoint_carrier.rs#L738) | receiver-type-required |
| `public_queue_items` | `projection         .events         .iter()         .filter` | [739](../../src/endpoint_carrier.rs#L739) | receiver-type-required |
| `public_queue_items` | `projection         .events         .iter` | [739](../../src/endpoint_carrier.rs#L739) | receiver-type-required |
| `public_queue_items` | `event.kind` | [742](../../src/endpoint_carrier.rs#L742) | receiver-type-required |
| `public_queue_items` | `live.contains` | [742](../../src/endpoint_carrier.rs#L742) | receiver-type-required |
| `public_queue_items` | `event.seq` | [742](../../src/endpoint_carrier.rs#L742), [745](../../src/endpoint_carrier.rs#L745) | receiver-type-required |
| `public_queue_items` | `serde_json::from_slice` | [744](../../src/endpoint_carrier.rs#L744) | external-constructor-callback-or-unresolved |
| `public_queue_items` | `event.raw().canonical_bytes` | [744](../../src/endpoint_carrier.rs#L744) | receiver-type-required |
| `public_queue_items` | `event.raw` | [744](../../src/endpoint_carrier.rs#L744) | receiver-type-required |
| `public_queue_items` | `value.get` | [754](../../src/endpoint_carrier.rs#L754) | receiver-type-required |
| `public_queue_items` | `rpc_id.clone` | [755](../../src/endpoint_carrier.rs#L755) | receiver-type-required |
| `public_queue_items` | `items.push` | [766](../../src/endpoint_carrier.rs#L766) | receiver-type-required |
| `public_queue_items` | `IJsonValue::parse` | [766](../../src/endpoint_carrier.rs#L766) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `public_queue_items` | `serde_json::to_vec` | [766](../../src/endpoint_carrier.rs#L766) | external-constructor-callback-or-unresolved |
| `public_queue_items` | `Ok` | [768](../../src/endpoint_carrier.rs#L768) | external-constructor-callback-or-unresolved |
| `projection` | `schema::Event::decode(             br#"{"v":1,"seq":2,"kind":"input","ts":"2026-10-26T00:00:00.000Z","content":[{"type":"text","text":"queued"}],"source":"cross_thread","origin_key":"rpc-2","submission":{"provider":"fixture","model":"test"},"origin_tuple":{"principal":"p","client":"c","target":"session","op":"submit","key":"rpc-2"}}"#,         )         .expect` | [776](../../src/endpoint_carrier.rs#L776) | receiver-type-required |
| `projection` | `schema::Event::decode` | [776](../../src/endpoint_carrier.rs#L776) | [schema::event::Event::decode](../../../schema/src/event.rs#L166) |
| `projection` | `BTreeMap::new` | [787](../../src/endpoint_carrier.rs#L787), [788](../../src/endpoint_carrier.rs#L788) | external-constructor-callback-or-unresolved |
| `projection` | `live_inputs.clone` | [796](../../src/endpoint_carrier.rs#L796) | receiver-type-required |
| `projection` | `Vec::new` | [797](../../src/endpoint_carrier.rs#L797), [806](../../src/endpoint_carrier.rs#L806) | external-constructor-callback-or-unresolved |
| `ledger_recovery_starts_a_new_queue_generation` | `Vec::new` | [816](../../src/endpoint_carrier.rs#L816) | external-constructor-callback-or-unresolved |
| `queue_snapshot_uses_only_live_inputs_and_preserves_public_message_source` | `public_queue_items(&projection(vec![2])).expect` | [825](../../src/endpoint_carrier.rs#L825) | receiver-type-required |
| `queue_snapshot_uses_only_live_inputs_and_preserves_public_message_source` | `public_queue_items` | [825](../../src/endpoint_carrier.rs#L825) | external-constructor-callback-or-unresolved |
| `queue_snapshot_uses_only_live_inputs_and_preserves_public_message_source` | `projection` | [825](../../src/endpoint_carrier.rs#L825) | [tekes-supervisor::endpoint_carrier::public_queue_projection_tests::projection](../../src/endpoint_carrier.rs#L775) |
| `queue_snapshot_uses_only_live_inputs_and_preserves_public_message_source` | `serde_json::from_slice(&items[0].canonical_bytes().unwrap()).unwrap` | [826](../../src/endpoint_carrier.rs#L826) | receiver-type-required |
| `queue_snapshot_uses_only_live_inputs_and_preserves_public_message_source` | `serde_json::from_slice` | [826](../../src/endpoint_carrier.rs#L826) | external-constructor-callback-or-unresolved |
| `queue_snapshot_uses_only_live_inputs_and_preserves_public_message_source` | `items[0].canonical_bytes().unwrap` | [826](../../src/endpoint_carrier.rs#L826) | receiver-type-required |
| `queue_snapshot_uses_only_live_inputs_and_preserves_public_message_source` | `items[0].canonical_bytes` | [826](../../src/endpoint_carrier.rs#L826) | receiver-type-required |
| `queue_snapshot_uses_only_live_inputs_and_preserves_public_message_source` | `items             .iter()             .map(&#124;item&#124; serde_json::from_slice::<Value>(&item.canonical_bytes().unwrap()).unwrap())             .collect::<Vec<_>>` | [833](../../src/endpoint_carrier.rs#L833) | receiver-type-required |
| `queue_snapshot_uses_only_live_inputs_and_preserves_public_message_source` | `items             .iter()             .map` | [833](../../src/endpoint_carrier.rs#L833) | receiver-type-required |
| `queue_snapshot_uses_only_live_inputs_and_preserves_public_message_source` | `items             .iter` | [833](../../src/endpoint_carrier.rs#L833) | receiver-type-required |
| `queue_snapshot_uses_only_live_inputs_and_preserves_public_message_source` | `serde_json::from_slice::<Value>(&item.canonical_bytes().unwrap()).unwrap` | [835](../../src/endpoint_carrier.rs#L835) | receiver-type-required |
| `queue_snapshot_uses_only_live_inputs_and_preserves_public_message_source` | `serde_json::from_slice::<Value>` | [835](../../src/endpoint_carrier.rs#L835) | external-constructor-callback-or-unresolved |
| `queue_snapshot_uses_only_live_inputs_and_preserves_public_message_source` | `item.canonical_bytes().unwrap` | [835](../../src/endpoint_carrier.rs#L835) | receiver-type-required |
| `queue_snapshot_uses_only_live_inputs_and_preserves_public_message_source` | `item.canonical_bytes` | [835](../../src/endpoint_carrier.rs#L835) | receiver-type-required |
| `drop` | `self             .streams             .inner             .attachments             .lock()             .unwrap_or_else` | [866](../../src/endpoint_carrier.rs#L866) | receiver-type-required |
| `drop` | `self             .streams             .inner             .attachments             .lock` | [866](../../src/endpoint_carrier.rs#L866) | receiver-type-required |
| `drop` | `attachments.journal_leases.get_mut` | [872](../../src/endpoint_carrier.rs#L872) | receiver-type-required |
| `drop` | `count.saturating_sub` | [873](../../src/endpoint_carrier.rs#L873) | receiver-type-required |
| `drop` | `attachments.journal_leases.remove` | [875](../../src/endpoint_carrier.rs#L875) | receiver-type-required |
| `drop` | `self.streams                     .inner                     .legacy_histories                     .lock()                     .unwrap_or_else(std::sync::PoisonError::into_inner)                     .remove` | [876](../../src/endpoint_carrier.rs#L876) | receiver-type-required |
| `drop` | `self.streams                     .inner                     .legacy_histories                     .lock()                     .unwrap_or_else` | [876](../../src/endpoint_carrier.rs#L876) | receiver-type-required |
| `drop` | `self.streams                     .inner                     .legacy_histories                     .lock` | [876](../../src/endpoint_carrier.rs#L876) | receiver-type-required |
| `recover_actionables` | `self.inner.root.join("threads").join` | [917](../../src/endpoint_carrier.rs#L917) | receiver-type-required |
| `recover_actionables` | `self.inner.root.join` | [917](../../src/endpoint_carrier.rs#L917) | receiver-type-required |
| `recover_actionables` | `HashSet::new` | [919](../../src/endpoint_carrier.rs#L919) | external-constructor-callback-or-unresolved |
| `recover_actionables` | `pending.pop` | [920](../../src/endpoint_carrier.rs#L920) | receiver-type-required |
| `recover_actionables` | `visited.insert` | [921](../../src/endpoint_carrier.rs#L921) | receiver-type-required |
| `recover_actionables` | `line.clone` | [921](../../src/endpoint_carrier.rs#L921) | receiver-type-required |
| `recover_actionables` | `(line != "main.jsonl").then_some` | [924](../../src/endpoint_carrier.rs#L924) | receiver-type-required |
| `recover_actionables` | `line.as_str` | [924](../../src/endpoint_carrier.rs#L924) | receiver-type-required |
| `recover_actionables` | `actionable_projection_mode(&folder, session, source, true)                 .map_err` | [925](../../src/endpoint_carrier.rs#L925) | receiver-type-required |
| `recover_actionables` | `actionable_projection_mode` | [925](../../src/endpoint_carrier.rs#L925) | [tekes-supervisor::endpoint_carrier::actionable_projection_mode](../../src/endpoint_carrier.rs#L3615) |
| `recover_actionables` | `self.reconcile_actionables_from` | [927](../../src/endpoint_carrier.rs#L927) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::reconcile_actionables_from](../../src/endpoint_carrier.rs#L982) |
| `recover_actionables` | `projection                 .events                 .iter()                 .filter` | [928](../../src/endpoint_carrier.rs#L928) | receiver-type-required |
| `recover_actionables` | `projection                 .events                 .iter` | [928](../../src/endpoint_carrier.rs#L928) | receiver-type-required |
| `recover_actionables` | `e.kind` | [931](../../src/endpoint_carrier.rs#L931) | receiver-type-required |
| `recover_actionables` | `spawn                     .string_field("child")                     .ok_or_else` | [933](../../src/endpoint_carrier.rs#L933) | receiver-type-required |
| `recover_actionables` | `spawn                     .string_field` | [933](../../src/endpoint_carrier.rs#L933) | receiver-type-required |
| `recover_actionables` | `internal_carrier` | [935](../../src/endpoint_carrier.rs#L935), [940](../../src/endpoint_carrier.rs#L940) | [tekes-supervisor::endpoint_carrier::internal_carrier](../../src/endpoint_carrier.rs#L3804) |
| `recover_actionables` | `child                     .strip_suffix(".jsonl")                     .ok_or_else` | [938](../../src/endpoint_carrier.rs#L938) | receiver-type-required |
| `recover_actionables` | `child                     .strip_suffix` | [938](../../src/endpoint_carrier.rs#L938) | receiver-type-required |
| `recover_actionables` | `endpoint::validate_session_id(id).map_err` | [941](../../src/endpoint_carrier.rs#L941) | receiver-type-required |
| `recover_actionables` | `endpoint::validate_session_id` | [941](../../src/endpoint_carrier.rs#L941) | [endpoint::types::validate_session_id](../../../endpoint/src/types.rs#L130) |
| `recover_actionables` | `folder.join(child).exists` | [942](../../src/endpoint_carrier.rs#L942) | receiver-type-required |
| `recover_actionables` | `folder.join` | [942](../../src/endpoint_carrier.rs#L942) | receiver-type-required |
| `recover_actionables` | `pending.push` | [943](../../src/endpoint_carrier.rs#L943) | receiver-type-required |
| `recover_actionables` | `child.to_owned` | [943](../../src/endpoint_carrier.rs#L943) | receiver-type-required |
| `recover_actionables` | `Ok` | [947](../../src/endpoint_carrier.rs#L947) | external-constructor-callback-or-unresolved |
| `reconcile_actionables` | `self.inner.root.join("threads").join` | [958](../../src/endpoint_carrier.rs#L958) | receiver-type-required |
| `reconcile_actionables` | `self.inner.root.join` | [958](../../src/endpoint_carrier.rs#L958) | receiver-type-required |
| `reconcile_actionables` | `actionable_projection(&folder, session_id, source_line).map_err` | [960](../../src/endpoint_carrier.rs#L960) | receiver-type-required |
| `reconcile_actionables` | `actionable_projection` | [960](../../src/endpoint_carrier.rs#L960) | [tekes-supervisor::endpoint_carrier::actionable_projection](../../src/endpoint_carrier.rs#L3607) |
| `reconcile_actionables` | `self.reconcile_actionables_from` | [961](../../src/endpoint_carrier.rs#L961) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::reconcile_actionables_from](../../src/endpoint_carrier.rs#L982) |
| `reconcile_actionables_main` | `projection             .events             .first()             .ok_or_else` | [972](../../src/endpoint_carrier.rs#L972) | receiver-type-required |
| `reconcile_actionables_main` | `projection             .events             .first` | [972](../../src/endpoint_carrier.rs#L972) | receiver-type-required |
| `reconcile_actionables_main` | `internal_carrier` | [975](../../src/endpoint_carrier.rs#L975), [977](../../src/endpoint_carrier.rs#L977) | [tekes-supervisor::endpoint_carrier::internal_carrier](../../src/endpoint_carrier.rs#L3804) |
| `reconcile_actionables_main` | `genesis.string_field` | [976](../../src/endpoint_carrier.rs#L976) | receiver-type-required |
| `reconcile_actionables_main` | `Some` | [976](../../src/endpoint_carrier.rs#L976) | external-constructor-callback-or-unresolved |
| `reconcile_actionables_main` | `Err` | [977](../../src/endpoint_carrier.rs#L977) | external-constructor-callback-or-unresolved |
| `reconcile_actionables_main` | `self.reconcile_actionables_from` | [979](../../src/endpoint_carrier.rs#L979) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::reconcile_actionables_from](../../src/endpoint_carrier.rs#L982) |
| `reconcile_actionables_from` | `line_requests(session_id, source_line, projection).map_err` | [989](../../src/endpoint_carrier.rs#L989) | receiver-type-required |
| `reconcile_actionables_from` | `line_requests` | [989](../../src/endpoint_carrier.rs#L989) | [tekes-supervisor::endpoint_carrier::line_requests](../../src/endpoint_carrier.rs#L3449) |
| `reconcile_actionables_from` | `self.inner.requests.insert` | [991](../../src/endpoint_carrier.rs#L991) | receiver-type-required |
| `reconcile_actionables_from` | `requests             .iter()             .filter(&#124;(state, _)&#124; state.resolution.is_none())             .map(&#124;(state, _)&#124; state.request.rpc_id.clone())             .collect::<BTreeSet<_>>` | [999](../../src/endpoint_carrier.rs#L999) | receiver-type-required |
| `reconcile_actionables_from` | `requests             .iter()             .filter(&#124;(state, _)&#124; state.resolution.is_none())             .map` | [999](../../src/endpoint_carrier.rs#L999) | receiver-type-required |
| `reconcile_actionables_from` | `requests             .iter()             .filter` | [999](../../src/endpoint_carrier.rs#L999) | receiver-type-required |
| `reconcile_actionables_from` | `requests             .iter` | [999](../../src/endpoint_carrier.rs#L999) | receiver-type-required |
| `reconcile_actionables_from` | `state.resolution.is_none` | [1001](../../src/endpoint_carrier.rs#L1001) | receiver-type-required |
| `reconcile_actionables_from` | `state.request.rpc_id.clone` | [1002](../../src/endpoint_carrier.rs#L1002) | receiver-type-required |
| `reconcile_actionables_from` | `session_id.to_owned` | [1004](../../src/endpoint_carrier.rs#L1004) | receiver-type-required |
| `reconcile_actionables_from` | `source_line.map` | [1004](../../src/endpoint_carrier.rs#L1004) | receiver-type-required |
| `reconcile_actionables_from` | `self             .inner             .published_actionables             .lock()             .unwrap_or_else` | [1005](../../src/endpoint_carrier.rs#L1005) | receiver-type-required |
| `reconcile_actionables_from` | `self             .inner             .published_actionables             .lock` | [1005](../../src/endpoint_carrier.rs#L1005) | receiver-type-required |
| `reconcile_actionables_from` | `published.get(&key).cloned().unwrap_or_default` | [1010](../../src/endpoint_carrier.rs#L1010) | receiver-type-required |
| `reconcile_actionables_from` | `published.get(&key).cloned` | [1010](../../src/endpoint_carrier.rs#L1010) | receiver-type-required |
| `reconcile_actionables_from` | `published.get` | [1010](../../src/endpoint_carrier.rs#L1010), [1046](../../src/endpoint_carrier.rs#L1046) | receiver-type-required |
| `reconcile_actionables_from` | `Ok` | [1014](../../src/endpoint_carrier.rs#L1014), [1055](../../src/endpoint_carrier.rs#L1055) | external-constructor-callback-or-unresolved |
| `reconcile_actionables_from` | `self.note_pending_line` | [1019](../../src/endpoint_carrier.rs#L1019) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::note_pending_line](../../src/endpoint_carrier.rs#L1058) |
| `reconcile_actionables_from` | `pending.is_empty` | [1019](../../src/endpoint_carrier.rs#L1019) | receiver-type-required |
| `reconcile_actionables_from` | `requests                 .into_iter()                 .filter(&#124;(state, _)&#124; {                     let id = &state.request.rpc_id;                     pending.contains(id) != previous.contains(id)                 })                 .map(&#124;(_, frame)&#124; frame)                 .collect::<Vec<_>>` | [1020](../../src/endpoint_carrier.rs#L1020) | receiver-type-required |
| `reconcile_actionables_from` | `requests                 .into_iter()                 .filter(&#124;(state, _)&#124; {                     let id = &state.request.rpc_id;                     pending.contains(id) != previous.contains(id)                 })                 .map` | [1020](../../src/endpoint_carrier.rs#L1020) | receiver-type-required |
| `reconcile_actionables_from` | `requests                 .into_iter()                 .filter` | [1020](../../src/endpoint_carrier.rs#L1020) | receiver-type-required |
| `reconcile_actionables_from` | `requests                 .into_iter` | [1020](../../src/endpoint_carrier.rs#L1020) | receiver-type-required |
| `reconcile_actionables_from` | `pending.contains` | [1024](../../src/endpoint_carrier.rs#L1024) | receiver-type-required |
| `reconcile_actionables_from` | `previous.contains` | [1024](../../src/endpoint_carrier.rs#L1024) | receiver-type-required |
| `reconcile_actionables_from` | `published.insert` | [1029](../../src/endpoint_carrier.rs#L1029), [1047](../../src/endpoint_carrier.rs#L1047), [1053](../../src/endpoint_carrier.rs#L1053) | receiver-type-required |
| `reconcile_actionables_from` | `key.clone` | [1029](../../src/endpoint_carrier.rs#L1029) | receiver-type-required |
| `reconcile_actionables_from` | `recorded.clone` | [1029](../../src/endpoint_carrier.rs#L1029) | receiver-type-required |
| `reconcile_actionables_from` | `drop` | [1035](../../src/endpoint_carrier.rs#L1035) | external-constructor-callback-or-unresolved |
| `reconcile_actionables_from` | `self.publish_session_frame` | [1037](../../src/endpoint_carrier.rs#L1037) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_session_frame](../../src/endpoint_carrier.rs#L1532) |
| `reconcile_actionables_from` | `self                         .inner                         .published_actionables                         .lock()                         .unwrap_or_else` | [1041](../../src/endpoint_carrier.rs#L1041) | receiver-type-required |
| `reconcile_actionables_from` | `self                         .inner                         .published_actionables                         .lock` | [1041](../../src/endpoint_carrier.rs#L1041) | receiver-type-required |
| `reconcile_actionables_from` | `Some` | [1046](../../src/endpoint_carrier.rs#L1046) | external-constructor-callback-or-unresolved |
| `reconcile_actionables_from` | `Err` | [1049](../../src/endpoint_carrier.rs#L1049) | external-constructor-callback-or-unresolved |
| `note_pending_line` | `self             .inner             .attachments             .lock()             .unwrap_or_else` | [1059](../../src/endpoint_carrier.rs#L1059) | receiver-type-required |
| `note_pending_line` | `self             .inner             .attachments             .lock` | [1059](../../src/endpoint_carrier.rs#L1059) | receiver-type-required |
| `note_pending_line` | `attachments.pending_lines.insert` | [1065](../../src/endpoint_carrier.rs#L1065) | receiver-type-required |
| `note_pending_line` | `key.clone` | [1065](../../src/endpoint_carrier.rs#L1065) | receiver-type-required |
| `note_pending_line` | `attachments.pending_lines.remove` | [1067](../../src/endpoint_carrier.rs#L1067) | receiver-type-required |
| `forget_session` | `self.inner             .attachments             .lock()             .unwrap_or_else(std::sync::PoisonError::into_inner)             .pending_lines             .retain` | [1076](../../src/endpoint_carrier.rs#L1076) | receiver-type-required |
| `forget_session` | `self.inner             .attachments             .lock()             .unwrap_or_else` | [1076](../../src/endpoint_carrier.rs#L1076) | receiver-type-required |
| `forget_session` | `self.inner             .attachments             .lock` | [1076](../../src/endpoint_carrier.rs#L1076) | receiver-type-required |
| `forget_session` | `self.inner             .published_actionables             .lock()             .unwrap_or_else(std::sync::PoisonError::into_inner)             .retain` | [1082](../../src/endpoint_carrier.rs#L1082) | receiver-type-required |
| `forget_session` | `self.inner             .published_actionables             .lock()             .unwrap_or_else` | [1082](../../src/endpoint_carrier.rs#L1082) | receiver-type-required |
| `forget_session` | `self.inner             .published_actionables             .lock` | [1082](../../src/endpoint_carrier.rs#L1082) | receiver-type-required |
| `forget_session` | `self.inner.requests.forget_session` | [1087](../../src/endpoint_carrier.rs#L1087) | receiver-type-required |
| `actionable_ids_for_test` | `self.actionables_baseline` | [1094](../../src/endpoint_carrier.rs#L1094) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::actionables_baseline](../../src/endpoint_carrier.rs#L2131) |
| `actionable_ids_for_test` | `items.into_iter().map(&#124;item&#124; item.id).collect` | [1096](../../src/endpoint_carrier.rs#L1096) | receiver-type-required |
| `actionable_ids_for_test` | `items.into_iter().map` | [1096](../../src/endpoint_carrier.rs#L1096) | receiver-type-required |
| `actionable_ids_for_test` | `items.into_iter` | [1096](../../src/endpoint_carrier.rs#L1096) | receiver-type-required |
| `published_pending_for_test` | `self.inner             .published_actionables             .lock()             .unwrap_or_else(std::sync::PoisonError::into_inner)             .get(&(session_id.to_owned(), source_line.map(str::to_owned)))             .map(&#124;(_, pending)&#124; pending.clone())             .unwrap_or_default` | [1110](../../src/endpoint_carrier.rs#L1110) | receiver-type-required |
| `published_pending_for_test` | `self.inner             .published_actionables             .lock()             .unwrap_or_else(std::sync::PoisonError::into_inner)             .get(&(session_id.to_owned(), source_line.map(str::to_owned)))             .map` | [1110](../../src/endpoint_carrier.rs#L1110) | receiver-type-required |
| `published_pending_for_test` | `self.inner             .published_actionables             .lock()             .unwrap_or_else(std::sync::PoisonError::into_inner)             .get` | [1110](../../src/endpoint_carrier.rs#L1110) | receiver-type-required |
| `published_pending_for_test` | `self.inner             .published_actionables             .lock()             .unwrap_or_else` | [1110](../../src/endpoint_carrier.rs#L1110) | receiver-type-required |
| `published_pending_for_test` | `self.inner             .published_actionables             .lock` | [1110](../../src/endpoint_carrier.rs#L1110) | receiver-type-required |
| `published_pending_for_test` | `session_id.to_owned` | [1114](../../src/endpoint_carrier.rs#L1114) | receiver-type-required |
| `published_pending_for_test` | `source_line.map` | [1114](../../src/endpoint_carrier.rs#L1114) | receiver-type-required |
| `published_pending_for_test` | `pending.clone` | [1115](../../src/endpoint_carrier.rs#L1115) | receiver-type-required |
| `new` | `Self::with_description` | [1121](../../src/endpoint_carrier.rs#L1121) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::with_description](../../src/endpoint_carrier.rs#L1141) |
| `new` | `"TekesKernel".to_owned` | [1126](../../src/endpoint_carrier.rs#L1126) | receiver-type-required |
| `new` | `env!("CARGO_PKG_VERSION").to_owned` | [1127](../../src/endpoint_carrier.rs#L1127) | receiver-type-required |
| `new` | `endpoint::SessionEndpointCapability::required` | [1129](../../src/endpoint_carrier.rs#L1129) | [endpoint::mux::SessionEndpointCapability::required](../../../endpoint/src/mux.rs#L34) |
| `new` | `"/".to_owned` | [1130](../../src/endpoint_carrier.rs#L1130), [1134](../../src/endpoint_carrier.rs#L1134) | receiver-type-required |
| `with_description` | `Arc::new` | [1143](../../src/endpoint_carrier.rs#L1143) | external-constructor-callback-or-unresolved |
| `with_description` | `root.as_ref().to_path_buf` | [1144](../../src/endpoint_carrier.rs#L1144) | receiver-type-required |
| `with_description` | `root.as_ref` | [1144](../../src/endpoint_carrier.rs#L1144) | receiver-type-required |
| `with_description` | `EndpointSubscriptionHub::default` | [1146](../../src/endpoint_carrier.rs#L1146) | external-constructor-callback-or-unresolved |
| `with_description` | `Mutex::new` | [1147](../../src/endpoint_carrier.rs#L1147), [1148](../../src/endpoint_carrier.rs#L1148), [1149](../../src/endpoint_carrier.rs#L1149), [1150](../../src/endpoint_carrier.rs#L1150), [1151](../../src/endpoint_carrier.rs#L1151), [1152](../../src/endpoint_carrier.rs#L1152), [1153](../../src/endpoint_carrier.rs#L1153), [1154](../../src/endpoint_carrier.rs#L1154), [1156](../../src/endpoint_carrier.rs#L1156), [1158](../../src/endpoint_carrier.rs#L1158) | external-constructor-callback-or-unresolved |
| `with_description` | `StreamGenerations::default` | [1147](../../src/endpoint_carrier.rs#L1147) | external-constructor-callback-or-unresolved |
| `with_description` | `BTreeMap::new` | [1148](../../src/endpoint_carrier.rs#L1148) | external-constructor-callback-or-unresolved |
| `with_description` | `HashMap::new` | [1149](../../src/endpoint_carrier.rs#L1149), [1156](../../src/endpoint_carrier.rs#L1156) | external-constructor-callback-or-unresolved |
| `with_description` | `LedgerSyncGate::system` | [1151](../../src/endpoint_carrier.rs#L1151) | [tekes-supervisor::endpoint_carrier::LedgerSyncGate::system](../../src/endpoint_carrier.rs#L558) |
| `with_description` | `AtomicU64::new` | [1155](../../src/endpoint_carrier.rs#L1155) | external-constructor-callback-or-unresolved |
| `with_description` | `RequestIndex::default` | [1157](../../src/endpoint_carrier.rs#L1157) | external-constructor-callback-or-unresolved |
| `with_description` | `Attachments::default` | [1158](../../src/endpoint_carrier.rs#L1158) | external-constructor-callback-or-unresolved |
| `attach_sync_gate` | `self             .inner             .sync_gate             .lock()             .unwrap_or_else` | [1164](../../src/endpoint_carrier.rs#L1164) | receiver-type-required |
| `attach_sync_gate` | `self             .inner             .sync_gate             .lock` | [1164](../../src/endpoint_carrier.rs#L1164) | receiver-type-required |
| `attach_user_agent_dir` | `self             .inner             .user_agent_dir             .lock()             .unwrap_or_else` | [1172](../../src/endpoint_carrier.rs#L1172) | receiver-type-required |
| `attach_user_agent_dir` | `self             .inner             .user_agent_dir             .lock` | [1172](../../src/endpoint_carrier.rs#L1172) | receiver-type-required |
| `attach_user_agent_dir` | `Some` | [1176](../../src/endpoint_carrier.rs#L1176) | external-constructor-callback-or-unresolved |
| `sync_gate` | `Arc::clone` | [1180](../../src/endpoint_carrier.rs#L1180) | external-constructor-callback-or-unresolved |
| `sync_gate` | `self                 .inner                 .sync_gate                 .lock()                 .unwrap_or_else` | [1181](../../src/endpoint_carrier.rs#L1181) | receiver-type-required |
| `sync_gate` | `self                 .inner                 .sync_gate                 .lock` | [1181](../../src/endpoint_carrier.rs#L1181) | receiver-type-required |
| `attach_session_authority` | `self             .inner             .session_authority             .lock()             .unwrap_or_else` | [1192](../../src/endpoint_carrier.rs#L1192) | receiver-type-required |
| `attach_session_authority` | `self             .inner             .session_authority             .lock` | [1192](../../src/endpoint_carrier.rs#L1192) | receiver-type-required |
| `attach_session_authority` | `Some` | [1196](../../src/endpoint_carrier.rs#L1196) | external-constructor-callback-or-unresolved |
| `attach_session_admission` | `self             .inner             .session_admission             .lock()             .unwrap_or_else` | [1200](../../src/endpoint_carrier.rs#L1200) | receiver-type-required |
| `attach_session_admission` | `self             .inner             .session_admission             .lock` | [1200](../../src/endpoint_carrier.rs#L1200) | receiver-type-required |
| `attach_session_admission` | `Some` | [1204](../../src/endpoint_carrier.rs#L1204) | external-constructor-callback-or-unresolved |
| `archive_session` | `self             .inner             .session_admission             .lock()             .map_err(&#124;_&#124; poisoned())?             .as_ref()             .cloned()             .ok_or_else` | [1216](../../src/endpoint_carrier.rs#L1216) | receiver-type-required |
| `archive_session` | `self             .inner             .session_admission             .lock()             .map_err(&#124;_&#124; poisoned())?             .as_ref()             .cloned` | [1216](../../src/endpoint_carrier.rs#L1216) | receiver-type-required |
| `archive_session` | `self             .inner             .session_admission             .lock()             .map_err(&#124;_&#124; poisoned())?             .as_ref` | [1216](../../src/endpoint_carrier.rs#L1216) | receiver-type-required |
| `archive_session` | `self             .inner             .session_admission             .lock()             .map_err` | [1216](../../src/endpoint_carrier.rs#L1216) | receiver-type-required |
| `archive_session` | `self             .inner             .session_admission             .lock` | [1216](../../src/endpoint_carrier.rs#L1216) | receiver-type-required |
| `archive_session` | `poisoned` | [1220](../../src/endpoint_carrier.rs#L1220) | [tekes-supervisor::endpoint_carrier::poisoned](../../src/endpoint_carrier.rs#L3808) |
| `archive_session` | `ProductionCarrierError::Lifecycle` | [1224](../../src/endpoint_carrier.rs#L1224), [1231](../../src/endpoint_carrier.rs#L1231) | external-constructor-callback-or-unresolved |
| `archive_session` | `"session archive admission authority is not attached".to_owned` | [1225](../../src/endpoint_carrier.rs#L1225) | receiver-type-required |
| `archive_session` | `admission.with_session_gate` | [1228](../../src/endpoint_carrier.rs#L1228) | receiver-type-required |
| `archive_session` | `endpoint::SessionOperations::open_sessions(&self.inner.root)?                     .archive_session` | [1234](../../src/endpoint_carrier.rs#L1234) | receiver-type-required |
| `archive_session` | `endpoint::SessionOperations::open_sessions` | [1234](../../src/endpoint_carrier.rs#L1234) | [endpoint::session_operations::SessionOperations::open_sessions](../../../endpoint/src/session_operations.rs#L364) |
| `archive_session` | `self.detach_for_archive` | [1236](../../src/endpoint_carrier.rs#L1236) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::detach_for_archive](../../src/endpoint_carrier.rs#L1480) |
| `archive_session` | `Ok` | [1237](../../src/endpoint_carrier.rs#L1237) | external-constructor-callback-or-unresolved |
| `session_authority` | `self.inner             .session_authority             .lock()             .unwrap_or_else(std::sync::PoisonError::into_inner)             .as_ref()             .and_then` | [1243](../../src/endpoint_carrier.rs#L1243) | receiver-type-required |
| `session_authority` | `self.inner             .session_authority             .lock()             .unwrap_or_else(std::sync::PoisonError::into_inner)             .as_ref` | [1243](../../src/endpoint_carrier.rs#L1243) | receiver-type-required |
| `session_authority` | `self.inner             .session_authority             .lock()             .unwrap_or_else` | [1243](../../src/endpoint_carrier.rs#L1243) | receiver-type-required |
| `session_authority` | `self.inner             .session_authority             .lock` | [1243](../../src/endpoint_carrier.rs#L1243) | receiver-type-required |
| `live_sessions` | `self.session_authority()             .map(&#124;authority&#124; authority.live_sessions())             .unwrap_or_default` | [1252](../../src/endpoint_carrier.rs#L1252) | receiver-type-required |
| `live_sessions` | `self.session_authority()             .map` | [1252](../../src/endpoint_carrier.rs#L1252) | receiver-type-required |
| `live_sessions` | `self.session_authority` | [1252](../../src/endpoint_carrier.rs#L1252) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::session_authority](../../src/endpoint_carrier.rs#L1242) |
| `live_sessions` | `authority.live_sessions` | [1253](../../src/endpoint_carrier.rs#L1253) | receiver-type-required |
| `publish_session_status` | `self.publish_host_frame` | [1266](../../src/endpoint_carrier.rs#L1266) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_host_frame](../../src/endpoint_carrier.rs#L1503) |
| `publish_session_status` | `HostFrame::new` | [1266](../../src/endpoint_carrier.rs#L1266) | [endpoint::hub::HostFrame::new](../../../endpoint/src/hub.rs#L158) |
| `publish_session_status` | `IJsonValue::parse` | [1268](../../src/endpoint_carrier.rs#L1268) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `publish_session_status` | `serde_json::to_vec` | [1268](../../src/endpoint_carrier.rs#L1268) | external-constructor-callback-or-unresolved |
| `publish_workspace_changed` | `self.publish_host_frame` | [1280](../../src/endpoint_carrier.rs#L1280) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_host_frame](../../src/endpoint_carrier.rs#L1503) |
| `publish_workspace_changed` | `HostFrame::new` | [1280](../../src/endpoint_carrier.rs#L1280) | [endpoint::hub::HostFrame::new](../../../endpoint/src/hub.rs#L158) |
| `publish_workspace_changed` | `IJsonValue::parse` | [1282](../../src/endpoint_carrier.rs#L1282) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `publish_workspace_changed` | `serde_json::to_vec` | [1282](../../src/endpoint_carrier.rs#L1282) | external-constructor-callback-or-unresolved |
| `attach_session` | `self.attach_everywhere` | [1289](../../src/endpoint_carrier.rs#L1289) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::attach_everywhere](../../src/endpoint_carrier.rs#L1313) |
| `attach_session` | `semantic_line_projection_mode(             &self.inner.root.join("threads").join(session_id),             "main.jsonl",             true,         )         .map_err` | [1290](../../src/endpoint_carrier.rs#L1290) | receiver-type-required |
| `attach_session` | `semantic_line_projection_mode` | [1290](../../src/endpoint_carrier.rs#L1290) | [tekes-supervisor::endpoint_carrier::semantic_line_projection_mode](../../src/endpoint_carrier.rs#L3404) |
| `attach_session` | `self.inner.root.join("threads").join` | [1291](../../src/endpoint_carrier.rs#L1291) | receiver-type-required |
| `attach_session` | `self.inner.root.join` | [1291](../../src/endpoint_carrier.rs#L1291) | receiver-type-required |
| `attach_session` | `self.publish_host_frame` | [1296](../../src/endpoint_carrier.rs#L1296) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_host_frame](../../src/endpoint_carrier.rs#L1503) |
| `attach_session` | `HostFrame::new` | [1296](../../src/endpoint_carrier.rs#L1296) | [endpoint::hub::HostFrame::new](../../../endpoint/src/hub.rs#L158) |
| `attach_session` | `IJsonValue::parse` | [1298](../../src/endpoint_carrier.rs#L1298) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `attach_session` | `serde_json::to_vec` | [1298](../../src/endpoint_carrier.rs#L1298) | external-constructor-callback-or-unresolved |
| `attach_session` | `Ok` | [1304](../../src/endpoint_carrier.rs#L1304) | external-constructor-callback-or-unresolved |
| `attach_everywhere` | `self.attach_everywhere_with` | [1314](../../src/endpoint_carrier.rs#L1314) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::attach_everywhere_with](../../src/endpoint_carrier.rs#L1318) |
| `attach_everywhere_with` | `self.lacks_registration` | [1323](../../src/endpoint_carrier.rs#L1323) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::lacks_registration](../../src/endpoint_carrier.rs#L1414) |
| `attach_everywhere_with` | `self.touch` | [1324](../../src/endpoint_carrier.rs#L1324), [1349](../../src/endpoint_carrier.rs#L1349), [1408](../../src/endpoint_carrier.rs#L1408) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::touch](../../src/endpoint_carrier.rs#L1427) |
| `attach_everywhere_with` | `Ok` | [1325](../../src/endpoint_carrier.rs#L1325), [1350](../../src/endpoint_carrier.rs#L1350), [1409](../../src/endpoint_carrier.rs#L1409) | external-constructor-callback-or-unresolved |
| `attach_everywhere_with` | `load_mux_session` | [1330](../../src/endpoint_carrier.rs#L1330) | [tekes-supervisor::endpoint_carrier::load_mux_session](../../src/endpoint_carrier.rs#L3221) |
| `attach_everywhere_with` | `after_load` | [1332](../../src/endpoint_carrier.rs#L1332) | external-constructor-callback-or-unresolved |
| `attach_everywhere_with` | `self.inner.generations.lock().map_err` | [1336](../../src/endpoint_carrier.rs#L1336) | receiver-type-required |
| `attach_everywhere_with` | `self.inner.generations.lock` | [1336](../../src/endpoint_carrier.rs#L1336) | receiver-type-required |
| `attach_everywhere_with` | `poisoned` | [1336](../../src/endpoint_carrier.rs#L1336), [1374](../../src/endpoint_carrier.rs#L1374), [1394](../../src/endpoint_carrier.rs#L1394) | [tekes-supervisor::endpoint_carrier::poisoned](../../src/endpoint_carrier.rs#L3808) |
| `attach_everywhere_with` | `generations                 .mux                 .retain` | [1337](../../src/endpoint_carrier.rs#L1337) | receiver-type-required |
| `attach_everywhere_with` | `generation.lease.strong_count` | [1339](../../src/endpoint_carrier.rs#L1339) | receiver-type-required |
| `attach_everywhere_with` | `Vec::new` | [1340](../../src/endpoint_carrier.rs#L1340) | external-constructor-callback-or-unresolved |
| `attach_everywhere_with` | `generations.mux.iter().enumerate` | [1341](../../src/endpoint_carrier.rs#L1341) | receiver-type-required |
| `attach_everywhere_with` | `generations.mux.iter` | [1341](../../src/endpoint_carrier.rs#L1341) | receiver-type-required |
| `attach_everywhere_with` | `generation.handle.contains` | [1342](../../src/endpoint_carrier.rs#L1342) | receiver-type-required |
| `attach_everywhere_with` | `missing.push` | [1343](../../src/endpoint_carrier.rs#L1343) | receiver-type-required |
| `attach_everywhere_with` | `missing.is_empty` | [1346](../../src/endpoint_carrier.rs#L1346) | receiver-type-required |
| `attach_everywhere_with` | `drop` | [1348](../../src/endpoint_carrier.rs#L1348), [1361](../../src/endpoint_carrier.rs#L1361), [1407](../../src/endpoint_carrier.rs#L1407) | external-constructor-callback-or-unresolved |
| `attach_everywhere_with` | `BTreeSet::new` | [1352](../../src/endpoint_carrier.rs#L1352) | external-constructor-callback-or-unresolved |
| `attach_everywhere_with` | `generation.handle.baselines` | [1354](../../src/endpoint_carrier.rs#L1354) | receiver-type-required |
| `attach_everywhere_with` | `attached.insert` | [1355](../../src/endpoint_carrier.rs#L1355) | receiver-type-required |
| `attach_everywhere_with` | `attached.contains` | [1358](../../src/endpoint_carrier.rs#L1358) | receiver-type-required |
| `attach_everywhere_with` | `attached.len` | [1358](../../src/endpoint_carrier.rs#L1358) | receiver-type-required |
| `attach_everywhere_with` | `pinned.as_ref` | [1359](../../src/endpoint_carrier.rs#L1359) | receiver-type-required |
| `attach_everywhere_with` | `Some` | [1362](../../src/endpoint_carrier.rs#L1362) | external-constructor-callback-or-unresolved |
| `attach_everywhere_with` | `self.pinned_sessions` | [1362](../../src/endpoint_carrier.rs#L1362) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::pinned_sessions](../../src/endpoint_carrier.rs#L1440) |
| `attach_everywhere_with` | `pinned_now.contains` | [1366](../../src/endpoint_carrier.rs#L1366), [1377](../../src/endpoint_carrier.rs#L1377) | receiver-type-required |
| `attach_everywhere_with` | `pinned_now.len` | [1367](../../src/endpoint_carrier.rs#L1367) | receiver-type-required |
| `attach_everywhere_with` | `Err` | [1369](../../src/endpoint_carrier.rs#L1369), [1384](../../src/endpoint_carrier.rs#L1384) | external-constructor-callback-or-unresolved |
| `attach_everywhere_with` | `ProductionCarrierError::ActiveSessionLimit` | [1369](../../src/endpoint_carrier.rs#L1369), [1384](../../src/endpoint_carrier.rs#L1384) | external-constructor-callback-or-unresolved |
| `attach_everywhere_with` | `self.inner.attachments.lock().map_err` | [1374](../../src/endpoint_carrier.rs#L1374) | receiver-type-required |
| `attach_everywhere_with` | `self.inner.attachments.lock` | [1374](../../src/endpoint_carrier.rs#L1374) | receiver-type-required |
| `attach_everywhere_with` | `attached                         .iter()                         .filter(&#124;candidate&#124; !pinned_now.contains(*candidate))                         .min_by_key(&#124;candidate&#124; {                             attachments.touched.get(*candidate).copied().unwrap_or(0)                         })                         .cloned` | [1375](../../src/endpoint_carrier.rs#L1375) | receiver-type-required |
| `attach_everywhere_with` | `attached                         .iter()                         .filter(&#124;candidate&#124; !pinned_now.contains(*candidate))                         .min_by_key` | [1375](../../src/endpoint_carrier.rs#L1375) | receiver-type-required |
| `attach_everywhere_with` | `attached                         .iter()                         .filter` | [1375](../../src/endpoint_carrier.rs#L1375) | receiver-type-required |
| `attach_everywhere_with` | `attached                         .iter` | [1375](../../src/endpoint_carrier.rs#L1375) | receiver-type-required |
| `attach_everywhere_with` | `attachments.touched.get(*candidate).copied().unwrap_or` | [1379](../../src/endpoint_carrier.rs#L1379) | receiver-type-required |
| `attach_everywhere_with` | `attachments.touched.get(*candidate).copied` | [1379](../../src/endpoint_carrier.rs#L1379) | receiver-type-required |
| `attach_everywhere_with` | `attachments.touched.get` | [1379](../../src/endpoint_carrier.rs#L1379) | receiver-type-required |
| `attach_everywhere_with` | `generation.handle.detach_for_archive` | [1389](../../src/endpoint_carrier.rs#L1389) | receiver-type-required |
| `attach_everywhere_with` | `self.inner                     .attachments                     .lock()                     .map_err(&#124;_&#124; poisoned())?                     .touched                     .remove` | [1391](../../src/endpoint_carrier.rs#L1391) | receiver-type-required |
| `attach_everywhere_with` | `self.inner                     .attachments                     .lock()                     .map_err` | [1391](../../src/endpoint_carrier.rs#L1391) | receiver-type-required |
| `attach_everywhere_with` | `self.inner                     .attachments                     .lock` | [1391](../../src/endpoint_carrier.rs#L1391) | receiver-type-required |
| `attach_everywhere_with` | `generations.mux[index].handle.attach_with_replay` | [1399](../../src/endpoint_carrier.rs#L1399) | receiver-type-required |
| `attach_everywhere_with` | `self.next_rpc_id` | [1403](../../src/endpoint_carrier.rs#L1403) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::next_rpc_id](../../src/endpoint_carrier.rs#L1781) |
| `lacks_registration` | `self.inner.generations.lock().map_err` | [1415](../../src/endpoint_carrier.rs#L1415) | receiver-type-required |
| `lacks_registration` | `self.inner.generations.lock` | [1415](../../src/endpoint_carrier.rs#L1415) | receiver-type-required |
| `lacks_registration` | `poisoned` | [1415](../../src/endpoint_carrier.rs#L1415) | [tekes-supervisor::endpoint_carrier::poisoned](../../src/endpoint_carrier.rs#L3808) |
| `lacks_registration` | `generations             .mux             .retain` | [1416](../../src/endpoint_carrier.rs#L1416) | receiver-type-required |
| `lacks_registration` | `generation.lease.strong_count` | [1418](../../src/endpoint_carrier.rs#L1418) | receiver-type-required |
| `lacks_registration` | `generation.handle.contains` | [1420](../../src/endpoint_carrier.rs#L1420) | receiver-type-required |
| `lacks_registration` | `Ok` | [1421](../../src/endpoint_carrier.rs#L1421), [1424](../../src/endpoint_carrier.rs#L1424) | external-constructor-callback-or-unresolved |
| `touch` | `self             .inner             .attachments             .lock()             .unwrap_or_else` | [1428](../../src/endpoint_carrier.rs#L1428) | receiver-type-required |
| `touch` | `self             .inner             .attachments             .lock` | [1428](../../src/endpoint_carrier.rs#L1428) | receiver-type-required |
| `touch` | `attachments.touched.insert` | [1435](../../src/endpoint_carrier.rs#L1435) | receiver-type-required |
| `touch` | `session_id.to_owned` | [1435](../../src/endpoint_carrier.rs#L1435) | receiver-type-required |
| `pinned_sessions` | `self.live_sessions` | [1441](../../src/endpoint_carrier.rs#L1441) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::live_sessions](../../src/endpoint_carrier.rs#L1251) |
| `pinned_sessions` | `self             .inner             .attachments             .lock()             .unwrap_or_else` | [1442](../../src/endpoint_carrier.rs#L1442) | receiver-type-required |
| `pinned_sessions` | `self             .inner             .attachments             .lock` | [1442](../../src/endpoint_carrier.rs#L1442) | receiver-type-required |
| `pinned_sessions` | `pinned.extend` | [1447](../../src/endpoint_carrier.rs#L1447), [1448](../../src/endpoint_carrier.rs#L1448) | receiver-type-required |
| `pinned_sessions` | `attachments.pending_lines.iter().map` | [1447](../../src/endpoint_carrier.rs#L1447) | receiver-type-required |
| `pinned_sessions` | `attachments.pending_lines.iter` | [1447](../../src/endpoint_carrier.rs#L1447) | receiver-type-required |
| `pinned_sessions` | `s.clone` | [1447](../../src/endpoint_carrier.rs#L1447) | receiver-type-required |
| `pinned_sessions` | `attachments                 .journal_leases                 .iter()                 .filter(&#124;(_, count)&#124; **count > 0)                 .map` | [1449](../../src/endpoint_carrier.rs#L1449) | receiver-type-required |
| `pinned_sessions` | `attachments                 .journal_leases                 .iter()                 .filter` | [1449](../../src/endpoint_carrier.rs#L1449) | receiver-type-required |
| `pinned_sessions` | `attachments                 .journal_leases                 .iter` | [1449](../../src/endpoint_carrier.rs#L1449) | receiver-type-required |
| `pinned_sessions` | `session.clone` | [1453](../../src/endpoint_carrier.rs#L1453) | receiver-type-required |
| `claim_journal` | `self.pinned_sessions` | [1460](../../src/endpoint_carrier.rs#L1460) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::pinned_sessions](../../src/endpoint_carrier.rs#L1440) |
| `claim_journal` | `pinned.contains` | [1461](../../src/endpoint_carrier.rs#L1461) | receiver-type-required |
| `claim_journal` | `pinned.len` | [1461](../../src/endpoint_carrier.rs#L1461) | receiver-type-required |
| `claim_journal` | `Err` | [1462](../../src/endpoint_carrier.rs#L1462) | external-constructor-callback-or-unresolved |
| `claim_journal` | `ProductionCarrierError::ActiveSessionLimit` | [1462](../../src/endpoint_carrier.rs#L1462) | external-constructor-callback-or-unresolved |
| `claim_journal` | `self             .inner             .attachments             .lock()             .map_err(&#124;_&#124; poisoned())?             .journal_leases             .entry(session_id.to_owned())             .or_default` | [1466](../../src/endpoint_carrier.rs#L1466) | receiver-type-required |
| `claim_journal` | `self             .inner             .attachments             .lock()             .map_err(&#124;_&#124; poisoned())?             .journal_leases             .entry` | [1466](../../src/endpoint_carrier.rs#L1466) | receiver-type-required |
| `claim_journal` | `self             .inner             .attachments             .lock()             .map_err` | [1466](../../src/endpoint_carrier.rs#L1466) | receiver-type-required |
| `claim_journal` | `self             .inner             .attachments             .lock` | [1466](../../src/endpoint_carrier.rs#L1466) | receiver-type-required |
| `claim_journal` | `poisoned` | [1470](../../src/endpoint_carrier.rs#L1470) | [tekes-supervisor::endpoint_carrier::poisoned](../../src/endpoint_carrier.rs#L3808) |
| `claim_journal` | `session_id.to_owned` | [1472](../../src/endpoint_carrier.rs#L1472), [1476](../../src/endpoint_carrier.rs#L1476) | receiver-type-required |
| `claim_journal` | `Ok` | [1474](../../src/endpoint_carrier.rs#L1474) | external-constructor-callback-or-unresolved |
| `claim_journal` | `self.clone` | [1475](../../src/endpoint_carrier.rs#L1475) | receiver-type-required |
| `detach_for_archive` | `self.inner.generations.lock().map_err` | [1481](../../src/endpoint_carrier.rs#L1481) | receiver-type-required |
| `detach_for_archive` | `self.inner.generations.lock` | [1481](../../src/endpoint_carrier.rs#L1481) | receiver-type-required |
| `detach_for_archive` | `poisoned` | [1481](../../src/endpoint_carrier.rs#L1481) | [tekes-supervisor::endpoint_carrier::poisoned](../../src/endpoint_carrier.rs#L3808) |
| `detach_for_archive` | `generations             .mux             .retain` | [1482](../../src/endpoint_carrier.rs#L1482) | receiver-type-required |
| `detach_for_archive` | `generation.lease.strong_count` | [1484](../../src/endpoint_carrier.rs#L1484) | receiver-type-required |
| `detach_for_archive` | `generation.handle.detach_for_archive` | [1486](../../src/endpoint_carrier.rs#L1486) | receiver-type-required |
| `detach_for_archive` | `drop` | [1488](../../src/endpoint_carrier.rs#L1488) | external-constructor-callback-or-unresolved |
| `detach_for_archive` | `self.publish_host_frame` | [1489](../../src/endpoint_carrier.rs#L1489), [1496](../../src/endpoint_carrier.rs#L1496) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_host_frame](../../src/endpoint_carrier.rs#L1503) |
| `detach_for_archive` | `HostFrame::new` | [1489](../../src/endpoint_carrier.rs#L1489), [1496](../../src/endpoint_carrier.rs#L1496) | [endpoint::hub::HostFrame::new](../../../endpoint/src/hub.rs#L158) |
| `detach_for_archive` | `IJsonValue::parse` | [1491](../../src/endpoint_carrier.rs#L1491) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `detach_for_archive` | `serde_json::to_vec` | [1491](../../src/endpoint_carrier.rs#L1491) | external-constructor-callback-or-unresolved |
| `detach_for_archive` | `IJsonValue::parse_str` | [1498](../../src/endpoint_carrier.rs#L1498) | [schema::ijson::IJsonValue::parse_str](../../../schema/src/ijson.rs#L23) |
| `detach_for_archive` | `Ok` | [1500](../../src/endpoint_carrier.rs#L1500) | external-constructor-callback-or-unresolved |
| `publish_host_frame` | `frame.into_envelope` | [1504](../../src/endpoint_carrier.rs#L1504) | receiver-type-required |
| `publish_host_frame` | `self.next_rpc_id` | [1504](../../src/endpoint_carrier.rs#L1504) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::next_rpc_id](../../src/endpoint_carrier.rs#L1781) |
| `publish_host_frame` | `self.inner.generations.lock().map_err` | [1505](../../src/endpoint_carrier.rs#L1505) | receiver-type-required |
| `publish_host_frame` | `self.inner.generations.lock` | [1505](../../src/endpoint_carrier.rs#L1505) | receiver-type-required |
| `publish_host_frame` | `poisoned` | [1505](../../src/endpoint_carrier.rs#L1505) | [tekes-supervisor::endpoint_carrier::poisoned](../../src/endpoint_carrier.rs#L3808) |
| `publish_host_frame` | `generations             .host             .retain` | [1506](../../src/endpoint_carrier.rs#L1506), [1511](../../src/endpoint_carrier.rs#L1511) | receiver-type-required |
| `publish_host_frame` | `generation.lease.strong_count` | [1508](../../src/endpoint_carrier.rs#L1508) | receiver-type-required |
| `publish_host_frame` | `generation.queue.push` | [1513](../../src/endpoint_carrier.rs#L1513) | receiver-type-required |
| `publish_host_frame` | `envelope.clone` | [1513](../../src/endpoint_carrier.rs#L1513) | receiver-type-required |
| `publish_host_frame` | `Some` | [1522](../../src/endpoint_carrier.rs#L1522) | external-constructor-callback-or-unresolved |
| `publish_host_frame` | `Err` | [1527](../../src/endpoint_carrier.rs#L1527) | external-constructor-callback-or-unresolved |
| `publish_host_frame` | `error.into` | [1527](../../src/endpoint_carrier.rs#L1527) | receiver-type-required |
| `publish_host_frame` | `Ok` | [1529](../../src/endpoint_carrier.rs#L1529) | external-constructor-callback-or-unresolved |
| `publish_session_frame` | `self.update_control_cache` | [1537](../../src/endpoint_carrier.rs#L1537) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::update_control_cache](../../src/endpoint_carrier.rs#L1650) |
| `publish_session_frame` | `self.attach_for_publish` | [1538](../../src/endpoint_carrier.rs#L1538) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::attach_for_publish](../../src/endpoint_carrier.rs#L1639) |
| `publish_session_frame` | `Ok` | [1539](../../src/endpoint_carrier.rs#L1539) | external-constructor-callback-or-unresolved |
| `publish_session_frame` | `self             .inner             .hub             .publish_frame` | [1539](../../src/endpoint_carrier.rs#L1539) | receiver-type-required |
| `publish_session_frame` | `self.next_rpc_id` | [1542](../../src/endpoint_carrier.rs#L1542) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::next_rpc_id](../../src/endpoint_carrier.rs#L1781) |
| `publish_queue_snapshot` | `self.inner.root.join("threads").join` | [1552](../../src/endpoint_carrier.rs#L1552) | receiver-type-required |
| `publish_queue_snapshot` | `self.inner.root.join` | [1552](../../src/endpoint_carrier.rs#L1552) | receiver-type-required |
| `publish_queue_snapshot` | `folder.join` | [1553](../../src/endpoint_carrier.rs#L1553) | receiver-type-required |
| `publish_queue_snapshot` | `fs::symlink_metadata(&ledger)?.file_type().is_file` | [1554](../../src/endpoint_carrier.rs#L1554) | receiver-type-required |
| `publish_queue_snapshot` | `fs::symlink_metadata(&ledger)?.file_type` | [1554](../../src/endpoint_carrier.rs#L1554) | receiver-type-required |
| `publish_queue_snapshot` | `fs::symlink_metadata` | [1554](../../src/endpoint_carrier.rs#L1554) | external-constructor-callback-or-unresolved |
| `publish_queue_snapshot` | `Err` | [1555](../../src/endpoint_carrier.rs#L1555) | external-constructor-callback-or-unresolved |
| `publish_queue_snapshot` | `ProductionCarrierError::Lifecycle` | [1555](../../src/endpoint_carrier.rs#L1555), [1565](../../src/endpoint_carrier.rs#L1565) | external-constructor-callback-or-unresolved |
| `publish_queue_snapshot` | `"queue ledger must be a regular file".to_owned` | [1556](../../src/endpoint_carrier.rs#L1556) | receiver-type-required |
| `publish_queue_snapshot` | `self.sync_gate().ensure_durable_bytes` | [1561](../../src/endpoint_carrier.rs#L1561) | receiver-type-required |
| `publish_queue_snapshot` | `self.sync_gate` | [1561](../../src/endpoint_carrier.rs#L1561) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::sync_gate](../../src/endpoint_carrier.rs#L1179) |
| `publish_queue_snapshot` | `scan_valid_prefix(&contents, schema::READER_VERSION)             .projection             .ok_or_else` | [1562](../../src/endpoint_carrier.rs#L1562) | receiver-type-required |
| `publish_queue_snapshot` | `scan_valid_prefix` | [1562](../../src/endpoint_carrier.rs#L1562) | [store::tail::scan_valid_prefix](../../../store/src/tail.rs#L37) |
| `publish_queue_snapshot` | `"queue ledger has no valid prefix".to_owned` | [1565](../../src/endpoint_carrier.rs#L1565) | receiver-type-required |
| `publish_queue_snapshot` | `self.publish_queue_projection_for_delivery` | [1567](../../src/endpoint_carrier.rs#L1567) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_queue_projection_for_delivery](../../src/endpoint_carrier.rs#L1575) |
| `publish_queue_snapshot` | `contents.len` | [1571](../../src/endpoint_carrier.rs#L1571) | receiver-type-required |
| `publish_queue_projection_for_delivery` | `NamedLock::exclusive` | [1582](../../src/endpoint_carrier.rs#L1582) | [store::platform::NamedLock::exclusive](../../../store/src/platform.rs#L103) |
| `publish_queue_projection_for_delivery` | `folder.join` | [1582](../../src/endpoint_carrier.rs#L1582), [1583](../../src/endpoint_carrier.rs#L1583), [1614](../../src/endpoint_carrier.rs#L1614), [1625](../../src/endpoint_carrier.rs#L1625) | receiver-type-required |
| `publish_queue_projection_for_delivery` | `fs::metadata(folder.join("main.jsonl"))?.len` | [1583](../../src/endpoint_carrier.rs#L1583) | receiver-type-required |
| `publish_queue_projection_for_delivery` | `fs::metadata` | [1583](../../src/endpoint_carrier.rs#L1583) | external-constructor-callback-or-unresolved |
| `publish_queue_projection_for_delivery` | `Err` | [1585](../../src/endpoint_carrier.rs#L1585), [1600](../../src/endpoint_carrier.rs#L1600) | external-constructor-callback-or-unresolved |
| `publish_queue_projection_for_delivery` | `ProductionCarrierError::Lifecycle` | [1585](../../src/endpoint_carrier.rs#L1585), [1600](../../src/endpoint_carrier.rs#L1600), [1615](../../src/endpoint_carrier.rs#L1615), [1626](../../src/endpoint_carrier.rs#L1626) | external-constructor-callback-or-unresolved |
| `publish_queue_projection_for_delivery` | `"queue ledger changed during snapshot projection".to_owned` | [1586](../../src/endpoint_carrier.rs#L1586) | receiver-type-required |
| `publish_queue_projection_for_delivery` | `public_queue_items` | [1589](../../src/endpoint_carrier.rs#L1589) | [tekes-supervisor::endpoint_carrier::public_queue_items](../../src/endpoint_carrier.rs#L729) |
| `publish_queue_projection_for_delivery` | `read_queue_projection` | [1591](../../src/endpoint_carrier.rs#L1591) | [tekes-supervisor::endpoint_carrier::read_queue_projection](../../src/endpoint_carrier.rs#L714) |
| `publish_queue_projection_for_delivery` | `queue_projection_is_older_than` | [1596](../../src/endpoint_carrier.rs#L1596) | [tekes-supervisor::endpoint_carrier::queue_projection_is_older_than](../../src/endpoint_carrier.rs#L721) |
| `publish_queue_projection_for_delivery` | `Ok` | [1597](../../src/endpoint_carrier.rs#L1597), [1606](../../src/endpoint_carrier.rs#L1606), [1616](../../src/endpoint_carrier.rs#L1616) | external-constructor-callback-or-unresolved |
| `publish_queue_projection_for_delivery` | `"queue projection changed at an unchanged ledger sequence".to_owned` | [1601](../../src/endpoint_carrier.rs#L1601) | receiver-type-required |
| `publish_queue_projection_for_delivery` | `serde_json::to_vec` | [1608](../../src/endpoint_carrier.rs#L1608), [1619](../../src/endpoint_carrier.rs#L1619) | external-constructor-callback-or-unresolved |
| `publish_queue_projection_for_delivery` | `AtomicPublisher::replace(folder.join("session-queue.projection.json"), &bytes)                     .map_err` | [1614](../../src/endpoint_carrier.rs#L1614) | receiver-type-required |
| `publish_queue_projection_for_delivery` | `AtomicPublisher::replace` | [1614](../../src/endpoint_carrier.rs#L1614), [1625](../../src/endpoint_carrier.rs#L1625) | [store::atomic::AtomicPublisher::replace](../../../store/src/atomic.rs#L16) |
| `publish_queue_projection_for_delivery` | `error.to_string` | [1615](../../src/endpoint_carrier.rs#L1615), [1626](../../src/endpoint_carrier.rs#L1626) | receiver-type-required |
| `publish_queue_projection_for_delivery` | `items.clone` | [1623](../../src/endpoint_carrier.rs#L1623) | receiver-type-required |
| `publish_queue_projection_for_delivery` | `AtomicPublisher::replace(folder.join("session-queue.projection.json"), &bytes)             .map_err` | [1625](../../src/endpoint_carrier.rs#L1625) | receiver-type-required |
| `publish_queue_projection_for_delivery` | `self.publish_session_frame` | [1627](../../src/endpoint_carrier.rs#L1627) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_session_frame](../../src/endpoint_carrier.rs#L1532) |
| `publish_queue_projection_for_delivery` | `session_id.to_owned` | [1630](../../src/endpoint_carrier.rs#L1630) | receiver-type-required |
| `attach_for_publish` | `self.attach_everywhere` | [1640](../../src/endpoint_carrier.rs#L1640) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::attach_everywhere](../../src/endpoint_carrier.rs#L1313) |
| `attach_for_publish` | `Err` | [1641](../../src/endpoint_carrier.rs#L1641) | external-constructor-callback-or-unresolved |
| `attach_for_publish` | `Ok` | [1644](../../src/endpoint_carrier.rs#L1644), [1646](../../src/endpoint_carrier.rs#L1646) | external-constructor-callback-or-unresolved |
| `update_control_cache` | `self.update_control_frames` | [1654](../../src/endpoint_carrier.rs#L1654) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::update_control_frames](../../src/endpoint_carrier.rs#L1657) |
| `update_control_cache` | `std::slice::from_ref` | [1654](../../src/endpoint_carrier.rs#L1654) | external-constructor-callback-or-unresolved |
| `update_control_frames` | `self.inner.controls.lock().map_err` | [1661](../../src/endpoint_carrier.rs#L1661) | receiver-type-required |
| `update_control_frames` | `self.inner.controls.lock` | [1661](../../src/endpoint_carrier.rs#L1661) | receiver-type-required |
| `update_control_frames` | `poisoned` | [1661](../../src/endpoint_carrier.rs#L1661) | [tekes-supervisor::endpoint_carrier::poisoned](../../src/endpoint_carrier.rs#L3808) |
| `update_control_frames` | `frame.session_id` | [1663](../../src/endpoint_carrier.rs#L1663) | receiver-type-required |
| `update_control_frames` | `controls                     .entry(session_id.to_owned())                     .or_insert_with` | [1667](../../src/endpoint_carrier.rs#L1667) | receiver-type-required |
| `update_control_frames` | `controls                     .entry` | [1667](../../src/endpoint_carrier.rs#L1667) | receiver-type-required |
| `update_control_frames` | `session_id.to_owned` | [1668](../../src/endpoint_carrier.rs#L1668), [1670](../../src/endpoint_carrier.rs#L1670) | receiver-type-required |
| `update_control_frames` | `Vec::new` | [1671](../../src/endpoint_carrier.rs#L1671), [1672](../../src/endpoint_carrier.rs#L1672) | external-constructor-callback-or-unresolved |
| `update_control_frames` | `IJsonValue::parse_str(r#"{"asOfSeq":-1,"values":{}}"#)                             .expect` | [1673](../../src/endpoint_carrier.rs#L1673) | receiver-type-required |
| `update_control_frames` | `IJsonValue::parse_str` | [1673](../../src/endpoint_carrier.rs#L1673) | [schema::ijson::IJsonValue::parse_str](../../../schema/src/ijson.rs#L23) |
| `update_control_frames` | `control.queue.clone_from` | [1677](../../src/endpoint_carrier.rs#L1677) | receiver-type-required |
| `update_control_frames` | `control.jobs.clone_from` | [1678](../../src/endpoint_carrier.rs#L1678) | receiver-type-required |
| `update_control_frames` | `serde_json::from_slice` | [1682](../../src/endpoint_carrier.rs#L1682), [1689](../../src/endpoint_carrier.rs#L1689) | external-constructor-callback-or-unresolved |
| `update_control_frames` | `control                             .projections                             .canonical_bytes()                             .map_err` | [1683](../../src/endpoint_carrier.rs#L1683) | receiver-type-required |
| `update_control_frames` | `control                             .projections                             .canonical_bytes` | [1683](../../src/endpoint_carrier.rs#L1683) | receiver-type-required |
| `update_control_frames` | `Value::from` | [1688](../../src/endpoint_carrier.rs#L1688) | external-constructor-callback-or-unresolved |
| `update_control_frames` | `value.canonical_bytes().map_err` | [1690](../../src/endpoint_carrier.rs#L1690) | receiver-type-required |
| `update_control_frames` | `value.canonical_bytes` | [1690](../../src/endpoint_carrier.rs#L1690) | receiver-type-required |
| `update_control_frames` | `IJsonValue::parse` | [1692](../../src/endpoint_carrier.rs#L1692) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `update_control_frames` | `serde_json::to_vec` | [1692](../../src/endpoint_carrier.rs#L1692) | external-constructor-callback-or-unresolved |
| `update_control_frames` | `Ok` | [1697](../../src/endpoint_carrier.rs#L1697) | external-constructor-callback-or-unresolved |
| `publish_durable_session_event` | `EndpointJournal::open` | [1709](../../src/endpoint_carrier.rs#L1709) | [endpoint::journal::EndpointJournal::open](../../../endpoint/src/journal.rs#L291) |
| `publish_durable_session_event` | `self.inner.root.join("threads").join` | [1709](../../src/endpoint_carrier.rs#L1709) | receiver-type-required |
| `publish_durable_session_event` | `self.inner.root.join` | [1709](../../src/endpoint_carrier.rs#L1709) | receiver-type-required |
| `publish_durable_session_event` | `self.publish_durable_session_event_from_journal` | [1710](../../src/endpoint_carrier.rs#L1710) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_durable_session_event_from_journal](../../src/endpoint_carrier.rs#L1716) |
| `publish_durable_session_event_from_journal` | `Ok` | [1723](../../src/endpoint_carrier.rs#L1723) | external-constructor-callback-or-unresolved |
| `publish_durable_session_event_from_journal` | `self.inner.hub.publish_event` | [1723](../../src/endpoint_carrier.rs#L1723) | receiver-type-required |
| `publish_durable_session_event_from_journal` | `self.next_rpc_id` | [1726](../../src/endpoint_carrier.rs#L1726) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::next_rpc_id](../../src/endpoint_carrier.rs#L1781) |
| `close_mux_generations` | `self.inner.generations.lock().map_err` | [1733](../../src/endpoint_carrier.rs#L1733) | receiver-type-required |
| `close_mux_generations` | `self.inner.generations.lock` | [1733](../../src/endpoint_carrier.rs#L1733) | receiver-type-required |
| `close_mux_generations` | `poisoned` | [1733](../../src/endpoint_carrier.rs#L1733) | [tekes-supervisor::endpoint_carrier::poisoned](../../src/endpoint_carrier.rs#L3808) |
| `close_mux_generations` | `generations.mux.drain` | [1734](../../src/endpoint_carrier.rs#L1734) | receiver-type-required |
| `close_mux_generations` | `generation.handle.close` | [1735](../../src/endpoint_carrier.rs#L1735) | receiver-type-required |
| `close_mux_generations` | `Ok` | [1737](../../src/endpoint_carrier.rs#L1737) | external-constructor-callback-or-unresolved |
| `open_legacy_mux` | `self.inner.generations.lock().map_err` | [1744](../../src/endpoint_carrier.rs#L1744) | receiver-type-required |
| `open_legacy_mux` | `self.inner.generations.lock` | [1744](../../src/endpoint_carrier.rs#L1744) | receiver-type-required |
| `open_legacy_mux` | `poisoned` | [1744](../../src/endpoint_carrier.rs#L1744) | [tekes-supervisor::endpoint_carrier::poisoned](../../src/endpoint_carrier.rs#L3808) |
| `open_legacy_mux` | `generations             .mux             .retain` | [1745](../../src/endpoint_carrier.rs#L1745) | receiver-type-required |
| `open_legacy_mux` | `generation.lease.strong_count` | [1747](../../src/endpoint_carrier.rs#L1747) | receiver-type-required |
| `open_legacy_mux` | `AllSessionMux::open_with_replay(&self.inner.hub, &[])?.into_stream` | [1749](../../src/endpoint_carrier.rs#L1749) | receiver-type-required |
| `open_legacy_mux` | `AllSessionMux::open_with_replay` | [1749](../../src/endpoint_carrier.rs#L1749) | [endpoint::all_session::AllSessionMux::open_with_replay](../../../endpoint/src/all_session.rs#L39) |
| `open_legacy_mux` | `Arc::new` | [1750](../../src/endpoint_carrier.rs#L1750) | external-constructor-callback-or-unresolved |
| `open_legacy_mux` | `generations.mux.push` | [1751](../../src/endpoint_carrier.rs#L1751) | receiver-type-required |
| `open_legacy_mux` | `handle.clone` | [1752](../../src/endpoint_carrier.rs#L1752) | receiver-type-required |
| `open_legacy_mux` | `Arc::downgrade` | [1753](../../src/endpoint_carrier.rs#L1753) | external-constructor-callback-or-unresolved |
| `open_legacy_mux` | `Ok` | [1755](../../src/endpoint_carrier.rs#L1755) | external-constructor-callback-or-unresolved |
| `open_legacy_mux` | `Box::new` | [1755](../../src/endpoint_carrier.rs#L1755) | external-constructor-callback-or-unresolved |
| `open_legacy_mux` | `StreamDrop::Mux` | [1758](../../src/endpoint_carrier.rs#L1758) | external-constructor-callback-or-unresolved |
| `open_host` | `EndpointFrameQueue::new` | [1763](../../src/endpoint_carrier.rs#L1763) | [endpoint::stream_queue::EndpointFrameQueue::new](../../../endpoint/src/stream_queue.rs#L30) |
| `open_host` | `queue.receiver` | [1764](../../src/endpoint_carrier.rs#L1764) | receiver-type-required |
| `open_host` | `Arc::new` | [1765](../../src/endpoint_carrier.rs#L1765) | external-constructor-callback-or-unresolved |
| `open_host` | `self.inner.generations.lock().map_err` | [1766](../../src/endpoint_carrier.rs#L1766) | receiver-type-required |
| `open_host` | `self.inner.generations.lock` | [1766](../../src/endpoint_carrier.rs#L1766) | receiver-type-required |
| `open_host` | `poisoned` | [1766](../../src/endpoint_carrier.rs#L1766) | [tekes-supervisor::endpoint_carrier::poisoned](../../src/endpoint_carrier.rs#L3808) |
| `open_host` | `generations             .host             .retain` | [1767](../../src/endpoint_carrier.rs#L1767) | receiver-type-required |
| `open_host` | `generation.lease.strong_count` | [1769](../../src/endpoint_carrier.rs#L1769) | receiver-type-required |
| `open_host` | `generations.host.push` | [1770](../../src/endpoint_carrier.rs#L1770) | receiver-type-required |
| `open_host` | `queue.clone` | [1771](../../src/endpoint_carrier.rs#L1771) | receiver-type-required |
| `open_host` | `Arc::downgrade` | [1772](../../src/endpoint_carrier.rs#L1772) | external-constructor-callback-or-unresolved |
| `open_host` | `Ok` | [1774](../../src/endpoint_carrier.rs#L1774) | external-constructor-callback-or-unresolved |
| `open_host` | `Box::new` | [1774](../../src/endpoint_carrier.rs#L1774) | external-constructor-callback-or-unresolved |
| `open_host` | `StreamDrop::Host` | [1777](../../src/endpoint_carrier.rs#L1777) | external-constructor-callback-or-unresolved |
| `next_rpc_id` | `self.inner.next_rpc.fetch_add` | [1782](../../src/endpoint_carrier.rs#L1782) | receiver-type-required |
| `refresh_all_context_projections` | `active_session_ids` | [1791](../../src/endpoint_carrier.rs#L1791) | [tekes-supervisor::endpoint_carrier::active_session_ids](../../src/endpoint_carrier.rs#L3197) |
| `refresh_all_context_projections` | `self.pinned_sessions` | [1794](../../src/endpoint_carrier.rs#L1794) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::pinned_sessions](../../src/endpoint_carrier.rs#L1440) |
| `refresh_all_context_projections` | `self.inner.generations.lock().map_err` | [1796](../../src/endpoint_carrier.rs#L1796) | receiver-type-required |
| `refresh_all_context_projections` | `self.inner.generations.lock` | [1796](../../src/endpoint_carrier.rs#L1796) | receiver-type-required |
| `refresh_all_context_projections` | `poisoned` | [1796](../../src/endpoint_carrier.rs#L1796) | [tekes-supervisor::endpoint_carrier::poisoned](../../src/endpoint_carrier.rs#L3808) |
| `refresh_all_context_projections` | `HashSet::new` | [1797](../../src/endpoint_carrier.rs#L1797) | external-constructor-callback-or-unresolved |
| `refresh_all_context_projections` | `generation.handle.baselines` | [1799](../../src/endpoint_carrier.rs#L1799) | receiver-type-required |
| `refresh_all_context_projections` | `attached.insert` | [1800](../../src/endpoint_carrier.rs#L1800) | receiver-type-required |
| `refresh_all_context_projections` | `ids             .into_iter()             .partition` | [1805](../../src/endpoint_carrier.rs#L1805) | receiver-type-required |
| `refresh_all_context_projections` | `ids             .into_iter` | [1805](../../src/endpoint_carrier.rs#L1805) | receiver-type-required |
| `refresh_all_context_projections` | `pinned.contains` | [1807](../../src/endpoint_carrier.rs#L1807) | receiver-type-required |
| `refresh_all_context_projections` | `attached.contains` | [1807](../../src/endpoint_carrier.rs#L1807) | receiver-type-required |
| `refresh_all_context_projections` | `self.refresh_context_projection` | [1809](../../src/endpoint_carrier.rs#L1809) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::refresh_context_projection](../../src/endpoint_carrier.rs#L1829) |
| `refresh_all_context_projections` | `later.is_empty` | [1813](../../src/endpoint_carrier.rs#L1813) | receiver-type-required |
| `refresh_all_context_projections` | `self.clone` | [1814](../../src/endpoint_carrier.rs#L1814) | receiver-type-required |
| `refresh_all_context_projections` | `std::thread::spawn` | [1815](../../src/endpoint_carrier.rs#L1815) | external-constructor-callback-or-unresolved |
| `refresh_all_context_projections` | `streams.refresh_context_projection` | [1817](../../src/endpoint_carrier.rs#L1817) | receiver-type-required |
| `refresh_all_context_projections` | `std::thread::sleep` | [1822](../../src/endpoint_carrier.rs#L1822) | external-constructor-callback-or-unresolved |
| `refresh_all_context_projections` | `std::time::Duration::from_millis` | [1822](../../src/endpoint_carrier.rs#L1822) | external-constructor-callback-or-unresolved |
| `refresh_all_context_projections` | `Ok` | [1826](../../src/endpoint_carrier.rs#L1826) | external-constructor-callback-or-unresolved |
| `refresh_context_projection` | `endpoint::validate_session_id(session_id).map_err` | [1833](../../src/endpoint_carrier.rs#L1833) | receiver-type-required |
| `refresh_context_projection` | `endpoint::validate_session_id` | [1833](../../src/endpoint_carrier.rs#L1833) | [endpoint::types::validate_session_id](../../../endpoint/src/types.rs#L130) |
| `refresh_context_projection` | `self             .inner             .context_projection_lock             .lock()             .map_err` | [1834](../../src/endpoint_carrier.rs#L1834) | receiver-type-required |
| `refresh_context_projection` | `self             .inner             .context_projection_lock             .lock` | [1834](../../src/endpoint_carrier.rs#L1834) | receiver-type-required |
| `refresh_context_projection` | `poisoned` | [1838](../../src/endpoint_carrier.rs#L1838) | [tekes-supervisor::endpoint_carrier::poisoned](../../src/endpoint_carrier.rs#L3808) |
| `refresh_context_projection` | `self.inner.root.join("threads").join` | [1839](../../src/endpoint_carrier.rs#L1839) | receiver-type-required |
| `refresh_context_projection` | `self.inner.root.join` | [1839](../../src/endpoint_carrier.rs#L1839) | receiver-type-required |
| `refresh_context_projection` | `semantic_projection_with_gate(&folder, &self.sync_gate()).map_err` | [1841](../../src/endpoint_carrier.rs#L1841) | receiver-type-required |
| `refresh_context_projection` | `semantic_projection_with_gate` | [1841](../../src/endpoint_carrier.rs#L1841) | [tekes-supervisor::endpoint_carrier::semantic_projection_with_gate](../../src/endpoint_carrier.rs#L3393) |
| `refresh_context_projection` | `self.sync_gate` | [1841](../../src/endpoint_carrier.rs#L1841) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::sync_gate](../../src/endpoint_carrier.rs#L1179) |
| `refresh_context_projection` | `EndpointJournal::open` | [1842](../../src/endpoint_carrier.rs#L1842) | [endpoint::journal::EndpointJournal::open](../../../endpoint/src/journal.rs#L291) |
| `refresh_context_projection` | `self.refresh_context_projection_locked` | [1843](../../src/endpoint_carrier.rs#L1843) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::refresh_context_projection_locked](../../src/endpoint_carrier.rs#L1866) |
| `refresh_context_projection_shared` | `endpoint::validate_session_id(session_id).map_err` | [1856](../../src/endpoint_carrier.rs#L1856) | receiver-type-required |
| `refresh_context_projection_shared` | `endpoint::validate_session_id` | [1856](../../src/endpoint_carrier.rs#L1856) | [endpoint::types::validate_session_id](../../../endpoint/src/types.rs#L130) |
| `refresh_context_projection_shared` | `self             .inner             .context_projection_lock             .lock()             .map_err` | [1857](../../src/endpoint_carrier.rs#L1857) | receiver-type-required |
| `refresh_context_projection_shared` | `self             .inner             .context_projection_lock             .lock` | [1857](../../src/endpoint_carrier.rs#L1857) | receiver-type-required |
| `refresh_context_projection_shared` | `poisoned` | [1861](../../src/endpoint_carrier.rs#L1861) | [tekes-supervisor::endpoint_carrier::poisoned](../../src/endpoint_carrier.rs#L3808) |
| `refresh_context_projection_shared` | `self.inner.root.join("threads").join` | [1862](../../src/endpoint_carrier.rs#L1862) | receiver-type-required |
| `refresh_context_projection_shared` | `self.inner.root.join` | [1862](../../src/endpoint_carrier.rs#L1862) | receiver-type-required |
| `refresh_context_projection_shared` | `self.refresh_context_projection_locked` | [1863](../../src/endpoint_carrier.rs#L1863) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::refresh_context_projection_locked](../../src/endpoint_carrier.rs#L1866) |
| `refresh_context_projection_locked` | `endpoint::NativeEndpoint::open` | [1873](../../src/endpoint_carrier.rs#L1873) | [endpoint::service::NativeEndpoint::open](../../../endpoint/src/service.rs#L335) |
| `refresh_context_projection_locked` | `endpoint.session_config_snapshot(session_id).ok` | [1874](../../src/endpoint_carrier.rs#L1874) | receiver-type-required |
| `refresh_context_projection_locked` | `endpoint.session_config_snapshot` | [1874](../../src/endpoint_carrier.rs#L1874) | receiver-type-required |
| `refresh_context_projection_locked` | `config.as_mut` | [1876](../../src/endpoint_carrier.rs#L1876) | receiver-type-required |
| `refresh_context_projection_locked` | `self.inner                 .user_agent_dir                 .lock()                 .map_err(&#124;_&#124; poisoned())?                 .clone` | [1877](../../src/endpoint_carrier.rs#L1877) | receiver-type-required |
| `refresh_context_projection_locked` | `self.inner                 .user_agent_dir                 .lock()                 .map_err` | [1877](../../src/endpoint_carrier.rs#L1877) | receiver-type-required |
| `refresh_context_projection_locked` | `self.inner                 .user_agent_dir                 .lock` | [1877](../../src/endpoint_carrier.rs#L1877) | receiver-type-required |
| `refresh_context_projection_locked` | `poisoned` | [1880](../../src/endpoint_carrier.rs#L1880), [1891](../../src/endpoint_carrier.rs#L1891) | [tekes-supervisor::endpoint_carrier::poisoned](../../src/endpoint_carrier.rs#L3808) |
| `refresh_context_projection_locked` | `Some` | [1883](../../src/endpoint_carrier.rs#L1883) | external-constructor-callback-or-unresolved |
| `refresh_context_projection_locked` | `user_agent_dir.to_string_lossy().into_owned` | [1883](../../src/endpoint_carrier.rs#L1883) | receiver-type-required |
| `refresh_context_projection_locked` | `user_agent_dir.to_string_lossy` | [1883](../../src/endpoint_carrier.rs#L1883) | receiver-type-required |
| `refresh_context_projection_locked` | `crate::context_usage::sample` | [1885](../../src/endpoint_carrier.rs#L1885) | [tekes-supervisor::context_usage::sample](../../src/context_usage.rs#L209) |
| `refresh_context_projection_locked` | `config.as_ref` | [1885](../../src/endpoint_carrier.rs#L1885) | receiver-type-required |
| `refresh_context_projection_locked` | `journal.last_seq()?.map_or` | [1886](../../src/endpoint_carrier.rs#L1886) | receiver-type-required |
| `refresh_context_projection_locked` | `journal.last_seq` | [1886](../../src/endpoint_carrier.rs#L1886) | receiver-type-required |
| `refresh_context_projection_locked` | `seq.saturating_add` | [1886](../../src/endpoint_carrier.rs#L1886) | receiver-type-required |
| `refresh_context_projection_locked` | `self             .inner             .controls             .lock()             .map_err(&#124;_&#124; poisoned())?             .get(session_id)             .and_then(&#124;item&#124; {                 serde_json::from_slice::<Value>(&item.projections.canonical_bytes().ok()?).ok()             })             .and_then(&#124;value&#124; value["asOfSeq"].as_u64())             .unwrap_or` | [1887](../../src/endpoint_carrier.rs#L1887) | receiver-type-required |
| `refresh_context_projection_locked` | `self             .inner             .controls             .lock()             .map_err(&#124;_&#124; poisoned())?             .get(session_id)             .and_then(&#124;item&#124; {                 serde_json::from_slice::<Value>(&item.projections.canonical_bytes().ok()?).ok()             })             .and_then` | [1887](../../src/endpoint_carrier.rs#L1887) | receiver-type-required |
| `refresh_context_projection_locked` | `self             .inner             .controls             .lock()             .map_err(&#124;_&#124; poisoned())?             .get(session_id)             .and_then` | [1887](../../src/endpoint_carrier.rs#L1887) | receiver-type-required |
| `refresh_context_projection_locked` | `self             .inner             .controls             .lock()             .map_err(&#124;_&#124; poisoned())?             .get` | [1887](../../src/endpoint_carrier.rs#L1887) | receiver-type-required |
| `refresh_context_projection_locked` | `self             .inner             .controls             .lock()             .map_err` | [1887](../../src/endpoint_carrier.rs#L1887) | receiver-type-required |
| `refresh_context_projection_locked` | `self             .inner             .controls             .lock` | [1887](../../src/endpoint_carrier.rs#L1887) | receiver-type-required |
| `refresh_context_projection_locked` | `serde_json::from_slice::<Value>(&item.projections.canonical_bytes().ok()?).ok` | [1894](../../src/endpoint_carrier.rs#L1894) | receiver-type-required |
| `refresh_context_projection_locked` | `serde_json::from_slice::<Value>` | [1894](../../src/endpoint_carrier.rs#L1894) | external-constructor-callback-or-unresolved |
| `refresh_context_projection_locked` | `item.projections.canonical_bytes().ok` | [1894](../../src/endpoint_carrier.rs#L1894) | receiver-type-required |
| `refresh_context_projection_locked` | `item.projections.canonical_bytes` | [1894](../../src/endpoint_carrier.rs#L1894) | receiver-type-required |
| `refresh_context_projection_locked` | `value["asOfSeq"].as_u64` | [1896](../../src/endpoint_carrier.rs#L1896) | receiver-type-required |
| `refresh_context_projection_locked` | `crate::context_usage::publish(             folder,             value.clone(),             journal_sequence.max(control_sequence),         )         .map_err` | [1898](../../src/endpoint_carrier.rs#L1898) | receiver-type-required |
| `refresh_context_projection_locked` | `crate::context_usage::publish` | [1898](../../src/endpoint_carrier.rs#L1898) | [tekes-supervisor::context_usage::publish](../../src/context_usage.rs#L24) |
| `refresh_context_projection_locked` | `value.clone` | [1900](../../src/endpoint_carrier.rs#L1900) | receiver-type-required |
| `refresh_context_projection_locked` | `journal_sequence.max` | [1901](../../src/endpoint_carrier.rs#L1901) | receiver-type-required |
| `refresh_context_projection_locked` | `["contextDetails", "contextUsage"]             .map(&#124;key&#124; {                 Ok(endpoint::MuxFrame::Projection {                     session_id: session_id.to_owned(),                     key: key.to_owned(),                     value: IJsonValue::parse(&serde_json::to_vec(&value[key])?)?,                     seq,                 })             })             .into_iter()             .collect::<Result<Vec<_>, ProductionCarrierError>>` | [1904](../../src/endpoint_carrier.rs#L1904) | receiver-type-required |
| `refresh_context_projection_locked` | `["contextDetails", "contextUsage"]             .map(&#124;key&#124; {                 Ok(endpoint::MuxFrame::Projection {                     session_id: session_id.to_owned(),                     key: key.to_owned(),                     value: IJsonValue::parse(&serde_json::to_vec(&value[key])?)?,                     seq,                 })             })             .into_iter` | [1904](../../src/endpoint_carrier.rs#L1904) | receiver-type-required |
| `refresh_context_projection_locked` | `["contextDetails", "contextUsage"]             .map` | [1904](../../src/endpoint_carrier.rs#L1904) | receiver-type-required |
| `refresh_context_projection_locked` | `Ok` | [1906](../../src/endpoint_carrier.rs#L1906), [1929](../../src/endpoint_carrier.rs#L1929) | external-constructor-callback-or-unresolved |
| `refresh_context_projection_locked` | `session_id.to_owned` | [1907](../../src/endpoint_carrier.rs#L1907) | receiver-type-required |
| `refresh_context_projection_locked` | `key.to_owned` | [1908](../../src/endpoint_carrier.rs#L1908) | receiver-type-required |
| `refresh_context_projection_locked` | `IJsonValue::parse` | [1909](../../src/endpoint_carrier.rs#L1909) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `refresh_context_projection_locked` | `serde_json::to_vec` | [1909](../../src/endpoint_carrier.rs#L1909) | external-constructor-callback-or-unresolved |
| `refresh_context_projection_locked` | `self.update_control_frames` | [1917](../../src/endpoint_carrier.rs#L1917) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::update_control_frames](../../src/endpoint_carrier.rs#L1657) |
| `refresh_context_projection_locked` | `self.inner                     .hub                     .publish_frame` | [1924](../../src/endpoint_carrier.rs#L1924) | receiver-type-required |
| `refresh_context_projection_locked` | `self.next_rpc_id` | [1926](../../src/endpoint_carrier.rs#L1926) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::next_rpc_id](../../src/endpoint_carrier.rs#L1781) |
| `session_items` | `self.session_authority` | [1938](../../src/endpoint_carrier.rs#L1938) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::session_authority](../../src/endpoint_carrier.rs#L1242) |
| `session_items` | `authority.inventory_items` | [1939](../../src/endpoint_carrier.rs#L1939) | receiver-type-required |
| `session_items` | `items.map_err` | [1941](../../src/endpoint_carrier.rs#L1941) | receiver-type-required |
| `session_items` | `endpoint::NativeEndpoint::open` | [1943](../../src/endpoint_carrier.rs#L1943) | [endpoint::service::NativeEndpoint::open](../../../endpoint/src/service.rs#L335) |
| `session_items` | `Ok` | [1944](../../src/endpoint_carrier.rs#L1944) | external-constructor-callback-or-unresolved |
| `session_items` | `endpoint             .list_sessions(&self.live_sessions())?             .into_iter()             .filter(&#124;session&#124; include_archived &#124;&#124; !session.archived)             .collect` | [1944](../../src/endpoint_carrier.rs#L1944) | receiver-type-required |
| `session_items` | `endpoint             .list_sessions(&self.live_sessions())?             .into_iter()             .filter` | [1944](../../src/endpoint_carrier.rs#L1944) | receiver-type-required |
| `session_items` | `endpoint             .list_sessions(&self.live_sessions())?             .into_iter` | [1944](../../src/endpoint_carrier.rs#L1944) | receiver-type-required |
| `session_items` | `endpoint             .list_sessions` | [1944](../../src/endpoint_carrier.rs#L1944) | receiver-type-required |
| `session_items` | `self.live_sessions` | [1945](../../src/endpoint_carrier.rs#L1945) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::live_sessions](../../src/endpoint_carrier.rs#L1251) |
| `inventory_baseline` | `endpoint::SessionOperations::open_sessions` | [1955](../../src/endpoint_carrier.rs#L1955) | [endpoint::session_operations::SessionOperations::open_sessions](../../../endpoint/src/session_operations.rs#L364) |
| `inventory_baseline` | `management.completed_fork_lineage` | [1956](../../src/endpoint_carrier.rs#L1956) | receiver-type-required |
| `inventory_baseline` | `self             .session_items(false)?             .into_iter()             .filter(&#124;session&#124; !session.archived)             .map(&#124;session&#124; inventory_row(session, &lineage))             .collect::<Result<Vec<_>, endpoint::SessionOperationError>>` | [1957](../../src/endpoint_carrier.rs#L1957) | receiver-type-required |
| `inventory_baseline` | `self             .session_items(false)?             .into_iter()             .filter(&#124;session&#124; !session.archived)             .map` | [1957](../../src/endpoint_carrier.rs#L1957) | receiver-type-required |
| `inventory_baseline` | `self             .session_items(false)?             .into_iter()             .filter` | [1957](../../src/endpoint_carrier.rs#L1957) | receiver-type-required |
| `inventory_baseline` | `self             .session_items(false)?             .into_iter` | [1957](../../src/endpoint_carrier.rs#L1957) | receiver-type-required |
| `inventory_baseline` | `self             .session_items` | [1957](../../src/endpoint_carrier.rs#L1957) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::session_items](../../src/endpoint_carrier.rs#L1934) |
| `inventory_baseline` | `inventory_row` | [1961](../../src/endpoint_carrier.rs#L1961) | [tekes-supervisor::endpoint_carrier::inventory_row](../../src/endpoint_carrier.rs#L3235) |
| `inventory_baseline` | `sessions.sort_by` | [1963](../../src/endpoint_carrier.rs#L1963) | receiver-type-required |
| `inventory_baseline` | `right                 .updated_at                 .cmp(&left.updated_at)                 .then_with` | [1964](../../src/endpoint_carrier.rs#L1964) | receiver-type-required |
| `inventory_baseline` | `right                 .updated_at                 .cmp` | [1964](../../src/endpoint_carrier.rs#L1964) | receiver-type-required |
| `inventory_baseline` | `left.session_id.cmp` | [1967](../../src/endpoint_carrier.rs#L1967) | receiver-type-required |
| `inventory_baseline` | `Ok` | [1969](../../src/endpoint_carrier.rs#L1969) | external-constructor-callback-or-unresolved |
| `inventory_row` | `self.session_authority` | [1981](../../src/endpoint_carrier.rs#L1981) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::session_authority](../../src/endpoint_carrier.rs#L1242) |
| `inventory_row` | `Ok` | [1982](../../src/endpoint_carrier.rs#L1982), [1985](../../src/endpoint_carrier.rs#L1985), [1988](../../src/endpoint_carrier.rs#L1988), [1992](../../src/endpoint_carrier.rs#L1992) | external-constructor-callback-or-unresolved |
| `inventory_row` | `authority.inventory_item` | [1984](../../src/endpoint_carrier.rs#L1984) | receiver-type-required |
| `inventory_row` | `item.map_err` | [1987](../../src/endpoint_carrier.rs#L1987) | receiver-type-required |
| `inventory_row` | `Some` | [1988](../../src/endpoint_carrier.rs#L1988), [1992](../../src/endpoint_carrier.rs#L1992) | external-constructor-callback-or-unresolved |
| `inventory_row` | `endpoint::SessionOperations::open_sessions` | [1990](../../src/endpoint_carrier.rs#L1990) | [endpoint::session_operations::SessionOperations::open_sessions](../../../endpoint/src/session_operations.rs#L364) |
| `inventory_row` | `management.completed_fork_lineage` | [1991](../../src/endpoint_carrier.rs#L1991) | receiver-type-required |
| `inventory_row` | `inventory_row` | [1992](../../src/endpoint_carrier.rs#L1992) | [tekes-supervisor::endpoint_carrier::inventory_row](../../src/endpoint_carrier.rs#L3235) |
| `control_baseline` | `self             .session_authority()             .is_some_and` | [2003](../../src/endpoint_carrier.rs#L2003) | receiver-type-required |
| `control_baseline` | `self             .session_authority` | [2003](../../src/endpoint_carrier.rs#L2003) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::session_authority](../../src/endpoint_carrier.rs#L1242) |
| `control_baseline` | `authority.has_catalog` | [2005](../../src/endpoint_carrier.rs#L2005) | receiver-type-required |
| `control_baseline` | `Vec::new` | [2006](../../src/endpoint_carrier.rs#L2006), [2007](../../src/endpoint_carrier.rs#L2007), [2045](../../src/endpoint_carrier.rs#L2045), [2046](../../src/endpoint_carrier.rs#L2046), [2091](../../src/endpoint_carrier.rs#L2091), [2092](../../src/endpoint_carrier.rs#L2092), [2107](../../src/endpoint_carrier.rs#L2107), [2108](../../src/endpoint_carrier.rs#L2108) | external-constructor-callback-or-unresolved |
| `control_baseline` | `self.inner.controls.lock().map_err` | [2009](../../src/endpoint_carrier.rs#L2009), [2085](../../src/endpoint_carrier.rs#L2085), [2101](../../src/endpoint_carrier.rs#L2101) | receiver-type-required |
| `control_baseline` | `self.inner.controls.lock` | [2009](../../src/endpoint_carrier.rs#L2009), [2085](../../src/endpoint_carrier.rs#L2085), [2101](../../src/endpoint_carrier.rs#L2101) | receiver-type-required |
| `control_baseline` | `poisoned` | [2009](../../src/endpoint_carrier.rs#L2009), [2085](../../src/endpoint_carrier.rs#L2085), [2101](../../src/endpoint_carrier.rs#L2101), [2124](../../src/endpoint_carrier.rs#L2124) | [tekes-supervisor::endpoint_carrier::poisoned](../../src/endpoint_carrier.rs#L3808) |
| `control_baseline` | `active_session_ids` | [2010](../../src/endpoint_carrier.rs#L2010) | [tekes-supervisor::endpoint_carrier::active_session_ids](../../src/endpoint_carrier.rs#L3197) |
| `control_baseline` | `controls.contains_key` | [2011](../../src/endpoint_carrier.rs#L2011), [2012](../../src/endpoint_carrier.rs#L2012) | receiver-type-required |
| `control_baseline` | `unprojected.push` | [2017](../../src/endpoint_carrier.rs#L2017), [2025](../../src/endpoint_carrier.rs#L2025) | receiver-type-required |
| `control_baseline` | `session.clone` | [2017](../../src/endpoint_carrier.rs#L2017), [2023](../../src/endpoint_carrier.rs#L2023), [2025](../../src/endpoint_carrier.rs#L2025), [2042](../../src/endpoint_carrier.rs#L2042), [2044](../../src/endpoint_carrier.rs#L2044), [2088](../../src/endpoint_carrier.rs#L2088), [2090](../../src/endpoint_carrier.rs#L2090), [2104](../../src/endpoint_carrier.rs#L2104), [2106](../../src/endpoint_carrier.rs#L2106) | receiver-type-required |
| `control_baseline` | `self.inner.root.join("threads").join` | [2019](../../src/endpoint_carrier.rs#L2019), [2034](../../src/endpoint_carrier.rs#L2034), [2074](../../src/endpoint_carrier.rs#L2074) | receiver-type-required |
| `control_baseline` | `self.inner.root.join` | [2019](../../src/endpoint_carrier.rs#L2019), [2034](../../src/endpoint_carrier.rs#L2034), [2074](../../src/endpoint_carrier.rs#L2074) | receiver-type-required |
| `control_baseline` | `crate::context_usage::saved_control_item` | [2020](../../src/endpoint_carrier.rs#L2020) | [tekes-supervisor::context_usage::saved_control_item](../../src/context_usage.rs#L72) |
| `control_baseline` | `controls.insert` | [2023](../../src/endpoint_carrier.rs#L2023) | receiver-type-required |
| `control_baseline` | `read_queue_projection(&folder).filter` | [2035](../../src/endpoint_carrier.rs#L2035), [2097](../../src/endpoint_carrier.rs#L2097) | receiver-type-required |
| `control_baseline` | `read_queue_projection` | [2035](../../src/endpoint_carrier.rs#L2035), [2097](../../src/endpoint_carrier.rs#L2097) | [tekes-supervisor::endpoint_carrier::read_queue_projection](../../src/endpoint_carrier.rs#L714) |
| `control_baseline` | `fs::metadata(folder.join("main.jsonl"))                         .is_ok_and` | [2036](../../src/endpoint_carrier.rs#L2036) | receiver-type-required |
| `control_baseline` | `fs::metadata` | [2036](../../src/endpoint_carrier.rs#L2036), [2098](../../src/endpoint_carrier.rs#L2098) | external-constructor-callback-or-unresolved |
| `control_baseline` | `folder.join` | [2036](../../src/endpoint_carrier.rs#L2036), [2075](../../src/endpoint_carrier.rs#L2075) | receiver-type-required |
| `control_baseline` | `metadata.len` | [2037](../../src/endpoint_carrier.rs#L2037), [2099](../../src/endpoint_carrier.rs#L2099) | receiver-type-required |
| `control_baseline` | `controls                                 .entry(session.clone())                                 .or_insert_with` | [2041](../../src/endpoint_carrier.rs#L2041) | receiver-type-required |
| `control_baseline` | `controls                                 .entry` | [2041](../../src/endpoint_carrier.rs#L2041) | receiver-type-required |
| `control_baseline` | `IJsonValue::parse_str(                                         r#"{"asOfSeq":-1,"values":{}}"#,                                     )                                     .expect` | [2047](../../src/endpoint_carrier.rs#L2047) | receiver-type-required |
| `control_baseline` | `IJsonValue::parse_str` | [2047](../../src/endpoint_carrier.rs#L2047), [2093](../../src/endpoint_carrier.rs#L2093), [2109](../../src/endpoint_carrier.rs#L2109) | [schema::ijson::IJsonValue::parse_str](../../../schema/src/ijson.rs#L23) |
| `control_baseline` | `queue_unprojected.push` | [2054](../../src/endpoint_carrier.rs#L2054) | receiver-type-required |
| `control_baseline` | `self.refresh_context_projection` | [2064](../../src/endpoint_carrier.rs#L2064) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::refresh_context_projection](../../src/endpoint_carrier.rs#L1829) |
| `control_baseline` | `self.publish_queue_snapshot` | [2073](../../src/endpoint_carrier.rs#L2073) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::publish_queue_snapshot](../../src/endpoint_carrier.rs#L1548) |
| `control_baseline` | `self.sync_gate().read_durable_prefix` | [2076](../../src/endpoint_carrier.rs#L2076) | receiver-type-required |
| `control_baseline` | `self.sync_gate` | [2076](../../src/endpoint_carrier.rs#L2076) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::sync_gate](../../src/endpoint_carrier.rs#L1179) |
| `control_baseline` | `scan_valid_prefix(&prefix, schema::READER_VERSION)                         .projection                         .ok_or_else` | [2077](../../src/endpoint_carrier.rs#L2077) | receiver-type-required |
| `control_baseline` | `scan_valid_prefix` | [2077](../../src/endpoint_carrier.rs#L2077) | [store::tail::scan_valid_prefix](../../../store/src/tail.rs#L37) |
| `control_baseline` | `ProductionCarrierError::Lifecycle` | [2080](../../src/endpoint_carrier.rs#L2080), [2114](../../src/endpoint_carrier.rs#L2114) | external-constructor-callback-or-unresolved |
| `control_baseline` | `"queue ledger has no valid durable prefix".to_owned` | [2081](../../src/endpoint_carrier.rs#L2081) | receiver-type-required |
| `control_baseline` | `public_queue_items` | [2084](../../src/endpoint_carrier.rs#L2084) | [tekes-supervisor::endpoint_carrier::public_queue_items](../../src/endpoint_carrier.rs#L729) |
| `control_baseline` | `controls                             .entry(session.clone())                             .or_insert_with` | [2087](../../src/endpoint_carrier.rs#L2087), [2103](../../src/endpoint_carrier.rs#L2103) | receiver-type-required |
| `control_baseline` | `controls                             .entry` | [2087](../../src/endpoint_carrier.rs#L2087), [2103](../../src/endpoint_carrier.rs#L2103) | receiver-type-required |
| `control_baseline` | `IJsonValue::parse_str(r#"{"asOfSeq":-1,"values":{}}"#)                                     .expect` | [2093](../../src/endpoint_carrier.rs#L2093), [2109](../../src/endpoint_carrier.rs#L2109) | receiver-type-required |
| `control_baseline` | `fs::metadata(&ledger)                         .is_ok_and` | [2098](../../src/endpoint_carrier.rs#L2098) | receiver-type-required |
| `control_baseline` | `Err` | [2114](../../src/endpoint_carrier.rs#L2114) | external-constructor-callback-or-unresolved |
| `control_baseline` | `self             .inner             .controls             .lock()             .map_err(&#124;_&#124; poisoned())?             .values()             .cloned()             .collect` | [2120](../../src/endpoint_carrier.rs#L2120) | receiver-type-required |
| `control_baseline` | `self             .inner             .controls             .lock()             .map_err(&#124;_&#124; poisoned())?             .values()             .cloned` | [2120](../../src/endpoint_carrier.rs#L2120) | receiver-type-required |
| `control_baseline` | `self             .inner             .controls             .lock()             .map_err(&#124;_&#124; poisoned())?             .values` | [2120](../../src/endpoint_carrier.rs#L2120) | receiver-type-required |
| `control_baseline` | `self             .inner             .controls             .lock()             .map_err` | [2120](../../src/endpoint_carrier.rs#L2120) | receiver-type-required |
| `control_baseline` | `self             .inner             .controls             .lock` | [2120](../../src/endpoint_carrier.rs#L2120) | receiver-type-required |
| `control_baseline` | `Ok` | [2128](../../src/endpoint_carrier.rs#L2128) | external-constructor-callback-or-unresolved |
| `actionables_baseline` | `BTreeSet::new` | [2137](../../src/endpoint_carrier.rs#L2137) | external-constructor-callback-or-unresolved |
| `actionables_baseline` | `self.session_authority().and_then` | [2138](../../src/endpoint_carrier.rs#L2138) | receiver-type-required |
| `actionables_baseline` | `self.session_authority` | [2138](../../src/endpoint_carrier.rs#L2138) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::session_authority](../../src/endpoint_carrier.rs#L1242) |
| `actionables_baseline` | `a.hold_catalog` | [2138](../../src/endpoint_carrier.rs#L2138) | receiver-type-required |
| `actionables_baseline` | `self.index_holds` | [2141](../../src/endpoint_carrier.rs#L2141) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::index_holds](../../src/endpoint_carrier.rs#L2211) |
| `actionables_baseline` | `verified.holds.iter().any` | [2142](../../src/endpoint_carrier.rs#L2142) | receiver-type-required |
| `actionables_baseline` | `verified.holds.iter` | [2142](../../src/endpoint_carrier.rs#L2142) | receiver-type-required |
| `actionables_baseline` | `candidates.insert` | [2143](../../src/endpoint_carrier.rs#L2143), [2149](../../src/endpoint_carrier.rs#L2149), [2155](../../src/endpoint_carrier.rs#L2155), [2163](../../src/endpoint_carrier.rs#L2163) | receiver-type-required |
| `actionables_baseline` | `self.inner.root.join("threads").join` | [2147](../../src/endpoint_carrier.rs#L2147), [2153](../../src/endpoint_carrier.rs#L2153), [2161](../../src/endpoint_carrier.rs#L2161), [2174](../../src/endpoint_carrier.rs#L2174) | receiver-type-required |
| `actionables_baseline` | `self.inner.root.join` | [2147](../../src/endpoint_carrier.rs#L2147), [2153](../../src/endpoint_carrier.rs#L2153), [2161](../../src/endpoint_carrier.rs#L2161), [2174](../../src/endpoint_carrier.rs#L2174) | receiver-type-required |
| `actionables_baseline` | `may_hold_requests` | [2148](../../src/endpoint_carrier.rs#L2148), [2162](../../src/endpoint_carrier.rs#L2162) | [tekes-supervisor::request_index::may_hold_requests](../../src/request_index.rs#L235) |
| `actionables_baseline` | `self.inner.requests.children_may_hold` | [2154](../../src/endpoint_carrier.rs#L2154) | receiver-type-required |
| `actionables_baseline` | `active_session_ids` | [2160](../../src/endpoint_carrier.rs#L2160) | [tekes-supervisor::endpoint_carrier::active_session_ids](../../src/endpoint_carrier.rs#L3197) |
| `actionables_baseline` | `candidates.extend` | [2170](../../src/endpoint_carrier.rs#L2170) | receiver-type-required |
| `actionables_baseline` | `self.sessions_with_published_requests` | [2170](../../src/endpoint_carrier.rs#L2170) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::sessions_with_published_requests](../../src/endpoint_carrier.rs#L2225) |
| `actionables_baseline` | `Vec::new` | [2171](../../src/endpoint_carrier.rs#L2171) | external-constructor-callback-or-unresolved |
| `actionables_baseline` | `self                 .recover_actionables(&session)                 .map_err(&#124;error&#124; error.to_string())                 .and_then` | [2175](../../src/endpoint_carrier.rs#L2175) | receiver-type-required |
| `actionables_baseline` | `self                 .recover_actionables(&session)                 .map_err` | [2175](../../src/endpoint_carrier.rs#L2175) | receiver-type-required |
| `actionables_baseline` | `self                 .recover_actionables` | [2175](../../src/endpoint_carrier.rs#L2175) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::recover_actionables](../../src/endpoint_carrier.rs#L916) |
| `actionables_baseline` | `error.to_string` | [2177](../../src/endpoint_carrier.rs#L2177), [2180](../../src/endpoint_carrier.rs#L2180) | receiver-type-required |
| `actionables_baseline` | `pending_session_requests_mode(&folder, &session, true)                         .map_err` | [2179](../../src/endpoint_carrier.rs#L2179) | receiver-type-required |
| `actionables_baseline` | `pending_session_requests_mode` | [2179](../../src/endpoint_carrier.rs#L2179) | [tekes-supervisor::endpoint_carrier::pending_session_requests_mode](../../src/endpoint_carrier.rs#L3593) |
| `actionables_baseline` | `items.push` | [2198](../../src/endpoint_carrier.rs#L2198) | receiver-type-required |
| `actionables_baseline` | `items.sort_by` | [2207](../../src/endpoint_carrier.rs#L2207) | receiver-type-required |
| `actionables_baseline` | `left.id.cmp` | [2207](../../src/endpoint_carrier.rs#L2207) | receiver-type-required |
| `actionables_baseline` | `Ok` | [2208](../../src/endpoint_carrier.rs#L2208) | external-constructor-callback-or-unresolved |
| `index_holds` | `self.inner.requests.insert` | [2213](../../src/endpoint_carrier.rs#L2213) | receiver-type-required |
| `index_holds` | `hold.line.as_deref` | [2215](../../src/endpoint_carrier.rs#L2215) | receiver-type-required |
| `sessions_with_published_requests` | `self             .inner             .attachments             .lock()             .unwrap_or_else` | [2226](../../src/endpoint_carrier.rs#L2226) | receiver-type-required |
| `sessions_with_published_requests` | `self             .inner             .attachments             .lock` | [2226](../../src/endpoint_carrier.rs#L2226) | receiver-type-required |
| `sessions_with_published_requests` | `attachments             .pending_lines             .iter()             .map(&#124;(session, _)&#124; session.clone())             .collect::<Vec<_>>` | [2231](../../src/endpoint_carrier.rs#L2231) | receiver-type-required |
| `sessions_with_published_requests` | `attachments             .pending_lines             .iter()             .map` | [2231](../../src/endpoint_carrier.rs#L2231) | receiver-type-required |
| `sessions_with_published_requests` | `attachments             .pending_lines             .iter` | [2231](../../src/endpoint_carrier.rs#L2231) | receiver-type-required |
| `sessions_with_published_requests` | `session.clone` | [2234](../../src/endpoint_carrier.rs#L2234) | receiver-type-required |
| `sessions_with_published_requests` | `sessions.sort` | [2236](../../src/endpoint_carrier.rs#L2236) | receiver-type-required |
| `sessions_with_published_requests` | `sessions.dedup` | [2237](../../src/endpoint_carrier.rs#L2237) | receiver-type-required |
| `index_catalog_holds` | `self.session_authority().and_then` | [2248](../../src/endpoint_carrier.rs#L2248) | receiver-type-required |
| `index_catalog_holds` | `self.session_authority` | [2248](../../src/endpoint_carrier.rs#L2248) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::session_authority](../../src/endpoint_carrier.rs#L1242) |
| `index_catalog_holds` | `a.hold_catalog` | [2248](../../src/endpoint_carrier.rs#L2248) | receiver-type-required |
| `index_catalog_holds` | `self.index_holds` | [2250](../../src/endpoint_carrier.rs#L2250) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::index_holds](../../src/endpoint_carrier.rs#L2211) |
| `index_unverified_and_archived` | `self.session_authority().and_then` | [2260](../../src/endpoint_carrier.rs#L2260) | receiver-type-required |
| `index_unverified_and_archived` | `self.session_authority` | [2260](../../src/endpoint_carrier.rs#L2260) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::session_authority](../../src/endpoint_carrier.rs#L1242) |
| `index_unverified_and_archived` | `a.hold_catalog` | [2260](../../src/endpoint_carrier.rs#L2260) | receiver-type-required |
| `index_unverified_and_archived` | `active_session_ids(&self.inner.root).unwrap_or_default` | [2263](../../src/endpoint_carrier.rs#L2263) | receiver-type-required |
| `index_unverified_and_archived` | `active_session_ids` | [2263](../../src/endpoint_carrier.rs#L2263) | [tekes-supervisor::endpoint_carrier::active_session_ids](../../src/endpoint_carrier.rs#L3197) |
| `index_unverified_and_archived` | `Vec::new` | [2264](../../src/endpoint_carrier.rs#L2264) | external-constructor-callback-or-unresolved |
| `index_unverified_and_archived` | `self.inner.root.join("threads").join` | [2268](../../src/endpoint_carrier.rs#L2268), [2275](../../src/endpoint_carrier.rs#L2275) | receiver-type-required |
| `index_unverified_and_archived` | `self.inner.root.join` | [2268](../../src/endpoint_carrier.rs#L2268), [2275](../../src/endpoint_carrier.rs#L2275), [2281](../../src/endpoint_carrier.rs#L2281), [2292](../../src/endpoint_carrier.rs#L2292) | receiver-type-required |
| `index_unverified_and_archived` | `self.examine` | [2269](../../src/endpoint_carrier.rs#L2269), [2276](../../src/endpoint_carrier.rs#L2276), [2293](../../src/endpoint_carrier.rs#L2293) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::examine](../../src/endpoint_carrier.rs#L2303) |
| `index_unverified_and_archived` | `self.inner.requests.lookup(rpc_id).is_some` | [2270](../../src/endpoint_carrier.rs#L2270), [2277](../../src/endpoint_carrier.rs#L2277), [2294](../../src/endpoint_carrier.rs#L2294) | receiver-type-required |
| `index_unverified_and_archived` | `self.inner.requests.lookup` | [2270](../../src/endpoint_carrier.rs#L2270), [2277](../../src/endpoint_carrier.rs#L2277), [2294](../../src/endpoint_carrier.rs#L2294) | receiver-type-required |
| `index_unverified_and_archived` | `fs::read_dir` | [2281](../../src/endpoint_carrier.rs#L2281) | external-constructor-callback-or-unresolved |
| `index_unverified_and_archived` | `entries             .flatten()             .filter(&#124;entry&#124; entry.file_type().is_ok_and(&#124;kind&#124; kind.is_dir()))             .map(&#124;entry&#124; entry.file_name().to_string_lossy().into_owned())             .filter(&#124;name&#124; endpoint::validate_session_id(name).is_ok())             .collect::<Vec<_>>` | [2284](../../src/endpoint_carrier.rs#L2284) | receiver-type-required |
| `index_unverified_and_archived` | `entries             .flatten()             .filter(&#124;entry&#124; entry.file_type().is_ok_and(&#124;kind&#124; kind.is_dir()))             .map(&#124;entry&#124; entry.file_name().to_string_lossy().into_owned())             .filter` | [2284](../../src/endpoint_carrier.rs#L2284) | receiver-type-required |
| `index_unverified_and_archived` | `entries             .flatten()             .filter(&#124;entry&#124; entry.file_type().is_ok_and(&#124;kind&#124; kind.is_dir()))             .map` | [2284](../../src/endpoint_carrier.rs#L2284) | receiver-type-required |
| `index_unverified_and_archived` | `entries             .flatten()             .filter` | [2284](../../src/endpoint_carrier.rs#L2284) | receiver-type-required |
| `index_unverified_and_archived` | `entries             .flatten` | [2284](../../src/endpoint_carrier.rs#L2284) | receiver-type-required |
| `index_unverified_and_archived` | `entry.file_type().is_ok_and` | [2286](../../src/endpoint_carrier.rs#L2286) | receiver-type-required |
| `index_unverified_and_archived` | `entry.file_type` | [2286](../../src/endpoint_carrier.rs#L2286) | receiver-type-required |
| `index_unverified_and_archived` | `kind.is_dir` | [2286](../../src/endpoint_carrier.rs#L2286) | receiver-type-required |
| `index_unverified_and_archived` | `entry.file_name().to_string_lossy().into_owned` | [2287](../../src/endpoint_carrier.rs#L2287) | receiver-type-required |
| `index_unverified_and_archived` | `entry.file_name().to_string_lossy` | [2287](../../src/endpoint_carrier.rs#L2287) | receiver-type-required |
| `index_unverified_and_archived` | `entry.file_name` | [2287](../../src/endpoint_carrier.rs#L2287) | receiver-type-required |
| `index_unverified_and_archived` | `endpoint::validate_session_id(name).is_ok` | [2288](../../src/endpoint_carrier.rs#L2288) | receiver-type-required |
| `index_unverified_and_archived` | `endpoint::validate_session_id` | [2288](../../src/endpoint_carrier.rs#L2288) | [endpoint::types::validate_session_id](../../../endpoint/src/types.rs#L130) |
| `index_unverified_and_archived` | `archived.sort` | [2290](../../src/endpoint_carrier.rs#L2290) | receiver-type-required |
| `index_unverified_and_archived` | `self.inner.root.join("archive").join` | [2292](../../src/endpoint_carrier.rs#L2292) | receiver-type-required |
| `examine` | `ledger_signature` | [2304](../../src/endpoint_carrier.rs#L2304) | [tekes-supervisor::request_index::ledger_signature](../../src/request_index.rs#L192) |
| `examine` | `session.to_owned` | [2312](../../src/endpoint_carrier.rs#L2312) | receiver-type-required |
| `examine` | `self.inner.requests.examined` | [2314](../../src/endpoint_carrier.rs#L2314) | receiver-type-required |
| `examine` | `children_may_hold_requests` | [2318](../../src/endpoint_carrier.rs#L2318) | [tekes-supervisor::request_index::children_may_hold_requests](../../src/request_index.rs#L227) |
| `examine` | `may_hold_requests` | [2320](../../src/endpoint_carrier.rs#L2320) | [tekes-supervisor::request_index::may_hold_requests](../../src/request_index.rs#L235) |
| `examine` | `self.fold_into_index` | [2323](../../src/endpoint_carrier.rs#L2323) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::fold_into_index](../../src/endpoint_carrier.rs#L2329) |
| `examine` | `self.inner.requests.note_examined` | [2325](../../src/endpoint_carrier.rs#L2325) | receiver-type-required |
| `fold_into_index` | `self.inner.root.join(area).join` | [2331](../../src/endpoint_carrier.rs#L2331) | receiver-type-required |
| `fold_into_index` | `self.inner.root.join` | [2331](../../src/endpoint_carrier.rs#L2331) | receiver-type-required |
| `fold_into_index` | `session_requests_mode` | [2332](../../src/endpoint_carrier.rs#L2332) | [tekes-supervisor::endpoint_carrier::session_requests_mode](../../src/endpoint_carrier.rs#L3552) |
| `fold_into_index` | `self.inner.requests.insert` | [2335](../../src/endpoint_carrier.rs#L2335) | receiver-type-required |
| `fold_into_index` | `state.request.source_line.as_deref` | [2337](../../src/endpoint_carrier.rs#L2337) | receiver-type-required |
| `fold_into_index` | `states.is_empty` | [2343](../../src/endpoint_carrier.rs#L2343) | receiver-type-required |
| `verify_session_carrier` | `self.session_authority` | [2357](../../src/endpoint_carrier.rs#L2357) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::session_authority](../../src/endpoint_carrier.rs#L1242) |
| `verify_session_carrier` | `Ok` | [2358](../../src/endpoint_carrier.rs#L2358), [2361](../../src/endpoint_carrier.rs#L2361), [2367](../../src/endpoint_carrier.rs#L2367) | external-constructor-callback-or-unresolved |
| `verify_session_carrier` | `authority.ensure_verified` | [2360](../../src/endpoint_carrier.rs#L2360) | receiver-type-required |
| `verify_session_carrier` | `Err` | [2363](../../src/endpoint_carrier.rs#L2363) | external-constructor-callback-or-unresolved |
| `verify_session_carrier` | `ProductionCarrierError::Quarantined` | [2363](../../src/endpoint_carrier.rs#L2363) | external-constructor-callback-or-unresolved |
| `verify_session` | `self.verify_session_carrier(session_id)             .map_err` | [2373](../../src/endpoint_carrier.rs#L2373) | receiver-type-required |
| `verify_session` | `self.verify_session_carrier` | [2373](../../src/endpoint_carrier.rs#L2373) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::verify_session_carrier](../../src/endpoint_carrier.rs#L2353) |
| `open_mux_journal` | `self.claim_journal` | [2383](../../src/endpoint_carrier.rs#L2383) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::claim_journal](../../src/endpoint_carrier.rs#L1459) |
| `open_mux_journal` | `self.verify_session_carrier` | [2384](../../src/endpoint_carrier.rs#L2384) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::verify_session_carrier](../../src/endpoint_carrier.rs#L2353) |
| `open_mux_journal` | `self                     .open_legacy_journal(generation, address, max_messages, lease)                     .map_err` | [2388](../../src/endpoint_carrier.rs#L2388) | receiver-type-required |
| `open_mux_journal` | `self                     .open_legacy_journal` | [2388](../../src/endpoint_carrier.rs#L2388) | receiver-type-required |
| `open_mux_journal` | `Err` | [2392](../../src/endpoint_carrier.rs#L2392) | external-constructor-callback-or-unresolved |
| `open_mux_journal` | `self.session_authority` | [2397](../../src/endpoint_carrier.rs#L2397) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::session_authority](../../src/endpoint_carrier.rs#L1242) |
| `open_mux_journal` | `authority                 .reconcile_projection(&address.session_id)                 .map_err` | [2398](../../src/endpoint_carrier.rs#L2398) | receiver-type-required |
| `open_mux_journal` | `authority                 .reconcile_projection` | [2398](../../src/endpoint_carrier.rs#L2398) | receiver-type-required |
| `open_mux_journal` | `ProductionCarrierError::Lifecycle` | [2401](../../src/endpoint_carrier.rs#L2401), [2421](../../src/endpoint_carrier.rs#L2421), [2428](../../src/endpoint_carrier.rs#L2428) | external-constructor-callback-or-unresolved |
| `open_mux_journal` | `load_mux_journal` | [2407](../../src/endpoint_carrier.rs#L2407) | [tekes-supervisor::endpoint_carrier::load_mux_journal](../../src/endpoint_carrier.rs#L3210) |
| `open_mux_journal` | `self.next_rpc_id` | [2408](../../src/endpoint_carrier.rs#L2408) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::next_rpc_id](../../src/endpoint_carrier.rs#L1781) |
| `open_mux_journal` | `AllSessionMux::open` | [2409](../../src/endpoint_carrier.rs#L2409) | [endpoint::all_session::AllSessionMux::open](../../../endpoint/src/all_session.rs#L27) |
| `open_mux_journal` | `mux             .baselines()             .first()             .ok_or_else` | [2417](../../src/endpoint_carrier.rs#L2417) | receiver-type-required |
| `open_mux_journal` | `mux             .baselines()             .first` | [2417](../../src/endpoint_carrier.rs#L2417) | receiver-type-required |
| `open_mux_journal` | `mux             .baselines` | [2417](../../src/endpoint_carrier.rs#L2417) | receiver-type-required |
| `open_mux_journal` | `"journal follow did not establish a baseline".to_owned` | [2422](../../src/endpoint_carrier.rs#L2422) | receiver-type-required |
| `open_mux_journal` | `endpoint::frozen_history_page(&journal, through_sequence, None, max_messages)                 .map_err` | [2427](../../src/endpoint_carrier.rs#L2427) | receiver-type-required |
| `open_mux_journal` | `endpoint::frozen_history_page` | [2427](../../src/endpoint_carrier.rs#L2427) | [endpoint::mux::frozen_history_page](../../../endpoint/src/mux.rs#L713) |
| `open_mux_journal` | `error.to_string` | [2428](../../src/endpoint_carrier.rs#L2428) | receiver-type-required |
| `open_mux_journal` | `endpoint::NativeEndpoint::open(&self.inner.root)?             .hydrate_historical_submissions` | [2429](../../src/endpoint_carrier.rs#L2429) | receiver-type-required |
| `open_mux_journal` | `endpoint::NativeEndpoint::open` | [2429](../../src/endpoint_carrier.rs#L2429) | [endpoint::service::NativeEndpoint::open](../../../endpoint/src/service.rs#L335) |
| `open_mux_journal` | `self.snapshot_projections` | [2432](../../src/endpoint_carrier.rs#L2432) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::snapshot_projections](../../src/endpoint_carrier.rs#L2480) |
| `open_mux_journal` | `mux.into_stream` | [2433](../../src/endpoint_carrier.rs#L2433) | receiver-type-required |
| `open_mux_journal` | `VecDeque::from` | [2437](../../src/endpoint_carrier.rs#L2437) | external-constructor-callback-or-unresolved |
| `open_mux_journal` | `address.clone` | [2441](../../src/endpoint_carrier.rs#L2441), [2453](../../src/endpoint_carrier.rs#L2453) | receiver-type-required |
| `open_mux_journal` | `pending.extend` | [2448](../../src/endpoint_carrier.rs#L2448) | receiver-type-required |
| `open_mux_journal` | `replay                 .into_iter()                 .map` | [2449](../../src/endpoint_carrier.rs#L2449) | receiver-type-required |
| `open_mux_journal` | `replay                 .into_iter` | [2449](../../src/endpoint_carrier.rs#L2449) | receiver-type-required |
| `open_mux_journal` | `Ok` | [2459](../../src/endpoint_carrier.rs#L2459) | external-constructor-callback-or-unresolved |
| `open_mux_journal` | `Box::new` | [2459](../../src/endpoint_carrier.rs#L2459) | external-constructor-callback-or-unresolved |
| `open_mux_journal` | `Some` | [2460](../../src/endpoint_carrier.rs#L2460), [2465](../../src/endpoint_carrier.rs#L2465) | external-constructor-callback-or-unresolved |
| `open_mux_journal` | `self.clone` | [2461](../../src/endpoint_carrier.rs#L2461) | receiver-type-required |
| `open_mux_journal` | `ProductionStreamKind::Journal` | [2463](../../src/endpoint_carrier.rs#L2463) | external-constructor-callback-or-unresolved |
| `snapshot_projections` | `self             .inner             .controls             .lock()             .map_err(&#124;_&#124; poisoned())?             .get(session_id)             .cloned` | [2485](../../src/endpoint_carrier.rs#L2485) | receiver-type-required |
| `snapshot_projections` | `self             .inner             .controls             .lock()             .map_err(&#124;_&#124; poisoned())?             .get` | [2485](../../src/endpoint_carrier.rs#L2485) | receiver-type-required |
| `snapshot_projections` | `self             .inner             .controls             .lock()             .map_err` | [2485](../../src/endpoint_carrier.rs#L2485) | receiver-type-required |
| `snapshot_projections` | `self             .inner             .controls             .lock` | [2485](../../src/endpoint_carrier.rs#L2485) | receiver-type-required |
| `snapshot_projections` | `poisoned` | [2489](../../src/endpoint_carrier.rs#L2489) | [tekes-supervisor::endpoint_carrier::poisoned](../../src/endpoint_carrier.rs#L3808) |
| `snapshot_projections` | `cached.or_else` | [2492](../../src/endpoint_carrier.rs#L2492) | receiver-type-required |
| `snapshot_projections` | `crate::context_usage::saved_control_item` | [2493](../../src/endpoint_carrier.rs#L2493) | [tekes-supervisor::context_usage::saved_control_item](../../src/context_usage.rs#L72) |
| `snapshot_projections` | `self.inner.root.join("threads").join` | [2494](../../src/endpoint_carrier.rs#L2494) | receiver-type-required |
| `snapshot_projections` | `self.inner.root.join` | [2494](../../src/endpoint_carrier.rs#L2494) | receiver-type-required |
| `snapshot_projections` | `Vec::new` | [2500](../../src/endpoint_carrier.rs#L2500) | external-constructor-callback-or-unresolved |
| `snapshot_projections` | `serde_json::from_slice` | [2502](../../src/endpoint_carrier.rs#L2502) | external-constructor-callback-or-unresolved |
| `snapshot_projections` | `item.projections.canonical_bytes` | [2502](../../src/endpoint_carrier.rs#L2502) | receiver-type-required |
| `snapshot_projections` | `known["asOfSeq"].as_i64().unwrap_or` | [2507](../../src/endpoint_carrier.rs#L2507) | receiver-type-required |
| `snapshot_projections` | `known["asOfSeq"].as_i64` | [2507](../../src/endpoint_carrier.rs#L2507) | receiver-type-required |
| `snapshot_projections` | `true_sequence.min` | [2508](../../src/endpoint_carrier.rs#L2508) | receiver-type-required |
| `snapshot_projections` | `known["values"].is_object` | [2509](../../src/endpoint_carrier.rs#L2509) | receiver-type-required |
| `snapshot_projections` | `known["values"].clone` | [2510](../../src/endpoint_carrier.rs#L2510) | receiver-type-required |
| `snapshot_projections` | `u64::try_from` | [2513](../../src/endpoint_carrier.rs#L2513) | external-constructor-callback-or-unresolved |
| `snapshot_projections` | `values.get` | [2516](../../src/endpoint_carrier.rs#L2516) | receiver-type-required |
| `snapshot_projections` | `replay.push` | [2517](../../src/endpoint_carrier.rs#L2517) | receiver-type-required |
| `snapshot_projections` | `key.to_owned` | [2518](../../src/endpoint_carrier.rs#L2518) | receiver-type-required |
| `snapshot_projections` | `IJsonValue::parse` | [2519](../../src/endpoint_carrier.rs#L2519), [2527](../../src/endpoint_carrier.rs#L2527) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `snapshot_projections` | `serde_json::to_vec` | [2519](../../src/endpoint_carrier.rs#L2519), [2527](../../src/endpoint_carrier.rs#L2527) | external-constructor-callback-or-unresolved |
| `snapshot_projections` | `Ok` | [2526](../../src/endpoint_carrier.rs#L2526) | external-constructor-callback-or-unresolved |
| `open_mux` | `Err` | [2541](../../src/endpoint_carrier.rs#L2541), [2550](../../src/endpoint_carrier.rs#L2550) | external-constructor-callback-or-unresolved |
| `open_mux` | `ProductionCarrierError::Lifecycle` | [2541](../../src/endpoint_carrier.rs#L2541), [2550](../../src/endpoint_carrier.rs#L2550) | external-constructor-callback-or-unresolved |
| `open_mux` | `"V3 generation must be positive".to_owned` | [2542](../../src/endpoint_carrier.rs#L2542) | receiver-type-required |
| `open_mux` | `self.open_mux_journal` | [2549](../../src/endpoint_carrier.rs#L2549) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::open_mux_journal](../../src/endpoint_carrier.rs#L2377) |
| `open_mux` | `"workspace streams are not supported".into` | [2551](../../src/endpoint_carrier.rs#L2551) | receiver-type-required |
| `open_mux` | `self.open_host` | [2556](../../src/endpoint_carrier.rs#L2556) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::open_host](../../src/endpoint_carrier.rs#L1762) |
| `open_mux` | `self.inventory_baseline` | [2557](../../src/endpoint_carrier.rs#L2557) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::inventory_baseline](../../src/endpoint_carrier.rs#L1951) |
| `open_mux` | `Ok` | [2561](../../src/endpoint_carrier.rs#L2561), [2576](../../src/endpoint_carrier.rs#L2576), [2589](../../src/endpoint_carrier.rs#L2589) | external-constructor-callback-or-unresolved |
| `open_mux` | `Box::new` | [2561](../../src/endpoint_carrier.rs#L2561), [2576](../../src/endpoint_carrier.rs#L2576), [2589](../../src/endpoint_carrier.rs#L2589) | external-constructor-callback-or-unresolved |
| `open_mux` | `self.clone` | [2563](../../src/endpoint_carrier.rs#L2563), [2578](../../src/endpoint_carrier.rs#L2578), [2591](../../src/endpoint_carrier.rs#L2591) | receiver-type-required |
| `open_mux` | `items                             .iter()                             .cloned()                             .map(&#124;item&#124; (item.session_id.clone(), item))                             .collect` | [2566](../../src/endpoint_carrier.rs#L2566) | receiver-type-required |
| `open_mux` | `items                             .iter()                             .cloned()                             .map` | [2566](../../src/endpoint_carrier.rs#L2566), [2594](../../src/endpoint_carrier.rs#L2594) | receiver-type-required |
| `open_mux` | `items                             .iter()                             .cloned` | [2566](../../src/endpoint_carrier.rs#L2566), [2594](../../src/endpoint_carrier.rs#L2594) | receiver-type-required |
| `open_mux` | `items                             .iter` | [2566](../../src/endpoint_carrier.rs#L2566), [2594](../../src/endpoint_carrier.rs#L2594) | receiver-type-required |
| `open_mux` | `item.session_id.clone` | [2569](../../src/endpoint_carrier.rs#L2569) | receiver-type-required |
| `open_mux` | `[baseline].into_iter().collect` | [2572](../../src/endpoint_carrier.rs#L2572), [2600](../../src/endpoint_carrier.rs#L2600) | receiver-type-required |
| `open_mux` | `[baseline].into_iter` | [2572](../../src/endpoint_carrier.rs#L2572), [2600](../../src/endpoint_carrier.rs#L2600) | receiver-type-required |
| `open_mux` | `Some` | [2573](../../src/endpoint_carrier.rs#L2573), [2582](../../src/endpoint_carrier.rs#L2582), [2601](../../src/endpoint_carrier.rs#L2601) | external-constructor-callback-or-unresolved |
| `open_mux` | `[self.control_baseline(generation)?].into_iter().collect` | [2581](../../src/endpoint_carrier.rs#L2581) | receiver-type-required |
| `open_mux` | `[self.control_baseline(generation)?].into_iter` | [2581](../../src/endpoint_carrier.rs#L2581) | receiver-type-required |
| `open_mux` | `self.control_baseline` | [2581](../../src/endpoint_carrier.rs#L2581) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::control_baseline](../../src/endpoint_carrier.rs#L1995) |
| `open_mux` | `self.open_legacy_mux` | [2582](../../src/endpoint_carrier.rs#L2582), [2601](../../src/endpoint_carrier.rs#L2601) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::open_legacy_mux](../../src/endpoint_carrier.rs#L1743) |
| `open_mux` | `self.actionables_baseline` | [2585](../../src/endpoint_carrier.rs#L2585) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::actionables_baseline](../../src/endpoint_carrier.rs#L2131) |
| `open_mux` | `items                             .iter()                             .cloned()                             .map(&#124;item&#124; (item.id.clone(), item))                             .collect` | [2594](../../src/endpoint_carrier.rs#L2594) | receiver-type-required |
| `open_mux` | `item.id.clone` | [2597](../../src/endpoint_carrier.rs#L2597) | receiver-type-required |
| `mux_journal_page` | `Err` | [2619](../../src/endpoint_carrier.rs#L2619) | external-constructor-callback-or-unresolved |
| `mux_journal_page` | `ProductionCarrierError::Lifecycle` | [2619](../../src/endpoint_carrier.rs#L2619), [2633](../../src/endpoint_carrier.rs#L2633), [2646](../../src/endpoint_carrier.rs#L2646) | external-constructor-callback-or-unresolved |
| `mux_journal_page` | `"expected a V3 journal-page request".to_owned` | [2620](../../src/endpoint_carrier.rs#L2620) | receiver-type-required |
| `mux_journal_page` | `self.legacy_journal_page` | [2624](../../src/endpoint_carrier.rs#L2624) | receiver-type-required |
| `mux_journal_page` | `Ok` | [2626](../../src/endpoint_carrier.rs#L2626), [2649](../../src/endpoint_carrier.rs#L2649) | external-constructor-callback-or-unresolved |
| `mux_journal_page` | `self.verify_session_carrier` | [2628](../../src/endpoint_carrier.rs#L2628) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::verify_session_carrier](../../src/endpoint_carrier.rs#L2353) |
| `mux_journal_page` | `self.session_authority` | [2629](../../src/endpoint_carrier.rs#L2629) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::session_authority](../../src/endpoint_carrier.rs#L1242) |
| `mux_journal_page` | `authority                 .verify_journal_for_page(&address.session_id)                 .map_err` | [2630](../../src/endpoint_carrier.rs#L2630) | receiver-type-required |
| `mux_journal_page` | `authority                 .verify_journal_for_page` | [2630](../../src/endpoint_carrier.rs#L2630) | receiver-type-required |
| `mux_journal_page` | `load_mux_journal` | [2639](../../src/endpoint_carrier.rs#L2639) | [tekes-supervisor::endpoint_carrier::load_mux_journal](../../src/endpoint_carrier.rs#L3210) |
| `mux_journal_page` | `endpoint::frozen_history_page(             &journal,             through_sequence,             before_sequence,             max_messages,         )         .map_err` | [2640](../../src/endpoint_carrier.rs#L2640) | receiver-type-required |
| `mux_journal_page` | `endpoint::frozen_history_page` | [2640](../../src/endpoint_carrier.rs#L2640) | [endpoint::mux::frozen_history_page](../../../endpoint/src/mux.rs#L713) |
| `mux_journal_page` | `error.to_string` | [2646](../../src/endpoint_carrier.rs#L2646) | receiver-type-required |
| `mux_journal_page` | `endpoint::NativeEndpoint::open(&self.inner.root)?             .hydrate_historical_submissions` | [2647](../../src/endpoint_carrier.rs#L2647) | receiver-type-required |
| `mux_journal_page` | `endpoint::NativeEndpoint::open` | [2647](../../src/endpoint_carrier.rs#L2647) | [endpoint::service::NativeEndpoint::open](../../../endpoint/src/service.rs#L335) |
| `map_source` | `Ok` | [2686](../../src/endpoint_carrier.rs#L2686), [2713](../../src/endpoint_carrier.rs#L2713), [2716](../../src/endpoint_carrier.rs#L2716), [2763](../../src/endpoint_carrier.rs#L2763), [2765](../../src/endpoint_carrier.rs#L2765), [2777](../../src/endpoint_carrier.rs#L2777), [2787](../../src/endpoint_carrier.rs#L2787), [2799](../../src/endpoint_carrier.rs#L2799), [2807](../../src/endpoint_carrier.rs#L2807), [2814](../../src/endpoint_carrier.rs#L2814), [2822](../../src/endpoint_carrier.rs#L2822), [2825](../../src/endpoint_carrier.rs#L2825), [2874](../../src/endpoint_carrier.rs#L2874), [2876](../../src/endpoint_carrier.rs#L2876) | external-constructor-callback-or-unresolved |
| `map_source` | `serde_json::from_slice` | [2688](../../src/endpoint_carrier.rs#L2688), [2770](../../src/endpoint_carrier.rs#L2770), [2812](../../src/endpoint_carrier.rs#L2812), [2834](../../src/endpoint_carrier.rs#L2834) | external-constructor-callback-or-unresolved |
| `map_source` | `envelope.payload.canonical_bytes` | [2688](../../src/endpoint_carrier.rs#L2688), [2770](../../src/endpoint_carrier.rs#L2770), [2812](../../src/endpoint_carrier.rs#L2812), [2834](../../src/endpoint_carrier.rs#L2834) | receiver-type-required |
| `map_source` | `value                     .get("type")                     .and_then(Value::as_str)                     .unwrap_or_default` | [2689](../../src/endpoint_carrier.rs#L2689) | receiver-type-required |
| `map_source` | `value                     .get("type")                     .and_then` | [2689](../../src/endpoint_carrier.rs#L2689) | receiver-type-required |
| `map_source` | `value                     .get` | [2689](../../src/endpoint_carrier.rs#L2689) | receiver-type-required |
| `map_source` | `value.get("sessionId").and_then` | [2704](../../src/endpoint_carrier.rs#L2704) | receiver-type-required |
| `map_source` | `value.get` | [2704](../../src/endpoint_carrier.rs#L2704) | receiver-type-required |
| `map_source` | `Some` | [2707](../../src/endpoint_carrier.rs#L2707), [2716](../../src/endpoint_carrier.rs#L2716), [2753](../../src/endpoint_carrier.rs#L2753), [2777](../../src/endpoint_carrier.rs#L2777), [2787](../../src/endpoint_carrier.rs#L2787), [2799](../../src/endpoint_carrier.rs#L2799), [2864](../../src/endpoint_carrier.rs#L2864) | external-constructor-callback-or-unresolved |
| `map_source` | `self.owner.inventory_row` | [2709](../../src/endpoint_carrier.rs#L2709) | receiver-type-required |
| `map_source` | `items.get` | [2712](../../src/endpoint_carrier.rs#L2712), [2753](../../src/endpoint_carrier.rs#L2753), [2864](../../src/endpoint_carrier.rs#L2864) | receiver-type-required |
| `map_source` | `row.as_ref` | [2712](../../src/endpoint_carrier.rs#L2712) | receiver-type-required |
| `map_source` | `items.insert` | [2718](../../src/endpoint_carrier.rs#L2718) | receiver-type-required |
| `map_source` | `id.to_owned` | [2718](../../src/endpoint_carrier.rs#L2718), [2728](../../src/endpoint_carrier.rs#L2728) | receiver-type-required |
| `map_source` | `session.clone` | [2718](../../src/endpoint_carrier.rs#L2718), [2756](../../src/endpoint_carrier.rs#L2756) | receiver-type-required |
| `map_source` | `items.remove` | [2725](../../src/endpoint_carrier.rs#L2725) | receiver-type-required |
| `map_source` | `self.owner.inventory_baseline` | [2737](../../src/endpoint_carrier.rs#L2737) | receiver-type-required |
| `map_source` | `next_items                         .into_iter()                         .map(&#124;item&#124; (item.session_id.clone(), item))                         .collect::<BTreeMap<_, _>>` | [2741](../../src/endpoint_carrier.rs#L2741) | receiver-type-required |
| `map_source` | `next_items                         .into_iter()                         .map` | [2741](../../src/endpoint_carrier.rs#L2741), [2849](../../src/endpoint_carrier.rs#L2849) | receiver-type-required |
| `map_source` | `next_items                         .into_iter` | [2741](../../src/endpoint_carrier.rs#L2741), [2849](../../src/endpoint_carrier.rs#L2849) | receiver-type-required |
| `map_source` | `item.session_id.clone` | [2743](../../src/endpoint_carrier.rs#L2743) | receiver-type-required |
| `map_source` | `VecDeque::new` | [2745](../../src/endpoint_carrier.rs#L2745), [2853](../../src/endpoint_carrier.rs#L2853) | external-constructor-callback-or-unresolved |
| `map_source` | `items.keys().filter` | [2746](../../src/endpoint_carrier.rs#L2746) | receiver-type-required |
| `map_source` | `items.keys` | [2746](../../src/endpoint_carrier.rs#L2746) | receiver-type-required |
| `map_source` | `next_items.contains_key` | [2746](../../src/endpoint_carrier.rs#L2746) | receiver-type-required |
| `map_source` | `deltas.push_back` | [2747](../../src/endpoint_carrier.rs#L2747), [2754](../../src/endpoint_carrier.rs#L2754), [2856](../../src/endpoint_carrier.rs#L2856), [2865](../../src/endpoint_carrier.rs#L2865) | receiver-type-required |
| `map_source` | `id.clone` | [2749](../../src/endpoint_carrier.rs#L2749), [2858](../../src/endpoint_carrier.rs#L2858) | receiver-type-required |
| `map_source` | `deltas.pop_front` | [2761](../../src/endpoint_carrier.rs#L2761), [2872](../../src/endpoint_carrier.rs#L2872) | receiver-type-required |
| `map_source` | `self.pending.extend` | [2762](../../src/endpoint_carrier.rs#L2762), [2873](../../src/endpoint_carrier.rs#L2873) | receiver-type-required |
| `map_source` | `address.clone` | [2779](../../src/endpoint_carrier.rs#L2779), [2789](../../src/endpoint_carrier.rs#L2789), [2801](../../src/endpoint_carrier.rs#L2801) | receiver-type-required |
| `map_source` | `frame.session_id` | [2813](../../src/endpoint_carrier.rs#L2813) | receiver-type-required |
| `map_source` | `self.owner.inner.controls.lock().map_err` | [2824](../../src/endpoint_carrier.rs#L2824) | receiver-type-required |
| `map_source` | `self.owner.inner.controls.lock` | [2824](../../src/endpoint_carrier.rs#L2824) | receiver-type-required |
| `map_source` | `poisoned` | [2824](../../src/endpoint_carrier.rs#L2824) | [tekes-supervisor::endpoint_carrier::poisoned](../../src/endpoint_carrier.rs#L3808) |
| `map_source` | `controls.get(session_id).cloned().map` | [2825](../../src/endpoint_carrier.rs#L2825) | receiver-type-required |
| `map_source` | `controls.get(session_id).cloned` | [2825](../../src/endpoint_carrier.rs#L2825) | receiver-type-required |
| `map_source` | `controls.get` | [2825](../../src/endpoint_carrier.rs#L2825) | receiver-type-required |
| `map_source` | `self.owner.actionables_baseline` | [2842](../../src/endpoint_carrier.rs#L2842) | receiver-type-required |
| `map_source` | `next_items                         .into_iter()                         .map(&#124;item&#124; (item.id.clone(), item))                         .collect` | [2849](../../src/endpoint_carrier.rs#L2849) | receiver-type-required |
| `map_source` | `item.id.clone` | [2851](../../src/endpoint_carrier.rs#L2851) | receiver-type-required |
| `map_source` | `items.iter` | [2854](../../src/endpoint_carrier.rs#L2854) | receiver-type-required |
| `map_source` | `next.contains_key` | [2855](../../src/endpoint_carrier.rs#L2855) | receiver-type-required |
| `map_source` | `actionable.clone` | [2867](../../src/endpoint_carrier.rs#L2867) | receiver-type-required |
| `recv` | `Box::pin` | [2885](../../src/endpoint_carrier.rs#L2885) | external-constructor-callback-or-unresolved |
| `recv` | `self.pending.pop_front` | [2886](../../src/endpoint_carrier.rs#L2886) | receiver-type-required |
| `recv` | `Some` | [2887](../../src/endpoint_carrier.rs#L2887), [2898](../../src/endpoint_carrier.rs#L2898), [2901](../../src/endpoint_carrier.rs#L2901), [2903](../../src/endpoint_carrier.rs#L2903) | external-constructor-callback-or-unresolved |
| `recv` | `Ok` | [2887](../../src/endpoint_carrier.rs#L2887), [2901](../../src/endpoint_carrier.rs#L2901) | external-constructor-callback-or-unresolved |
| `recv` | `std::future::pending` | [2892](../../src/endpoint_carrier.rs#L2892) | external-constructor-callback-or-unresolved |
| `recv` | `self.source.as_mut` | [2895](../../src/endpoint_carrier.rs#L2895) | receiver-type-required |
| `recv` | `source.recv` | [2896](../../src/endpoint_carrier.rs#L2896) | receiver-type-required |
| `recv` | `Err` | [2898](../../src/endpoint_carrier.rs#L2898), [2903](../../src/endpoint_carrier.rs#L2903) | external-constructor-callback-or-unresolved |
| `recv` | `self.map_source` | [2900](../../src/endpoint_carrier.rs#L2900) | receiver-type-required |
| `recv` | `StreamFailure::internal` | [2903](../../src/endpoint_carrier.rs#L2903) | [endpoint::host::StreamFailure::internal](../../../endpoint/src/host.rs#L317) |
| `recv` | `error.to_string` | [2903](../../src/endpoint_carrier.rs#L2903) | receiver-type-required |
| `open_stream` | `Box::pin` | [2915](../../src/endpoint_carrier.rs#L2915) | external-constructor-callback-or-unresolved |
| `open_stream` | `std::future::ready` | [2915](../../src/endpoint_carrier.rs#L2915) | external-constructor-callback-or-unresolved |
| `open_stream` | `self.open_legacy_mux().map_err` | [2916](../../src/endpoint_carrier.rs#L2916) | receiver-type-required |
| `open_stream` | `self.open_legacy_mux` | [2916](../../src/endpoint_carrier.rs#L2916) | receiver-type-required |
| `open_stream` | `self.open_host().map_err` | [2917](../../src/endpoint_carrier.rs#L2917) | receiver-type-required |
| `open_stream` | `self.open_host` | [2917](../../src/endpoint_carrier.rs#L2917) | receiver-type-required |
| `stream_error` | `Ok` | [2933](../../src/endpoint_carrier.rs#L2933) | external-constructor-callback-or-unresolved |
| `stream_error` | `"server-request".to_owned` | [2934](../../src/endpoint_carrier.rs#L2934) | receiver-type-required |
| `stream_error` | `self.next_rpc_id` | [2935](../../src/endpoint_carrier.rs#L2935) | receiver-type-required |
| `stream_error` | `"stream/error".to_owned` | [2936](../../src/endpoint_carrier.rs#L2936) | receiver-type-required |
| `stream_error` | `IJsonValue::parse(                 &serde_json::to_vec(&json!({                     "type":"stream/error",                     "error":{"code":code.code(),"message":message,"details":{}}                 }))                 .map_err(internal)?,             )             .map_err` | [2937](../../src/endpoint_carrier.rs#L2937) | receiver-type-required |
| `stream_error` | `IJsonValue::parse` | [2937](../../src/endpoint_carrier.rs#L2937) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `stream_error` | `serde_json::to_vec(&json!({                     "type":"stream/error",                     "error":{"code":code.code(),"message":message,"details":{}}                 }))                 .map_err` | [2938](../../src/endpoint_carrier.rs#L2938) | receiver-type-required |
| `stream_error` | `serde_json::to_vec` | [2938](../../src/endpoint_carrier.rs#L2938) | external-constructor-callback-or-unresolved |
| `mux_description` | `self.inner.description.validate().map_err` | [2949](../../src/endpoint_carrier.rs#L2949) | receiver-type-required |
| `mux_description` | `self.inner.description.validate` | [2949](../../src/endpoint_carrier.rs#L2949) | receiver-type-required |
| `mux_description` | `HostFailure::Protocol` | [2950](../../src/endpoint_carrier.rs#L2950) | external-constructor-callback-or-unresolved |
| `mux_description` | `Ok` | [2952](../../src/endpoint_carrier.rs#L2952) | external-constructor-callback-or-unresolved |
| `mux_description` | `self.inner.description.clone` | [2952](../../src/endpoint_carrier.rs#L2952) | receiver-type-required |
| `open_mux_stream` | `Box::pin` | [2960](../../src/endpoint_carrier.rs#L2960) | external-constructor-callback-or-unresolved |
| `open_mux_stream` | `std::future::ready` | [2960](../../src/endpoint_carrier.rs#L2960) | external-constructor-callback-or-unresolved |
| `open_mux_stream` | `self.open_mux(generation, target).map_err` | [2961](../../src/endpoint_carrier.rs#L2961) | receiver-type-required |
| `open_mux_stream` | `self.open_mux` | [2961](../../src/endpoint_carrier.rs#L2961) | receiver-type-required |
| `journal_page` | `Box::pin` | [2969](../../src/endpoint_carrier.rs#L2969) | external-constructor-callback-or-unresolved |
| `journal_page` | `std::future::ready` | [2969](../../src/endpoint_carrier.rs#L2969) | external-constructor-callback-or-unresolved |
| `journal_page` | `self.mux_journal_page(request).map_err` | [2970](../../src/endpoint_carrier.rs#L2970) | receiver-type-required |
| `journal_page` | `self.mux_journal_page` | [2970](../../src/endpoint_carrier.rs#L2970) | receiver-type-required |
| `recv` | `self.receiver.recv` | [2989](../../src/endpoint_carrier.rs#L2989) | receiver-type-required |
| `drop` | `handle.close` | [2997](../../src/endpoint_carrier.rs#L2997) | receiver-type-required |
| `drop` | `queue.close` | [3000](../../src/endpoint_carrier.rs#L3000) | receiver-type-required |
| `capabilities` | `self.unary.capabilities` | [3020](../../src/endpoint_carrier.rs#L3020) | receiver-type-required |
| `extension_capabilities` | `self.unary.extension_capabilities` | [3024](../../src/endpoint_carrier.rs#L3024) | receiver-type-required |
| `method_class` | `self.unary.method_class` | [3028](../../src/endpoint_carrier.rs#L3028) | receiver-type-required |
| `validate_request` | `self.unary.validate_request` | [3032](../../src/endpoint_carrier.rs#L3032) | receiver-type-required |
| `reconcile_legacy_internal_prompt` | `self.unary.reconcile_legacy_internal_prompt` | [3040](../../src/endpoint_carrier.rs#L3040) | receiver-type-required |
| `call` | `Box::pin` | [3044](../../src/endpoint_carrier.rs#L3044) | external-constructor-callback-or-unresolved |
| `call` | `self.unary.method_class` | [3045](../../src/endpoint_carrier.rs#L3045) | receiver-type-required |
| `call` | `self.streams.legacy_mutation_failure` | [3046](../../src/endpoint_carrier.rs#L3046) | receiver-type-required |
| `call` | `lifecycle_target` | [3050](../../src/endpoint_carrier.rs#L3050) | [tekes-supervisor::endpoint_carrier::lifecycle_target](../../src/endpoint_carrier.rs#L3087) |
| `call` | `self.unary.call` | [3051](../../src/endpoint_carrier.rs#L3051) | receiver-type-required |
| `call` | `self.streams.attach_session` | [3055](../../src/endpoint_carrier.rs#L3055), [3069](../../src/endpoint_carrier.rs#L3069) | receiver-type-required |
| `call` | `self.streams.detach_for_archive` | [3058](../../src/endpoint_carrier.rs#L3058) | receiver-type-required |
| `call` | `result                         .value                         .as_ref()                         .and_then(result_session_id)                         .ok_or_else(&#124;&#124; {                             ProductionCarrierError::Lifecycle(                                 "session.create success omitted sessionId".to_owned(),                             )                         })                         .and_then` | [3060](../../src/endpoint_carrier.rs#L3060) | receiver-type-required |
| `call` | `result                         .value                         .as_ref()                         .and_then(result_session_id)                         .ok_or_else` | [3060](../../src/endpoint_carrier.rs#L3060) | receiver-type-required |
| `call` | `result                         .value                         .as_ref()                         .and_then` | [3060](../../src/endpoint_carrier.rs#L3060) | receiver-type-required |
| `call` | `result                         .value                         .as_ref` | [3060](../../src/endpoint_carrier.rs#L3060) | receiver-type-required |
| `call` | `ProductionCarrierError::Lifecycle` | [3065](../../src/endpoint_carrier.rs#L3065) | external-constructor-callback-or-unresolved |
| `call` | `"session.create success omitted sessionId".to_owned` | [3066](../../src/endpoint_carrier.rs#L3066) | receiver-type-required |
| `call` | `Ok` | [3070](../../src/endpoint_carrier.rs#L3070) | external-constructor-callback-or-unresolved |
| `call` | `hook.is_err` | [3072](../../src/endpoint_carrier.rs#L3072) | receiver-type-required |
| `call` | `self.streams.close_mux_generations` | [3073](../../src/endpoint_carrier.rs#L3073) | receiver-type-required |
| `lifecycle_target` | `request.operation.as_str` | [3088](../../src/endpoint_carrier.rs#L3088) | receiver-type-required |
| `lifecycle_target` | `payload_session_id(&request.payload).map` | [3090](../../src/endpoint_carrier.rs#L3090), [3092](../../src/endpoint_carrier.rs#L3092) | receiver-type-required |
| `lifecycle_target` | `payload_session_id` | [3090](../../src/endpoint_carrier.rs#L3090), [3092](../../src/endpoint_carrier.rs#L3092) | [tekes-supervisor::endpoint_carrier::payload_session_id](../../src/endpoint_carrier.rs#L3737) |
| `lifecycle_target` | `Some` | [3093](../../src/endpoint_carrier.rs#L3093) | external-constructor-callback-or-unresolved |
| `assemble` | `root.as_ref` | [3117](../../src/endpoint_carrier.rs#L3117) | receiver-type-required |
| `assemble` | `unary.admission_gates` | [3118](../../src/endpoint_carrier.rs#L3118) | receiver-type-required |
| `assemble` | `unary.session_admission_authority` | [3119](../../src/endpoint_carrier.rs#L3119) | receiver-type-required |
| `assemble` | `ProductionCarrierStreams::with_description` | [3120](../../src/endpoint_carrier.rs#L3120) | [tekes-supervisor::endpoint_carrier::ProductionCarrierStreams::with_description](../../src/endpoint_carrier.rs#L1141) |
| `assemble` | `unary.mux_description` | [3120](../../src/endpoint_carrier.rs#L3120) | receiver-type-required |
| `assemble` | `streams.attach_session_admission` | [3121](../../src/endpoint_carrier.rs#L3121) | receiver-type-required |
| `assemble` | `JournalRespondHandler::new` | [3122](../../src/endpoint_carrier.rs#L3122) | [endpoint::carrier_adapter::JournalRespondHandler::new](../../../endpoint/src/carrier_adapter.rs#L105) |
| `assemble` | `ProductionRespondAuthority::open(root, admission, live_respond)?                 .with_streams` | [3123](../../src/endpoint_carrier.rs#L3123) | receiver-type-required |
| `assemble` | `ProductionRespondAuthority::open` | [3123](../../src/endpoint_carrier.rs#L3123) | [tekes-supervisor::endpoint_carrier::ProductionRespondAuthority::open](../../src/endpoint_carrier.rs#L191) |
| `assemble` | `streams.clone` | [3124](../../src/endpoint_carrier.rs#L3124), [3128](../../src/endpoint_carrier.rs#L3128), [3131](../../src/endpoint_carrier.rs#L3131) | receiver-type-required |
| `assemble` | `RpcRegistry::open` | [3125](../../src/endpoint_carrier.rs#L3125), [3129](../../src/endpoint_carrier.rs#L3129) | [endpoint::idempotency::RpcRegistry::open](../../../endpoint/src/idempotency.rs#L138) |
| `assemble` | `Arc::new` | [3127](../../src/endpoint_carrier.rs#L3127), [3136](../../src/endpoint_carrier.rs#L3136) | external-constructor-callback-or-unresolved |
| `assemble` | `ComposedEndpointCarrierHost::new` | [3127](../../src/endpoint_carrier.rs#L3127) | [endpoint::carrier_adapter::ComposedEndpointCarrierHost::new](../../../endpoint/src/carrier_adapter.rs#L430) |
| `assemble` | `LifecycleCarrierHost::new` | [3128](../../src/endpoint_carrier.rs#L3128) | [tekes-supervisor::endpoint_carrier::LifecycleCarrierHost::new](../../src/endpoint_carrier.rs#L3013) |
| `assemble` | `host.set_readiness` | [3133](../../src/endpoint_carrier.rs#L3133) | receiver-type-required |
| `assemble` | `TransportServer::new(Arc::clone(&host) as Arc<dyn EndpointCarrierHost>, config)?                 .with_file_transfer` | [3135](../../src/endpoint_carrier.rs#L3135) | receiver-type-required |
| `assemble` | `TransportServer::new` | [3135](../../src/endpoint_carrier.rs#L3135) | [transport::server::TransportServer::new](../../../transport/src/server.rs#L293) |
| `assemble` | `Arc::clone` | [3135](../../src/endpoint_carrier.rs#L3135) | external-constructor-callback-or-unresolved |
| `assemble` | `crate::file_leases::SessionFileTransfer::open(root)                         .map_err` | [3137](../../src/endpoint_carrier.rs#L3137) | receiver-type-required |
| `assemble` | `crate::file_leases::SessionFileTransfer::open` | [3137](../../src/endpoint_carrier.rs#L3137) | [tekes-supervisor::file_leases::SessionFileTransfer::open](../../src/file_leases.rs#L29) |
| `assemble` | `Ok` | [3140](../../src/endpoint_carrier.rs#L3140) | external-constructor-callback-or-unresolved |
| `host` | `Arc::clone` | [3149](../../src/endpoint_carrier.rs#L3149) | external-constructor-callback-or-unresolved |
| `with_file_changes` | `self.server.set_file_changes` | [3153](../../src/endpoint_carrier.rs#L3153) | receiver-type-required |
| `mark_ready` | `self.host.set_readiness` | [3176](../../src/endpoint_carrier.rs#L3176) | receiver-type-required |
| `finish_recovery` | `self.mark_ready` | [3181](../../src/endpoint_carrier.rs#L3181) | [tekes-supervisor::endpoint_carrier::ProductionCarrierAssembly::mark_ready](../../src/endpoint_carrier.rs#L3175) |
| `finish_recovery` | `Ok` | [3182](../../src/endpoint_carrier.rs#L3182) | external-constructor-callback-or-unresolved |
| `begin_drain` | `self.host.set_readiness` | [3186](../../src/endpoint_carrier.rs#L3186) | receiver-type-required |
| `begin_drain` | `self.server.handle().begin_drain` | [3187](../../src/endpoint_carrier.rs#L3187) | receiver-type-required |
| `begin_drain` | `self.server.handle` | [3187](../../src/endpoint_carrier.rs#L3187) | receiver-type-required |
| `active_session_ids` | `Vec::new` | [3198](../../src/endpoint_carrier.rs#L3198) | external-constructor-callback-or-unresolved |
| `active_session_ids` | `fs::read_dir` | [3199](../../src/endpoint_carrier.rs#L3199) | external-constructor-callback-or-unresolved |
| `active_session_ids` | `root.join` | [3199](../../src/endpoint_carrier.rs#L3199) | receiver-type-required |
| `active_session_ids` | `entry.file_name().to_string_lossy().into_owned` | [3201](../../src/endpoint_carrier.rs#L3201) | receiver-type-required |
| `active_session_ids` | `entry.file_name().to_string_lossy` | [3201](../../src/endpoint_carrier.rs#L3201) | receiver-type-required |
| `active_session_ids` | `entry.file_name` | [3201](../../src/endpoint_carrier.rs#L3201) | receiver-type-required |
| `active_session_ids` | `entry.file_type()?.is_dir` | [3202](../../src/endpoint_carrier.rs#L3202) | receiver-type-required |
| `active_session_ids` | `entry.file_type` | [3202](../../src/endpoint_carrier.rs#L3202) | receiver-type-required |
| `active_session_ids` | `endpoint::validate_session_id(&name).is_ok` | [3202](../../src/endpoint_carrier.rs#L3202) | receiver-type-required |
| `active_session_ids` | `endpoint::validate_session_id` | [3202](../../src/endpoint_carrier.rs#L3202) | [endpoint::types::validate_session_id](../../../endpoint/src/types.rs#L130) |
| `active_session_ids` | `ids.push` | [3203](../../src/endpoint_carrier.rs#L3203) | receiver-type-required |
| `active_session_ids` | `ids.sort` | [3206](../../src/endpoint_carrier.rs#L3206) | receiver-type-required |
| `active_session_ids` | `Ok` | [3207](../../src/endpoint_carrier.rs#L3207) | external-constructor-callback-or-unresolved |
| `load_mux_journal` | `endpoint::validate_session_id(session_id)         .map_err` | [3214](../../src/endpoint_carrier.rs#L3214) | receiver-type-required |
| `load_mux_journal` | `endpoint::validate_session_id` | [3214](../../src/endpoint_carrier.rs#L3214) | [endpoint::types::validate_session_id](../../../endpoint/src/types.rs#L130) |
| `load_mux_journal` | `ProductionCarrierError::Lifecycle` | [3215](../../src/endpoint_carrier.rs#L3215) | external-constructor-callback-or-unresolved |
| `load_mux_journal` | `error.to_string` | [3215](../../src/endpoint_carrier.rs#L3215) | receiver-type-required |
| `load_mux_journal` | `Ok` | [3216](../../src/endpoint_carrier.rs#L3216) | external-constructor-callback-or-unresolved |
| `load_mux_journal` | `EndpointJournal::open` | [3216](../../src/endpoint_carrier.rs#L3216) | [endpoint::journal::EndpointJournal::open](../../../endpoint/src/journal.rs#L291) |
| `load_mux_journal` | `root.join("threads").join` | [3217](../../src/endpoint_carrier.rs#L3217) | receiver-type-required |
| `load_mux_journal` | `root.join` | [3217](../../src/endpoint_carrier.rs#L3217) | receiver-type-required |
| `load_mux_session` | `load_mux_journal` | [3222](../../src/endpoint_carrier.rs#L3222) | [tekes-supervisor::endpoint_carrier::load_mux_journal](../../src/endpoint_carrier.rs#L3210) |
| `load_mux_session` | `root.join("threads").join` | [3223](../../src/endpoint_carrier.rs#L3223) | receiver-type-required |
| `load_mux_session` | `root.join` | [3223](../../src/endpoint_carrier.rs#L3223) | receiver-type-required |
| `load_mux_session` | `pending_session_requests_mode(&folder, session_id, true)         .map_err(internal_carrier)?         .into_iter()         .map(&#124;request&#124; request.envelope)         .collect` | [3224](../../src/endpoint_carrier.rs#L3224) | receiver-type-required |
| `load_mux_session` | `pending_session_requests_mode(&folder, session_id, true)         .map_err(internal_carrier)?         .into_iter()         .map` | [3224](../../src/endpoint_carrier.rs#L3224) | receiver-type-required |
| `load_mux_session` | `pending_session_requests_mode(&folder, session_id, true)         .map_err(internal_carrier)?         .into_iter` | [3224](../../src/endpoint_carrier.rs#L3224) | receiver-type-required |
| `load_mux_session` | `pending_session_requests_mode(&folder, session_id, true)         .map_err` | [3224](../../src/endpoint_carrier.rs#L3224) | receiver-type-required |
| `load_mux_session` | `pending_session_requests_mode` | [3224](../../src/endpoint_carrier.rs#L3224) | [tekes-supervisor::endpoint_carrier::pending_session_requests_mode](../../src/endpoint_carrier.rs#L3593) |
| `load_mux_session` | `Ok` | [3229](../../src/endpoint_carrier.rs#L3229) | external-constructor-callback-or-unresolved |
| `inventory_row` | `session.cwd.clone` | [3239](../../src/endpoint_carrier.rs#L3239) | receiver-type-required |
| `inventory_row` | `session.title.map` | [3240](../../src/endpoint_carrier.rs#L3240) | receiver-type-required |
| `inventory_row` | `IJsonValue::parse(             &serde_json::to_vec(&json!({                 "asOfSeq":session.as_of_seq,                 "values":{"sessionTitle":{"title":title}},             }))             .expect("session summary projection serializes"),         )         .expect` | [3241](../../src/endpoint_carrier.rs#L3241) | receiver-type-required |
| `inventory_row` | `IJsonValue::parse` | [3241](../../src/endpoint_carrier.rs#L3241) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `inventory_row` | `serde_json::to_vec(&json!({                 "asOfSeq":session.as_of_seq,                 "values":{"sessionTitle":{"title":title}},             }))             .expect` | [3242](../../src/endpoint_carrier.rs#L3242) | receiver-type-required |
| `inventory_row` | `serde_json::to_vec` | [3242](../../src/endpoint_carrier.rs#L3242) | external-constructor-callback-or-unresolved |
| `inventory_row` | `classify` | [3255](../../src/endpoint_carrier.rs#L3255) | [engine::lifecycle::classify](../../../engine/src/lifecycle.rs#L84) |
| `inventory_row` | `lineage.get` | [3256](../../src/endpoint_carrier.rs#L3256) | receiver-type-required |
| `inventory_row` | `Ok` | [3257](../../src/endpoint_carrier.rs#L3257) | external-constructor-callback-or-unresolved |
| `inventory_row` | `fork.map` | [3259](../../src/endpoint_carrier.rs#L3259), [3260](../../src/endpoint_carrier.rs#L3260) | receiver-type-required |
| `inventory_row` | `fork.source.clone` | [3259](../../src/endpoint_carrier.rs#L3259) | receiver-type-required |
| `inventory_row` | `"fork".to_owned` | [3260](../../src/endpoint_carrier.rs#L3260) | receiver-type-required |
| `inventory_row` | `tail.as_str().to_owned` | [3265](../../src/endpoint_carrier.rs#L3265) | receiver-type-required |
| `inventory_row` | `tail.as_str` | [3265](../../src/endpoint_carrier.rs#L3265) | receiver-type-required |
| `inventory_row` | `Some` | [3268](../../src/endpoint_carrier.rs#L3268) | external-constructor-callback-or-unresolved |
| `live_sessions` | `HashSet::new` | [3282](../../src/endpoint_carrier.rs#L3282) | external-constructor-callback-or-unresolved |
| `reconcile_projection` | `Ok` | [3285](../../src/endpoint_carrier.rs#L3285) | external-constructor-callback-or-unresolved |
| `inventory_items` | `session_item` | [3291](../../src/endpoint_carrier.rs#L3291), [3293](../../src/endpoint_carrier.rs#L3293) | [tekes-supervisor::endpoint_carrier::folder_inventory_tests::session_item](../../src/endpoint_carrier.rs#L3348) |
| `inventory_items` | `"other".into` | [3294](../../src/endpoint_carrier.rs#L3294) | receiver-type-required |
| `inventory_items` | `self.0.publish_session_status("session", false).unwrap` | [3296](../../src/endpoint_carrier.rs#L3296) | receiver-type-required |
| `inventory_items` | `self.0.publish_session_status` | [3296](../../src/endpoint_carrier.rs#L3296) | receiver-type-required |
| `inventory_items` | `Some` | [3297](../../src/endpoint_carrier.rs#L3297) | external-constructor-callback-or-unresolved |
| `inventory_items` | `Ok` | [3297](../../src/endpoint_carrier.rs#L3297) | external-constructor-callback-or-unresolved |
| `inventory_item` | `Some` | [3304](../../src/endpoint_carrier.rs#L3304) | external-constructor-callback-or-unresolved |
| `inventory_item` | `Ok` | [3304](../../src/endpoint_carrier.rs#L3304) | external-constructor-callback-or-unresolved |
| `inventory_item` | `session_item` | [3304](../../src/endpoint_carrier.rs#L3304) | [tekes-supervisor::endpoint_carrier::folder_inventory_tests::session_item](../../src/endpoint_carrier.rs#L3348) |
| `inventory_keeps_worker_exit_during_snapshot_and_coalesces_repeated_status` | `tempfile::tempdir().unwrap` | [3311](../../src/endpoint_carrier.rs#L3311) | receiver-type-required |
| `inventory_keeps_worker_exit_during_snapshot_and_coalesces_repeated_status` | `tempfile::tempdir` | [3311](../../src/endpoint_carrier.rs#L3311) | external-constructor-callback-or-unresolved |
| `inventory_keeps_worker_exit_during_snapshot_and_coalesces_repeated_status` | `ProductionCarrierStreams::new` | [3312](../../src/endpoint_carrier.rs#L3312) | external-constructor-callback-or-unresolved |
| `inventory_keeps_worker_exit_during_snapshot_and_coalesces_repeated_status` | `root.path` | [3312](../../src/endpoint_carrier.rs#L3312) | receiver-type-required |
| `inventory_keeps_worker_exit_during_snapshot_and_coalesces_repeated_status` | `Arc::new` | [3314](../../src/endpoint_carrier.rs#L3314) | external-constructor-callback-or-unresolved |
| `inventory_keeps_worker_exit_during_snapshot_and_coalesces_repeated_status` | `SettlingCatalog` | [3314](../../src/endpoint_carrier.rs#L3314) | external-constructor-callback-or-unresolved |
| `inventory_keeps_worker_exit_during_snapshot_and_coalesces_repeated_status` | `streams.clone` | [3314](../../src/endpoint_carrier.rs#L3314) | receiver-type-required |
| `inventory_keeps_worker_exit_during_snapshot_and_coalesces_repeated_status` | `streams.attach_session_authority` | [3315](../../src/endpoint_carrier.rs#L3315) | receiver-type-required |
| `inventory_keeps_worker_exit_during_snapshot_and_coalesces_repeated_status` | `Arc::downgrade` | [3315](../../src/endpoint_carrier.rs#L3315) | external-constructor-callback-or-unresolved |
| `inventory_keeps_worker_exit_during_snapshot_and_coalesces_repeated_status` | `streams             .open_mux(1, SessionStreamTarget::SessionInventory)             .unwrap` | [3316](../../src/endpoint_carrier.rs#L3316) | receiver-type-required |
| `inventory_keeps_worker_exit_during_snapshot_and_coalesces_repeated_status` | `streams             .open_mux` | [3316](../../src/endpoint_carrier.rs#L3316) | receiver-type-required |
| `inventory_keeps_worker_exit_during_snapshot_and_coalesces_repeated_status` | `stream                 .recv()                 .as_mut()                 .poll` | [3320](../../src/endpoint_carrier.rs#L3320) | receiver-type-required |
| `inventory_keeps_worker_exit_during_snapshot_and_coalesces_repeated_status` | `stream                 .recv()                 .as_mut` | [3320](../../src/endpoint_carrier.rs#L3320) | receiver-type-required |
| `inventory_keeps_worker_exit_during_snapshot_and_coalesces_repeated_status` | `stream                 .recv` | [3320](../../src/endpoint_carrier.rs#L3320) | receiver-type-required |
| `inventory_keeps_worker_exit_during_snapshot_and_coalesces_repeated_status` | `Context::from_waker` | [3323](../../src/endpoint_carrier.rs#L3323) | external-constructor-callback-or-unresolved |
| `inventory_keeps_worker_exit_during_snapshot_and_coalesces_repeated_status` | `Waker::noop` | [3323](../../src/endpoint_carrier.rs#L3323) | external-constructor-callback-or-unresolved |
| `inventory_keeps_worker_exit_during_snapshot_and_coalesces_repeated_status` | `streams.publish_session_status("session", false).unwrap` | [3333](../../src/endpoint_carrier.rs#L3333), [3336](../../src/endpoint_carrier.rs#L3336) | receiver-type-required |
| `inventory_keeps_worker_exit_during_snapshot_and_coalesces_repeated_status` | `streams.publish_session_status` | [3333](../../src/endpoint_carrier.rs#L3333), [3336](../../src/endpoint_carrier.rs#L3336) | receiver-type-required |
| `inventory_keeps_worker_exit_during_snapshot_and_coalesces_repeated_status` | `streams.detach_for_archive("session").unwrap` | [3334](../../src/endpoint_carrier.rs#L3334), [3335](../../src/endpoint_carrier.rs#L3335) | receiver-type-required |
| `inventory_keeps_worker_exit_during_snapshot_and_coalesces_repeated_status` | `streams.detach_for_archive` | [3334](../../src/endpoint_carrier.rs#L3334), [3335](../../src/endpoint_carrier.rs#L3335) | receiver-type-required |
| `session_item` | `"session".into` | [3350](../../src/endpoint_carrier.rs#L3350) | receiver-type-required |
| `session_item` | `"/recorded/second".into` | [3351](../../src/endpoint_carrier.rs#L3351) | receiver-type-required |
| `session_item` | `Vec::new` | [3365](../../src/endpoint_carrier.rs#L3365), [3366](../../src/endpoint_carrier.rs#L3366), [3367](../../src/endpoint_carrier.rs#L3367) | external-constructor-callback-or-unresolved |
| `session_item` | `"workspace-write".into` | [3375](../../src/endpoint_carrier.rs#L3375) | receiver-type-required |
| `inventory_uses_only_its_own_recorded_execution_cwd` | `session_item` | [3384](../../src/endpoint_carrier.rs#L3384) | [tekes-supervisor::endpoint_carrier::folder_inventory_tests::session_item](../../src/endpoint_carrier.rs#L3348) |
| `inventory_uses_only_its_own_recorded_execution_cwd` | `Default::default` | [3385](../../src/endpoint_carrier.rs#L3385) | external-constructor-callback-or-unresolved |
| `semantic_projection_with_gate` | `semantic_line_projection_with_gate` | [3397](../../src/endpoint_carrier.rs#L3397) | [tekes-supervisor::endpoint_carrier::semantic_line_projection_with_gate](../../src/endpoint_carrier.rs#L3412) |
| `semantic_projection_with_gate` | `Some` | [3397](../../src/endpoint_carrier.rs#L3397) | external-constructor-callback-or-unresolved |
| `semantic_line_projection_mode` | `semantic_line_projection_with_gate` | [3409](../../src/endpoint_carrier.rs#L3409) | [tekes-supervisor::endpoint_carrier::semantic_line_projection_with_gate](../../src/endpoint_carrier.rs#L3412) |
| `semantic_line_projection_with_gate` | `line             .strip_suffix(".jsonl")             .ok_or_else` | [3419](../../src/endpoint_carrier.rs#L3419) | receiver-type-required |
| `semantic_line_projection_with_gate` | `line             .strip_suffix` | [3419](../../src/endpoint_carrier.rs#L3419) | receiver-type-required |
| `semantic_line_projection_with_gate` | `internal` | [3421](../../src/endpoint_carrier.rs#L3421), [3430](../../src/endpoint_carrier.rs#L3430) | [tekes-supervisor::endpoint_carrier::internal](../../src/endpoint_carrier.rs#L3789) |
| `semantic_line_projection_with_gate` | `endpoint::validate_session_id(id).map_err` | [3422](../../src/endpoint_carrier.rs#L3422) | receiver-type-required |
| `semantic_line_projection_with_gate` | `endpoint::validate_session_id` | [3422](../../src/endpoint_carrier.rs#L3422) | [endpoint::types::validate_session_id](../../../endpoint/src/types.rs#L130) |
| `semantic_line_projection_with_gate` | `folder.join` | [3424](../../src/endpoint_carrier.rs#L3424) | receiver-type-required |
| `semantic_line_projection_with_gate` | `fs::symlink_metadata(&path)         .map_err(internal)?         .file_type()         .is_file` | [3425](../../src/endpoint_carrier.rs#L3425) | receiver-type-required |
| `semantic_line_projection_with_gate` | `fs::symlink_metadata(&path)         .map_err(internal)?         .file_type` | [3425](../../src/endpoint_carrier.rs#L3425) | receiver-type-required |
| `semantic_line_projection_with_gate` | `fs::symlink_metadata(&path)         .map_err` | [3425](../../src/endpoint_carrier.rs#L3425) | receiver-type-required |
| `semantic_line_projection_with_gate` | `fs::symlink_metadata` | [3425](../../src/endpoint_carrier.rs#L3425) | external-constructor-callback-or-unresolved |
| `semantic_line_projection_with_gate` | `Err` | [3430](../../src/endpoint_carrier.rs#L3430), [3438](../../src/endpoint_carrier.rs#L3438) | external-constructor-callback-or-unresolved |
| `semantic_line_projection_with_gate` | `gate.ensure_durable_bytes(&path).map_err` | [3433](../../src/endpoint_carrier.rs#L3433) | receiver-type-required |
| `semantic_line_projection_with_gate` | `gate.ensure_durable_bytes` | [3433](../../src/endpoint_carrier.rs#L3433) | receiver-type-required |
| `semantic_line_projection_with_gate` | `fs::read(path).map_err` | [3434](../../src/endpoint_carrier.rs#L3434) | receiver-type-required |
| `semantic_line_projection_with_gate` | `fs::read` | [3434](../../src/endpoint_carrier.rs#L3434) | external-constructor-callback-or-unresolved |
| `semantic_line_projection_with_gate` | `scan_valid_prefix` | [3436](../../src/endpoint_carrier.rs#L3436) | [store::tail::scan_valid_prefix](../../../store/src/tail.rs#L37) |
| `semantic_line_projection_with_gate` | `scan.needs_repair` | [3437](../../src/endpoint_carrier.rs#L3437) | receiver-type-required |
| `semantic_line_projection_with_gate` | `HostFailure::Internal` | [3438](../../src/endpoint_carrier.rs#L3438), [3443](../../src/endpoint_carrier.rs#L3443) | external-constructor-callback-or-unresolved |
| `semantic_line_projection_with_gate` | `"respond semantic ledger requires tail recovery".to_owned` | [3439](../../src/endpoint_carrier.rs#L3439) | receiver-type-required |
| `semantic_line_projection_with_gate` | `scan.projection         .ok_or_else` | [3442](../../src/endpoint_carrier.rs#L3442) | receiver-type-required |
| `semantic_line_projection_with_gate` | `"respond semantic ledger is empty".to_owned` | [3443](../../src/endpoint_carrier.rs#L3443) | receiver-type-required |
| `line_requests` | `Vec::new` | [3454](../../src/endpoint_carrier.rs#L3454) | external-constructor-callback-or-unresolved |
| `line_requests` | `projection         .events         .iter()         .filter` | [3455](../../src/endpoint_carrier.rs#L3455) | receiver-type-required |
| `line_requests` | `projection         .events         .iter` | [3455](../../src/endpoint_carrier.rs#L3455) | receiver-type-required |
| `line_requests` | `e.kind` | [3458](../../src/endpoint_carrier.rs#L3458), [3466](../../src/endpoint_carrier.rs#L3466), [3506](../../src/endpoint_carrier.rs#L3506), [3526](../../src/endpoint_carrier.rs#L3526) | receiver-type-required |
| `line_requests` | `hold             .string_field("call")             .ok_or_else` | [3460](../../src/endpoint_carrier.rs#L3460) | receiver-type-required |
| `line_requests` | `hold             .string_field` | [3460](../../src/endpoint_carrier.rs#L3460) | receiver-type-required |
| `line_requests` | `internal` | [3462](../../src/endpoint_carrier.rs#L3462), [3467](../../src/endpoint_carrier.rs#L3467), [3489](../../src/endpoint_carrier.rs#L3489) | [tekes-supervisor::endpoint_carrier::internal](../../src/endpoint_carrier.rs#L3789) |
| `line_requests` | `projection             .events             .iter()             .find(&#124;e&#124; e.kind() == &EventKind::ToolCall && e.string_field("call") == Some(call))             .ok_or_else` | [3463](../../src/endpoint_carrier.rs#L3463) | receiver-type-required |
| `line_requests` | `projection             .events             .iter()             .find` | [3463](../../src/endpoint_carrier.rs#L3463) | receiver-type-required |
| `line_requests` | `projection             .events             .iter` | [3463](../../src/endpoint_carrier.rs#L3463) | receiver-type-required |
| `line_requests` | `e.string_field` | [3466](../../src/endpoint_carrier.rs#L3466), [3507](../../src/endpoint_carrier.rs#L3507), [3527](../../src/endpoint_carrier.rs#L3527) | receiver-type-required |
| `line_requests` | `Some` | [3466](../../src/endpoint_carrier.rs#L3466), [3468](../../src/endpoint_carrier.rs#L3468), [3491](../../src/endpoint_carrier.rs#L3491), [3507](../../src/endpoint_carrier.rs#L3507), [3527](../../src/endpoint_carrier.rs#L3527) | external-constructor-callback-or-unresolved |
| `line_requests` | `hold.string_field` | [3468](../../src/endpoint_carrier.rs#L3468), [3492](../../src/endpoint_carrier.rs#L3492) | receiver-type-required |
| `line_requests` | `hold.has_field` | [3468](../../src/endpoint_carrier.rs#L3468) | receiver-type-required |
| `line_requests` | `serde_json::to_value(hold.raw()).map_err` | [3470](../../src/endpoint_carrier.rs#L3470) | receiver-type-required |
| `line_requests` | `serde_json::to_value` | [3470](../../src/endpoint_carrier.rs#L3470), [3510](../../src/endpoint_carrier.rs#L3510), [3528](../../src/endpoint_carrier.rs#L3528) | external-constructor-callback-or-unresolved |
| `line_requests` | `hold.raw` | [3470](../../src/endpoint_carrier.rs#L3470) | receiver-type-required |
| `line_requests` | `session_id.to_owned` | [3476](../../src/endpoint_carrier.rs#L3476), [3485](../../src/endpoint_carrier.rs#L3485) | receiver-type-required |
| `line_requests` | `tool                     .string_field("name")                     .ok_or_else(&#124;&#124; internal("tool lacks name"))?                     .to_owned` | [3487](../../src/endpoint_carrier.rs#L3487) | receiver-type-required |
| `line_requests` | `tool                     .string_field("name")                     .ok_or_else` | [3487](../../src/endpoint_carrier.rs#L3487) | receiver-type-required |
| `line_requests` | `tool                     .string_field` | [3487](../../src/endpoint_carrier.rs#L3487) | receiver-type-required |
| `line_requests` | `call.to_owned` | [3491](../../src/endpoint_carrier.rs#L3491) | receiver-type-required |
| `line_requests` | `hold.string_field("scope").map` | [3492](../../src/endpoint_carrier.rs#L3492) | receiver-type-required |
| `line_requests` | `IJsonValue::parse(&serde_json::to_vec(&frame).map_err(internal)?).map_err` | [3496](../../src/endpoint_carrier.rs#L3496) | receiver-type-required |
| `line_requests` | `IJsonValue::parse` | [3496](../../src/endpoint_carrier.rs#L3496) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `line_requests` | `serde_json::to_vec(&frame).map_err` | [3496](../../src/endpoint_carrier.rs#L3496) | receiver-type-required |
| `line_requests` | `serde_json::to_vec` | [3496](../../src/endpoint_carrier.rs#L3496) | external-constructor-callback-or-unresolved |
| `line_requests` | `PendingRequest::derive(session_id, source_line, kind, hold.seq(), payload)             .map_err` | [3502](../../src/endpoint_carrier.rs#L3502) | receiver-type-required |
| `line_requests` | `PendingRequest::derive` | [3502](../../src/endpoint_carrier.rs#L3502) | [endpoint::requests::PendingRequest::derive](../../../endpoint/src/requests.rs#L62) |
| `line_requests` | `hold.seq` | [3502](../../src/endpoint_carrier.rs#L3502), [3505](../../src/endpoint_carrier.rs#L3505), [3525](../../src/endpoint_carrier.rs#L3525) | receiver-type-required |
| `line_requests` | `projection.events.iter().find` | [3504](../../src/endpoint_carrier.rs#L3504), [3524](../../src/endpoint_carrier.rs#L3524) | receiver-type-required |
| `line_requests` | `projection.events.iter` | [3504](../../src/endpoint_carrier.rs#L3504), [3524](../../src/endpoint_carrier.rs#L3524) | receiver-type-required |
| `line_requests` | `e.seq` | [3505](../../src/endpoint_carrier.rs#L3505), [3525](../../src/endpoint_carrier.rs#L3525) | receiver-type-required |
| `line_requests` | `serde_json::to_value(response.raw()).map_err` | [3510](../../src/endpoint_carrier.rs#L3510) | receiver-type-required |
| `line_requests` | `response.raw` | [3510](../../src/endpoint_carrier.rs#L3510) | receiver-type-required |
| `line_requests` | `RequestState::resolved(request, response.seq(), outcome).map_err` | [3523](../../src/endpoint_carrier.rs#L3523) | receiver-type-required |
| `line_requests` | `RequestState::resolved` | [3523](../../src/endpoint_carrier.rs#L3523), [3532](../../src/endpoint_carrier.rs#L3532) | [endpoint::requests::RequestState::resolved](../../../endpoint/src/requests.rs#L97) |
| `line_requests` | `response.seq` | [3523](../../src/endpoint_carrier.rs#L3523) | receiver-type-required |
| `line_requests` | `serde_json::to_value(e.raw())                     .ok()                     .is_some_and` | [3528](../../src/endpoint_carrier.rs#L3528) | receiver-type-required |
| `line_requests` | `serde_json::to_value(e.raw())                     .ok` | [3528](../../src/endpoint_carrier.rs#L3528) | receiver-type-required |
| `line_requests` | `e.raw` | [3528](../../src/endpoint_carrier.rs#L3528) | receiver-type-required |
| `line_requests` | `value["outcome"].get("aborted").is_some` | [3530](../../src/endpoint_carrier.rs#L3530) | receiver-type-required |
| `line_requests` | `value["outcome"].get` | [3530](../../src/endpoint_carrier.rs#L3530) | receiver-type-required |
| `line_requests` | `RequestState::resolved(                 request,                 aborted.seq(),                 endpoint::ResolutionOutcome::Cancelled,             )             .map_err` | [3532](../../src/endpoint_carrier.rs#L3532) | receiver-type-required |
| `line_requests` | `aborted.seq` | [3534](../../src/endpoint_carrier.rs#L3534) | receiver-type-required |
| `line_requests` | `requests.push` | [3544](../../src/endpoint_carrier.rs#L3544) | receiver-type-required |
| `line_requests` | `Ok` | [3546](../../src/endpoint_carrier.rs#L3546) | external-constructor-callback-or-unresolved |
| `session_requests_mode` | `Vec::new` | [3557](../../src/endpoint_carrier.rs#L3557) | external-constructor-callback-or-unresolved |
| `session_requests_mode` | `HashSet::new` | [3559](../../src/endpoint_carrier.rs#L3559) | external-constructor-callback-or-unresolved |
| `session_requests_mode` | `pending.pop` | [3560](../../src/endpoint_carrier.rs#L3560) | receiver-type-required |
| `session_requests_mode` | `visited.insert` | [3561](../../src/endpoint_carrier.rs#L3561) | receiver-type-required |
| `session_requests_mode` | `line.clone` | [3561](../../src/endpoint_carrier.rs#L3561) | receiver-type-required |
| `session_requests_mode` | `(line != "main.jsonl").then_some` | [3564](../../src/endpoint_carrier.rs#L3564) | receiver-type-required |
| `session_requests_mode` | `line.as_str` | [3564](../../src/endpoint_carrier.rs#L3564) | receiver-type-required |
| `session_requests_mode` | `semantic_line_projection_mode` | [3565](../../src/endpoint_carrier.rs#L3565) | [tekes-supervisor::endpoint_carrier::semantic_line_projection_mode](../../src/endpoint_carrier.rs#L3404) |
| `session_requests_mode` | `states.extend` | [3566](../../src/endpoint_carrier.rs#L3566) | receiver-type-required |
| `session_requests_mode` | `line_requests(session, source, &projection)?                 .into_iter()                 .map` | [3567](../../src/endpoint_carrier.rs#L3567) | receiver-type-required |
| `session_requests_mode` | `line_requests(session, source, &projection)?                 .into_iter` | [3567](../../src/endpoint_carrier.rs#L3567) | receiver-type-required |
| `session_requests_mode` | `line_requests` | [3567](../../src/endpoint_carrier.rs#L3567) | [tekes-supervisor::endpoint_carrier::line_requests](../../src/endpoint_carrier.rs#L3449) |
| `session_requests_mode` | `projection             .events             .iter()             .filter` | [3571](../../src/endpoint_carrier.rs#L3571) | receiver-type-required |
| `session_requests_mode` | `projection             .events             .iter` | [3571](../../src/endpoint_carrier.rs#L3571) | receiver-type-required |
| `session_requests_mode` | `e.kind` | [3574](../../src/endpoint_carrier.rs#L3574) | receiver-type-required |
| `session_requests_mode` | `spawn                 .string_field("child")                 .ok_or_else` | [3576](../../src/endpoint_carrier.rs#L3576) | receiver-type-required |
| `session_requests_mode` | `spawn                 .string_field` | [3576](../../src/endpoint_carrier.rs#L3576) | receiver-type-required |
| `session_requests_mode` | `internal` | [3578](../../src/endpoint_carrier.rs#L3578), [3581](../../src/endpoint_carrier.rs#L3581) | [tekes-supervisor::endpoint_carrier::internal](../../src/endpoint_carrier.rs#L3789) |
| `session_requests_mode` | `child                 .strip_suffix(".jsonl")                 .ok_or_else` | [3579](../../src/endpoint_carrier.rs#L3579) | receiver-type-required |
| `session_requests_mode` | `child                 .strip_suffix` | [3579](../../src/endpoint_carrier.rs#L3579) | receiver-type-required |
| `session_requests_mode` | `endpoint::validate_session_id(id).map_err` | [3582](../../src/endpoint_carrier.rs#L3582) | receiver-type-required |
| `session_requests_mode` | `endpoint::validate_session_id` | [3582](../../src/endpoint_carrier.rs#L3582) | [endpoint::types::validate_session_id](../../../endpoint/src/types.rs#L130) |
| `session_requests_mode` | `folder.join(child).exists` | [3583](../../src/endpoint_carrier.rs#L3583) | receiver-type-required |
| `session_requests_mode` | `folder.join` | [3583](../../src/endpoint_carrier.rs#L3583) | receiver-type-required |
| `session_requests_mode` | `pending.push` | [3584](../../src/endpoint_carrier.rs#L3584) | receiver-type-required |
| `session_requests_mode` | `child.to_owned` | [3584](../../src/endpoint_carrier.rs#L3584) | receiver-type-required |
| `session_requests_mode` | `states.sort_by_key` | [3588](../../src/endpoint_carrier.rs#L3588) | receiver-type-required |
| `session_requests_mode` | `Ok` | [3589](../../src/endpoint_carrier.rs#L3589) | external-constructor-callback-or-unresolved |
| `pending_session_requests_mode` | `Ok` | [3598](../../src/endpoint_carrier.rs#L3598) | external-constructor-callback-or-unresolved |
| `pending_session_requests_mode` | `session_requests_mode(folder, session, tolerant)?         .into_iter()         .filter(&#124;state&#124; state.resolution.is_none())         .map(&#124;state&#124; state.request)         .collect` | [3598](../../src/endpoint_carrier.rs#L3598) | receiver-type-required |
| `pending_session_requests_mode` | `session_requests_mode(folder, session, tolerant)?         .into_iter()         .filter(&#124;state&#124; state.resolution.is_none())         .map` | [3598](../../src/endpoint_carrier.rs#L3598) | receiver-type-required |
| `pending_session_requests_mode` | `session_requests_mode(folder, session, tolerant)?         .into_iter()         .filter` | [3598](../../src/endpoint_carrier.rs#L3598) | receiver-type-required |
| `pending_session_requests_mode` | `session_requests_mode(folder, session, tolerant)?         .into_iter` | [3598](../../src/endpoint_carrier.rs#L3598) | receiver-type-required |
| `pending_session_requests_mode` | `session_requests_mode` | [3598](../../src/endpoint_carrier.rs#L3598) | [tekes-supervisor::endpoint_carrier::session_requests_mode](../../src/endpoint_carrier.rs#L3552) |
| `pending_session_requests_mode` | `state.resolution.is_none` | [3600](../../src/endpoint_carrier.rs#L3600) | receiver-type-required |
| `actionable_projection` | `actionable_projection_mode` | [3612](../../src/endpoint_carrier.rs#L3612) | [tekes-supervisor::endpoint_carrier::actionable_projection_mode](../../src/endpoint_carrier.rs#L3615) |
| `actionable_projection_mode` | `source_line.unwrap_or` | [3621](../../src/endpoint_carrier.rs#L3621) | receiver-type-required |
| `actionable_projection_mode` | `semantic_line_projection_mode` | [3622](../../src/endpoint_carrier.rs#L3622), [3659](../../src/endpoint_carrier.rs#L3659) | [tekes-supervisor::endpoint_carrier::semantic_line_projection_mode](../../src/endpoint_carrier.rs#L3404) |
| `actionable_projection_mode` | `projection.clone` | [3623](../../src/endpoint_carrier.rs#L3623) | receiver-type-required |
| `actionable_projection_mode` | `line.to_owned` | [3624](../../src/endpoint_carrier.rs#L3624) | receiver-type-required |
| `actionable_projection_mode` | `HashSet::new` | [3625](../../src/endpoint_carrier.rs#L3625) | external-constructor-callback-or-unresolved |
| `actionable_projection_mode` | `visited.insert` | [3628](../../src/endpoint_carrier.rs#L3628) | receiver-type-required |
| `actionable_projection_mode` | `current_line.clone` | [3628](../../src/endpoint_carrier.rs#L3628) | receiver-type-required |
| `actionable_projection_mode` | `Err` | [3629](../../src/endpoint_carrier.rs#L3629), [3643](../../src/endpoint_carrier.rs#L3643), [3669](../../src/endpoint_carrier.rs#L3669) | external-constructor-callback-or-unresolved |
| `actionable_projection_mode` | `internal` | [3629](../../src/endpoint_carrier.rs#L3629), [3634](../../src/endpoint_carrier.rs#L3634), [3643](../../src/endpoint_carrier.rs#L3643), [3652](../../src/endpoint_carrier.rs#L3652), [3655](../../src/endpoint_carrier.rs#L3655), [3658](../../src/endpoint_carrier.rs#L3658), [3664](../../src/endpoint_carrier.rs#L3664), [3669](../../src/endpoint_carrier.rs#L3669) | [tekes-supervisor::endpoint_carrier::internal](../../src/endpoint_carrier.rs#L3789) |
| `actionable_projection_mode` | `current             .events             .first()             .ok_or_else` | [3631](../../src/endpoint_carrier.rs#L3631) | receiver-type-required |
| `actionable_projection_mode` | `current             .events             .first` | [3631](../../src/endpoint_carrier.rs#L3631) | receiver-type-required |
| `actionable_projection_mode` | `current_line                 .strip_suffix(".jsonl")                 .expect` | [3638](../../src/endpoint_carrier.rs#L3638) | receiver-type-required |
| `actionable_projection_mode` | `current_line                 .strip_suffix` | [3638](../../src/endpoint_carrier.rs#L3638) | receiver-type-required |
| `actionable_projection_mode` | `genesis.string_field` | [3642](../../src/endpoint_carrier.rs#L3642) | receiver-type-required |
| `actionable_projection_mode` | `Some` | [3642](../../src/endpoint_carrier.rs#L3642), [3666](../../src/endpoint_carrier.rs#L3666), [3667](../../src/endpoint_carrier.rs#L3667) | external-constructor-callback-or-unresolved |
| `actionable_projection_mode` | `serde_json::to_value(genesis.raw()).map_err` | [3648](../../src/endpoint_carrier.rs#L3648) | receiver-type-required |
| `actionable_projection_mode` | `serde_json::to_value` | [3648](../../src/endpoint_carrier.rs#L3648) | external-constructor-callback-or-unresolved |
| `actionable_projection_mode` | `genesis.raw` | [3648](../../src/endpoint_carrier.rs#L3648) | receiver-type-required |
| `actionable_projection_mode` | `parent["file"]             .as_str()             .ok_or_else` | [3650](../../src/endpoint_carrier.rs#L3650) | receiver-type-required |
| `actionable_projection_mode` | `parent["file"]             .as_str` | [3650](../../src/endpoint_carrier.rs#L3650) | receiver-type-required |
| `actionable_projection_mode` | `parent["seq"]             .as_u64()             .ok_or_else` | [3653](../../src/endpoint_carrier.rs#L3653) | receiver-type-required |
| `actionable_projection_mode` | `parent["seq"]             .as_u64` | [3653](../../src/endpoint_carrier.rs#L3653) | receiver-type-required |
| `actionable_projection_mode` | `parent["spawn_id"]             .as_str()             .ok_or_else` | [3656](../../src/endpoint_carrier.rs#L3656) | receiver-type-required |
| `actionable_projection_mode` | `parent["spawn_id"]             .as_str` | [3656](../../src/endpoint_carrier.rs#L3656) | receiver-type-required |
| `actionable_projection_mode` | `parent_projection             .events             .iter()             .find(&#124;e&#124; e.seq() == parent_seq)             .ok_or_else` | [3660](../../src/endpoint_carrier.rs#L3660) | receiver-type-required |
| `actionable_projection_mode` | `parent_projection             .events             .iter()             .find` | [3660](../../src/endpoint_carrier.rs#L3660) | receiver-type-required |
| `actionable_projection_mode` | `parent_projection             .events             .iter` | [3660](../../src/endpoint_carrier.rs#L3660) | receiver-type-required |
| `actionable_projection_mode` | `e.seq` | [3663](../../src/endpoint_carrier.rs#L3663) | receiver-type-required |
| `actionable_projection_mode` | `spawn.kind` | [3665](../../src/endpoint_carrier.rs#L3665) | receiver-type-required |
| `actionable_projection_mode` | `spawn.string_field` | [3666](../../src/endpoint_carrier.rs#L3666), [3667](../../src/endpoint_carrier.rs#L3667) | receiver-type-required |
| `actionable_projection_mode` | `current_line.as_str` | [3666](../../src/endpoint_carrier.rs#L3666) | receiver-type-required |
| `actionable_projection_mode` | `parent_line.to_owned` | [3672](../../src/endpoint_carrier.rs#L3672) | receiver-type-required |
| `actionable_projection_mode` | `Ok` | [3675](../../src/endpoint_carrier.rs#L3675) | external-constructor-callback-or-unresolved |
| `validate_request_binding` | `events         .iter()         .find(&#124;event&#124; event.seq() == causal_seq && event.kind() == &EventKind::ApprovalRequest)         .ok_or_else` | [3684](../../src/endpoint_carrier.rs#L3684) | receiver-type-required |
| `validate_request_binding` | `events         .iter()         .find` | [3684](../../src/endpoint_carrier.rs#L3684) | receiver-type-required |
| `validate_request_binding` | `events         .iter` | [3684](../../src/endpoint_carrier.rs#L3684) | receiver-type-required |
| `validate_request_binding` | `event.seq` | [3686](../../src/endpoint_carrier.rs#L3686) | receiver-type-required |
| `validate_request_binding` | `event.kind` | [3686](../../src/endpoint_carrier.rs#L3686) | receiver-type-required |
| `validate_request_binding` | `HostFailure::Internal` | [3687](../../src/endpoint_carrier.rs#L3687), [3690](../../src/endpoint_carrier.rs#L3690), [3700](../../src/endpoint_carrier.rs#L3700), [3704](../../src/endpoint_carrier.rs#L3704) | external-constructor-callback-or-unresolved |
| `validate_request_binding` | `"ledger lacks the causal approval hold".to_owned` | [3687](../../src/endpoint_carrier.rs#L3687) | receiver-type-required |
| `validate_request_binding` | `event         .string_field("call")         .ok_or_else` | [3688](../../src/endpoint_carrier.rs#L3688) | receiver-type-required |
| `validate_request_binding` | `event         .string_field` | [3688](../../src/endpoint_carrier.rs#L3688) | receiver-type-required |
| `validate_request_binding` | `"causal approval hold lacks its call".to_owned` | [3690](../../src/endpoint_carrier.rs#L3690) | receiver-type-required |
| `validate_request_binding` | `serde_json::from_slice(&payload.canonical_bytes().map_err(internal)?).map_err` | [3692](../../src/endpoint_carrier.rs#L3692) | receiver-type-required |
| `validate_request_binding` | `serde_json::from_slice` | [3692](../../src/endpoint_carrier.rs#L3692) | external-constructor-callback-or-unresolved |
| `validate_request_binding` | `payload.canonical_bytes().map_err` | [3692](../../src/endpoint_carrier.rs#L3692) | receiver-type-required |
| `validate_request_binding` | `payload.canonical_bytes` | [3692](../../src/endpoint_carrier.rs#L3692) | receiver-type-required |
| `validate_request_binding` | `event.string_field` | [3695](../../src/endpoint_carrier.rs#L3695) | receiver-type-required |
| `validate_request_binding` | `Some` | [3695](../../src/endpoint_carrier.rs#L3695), [3698](../../src/endpoint_carrier.rs#L3698), [3707](../../src/endpoint_carrier.rs#L3707) | external-constructor-callback-or-unresolved |
| `validate_request_binding` | `event.has_field` | [3695](../../src/endpoint_carrier.rs#L3695) | receiver-type-required |
| `validate_request_binding` | `payload.get("callId").and_then` | [3698](../../src/endpoint_carrier.rs#L3698) | receiver-type-required |
| `validate_request_binding` | `payload.get` | [3698](../../src/endpoint_carrier.rs#L3698) | receiver-type-required |
| `validate_request_binding` | `Err` | [3700](../../src/endpoint_carrier.rs#L3700), [3704](../../src/endpoint_carrier.rs#L3704) | external-constructor-callback-or-unresolved |
| `validate_request_binding` | `"approval request disagrees with its semantic hold".to_owned` | [3701](../../src/endpoint_carrier.rs#L3701) | receiver-type-required |
| `validate_request_binding` | `"question request disagrees with its semantic hold".to_owned` | [3705](../../src/endpoint_carrier.rs#L3705) | receiver-type-required |
| `validate_request_binding` | `Ok` | [3707](../../src/endpoint_carrier.rs#L3707), [3708](../../src/endpoint_carrier.rs#L3708) | external-constructor-callback-or-unresolved |
| `validate_request_binding` | `call.to_owned` | [3707](../../src/endpoint_carrier.rs#L3707) | receiver-type-required |
| `unresolved_hold_turn` | `events         .iter()         .rev()         .find(&#124;event&#124; {             event.kind() == &EventKind::ApprovalRequest && event.string_field("call") == Some(call)         })         .ok_or_else` | [3713](../../src/endpoint_carrier.rs#L3713) | receiver-type-required |
| `unresolved_hold_turn` | `events         .iter()         .rev()         .find` | [3713](../../src/endpoint_carrier.rs#L3713) | receiver-type-required |
| `unresolved_hold_turn` | `events         .iter()         .rev` | [3713](../../src/endpoint_carrier.rs#L3713) | receiver-type-required |
| `unresolved_hold_turn` | `events         .iter` | [3713](../../src/endpoint_carrier.rs#L3713) | receiver-type-required |
| `unresolved_hold_turn` | `event.kind` | [3717](../../src/endpoint_carrier.rs#L3717) | receiver-type-required |
| `unresolved_hold_turn` | `event.string_field` | [3717](../../src/endpoint_carrier.rs#L3717), [3726](../../src/endpoint_carrier.rs#L3726) | receiver-type-required |
| `unresolved_hold_turn` | `Some` | [3717](../../src/endpoint_carrier.rs#L3717), [3726](../../src/endpoint_carrier.rs#L3726) | external-constructor-callback-or-unresolved |
| `unresolved_hold_turn` | `StoreError::Corruption` | [3719](../../src/endpoint_carrier.rs#L3719), [3728](../../src/endpoint_carrier.rs#L3728), [3734](../../src/endpoint_carrier.rs#L3734) | external-constructor-callback-or-unresolved |
| `unresolved_hold_turn` | `"respond hold is missing".to_owned` | [3719](../../src/endpoint_carrier.rs#L3719) | receiver-type-required |
| `unresolved_hold_turn` | `events.iter().any` | [3720](../../src/endpoint_carrier.rs#L3720) | receiver-type-required |
| `unresolved_hold_turn` | `events.iter` | [3720](../../src/endpoint_carrier.rs#L3720) | receiver-type-required |
| `unresolved_hold_turn` | `event.seq` | [3721](../../src/endpoint_carrier.rs#L3721) | receiver-type-required |
| `unresolved_hold_turn` | `request.seq` | [3721](../../src/endpoint_carrier.rs#L3721) | receiver-type-required |
| `unresolved_hold_turn` | `Err` | [3728](../../src/endpoint_carrier.rs#L3728) | external-constructor-callback-or-unresolved |
| `unresolved_hold_turn` | `"respond hold is already resolved".to_owned` | [3729](../../src/endpoint_carrier.rs#L3729) | receiver-type-required |
| `unresolved_hold_turn` | `request         .turn()         .ok_or_else` | [3732](../../src/endpoint_carrier.rs#L3732) | receiver-type-required |
| `unresolved_hold_turn` | `request         .turn` | [3732](../../src/endpoint_carrier.rs#L3732) | receiver-type-required |
| `unresolved_hold_turn` | `"respond hold has no turn".to_owned` | [3734](../../src/endpoint_carrier.rs#L3734) | receiver-type-required |
| `payload_session_id` | `serde_json::from_slice::<Value>(&payload.canonical_bytes().ok()?)         .ok()?         .get("sessionId")?         .as_str()         .map` | [3738](../../src/endpoint_carrier.rs#L3738) | receiver-type-required |
| `payload_session_id` | `serde_json::from_slice::<Value>(&payload.canonical_bytes().ok()?)         .ok()?         .get("sessionId")?         .as_str` | [3738](../../src/endpoint_carrier.rs#L3738) | receiver-type-required |
| `payload_session_id` | `serde_json::from_slice::<Value>(&payload.canonical_bytes().ok()?)         .ok()?         .get` | [3738](../../src/endpoint_carrier.rs#L3738) | receiver-type-required |
| `payload_session_id` | `serde_json::from_slice::<Value>(&payload.canonical_bytes().ok()?)         .ok` | [3738](../../src/endpoint_carrier.rs#L3738) | receiver-type-required |
| `payload_session_id` | `serde_json::from_slice::<Value>` | [3738](../../src/endpoint_carrier.rs#L3738) | external-constructor-callback-or-unresolved |
| `payload_session_id` | `payload.canonical_bytes().ok` | [3738](../../src/endpoint_carrier.rs#L3738) | receiver-type-required |
| `payload_session_id` | `payload.canonical_bytes` | [3738](../../src/endpoint_carrier.rs#L3738) | receiver-type-required |
| `result_session_id` | `serde_json::from_slice::<Value>(&value.canonical_bytes().ok()?)         .ok()?         .get("sessionId")?         .as_str()         .map` | [3746](../../src/endpoint_carrier.rs#L3746) | receiver-type-required |
| `result_session_id` | `serde_json::from_slice::<Value>(&value.canonical_bytes().ok()?)         .ok()?         .get("sessionId")?         .as_str` | [3746](../../src/endpoint_carrier.rs#L3746) | receiver-type-required |
| `result_session_id` | `serde_json::from_slice::<Value>(&value.canonical_bytes().ok()?)         .ok()?         .get` | [3746](../../src/endpoint_carrier.rs#L3746) | receiver-type-required |
| `result_session_id` | `serde_json::from_slice::<Value>(&value.canonical_bytes().ok()?)         .ok` | [3746](../../src/endpoint_carrier.rs#L3746) | receiver-type-required |
| `result_session_id` | `serde_json::from_slice::<Value>` | [3746](../../src/endpoint_carrier.rs#L3746) | external-constructor-callback-or-unresolved |
| `result_session_id` | `value.canonical_bytes().ok` | [3746](../../src/endpoint_carrier.rs#L3746) | receiver-type-required |
| `result_session_id` | `value.canonical_bytes` | [3746](../../src/endpoint_carrier.rs#L3746) | receiver-type-required |
| `route_failure` | `HostFailure::Internal` | [3754](../../src/endpoint_carrier.rs#L3754) | external-constructor-callback-or-unresolved |
| `public_question` | `invocation["question"]         .as_str()         .ok_or_else` | [3766](../../src/endpoint_carrier.rs#L3766) | receiver-type-required |
| `public_question` | `invocation["question"]         .as_str` | [3766](../../src/endpoint_carrier.rs#L3766) | receiver-type-required |
| `public_question` | `internal` | [3768](../../src/endpoint_carrier.rs#L3768) | [tekes-supervisor::endpoint_carrier::internal](../../src/endpoint_carrier.rs#L3789) |
| `public_question` | `invocation["options"]         .as_array()         .map(&#124;options&#124; {             options                 .iter()                 .filter_map(Value::as_str)                 .map(&#124;label&#124; json!({ "label": label }))                 .collect::<Vec<_>>()         })         .unwrap_or_default` | [3769](../../src/endpoint_carrier.rs#L3769) | receiver-type-required |
| `public_question` | `invocation["options"]         .as_array()         .map` | [3769](../../src/endpoint_carrier.rs#L3769) | receiver-type-required |
| `public_question` | `invocation["options"]         .as_array` | [3769](../../src/endpoint_carrier.rs#L3769) | receiver-type-required |
| `public_question` | `options                 .iter()                 .filter_map(Value::as_str)                 .map(&#124;label&#124; json!({ "label": label }))                 .collect::<Vec<_>>` | [3772](../../src/endpoint_carrier.rs#L3772) | receiver-type-required |
| `public_question` | `options                 .iter()                 .filter_map(Value::as_str)                 .map` | [3772](../../src/endpoint_carrier.rs#L3772) | receiver-type-required |
| `public_question` | `options                 .iter()                 .filter_map` | [3772](../../src/endpoint_carrier.rs#L3772) | receiver-type-required |
| `public_question` | `options                 .iter` | [3772](../../src/endpoint_carrier.rs#L3772) | receiver-type-required |
| `public_question` | `IJsonValue::parse(&serde_json::to_vec(&row).map_err(internal)?).map_err` | [3786](../../src/endpoint_carrier.rs#L3786) | receiver-type-required |
| `public_question` | `IJsonValue::parse` | [3786](../../src/endpoint_carrier.rs#L3786) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `public_question` | `serde_json::to_vec(&row).map_err` | [3786](../../src/endpoint_carrier.rs#L3786) | receiver-type-required |
| `public_question` | `serde_json::to_vec` | [3786](../../src/endpoint_carrier.rs#L3786) | external-constructor-callback-or-unresolved |
| `internal` | `HostFailure::Internal` | [3790](../../src/endpoint_carrier.rs#L3790) | external-constructor-callback-or-unresolved |
| `internal` | `error.to_string` | [3790](../../src/endpoint_carrier.rs#L3790) | receiver-type-required |
| `carrier_failure` | `HostFailure::Quarantined` | [3799](../../src/endpoint_carrier.rs#L3799) | external-constructor-callback-or-unresolved |
| `carrier_failure` | `internal` | [3800](../../src/endpoint_carrier.rs#L3800) | [tekes-supervisor::endpoint_carrier::internal](../../src/endpoint_carrier.rs#L3789) |
| `internal_carrier` | `ProductionCarrierError::Lifecycle` | [3805](../../src/endpoint_carrier.rs#L3805) | external-constructor-callback-or-unresolved |
| `internal_carrier` | `error.to_string` | [3805](../../src/endpoint_carrier.rs#L3805) | receiver-type-required |
| `poisoned` | `ProductionCarrierError::Lifecycle` | [3809](../../src/endpoint_carrier.rs#L3809) | external-constructor-callback-or-unresolved |
| `poisoned` | `"carrier generation mutex poisoned".to_owned` | [3809](../../src/endpoint_carrier.rs#L3809) | receiver-type-required |
| `system_timestamp` | `SystemTime::now()         .duration_since(UNIX_EPOCH)         .map_err` | [3813](../../src/endpoint_carrier.rs#L3813) | receiver-type-required |
| `system_timestamp` | `SystemTime::now()         .duration_since` | [3813](../../src/endpoint_carrier.rs#L3813) | receiver-type-required |
| `system_timestamp` | `SystemTime::now` | [3813](../../src/endpoint_carrier.rs#L3813) | external-constructor-callback-or-unresolved |
| `system_timestamp` | `now.as_secs` | [3816](../../src/endpoint_carrier.rs#L3816) | receiver-type-required |
| `system_timestamp` | `now.subsec_millis` | [3817](../../src/endpoint_carrier.rs#L3817) | receiver-type-required |
| `system_timestamp` | `i64::try_from(seconds / 86_400).map_err` | [3822](../../src/endpoint_carrier.rs#L3822) | receiver-type-required |
| `system_timestamp` | `i64::try_from` | [3822](../../src/endpoint_carrier.rs#L3822) | external-constructor-callback-or-unresolved |
| `system_timestamp` | `i64::from` | [3834](../../src/endpoint_carrier.rs#L3834) | external-constructor-callback-or-unresolved |
| `system_timestamp` | `Ok` | [3835](../../src/endpoint_carrier.rs#L3835) | external-constructor-callback-or-unresolved |
| `question_denial_projects_as_cancelled_and_answer_as_answered` | `request.clone` | [3897](../../src/endpoint_carrier.rs#L3897) | receiver-type-required |
| `question_denial_projects_as_cancelled_and_answer_as_answered` | `Vec::new` | [3907](../../src/endpoint_carrier.rs#L3907) | external-constructor-callback-or-unresolved |
| `question_denial_projects_as_cancelled_and_answer_as_answered` | `bytes.extend` | [3909](../../src/endpoint_carrier.rs#L3909) | receiver-type-required |
| `question_denial_projects_as_cancelled_and_answer_as_answered` | `serde_json_canonicalizer::to_vec(&event).expect` | [3909](../../src/endpoint_carrier.rs#L3909) | receiver-type-required |
| `question_denial_projects_as_cancelled_and_answer_as_answered` | `serde_json_canonicalizer::to_vec` | [3909](../../src/endpoint_carrier.rs#L3909) | external-constructor-callback-or-unresolved |
| `question_denial_projects_as_cancelled_and_answer_as_answered` | `bytes.push` | [3910](../../src/endpoint_carrier.rs#L3910) | receiver-type-required |
| `question_denial_projects_as_cancelled_and_answer_as_answered` | `schema::validate_ledger(&bytes, schema::READER_VERSION).expect` | [3912](../../src/endpoint_carrier.rs#L3912) | receiver-type-required |
| `question_denial_projects_as_cancelled_and_answer_as_answered` | `schema::validate_ledger` | [3912](../../src/endpoint_carrier.rs#L3912) | [schema::fold::validate_ledger](../../../schema/src/fold.rs#L1101) |
| `question_denial_projects_as_cancelled_and_answer_as_answered` | `ledger` | [3914](../../src/endpoint_carrier.rs#L3914), [3923](../../src/endpoint_carrier.rs#L3923) | external-constructor-callback-or-unresolved |
| `question_denial_projects_as_cancelled_and_answer_as_answered` | `line_requests(thread, None, &cancelled).expect` | [3917](../../src/endpoint_carrier.rs#L3917) | receiver-type-required |
| `question_denial_projects_as_cancelled_and_answer_as_answered` | `line_requests` | [3917](../../src/endpoint_carrier.rs#L3917), [3926](../../src/endpoint_carrier.rs#L3926) | external-constructor-callback-or-unresolved |
| `question_denial_projects_as_cancelled_and_answer_as_answered` | `line_requests(thread, None, &answered).expect` | [3926](../../src/endpoint_carrier.rs#L3926) | receiver-type-required |
| `blank_thread` | `ThreadStore::open(root).expect` | [3945](../../src/endpoint_carrier.rs#L3945) | receiver-type-required |
| `blank_thread` | `ThreadStore::open` | [3945](../../src/endpoint_carrier.rs#L3945) | external-constructor-callback-or-unresolved |
| `blank_thread` | `root.join("threads").join` | [3946](../../src/endpoint_carrier.rs#L3946) | receiver-type-required |
| `blank_thread` | `root.join` | [3946](../../src/endpoint_carrier.rs#L3946) | receiver-type-required |
| `blank_thread` | `fs::create_dir_all(folder.join("assets")).expect` | [3947](../../src/endpoint_carrier.rs#L3947) | receiver-type-required |
| `blank_thread` | `fs::create_dir_all` | [3947](../../src/endpoint_carrier.rs#L3947) | external-constructor-callback-or-unresolved |
| `blank_thread` | `folder.join` | [3947](../../src/endpoint_carrier.rs#L3947), [3948](../../src/endpoint_carrier.rs#L3948) | receiver-type-required |
| `blank_thread` | `fs::write(folder.join("main.jsonl"), genesis + "\n").expect` | [3948](../../src/endpoint_carrier.rs#L3948) | receiver-type-required |
| `blank_thread` | `fs::write` | [3948](../../src/endpoint_carrier.rs#L3948) | external-constructor-callback-or-unresolved |
| `registered` | `streams.inner.generations.lock().expect` | [3956](../../src/endpoint_carrier.rs#L3956) | receiver-type-required |
| `registered` | `streams.inner.generations.lock` | [3956](../../src/endpoint_carrier.rs#L3956) | receiver-type-required |
| `registered` | `BTreeSet::new` | [3958](../../src/endpoint_carrier.rs#L3958) | external-constructor-callback-or-unresolved |
| `registered` | `generation.handle.baselines().expect` | [3960](../../src/endpoint_carrier.rs#L3960) | receiver-type-required |
| `registered` | `generation.handle.baselines` | [3960](../../src/endpoint_carrier.rs#L3960) | receiver-type-required |
| `registered` | `all.insert` | [3961](../../src/endpoint_carrier.rs#L3961) | receiver-type-required |
| `registered` | `all.len` | [3964](../../src/endpoint_carrier.rs#L3964) | receiver-type-required |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `tempfile::tempdir().expect` | [3973](../../src/endpoint_carrier.rs#L3973) | receiver-type-required |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `tempfile::tempdir` | [3973](../../src/endpoint_carrier.rs#L3973) | external-constructor-callback-or-unresolved |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `id` | [3974](../../src/endpoint_carrier.rs#L3974) | [tekes-supervisor::endpoint_carrier::lazy_registration_tests::id](../../src/endpoint_carrier.rs#L3951) |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `blank_thread` | [3976](../../src/endpoint_carrier.rs#L3976) | [tekes-supervisor::endpoint_carrier::lazy_registration_tests::blank_thread](../../src/endpoint_carrier.rs#L3941) |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `root.path` | [3976](../../src/endpoint_carrier.rs#L3976), [3978](../../src/endpoint_carrier.rs#L3978) | receiver-type-required |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `ProductionCarrierStreams::new` | [3978](../../src/endpoint_carrier.rs#L3978) | external-constructor-callback-or-unresolved |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `streams.open_legacy_mux().expect` | [3979](../../src/endpoint_carrier.rs#L3979) | receiver-type-required |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `streams.open_legacy_mux` | [3979](../../src/endpoint_carrier.rs#L3979) | receiver-type-required |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `streams             .attach_everywhere(&live)             .expect` | [3980](../../src/endpoint_carrier.rs#L3980) | receiver-type-required |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `streams             .attach_everywhere` | [3980](../../src/endpoint_carrier.rs#L3980) | receiver-type-required |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `std::sync::atomic::AtomicUsize::new` | [3984](../../src/endpoint_carrier.rs#L3984) | external-constructor-callback-or-unresolved |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `std::thread::scope` | [3985](../../src/endpoint_carrier.rs#L3985), [4012](../../src/endpoint_carrier.rs#L4012) | external-constructor-callback-or-unresolved |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `scope.spawn` | [3988](../../src/endpoint_carrier.rs#L3988), [4014](../../src/endpoint_carrier.rs#L4014) | receiver-type-required |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `arrived.fetch_add` | [3990](../../src/endpoint_carrier.rs#L3990) | receiver-type-required |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `std::time::Instant::now` | [3992](../../src/endpoint_carrier.rs#L3992), [4017](../../src/endpoint_carrier.rs#L4017), [4027](../../src/endpoint_carrier.rs#L4027) | external-constructor-callback-or-unresolved |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `std::time::Duration::from_secs` | [3992](../../src/endpoint_carrier.rs#L3992), [4017](../../src/endpoint_carrier.rs#L4017), [4027](../../src/endpoint_carrier.rs#L4027) | external-constructor-callback-or-unresolved |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `arrived.load` | [3993](../../src/endpoint_carrier.rs#L3993) | receiver-type-required |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `std::thread::sleep` | [3998](../../src/endpoint_carrier.rs#L3998), [4020](../../src/endpoint_carrier.rs#L4020), [4033](../../src/endpoint_carrier.rs#L4033) | external-constructor-callback-or-unresolved |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `std::time::Duration::from_millis` | [3998](../../src/endpoint_carrier.rs#L3998), [4020](../../src/endpoint_carrier.rs#L4020), [4033](../../src/endpoint_carrier.rs#L4033) | external-constructor-callback-or-unresolved |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `streams                         .attach_everywhere_with(session, Some(&rendezvous))                         .expect` | [4001](../../src/endpoint_carrier.rs#L4001) | receiver-type-required |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `streams                         .attach_everywhere_with` | [4001](../../src/endpoint_carrier.rs#L4001) | receiver-type-required |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `Some` | [4002](../../src/endpoint_carrier.rs#L4002), [4024](../../src/endpoint_carrier.rs#L4024) | external-constructor-callback-or-unresolved |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `AtomicBool::new` | [4010](../../src/endpoint_carrier.rs#L4010), [4011](../../src/endpoint_carrier.rs#L4011) | external-constructor-callback-or-unresolved |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `holding.store` | [4016](../../src/endpoint_carrier.rs#L4016) | receiver-type-required |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `release.load` | [4018](../../src/endpoint_carrier.rs#L4018) | receiver-type-required |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `streams_ref                     .attach_everywhere_with(c_ref, Some(&hold))                     .expect` | [4023](../../src/endpoint_carrier.rs#L4023) | receiver-type-required |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `streams_ref                     .attach_everywhere_with` | [4023](../../src/endpoint_carrier.rs#L4023) | receiver-type-required |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `holding.load` | [4028](../../src/endpoint_carrier.rs#L4028) | receiver-type-required |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `streams                 .publish_session_frame(                     &live,                     endpoint::MuxFrame::Queue {                         session_id: live.clone(),                         items: Vec::new(),                     },                 )                 .expect` | [4035](../../src/endpoint_carrier.rs#L4035) | receiver-type-required |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `streams                 .publish_session_frame` | [4035](../../src/endpoint_carrier.rs#L4035) | receiver-type-required |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `live.clone` | [4039](../../src/endpoint_carrier.rs#L4039) | receiver-type-required |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `Vec::new` | [4040](../../src/endpoint_carrier.rs#L4040) | external-constructor-callback-or-unresolved |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `release.store` | [4044](../../src/endpoint_carrier.rs#L4044) | receiver-type-required |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `slow.join().expect` | [4045](../../src/endpoint_carrier.rs#L4045) | receiver-type-required |
| `first_touches_load_in_parallel_and_do_not_hold_up_live_frames` | `slow.join` | [4045](../../src/endpoint_carrier.rs#L4045) | receiver-type-required |
| `a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session` | `tempfile::tempdir().expect` | [4054](../../src/endpoint_carrier.rs#L4054) | receiver-type-required |
| `a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session` | `tempfile::tempdir` | [4054](../../src/endpoint_carrier.rs#L4054) | external-constructor-callback-or-unresolved |
| `a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session` | `(10..70).map(id).collect::<Vec<_>>` | [4055](../../src/endpoint_carrier.rs#L4055) | receiver-type-required |
| `a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session` | `(10..70).map` | [4055](../../src/endpoint_carrier.rs#L4055) | receiver-type-required |
| `a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session` | `blank_thread` | [4057](../../src/endpoint_carrier.rs#L4057) | [tekes-supervisor::endpoint_carrier::lazy_registration_tests::blank_thread](../../src/endpoint_carrier.rs#L3941) |
| `a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session` | `root.path` | [4057](../../src/endpoint_carrier.rs#L4057), [4059](../../src/endpoint_carrier.rs#L4059), [4064](../../src/endpoint_carrier.rs#L4064) | receiver-type-required |
| `a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session` | `ProductionCarrierStreams::new` | [4059](../../src/endpoint_carrier.rs#L4059) | external-constructor-callback-or-unresolved |
| `a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session` | `streams.open_legacy_mux().expect` | [4060](../../src/endpoint_carrier.rs#L4060) | receiver-type-required |
| `a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session` | `streams.open_legacy_mux` | [4060](../../src/endpoint_carrier.rs#L4060) | receiver-type-required |
| `a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session` | `streams.claim_journal(open).expect` | [4062](../../src/endpoint_carrier.rs#L4062) | receiver-type-required |
| `a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session` | `streams.claim_journal` | [4062](../../src/endpoint_carrier.rs#L4062) | receiver-type-required |
| `a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session` | `root.path()                 .join("threads")                 .join(session)                 .join` | [4064](../../src/endpoint_carrier.rs#L4064) | receiver-type-required |
| `a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session` | `root.path()                 .join("threads")                 .join` | [4064](../../src/endpoint_carrier.rs#L4064) | receiver-type-required |
| `a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session` | `root.path()                 .join` | [4064](../../src/endpoint_carrier.rs#L4064) | receiver-type-required |
| `a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session` | `streams             .refresh_all_context_projections()             .expect` | [4070](../../src/endpoint_carrier.rs#L4070) | receiver-type-required |
| `a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session` | `streams             .refresh_all_context_projections` | [4070](../../src/endpoint_carrier.rs#L4070) | receiver-type-required |
| `a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session` | `std::time::Instant::now` | [4079](../../src/endpoint_carrier.rs#L4079) | external-constructor-callback-or-unresolved |
| `a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session` | `std::time::Duration::from_secs` | [4079](../../src/endpoint_carrier.rs#L4079) | external-constructor-callback-or-unresolved |
| `a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session` | `sessions.iter().all` | [4080](../../src/endpoint_carrier.rs#L4080) | receiver-type-required |
| `a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session` | `sessions.iter` | [4080](../../src/endpoint_carrier.rs#L4080) | receiver-type-required |
| `a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session` | `projection(session).exists` | [4080](../../src/endpoint_carrier.rs#L4080) | receiver-type-required |
| `a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session` | `projection` | [4080](../../src/endpoint_carrier.rs#L4080) | external-constructor-callback-or-unresolved |
| `a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session` | `std::thread::sleep` | [4085](../../src/endpoint_carrier.rs#L4085) | external-constructor-callback-or-unresolved |
| `a_context_refresh_serves_the_open_thread_first_and_registers_no_idle_session` | `std::time::Duration::from_millis` | [4085](../../src/endpoint_carrier.rs#L4085) | external-constructor-callback-or-unresolved |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `tempfile::tempdir().expect` | [4092](../../src/endpoint_carrier.rs#L4092) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `tempfile::tempdir` | [4092](../../src/endpoint_carrier.rs#L4092) | external-constructor-callback-or-unresolved |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `id` | [4093](../../src/endpoint_carrier.rs#L4093) | [tekes-supervisor::endpoint_carrier::lazy_registration_tests::id](../../src/endpoint_carrier.rs#L3951) |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `ThreadStore::open(root.path()).expect` | [4094](../../src/endpoint_carrier.rs#L4094) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `ThreadStore::open` | [4094](../../src/endpoint_carrier.rs#L4094) | external-constructor-callback-or-unresolved |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `root.path` | [4094](../../src/endpoint_carrier.rs#L4094), [4095](../../src/endpoint_carrier.rs#L4095), [4135](../../src/endpoint_carrier.rs#L4135), [4137](../../src/endpoint_carrier.rs#L4137), [4142](../../src/endpoint_carrier.rs#L4142), [4147](../../src/endpoint_carrier.rs#L4147), [4148](../../src/endpoint_carrier.rs#L4148), [4228](../../src/endpoint_carrier.rs#L4228) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `root.path().join("threads").join` | [4095](../../src/endpoint_carrier.rs#L4095) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `root.path().join` | [4095](../../src/endpoint_carrier.rs#L4095), [4137](../../src/endpoint_carrier.rs#L4137), [4142](../../src/endpoint_carrier.rs#L4142), [4147](../../src/endpoint_carrier.rs#L4147), [4148](../../src/endpoint_carrier.rs#L4148) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `fs::create_dir_all(folder.join("assets")).expect` | [4096](../../src/endpoint_carrier.rs#L4096) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `fs::create_dir_all` | [4096](../../src/endpoint_carrier.rs#L4096), [4149](../../src/endpoint_carrier.rs#L4149), [4150](../../src/endpoint_carrier.rs#L4150) | external-constructor-callback-or-unresolved |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `folder.join` | [4096](../../src/endpoint_carrier.rs#L4096), [4121](../../src/endpoint_carrier.rs#L4121), [4155](../../src/endpoint_carrier.rs#L4155), [4156](../../src/endpoint_carrier.rs#L4156), [4218](../../src/endpoint_carrier.rs#L4218), [4222](../../src/endpoint_carrier.rs#L4222) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `test_support::execution_fixture` | [4097](../../src/endpoint_carrier.rs#L4097) | [test-support::execution_fixture](../../../test-support/src/lib.rs#L188) |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `fs::write(             folder.join("main.jsonl"),             format!(                 "{}\n",                 String::from_utf8(                     schema::Event::decode(&serde_json::to_vec(&genesis).expect("genesis json"))                         .expect("genesis event")                         .canonical_bytes()                         .expect("genesis bytes"),                 )                 .expect("utf8")             ),         )         .expect` | [4120](../../src/endpoint_carrier.rs#L4120) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `fs::write` | [4120](../../src/endpoint_carrier.rs#L4120), [4136](../../src/endpoint_carrier.rs#L4136), [4141](../../src/endpoint_carrier.rs#L4141), [4218](../../src/endpoint_carrier.rs#L4218) | external-constructor-callback-or-unresolved |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `profile::ConfigRepository::open(root.path()).expect` | [4135](../../src/endpoint_carrier.rs#L4135) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `profile::ConfigRepository::open` | [4135](../../src/endpoint_carrier.rs#L4135) | [profile::config::ConfigRepository::open](../../../profile/src/config.rs#L568) |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `fs::write(             root.path().join("config/providers.json"),             include_bytes!("../../../fixtures/config/providers.canonical.json"),         )         .expect` | [4136](../../src/endpoint_carrier.rs#L4136) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `fs::write(             root.path().join("config/settings.json"),             include_bytes!("../../../fixtures/config/settings.canonical.json"),         )         .expect` | [4141](../../src/endpoint_carrier.rs#L4141) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `fs::create_dir_all(&user_agent_dir).expect` | [4149](../../src/endpoint_carrier.rs#L4149) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `fs::create_dir_all(&other_user_agent_dir).expect` | [4150](../../src/endpoint_carrier.rs#L4150) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `fs::canonicalize(&user_agent_dir).expect` | [4151](../../src/endpoint_carrier.rs#L4151) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `fs::canonicalize` | [4151](../../src/endpoint_carrier.rs#L4151), [4153](../../src/endpoint_carrier.rs#L4153) | external-constructor-callback-or-unresolved |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `fs::canonicalize(&other_user_agent_dir).expect` | [4153](../../src/endpoint_carrier.rs#L4153) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `profile::SessionScope::for_ledger(folder.join("main.jsonl")).expect` | [4155](../../src/endpoint_carrier.rs#L4155) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `profile::SessionScope::for_ledger` | [4155](../../src/endpoint_carrier.rs#L4155) | [profile::scope::SessionScope::for_ledger](../../../profile/src/scope.rs#L25) |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `store::AssetStore::new(folder.join("assets")).expect` | [4156](../../src/endpoint_carrier.rs#L4156) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `store::AssetStore::new` | [4156](../../src/endpoint_carrier.rs#L4156) | [store::asset::AssetStore::new](../../../store/src/asset.rs#L27) |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `profile::LaunchProfile::resolve_and_publish_for_scope(             &repository,             &scope,             &user_agent_dir,             &assets,         )         .expect` | [4157](../../src/endpoint_carrier.rs#L4157) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `profile::LaunchProfile::resolve_and_publish_for_scope` | [4157](../../src/endpoint_carrier.rs#L4157) | [profile::instruction::LaunchProfile::resolve_and_publish_for_scope](../../../profile/src/instruction.rs#L149) |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `assets.publish(b"sys").expect` | [4164](../../src/endpoint_carrier.rs#L4164) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `assets.publish` | [4164](../../src/endpoint_carrier.rs#L4164), [4165](../../src/endpoint_carrier.rs#L4165) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `assets.publish(b"[]").expect` | [4165](../../src/endpoint_carrier.rs#L4165) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `assets             .publish(br#"{"model":"gpt-5","instructions":"sys","input":[{"role":"user","content":"hello"}],"tools":[]}"#)             .expect` | [4166](../../src/endpoint_carrier.rs#L4166) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `assets             .publish` | [4166](../../src/endpoint_carrier.rs#L4166) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `events             .iter()             .map(&#124;event&#124; {                 String::from_utf8(                     schema::Event::decode(&serde_json::to_vec(event).expect("event json"))                         .expect("event decode")                         .canonical_bytes()                         .expect("event canonical"),                 )                 .expect("utf8")             })             .collect::<Vec<_>>` | [4206](../../src/endpoint_carrier.rs#L4206) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `events             .iter()             .map` | [4206](../../src/endpoint_carrier.rs#L4206) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `events             .iter` | [4206](../../src/endpoint_carrier.rs#L4206) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `String::from_utf8(                     schema::Event::decode(&serde_json::to_vec(event).expect("event json"))                         .expect("event decode")                         .canonical_bytes()                         .expect("event canonical"),                 )                 .expect` | [4209](../../src/endpoint_carrier.rs#L4209) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `String::from_utf8` | [4209](../../src/endpoint_carrier.rs#L4209) | external-constructor-callback-or-unresolved |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `schema::Event::decode(&serde_json::to_vec(event).expect("event json"))                         .expect("event decode")                         .canonical_bytes()                         .expect` | [4210](../../src/endpoint_carrier.rs#L4210) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `schema::Event::decode(&serde_json::to_vec(event).expect("event json"))                         .expect("event decode")                         .canonical_bytes` | [4210](../../src/endpoint_carrier.rs#L4210) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `schema::Event::decode(&serde_json::to_vec(event).expect("event json"))                         .expect` | [4210](../../src/endpoint_carrier.rs#L4210) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `schema::Event::decode` | [4210](../../src/endpoint_carrier.rs#L4210) | [schema::event::Event::decode](../../../schema/src/event.rs#L166) |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `serde_json::to_vec(event).expect` | [4210](../../src/endpoint_carrier.rs#L4210) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `serde_json::to_vec` | [4210](../../src/endpoint_carrier.rs#L4210) | external-constructor-callback-or-unresolved |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `fs::write(folder.join("main.jsonl"), lines.join("\n") + "\n").expect` | [4218](../../src/endpoint_carrier.rs#L4218) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `lines.join` | [4218](../../src/endpoint_carrier.rs#L4218) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `serde_json::from_slice(                 &fs::read(folder.join("context-usage.projection.json")).expect("projection"),             )             .expect` | [4221](../../src/endpoint_carrier.rs#L4221) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `serde_json::from_slice` | [4221](../../src/endpoint_carrier.rs#L4221) | external-constructor-callback-or-unresolved |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `fs::read(folder.join("context-usage.projection.json")).expect` | [4222](../../src/endpoint_carrier.rs#L4222) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `fs::read` | [4222](../../src/endpoint_carrier.rs#L4222) | external-constructor-callback-or-unresolved |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `saved["value"]["contextUsage"].clone` | [4225](../../src/endpoint_carrier.rs#L4225) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `ProductionCarrierStreams::new` | [4228](../../src/endpoint_carrier.rs#L4228) | external-constructor-callback-or-unresolved |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `streams             .refresh_context_projection(&session)             .expect` | [4229](../../src/endpoint_carrier.rs#L4229), [4237](../../src/endpoint_carrier.rs#L4237), [4245](../../src/endpoint_carrier.rs#L4245) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `streams             .refresh_context_projection` | [4229](../../src/endpoint_carrier.rs#L4229), [4237](../../src/endpoint_carrier.rs#L4237), [4245](../../src/endpoint_carrier.rs#L4245) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `read_usage` | [4232](../../src/endpoint_carrier.rs#L4232), [4240](../../src/endpoint_carrier.rs#L4240), [4248](../../src/endpoint_carrier.rs#L4248) | external-constructor-callback-or-unresolved |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `streams.attach_user_agent_dir` | [4236](../../src/endpoint_carrier.rs#L4236), [4244](../../src/endpoint_carrier.rs#L4244) | receiver-type-required |
| `refresh_context_projection_matches_launch_user_agent_dir_digest` | `lines[7].len` | [4252](../../src/endpoint_carrier.rs#L4252) | receiver-type-required |
