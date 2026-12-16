# provider::request

[Package atlas](index.md) · [Source](../../src/request.rs)

## Declarations

Visibility is the declaration spelling; trait members and reexports require their enclosing interface. `cfg` is not evaluated.

| Symbol | Kind | Visibility | Test / cfg |
|---|---|---|---|
| [provider::request::AdapterId](../../src/request.rs#L14) | enum_item | `pub` |  |
| [provider::request::AdapterId::as_str](../../src/request.rs#L24) | function_item | `pub` |  |
| [provider::request::AdapterId::capabilities](../../src/request.rs#L35) | function_item | `pub` |  |
| [provider::request::Err](../../src/request.rs#L54) | type_item | `private` |  |
| [provider::request::AdapterId::from_str](../../src/request.rs#L56) | function_item | `private` |  |
| [provider::request::ProviderCapabilities](../../src/request.rs#L69) | struct_item | `pub` |  |
| [provider::request::PrepareInput](../../src/request.rs#L76) | struct_item | `pub` |  |
| [provider::request::PreparedRequest](../../src/request.rs#L88) | struct_item | `pub` |  |
| [provider::request::PrepareError](../../src/request.rs#L102) | enum_item | `pub` |  |
| [provider::request::endpoint_origin](../../src/request.rs#L113) | function_item | `pub` |  |
| [provider::request::ToolChoice](../../src/request.rs#L126) | enum_item | `pub` |  |
| [provider::request::prepare](../../src/request.rs#L132) | function_item | `pub` |  |
| [provider::request::prepare_with_tool_choice](../../src/request.rs#L137) | function_item | `pub` |  |
| [provider::request::prepare_with_native_deferred_tools](../../src/request.rs#L144) | function_item | `pub` |  |
| [provider::request::prepare_interaction_poll](../../src/request.rs#L154) | function_item | `pub` |  |
| [provider::request::validate_endpoint_base](../../src/request.rs#L200) | function_item | `private` |  |
| [provider::request::prepare_inner](../../src/request.rs#L210) | function_item | `private` |  |
| [provider::request::encode_request_body](../../src/request.rs#L545) | function_item | `private` |  |
| [provider::request::provider_request_digest](../../src/request.rs#L598) | function_item | `pub` |  |
| [provider::request::provider_request_digest_for_dialect](../../src/request.rs#L609) | function_item | `pub` |  |
| [provider::request::provider_query_key](../../src/request.rs#L644) | function_item | `pub` |  |
| [provider::request::value](../../src/request.rs#L651) | function_item | `private` |  |
| [provider::request::values](../../src/request.rs#L655) | function_item | `private` |  |
| [provider::request::anthropic_max_tokens](../../src/request.rs#L665) | function_item | `private` |  |
| [provider::request::anthropic_budget_for_effort](../../src/request.rs#L685) | function_item | `private` |  |
| [provider::request::extract_google_builtin_tools](../../src/request.rs#L697) | function_item | `private` |  |
| [provider::request::append_google_builtin_tools](../../src/request.rs#L714) | function_item | `private` |  |
| [provider::request::parse_media_resolution](../../src/request.rs#L739) | function_item | `private` |  |
| [provider::request::google_media_resolution_enum](../../src/request.rs#L754) | function_item | `private` |  |
| [provider::request::apply_dialect_controls](../../src/request.rs#L763) | function_item | `private` |  |
| [provider::request::supports_google_title_off_switch](../../src/request.rs#L998) | function_item | `private` |  |
| [provider::request::is_non_reasoning_profile](../../src/request.rs#L1019) | function_item | `private` |  |
| [provider::request::apply_reasoning_disabled](../../src/request.rs#L1032) | function_item | `private` |  |
| [provider::request::apply_title_output_cap](../../src/request.rs#L1094) | function_item | `private` |  |
| [provider::request::unsupported_controls](../../src/request.rs#L1166) | function_item | `private` |  |
| [provider::request::attach_anthropic_breakpoints](../../src/request.rs#L1189) | function_item | `private` |  |
| [provider::request::merge_controls](../../src/request.rs#L1222) | function_item | `private` |  |
| [provider::request::render_responses](../../src/request.rs#L1240) | function_item | `private` |  |
| [provider::request::render_anthropic](../../src/request.rs#L1300) | function_item | `private` |  |
| [provider::request::render_chat](../../src/request.rs#L1393) | function_item | `private` |  |
| [provider::request::render_google_file_part](../../src/request.rs#L1539) | function_item | `private` |  |
| [provider::request::render_google_tool_result](../../src/request.rs#L1570) | function_item | `private` |  |
| [provider::request::render_google](../../src/request.rs#L1642) | function_item | `private` |  |
| [provider::request::google_function_response](../../src/request.rs#L1703) | function_item | `private` |  |
| [provider::request::render_interactions_file_part](../../src/request.rs#L1711) | function_item | `private` |  |
| [provider::request::render_interactions_tool_result](../../src/request.rs#L1746) | function_item | `private` |  |
| [provider::request::render_interactions](../../src/request.rs#L1832) | function_item | `private` |  |
| [provider::request::render_tools](../../src/request.rs#L1924) | function_item | `private` |  |
| [provider::request::normalize_tool_parameters](../../src/request.rs#L1974) | function_item | `private` |  |
| [provider::request::ANTHROPIC_STRICT_UNSUPPORTED](../../src/request.rs#L1991) | const_item | `private` |  |
| [provider::request::anthropic_strict_subset](../../src/request.rs#L2003) | function_item | `private` |  |
| [provider::request::anthropic_root_conditional](../../src/request.rs#L2030) | function_item | `private` |  |
| [provider::request::kimi_nullable_constraints](../../src/request.rs#L2069) | function_item | `private` |  |
| [provider::request::anthropic_conditional_tests::kimi_nullable_bounds_preserve_null_enum_and_reject_composition_collision](../../src/request.rs#L2144) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::anthropic_conditional_tests::only_isolated_single_conditional_is_hoisted_without_losing_constraints](../../src/request.rs#L2163) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::contains_composition_constraints](../../src/request.rs#L2186) | function_item | `private` |  |
| [provider::request::contains_non_strict_object](../../src/request.rs#L2201) | function_item | `private` |  |
| [provider::request::strict_optional_tests::mcp_schema_metadata_and_omitted_empty_required_render_without_losing_constraints](../../src/request.rs#L2236) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::strict_optional_tests::unique_items_in_nullable_array_preserves_constraints_without_strict_mode](../../src/request.rs#L2257) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::strict_optional_tests::optional_fields_keep_their_schema_and_disable_strict_mode](../../src/request.rs#L2274) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::validate_tool_schema](../../src/request.rs#L2299) | function_item | `private` |  |
| [provider::request::item_role](../../src/request.rs#L2342) | function_item | `private` |  |
| [provider::request::sealed_fragments](../../src/request.rs#L2349) | function_item | `private` |  |
| [provider::request::sealed_fragment_value](../../src/request.rs#L2360) | function_item | `private` |  |
| [provider::request::DEGRADED_FILE_TEXT_LIMIT](../../src/request.rs#L2375) | const_item | `private` |  |
| [provider::request::degraded_file_text](../../src/request.rs#L2382) | function_item | `private` |  |
| [provider::request::data_url](../../src/request.rs#L2411) | function_item | `private` |  |
| [provider::request::item_content](../../src/request.rs#L2419) | function_item | `private` |  |
| [provider::request::block_type](../../src/request.rs#L2426) | function_item | `private` |  |
| [provider::request::required_text](../../src/request.rs#L2433) | function_item | `private` |  |
| [provider::request::required_value](../../src/request.rs#L2442) | function_item | `private` |  |
| [provider::request::tool_result_text](../../src/request.rs#L2452) | function_item | `private` |  |
| [provider::request::canonical_argument_string](../../src/request.rs#L2463) | function_item | `private` |  |
| [provider::request::invalid](../../src/request.rs#L2469) | function_item | `private` |  |
| [provider::request::file_degradation_tests::user](../../src/request.rs#L2478) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::file_degradation_tests::file](../../src/request.rs#L2482) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::file_degradation_tests::pdf_on_anthropic_is_still_a_document](../../src/request.rs#L2490) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::file_degradation_tests::text_file_on_anthropic_degrades_to_fenced_text](../../src/request.rs#L2504) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::file_degradation_tests::binary_file_on_chat_completions_degrades_to_the_stub](../../src/request.rs#L2517) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::file_degradation_tests::oversized_utf8_file_degrades_to_the_stub](../../src/request.rs#L2535) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::file_degradation_tests::text_file_on_responses_is_delivered_as_input_file](../../src/request.rs#L2563) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::file_degradation_tests::google_and_interactions_degrade_in_their_native_text_forms](../../src/request.rs#L2588) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::file_degradation_tests::image_files_are_never_degraded](../../src/request.rs#L2611) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::anthropic_tool_adjacency_tests::a_bounded_schema_is_offered_to_anthropic_without_the_strict_claim](../../src/request.rs#L2651) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::anthropic_tool_adjacency_tests::host_state_between_call_and_result_does_not_break_anthropic_adjacency](../../src/request.rs#L2690) | function_item | `private` | test; #[cfg(test)] |

## Imports / reexports

| Local name | Source path | Visibility |
|---|---|---|
| `BTreeMap` | `std::collections::BTreeMap` | `private` |
| `FromStr` | `std::str::FromStr` | `private` |
| `IJsonValue` | `schema::IJsonValue` | `private` |
| `Deserialize` | `serde::Deserialize` | `private` |
| `Serialize` | `serde::Serialize` | `private` |
| `Value` | `serde_json::Value` | `private` |
| `json` | `serde_json::json` | `private` |
| `Digest` | `sha2::Digest` | `private` |
| `Sha256` | `sha2::Sha256` | `private` |
| `Error` | `thiserror::Error` | `private` |
| `DialectId` | `crate::DialectId` | `private` |
| `ProviderTarget` | `crate::ProviderTarget` | `private` |
| `validate_target` | `crate::validate_target` | `private` |
| `*` | `super::*` | `private` |
| `*` | `super::*` | `private` |
| `*` | `super::*` | `private` |
| `_` | `base64::Engine` | `private` |
| `*` | `super::*` | `private` |

## Module declarations

| Module | Visibility | Attributes |
|---|---|---|
| `provider::request::anthropic_conditional_tests` | `private` | #[cfg(test)] |
| `provider::request::strict_optional_tests` | `private` | #[cfg(test)] |
| `provider::request::file_degradation_tests` | `private` | #[cfg(test)] |
| `provider::request::anthropic_tool_adjacency_tests` | `private` | #[cfg(test)] |

## Function call graphs

Edges below are syntactically resolved calls only, including private functions. Graphs partition callers into groups of 20; they are not execution order. All unresolved sites are listed below and in the JSON inventory.

<details><summary>Functions 1–20: 29 direct edges</summary>

```mermaid
flowchart TD
  n0["provider::dialect::validate_target"]
  n1["provider::native_deferred::apply"]
  n2["provider::request::apply_title_output_cap"]
  n3["provider::request::endpoint_origin"]
  n4["provider::request::attach_anthropic_breakpoints"]
  n5["provider::request::merge_controls"]
  n6["provider::request::prepare"]
  n7["provider::request::prepare_with_tool_choice"]
  n8["provider::request::prepare_with_native_deferred_tools"]
  n9["provider::request::prepare_interaction_poll"]
  n10["provider::request::render_google"]
  n11["provider::request::render_tools"]
  n12["provider::request::validate_endpoint_base"]
  n13["provider::request::prepare_inner"]
  n14["provider::request::invalid"]
  n15["provider::request::AdapterId::as_str"]
  n16["provider::request::AdapterId::capabilities"]
  n17["provider::request::encode_request_body"]
  n18["provider::request::AdapterId::from_str"]
  n19["provider::request::provider_request_digest"]
  n20["provider::request::provider_request_digest_for_dialect"]
  n21["provider::request::provider_query_key"]
  n22["provider::request::value"]
  n23["provider::request::values"]
  n24["provider::request::anthropic_max_tokens"]
  n25["provider::request::anthropic_budget_for_effort"]
  n26["provider::request::extract_google_builtin_tools"]
  n27["provider::request::append_google_builtin_tools"]
  n28["provider::request::apply_dialect_controls"]
  n6 --> n7
  n7 --> n13
  n8 --> n13
  n9 --> n0
  n9 --> n12
  n9 --> n14
  n9 --> n20
  n13 --> n0
  n13 --> n1
  n13 --> n2
  n13 --> n4
  n13 --> n5
  n13 --> n10
  n13 --> n11
  n13 --> n12
  n13 --> n14
  n13 --> n17
  n13 --> n20
  n13 --> n21
  n13 --> n22
  n13 --> n23
  n13 --> n26
  n13 --> n27
  n13 --> n28
  n17 --> n14
  n19 --> n20
  n25 --> n14
  n26 --> n14
  n27 --> n14
```

</details>

<details><summary>Functions 21–40: 58 direct edges</summary>

```mermaid
flowchart TD
  n0["provider::request::is_non_reasoning_profile"]
  n1["provider::request::apply_reasoning_disabled"]
  n2["provider::request::apply_title_output_cap"]
  n3["provider::request::unsupported_controls"]
  n4["provider::request::attach_anthropic_breakpoints"]
  n5["provider::request::merge_controls"]
  n6["provider::request::render_responses"]
  n7["provider::request::render_anthropic"]
  n8["provider::request::render_chat"]
  n9["provider::request::render_google_file_part"]
  n10["provider::request::render_google_tool_result"]
  n11["provider::request::render_google"]
  n12["provider::request::google_function_response"]
  n13["provider::request::render_interactions_file_part"]
  n14["provider::request::render_interactions_tool_result"]
  n15["provider::request::render_interactions"]
  n16["provider::request::item_role"]
  n17["provider::request::sealed_fragments"]
  n18["provider::request::sealed_fragment_value"]
  n19["provider::request::degraded_file_text"]
  n20["provider::request::item_content"]
  n21["provider::request::block_type"]
  n22["provider::request::required_text"]
  n23["provider::request::invalid"]
  n24["provider::request::anthropic_budget_for_effort"]
  n25["provider::request::parse_media_resolution"]
  n26["provider::request::google_media_resolution_enum"]
  n27["provider::request::apply_dialect_controls"]
  n28["provider::request::supports_google_title_off_switch"]
  n1 --> n0
  n1 --> n23
  n1 --> n28
  n2 --> n0
  n2 --> n23
  n2 --> n28
  n3 --> n23
  n4 --> n23
  n6 --> n16
  n6 --> n17
  n6 --> n20
  n6 --> n21
  n6 --> n22
  n6 --> n23
  n7 --> n16
  n7 --> n17
  n7 --> n20
  n7 --> n21
  n7 --> n22
  n7 --> n23
  n8 --> n16
  n8 --> n18
  n8 --> n19
  n8 --> n20
  n8 --> n21
  n8 --> n22
  n8 --> n23
  n9 --> n22
  n9 --> n25
  n10 --> n9
  n10 --> n12
  n10 --> n22
  n10 --> n23
  n11 --> n9
  n11 --> n10
  n11 --> n16
  n11 --> n18
  n11 --> n20
  n11 --> n21
  n11 --> n23
  n13 --> n22
  n13 --> n25
  n14 --> n13
  n14 --> n22
  n14 --> n23
  n15 --> n14
  n15 --> n16
  n15 --> n17
  n15 --> n20
  n15 --> n21
  n15 --> n22
  n15 --> n23
  n25 --> n23
  n27 --> n1
  n27 --> n3
  n27 --> n23
  n27 --> n24
  n27 --> n25
```

</details>

<details><summary>Functions 41–60: 26 direct edges</summary>

```mermaid
flowchart TD
  n0["provider::request::render_tools"]
  n1["provider::request::normalize_tool_parameters"]
  n2["provider::request::anthropic_strict_subset"]
  n3["provider::request::anthropic_root_conditional"]
  n4["provider::request::kimi_nullable_constraints"]
  n5["provider::request::contains_composition_constraints"]
  n6["provider::request::contains_non_strict_object"]
  n7["provider::request::validate_tool_schema"]
  n8["provider::request::item_role"]
  n9["provider::request::sealed_fragments"]
  n10["provider::request::sealed_fragment_value"]
  n11["provider::request::degraded_file_text"]
  n12["provider::request::data_url"]
  n13["provider::request::item_content"]
  n14["provider::request::block_type"]
  n15["provider::request::required_text"]
  n16["provider::request::required_value"]
  n17["provider::request::tool_result_text"]
  n18["provider::request::canonical_argument_string"]
  n19["provider::request::invalid"]
  n0 --> n1
  n0 --> n2
  n0 --> n4
  n0 --> n5
  n0 --> n6
  n0 --> n7
  n0 --> n15
  n0 --> n16
  n0 --> n19
  n2 --> n2
  n4 --> n4
  n4 --> n19
  n5 --> n5
  n7 --> n19
  n8 --> n19
  n9 --> n10
  n9 --> n19
  n10 --> n19
  n11 --> n15
  n11 --> n19
  n13 --> n19
  n14 --> n19
  n15 --> n19
  n16 --> n19
  n17 --> n18
  n18 --> n19
```

</details>

## Call sites

Includes test functions (marked in declarations). Receiver-type-required sites need type analysis/manual tracing. Calls in closures are attributed to their enclosing function; their occurrence here does not mean the closure executes immediately.

| Caller | Callee expression | Source lines | Target / classification |
|---|---|---|---|
| `from_str` | `Ok` | [58](../../src/request.rs#L58), [59](../../src/request.rs#L59), [60](../../src/request.rs#L60), [61](../../src/request.rs#L61), [62](../../src/request.rs#L62) | external-constructor-callback-or-unresolved |
| `from_str` | `Err` | [63](../../src/request.rs#L63) | external-constructor-callback-or-unresolved |
| `from_str` | `PrepareError::UnknownAdapter` | [63](../../src/request.rs#L63) | external-constructor-callback-or-unresolved |
| `from_str` | `other.to_owned` | [63](../../src/request.rs#L63) | receiver-type-required |
| `endpoint_origin` | `reqwest::Url::parse(endpoint)         .map_err` | [114](../../src/request.rs#L114) | receiver-type-required |
| `endpoint_origin` | `reqwest::Url::parse` | [114](../../src/request.rs#L114) | external-constructor-callback-or-unresolved |
| `endpoint_origin` | `PrepareError::InvalidEndpoint` | [115](../../src/request.rs#L115), [118](../../src/request.rs#L118), [121](../../src/request.rs#L121) | external-constructor-callback-or-unresolved |
| `endpoint_origin` | `error.to_string` | [115](../../src/request.rs#L115) | receiver-type-required |
| `endpoint_origin` | `url         .host_str()         .ok_or_else` | [116](../../src/request.rs#L116) | receiver-type-required |
| `endpoint_origin` | `url         .host_str` | [116](../../src/request.rs#L116) | receiver-type-required |
| `endpoint_origin` | `"endpoint has no host".to_owned` | [118](../../src/request.rs#L118) | receiver-type-required |
| `endpoint_origin` | `url         .port_or_known_default()         .ok_or_else` | [119](../../src/request.rs#L119) | receiver-type-required |
| `endpoint_origin` | `url         .port_or_known_default` | [119](../../src/request.rs#L119) | receiver-type-required |
| `endpoint_origin` | `"endpoint has no known port".to_owned` | [121](../../src/request.rs#L121) | receiver-type-required |
| `endpoint_origin` | `Ok` | [122](../../src/request.rs#L122) | external-constructor-callback-or-unresolved |
| `prepare` | `prepare_with_tool_choice` | [133](../../src/request.rs#L133) | [provider::request::prepare_with_tool_choice](../../src/request.rs#L137) |
| `prepare_with_tool_choice` | `prepare_inner` | [141](../../src/request.rs#L141) | [provider::request::prepare_inner](../../src/request.rs#L210) |
| `prepare_with_native_deferred_tools` | `prepare_inner` | [149](../../src/request.rs#L149) | [provider::request::prepare_inner](../../src/request.rs#L210) |
| `prepare_with_native_deferred_tools` | `Some` | [149](../../src/request.rs#L149) | external-constructor-callback-or-unresolved |
| `prepare_interaction_poll` | `validate_endpoint_base` | [159](../../src/request.rs#L159) | [provider::request::validate_endpoint_base](../../src/request.rs#L200) |
| `prepare_interaction_poll` | `validate_target(target).map_err` | [161](../../src/request.rs#L161) | receiver-type-required |
| `prepare_interaction_poll` | `validate_target` | [161](../../src/request.rs#L161) | [provider::dialect::validate_target](../../src/dialect.rs#L772) |
| `prepare_interaction_poll` | `PrepareError::InvalidTarget` | [161](../../src/request.rs#L161), [163](../../src/request.rs#L163) | external-constructor-callback-or-unresolved |
| `prepare_interaction_poll` | `error.to_string` | [161](../../src/request.rs#L161) | receiver-type-required |
| `prepare_interaction_poll` | `Err` | [163](../../src/request.rs#L163), [173](../../src/request.rs#L173) | external-constructor-callback-or-unresolved |
| `prepare_interaction_poll` | `"interaction polling requires google_interactions_v1".to_owned` | [164](../../src/request.rs#L164) | receiver-type-required |
| `prepare_interaction_poll` | `interaction_id.is_empty` | [167](../../src/request.rs#L167) | receiver-type-required |
| `prepare_interaction_poll` | `interaction_id.contains` | [170](../../src/request.rs#L170) | receiver-type-required |
| `prepare_interaction_poll` | `interaction_id.bytes().all` | [171](../../src/request.rs#L171) | receiver-type-required |
| `prepare_interaction_poll` | `interaction_id.bytes` | [171](../../src/request.rs#L171) | receiver-type-required |
| `prepare_interaction_poll` | `invalid` | [173](../../src/request.rs#L173) | [provider::request::invalid](../../src/request.rs#L2469) |
| `prepare_interaction_poll` | `BTreeMap::from` | [177](../../src/request.rs#L177) | external-constructor-callback-or-unresolved |
| `prepare_interaction_poll` | `"accept".to_owned` | [177](../../src/request.rs#L177) | receiver-type-required |
| `prepare_interaction_poll` | `"application/json".to_owned` | [177](../../src/request.rs#L177) | receiver-type-required |
| `prepare_interaction_poll` | `provider_request_digest_for_dialect` | [178](../../src/request.rs#L178) | [provider::request::provider_request_digest_for_dialect](../../src/request.rs#L609) |
| `prepare_interaction_poll` | `resolved.dialect.as_str` | [179](../../src/request.rs#L179) | receiver-type-required |
| `prepare_interaction_poll` | `resolved.wire_model` | [182](../../src/request.rs#L182) | receiver-type-required |
| `prepare_interaction_poll` | `Ok` | [186](../../src/request.rs#L186) | external-constructor-callback-or-unresolved |
| `prepare_interaction_poll` | `"GET".to_owned` | [187](../../src/request.rs#L187) | receiver-type-required |
| `prepare_interaction_poll` | `Vec::new` | [192](../../src/request.rs#L192) | external-constructor-callback-or-unresolved |
| `validate_endpoint_base` | `endpoint.trim_end_matches` | [201](../../src/request.rs#L201) | receiver-type-required |
| `validate_endpoint_base` | `configured_base.starts_with` | [202](../../src/request.rs#L202), [203](../../src/request.rs#L203) | receiver-type-required |
| `validate_endpoint_base` | `Err` | [205](../../src/request.rs#L205) | external-constructor-callback-or-unresolved |
| `validate_endpoint_base` | `PrepareError::InvalidEndpoint` | [205](../../src/request.rs#L205) | external-constructor-callback-or-unresolved |
| `validate_endpoint_base` | `endpoint.to_owned` | [205](../../src/request.rs#L205) | receiver-type-required |
| `validate_endpoint_base` | `Ok` | [207](../../src/request.rs#L207) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `validate_endpoint_base` | [215](../../src/request.rs#L215) | [provider::request::validate_endpoint_base](../../src/request.rs#L200) |
| `prepare_inner` | `validate_target(&input.target)         .map_err` | [216](../../src/request.rs#L216) | receiver-type-required |
| `prepare_inner` | `validate_target` | [216](../../src/request.rs#L216) | [provider::dialect::validate_target](../../src/dialect.rs#L772) |
| `prepare_inner` | `PrepareError::InvalidTarget` | [217](../../src/request.rs#L217), [228](../../src/request.rs#L228), [235](../../src/request.rs#L235) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `error.to_string` | [217](../../src/request.rs#L217), [225](../../src/request.rs#L225) | receiver-type-required |
| `prepare_inner` | `dialect.family` | [219](../../src/request.rs#L219) | receiver-type-required |
| `prepare_inner` | `resolved.wire_model` | [220](../../src/request.rs#L220) | receiver-type-required |
| `prepare_inner` | `value` | [221](../../src/request.rs#L221), [249](../../src/request.rs#L249) | [provider::request::value](../../src/request.rs#L651) |
| `prepare_inner` | `profile.get` | [222](../../src/request.rs#L222), [232](../../src/request.rs#L232) | receiver-type-required |
| `prepare_inner` | `Some` | [223](../../src/request.rs#L223), [233](../../src/request.rs#L233), [431](../../src/request.rs#L431) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `serde_json::to_value(&input.target)                 .map_err` | [224](../../src/request.rs#L224) | receiver-type-required |
| `prepare_inner` | `serde_json::to_value` | [224](../../src/request.rs#L224) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `PrepareError::InvalidJson` | [225](../../src/request.rs#L225), [288](../../src/request.rs#L288) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `Err` | [228](../../src/request.rs#L228), [235](../../src/request.rs#L235), [254](../../src/request.rs#L254), [288](../../src/request.rs#L288), [415](../../src/request.rs#L415), [479](../../src/request.rs#L479) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `"epoch target does not match request target".to_owned` | [229](../../src/request.rs#L229) | receiver-type-required |
| `prepare_inner` | `profile.get("serializer_revision").and_then` | [232](../../src/request.rs#L232) | receiver-type-required |
| `prepare_inner` | `"epoch serializer revision does not match request target".to_owned` | [236](../../src/request.rs#L236) | receiver-type-required |
| `prepare_inner` | `profile         .get("system")         .and_then(Value::as_str)         .unwrap_or_default` | [239](../../src/request.rs#L239) | receiver-type-required |
| `prepare_inner` | `profile         .get("system")         .and_then` | [239](../../src/request.rs#L239) | receiver-type-required |
| `prepare_inner` | `profile         .get` | [239](../../src/request.rs#L239), [243](../../src/request.rs#L243) | receiver-type-required |
| `prepare_inner` | `profile         .get("controls")         .and_then(Value::as_object)         .cloned()         .unwrap_or_default` | [243](../../src/request.rs#L243) | receiver-type-required |
| `prepare_inner` | `profile         .get("controls")         .and_then(Value::as_object)         .cloned` | [243](../../src/request.rs#L243) | receiver-type-required |
| `prepare_inner` | `profile         .get("controls")         .and_then` | [243](../../src/request.rs#L243) | receiver-type-required |
| `prepare_inner` | `values` | [248](../../src/request.rs#L248) | [provider::request::values](../../src/request.rs#L655) |
| `prepare_inner` | `controls.remove` | [250](../../src/request.rs#L250), [251](../../src/request.rs#L251) | receiver-type-required |
| `prepare_inner` | `invalid` | [254](../../src/request.rs#L254), [264](../../src/request.rs#L264), [391](../../src/request.rs#L391), [415](../../src/request.rs#L415), [459](../../src/request.rs#L459), [479](../../src/request.rs#L479) | [provider::request::invalid](../../src/request.rs#L2469) |
| `prepare_inner` | `controls         .remove("title_max_output_tokens")         .map(&#124;value&#124; {             value                 .as_u64()                 .filter(&#124;cap&#124; *cap > 0)                 .ok_or_else(&#124;&#124; invalid("title_max_output_tokens must be a positive integer"))         })         .transpose` | [258](../../src/request.rs#L258) | receiver-type-required |
| `prepare_inner` | `controls         .remove("title_max_output_tokens")         .map` | [258](../../src/request.rs#L258) | receiver-type-required |
| `prepare_inner` | `controls         .remove` | [258](../../src/request.rs#L258) | receiver-type-required |
| `prepare_inner` | `value                 .as_u64()                 .filter(&#124;cap&#124; *cap > 0)                 .ok_or_else` | [261](../../src/request.rs#L261) | receiver-type-required |
| `prepare_inner` | `value                 .as_u64()                 .filter` | [261](../../src/request.rs#L261) | receiver-type-required |
| `prepare_inner` | `value                 .as_u64` | [261](../../src/request.rs#L261) | receiver-type-required |
| `prepare_inner` | `extract_google_builtin_tools` | [271](../../src/request.rs#L271) | [provider::request::extract_google_builtin_tools](../../src/request.rs#L697) |
| `prepare_inner` | `Vec::new` | [273](../../src/request.rs#L273) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `apply_dialect_controls` | [275](../../src/request.rs#L275) | [provider::request::apply_dialect_controls](../../src/request.rs#L763) |
| `prepare_inner` | `controls         .get("thinking")         .and_then(&#124;thinking&#124; thinking.get("budget_tokens"))         .and_then` | [281](../../src/request.rs#L281) | receiver-type-required |
| `prepare_inner` | `controls         .get("thinking")         .and_then` | [281](../../src/request.rs#L281) | receiver-type-required |
| `prepare_inner` | `controls         .get` | [281](../../src/request.rs#L281) | receiver-type-required |
| `prepare_inner` | `thinking.get` | [283](../../src/request.rs#L283) | receiver-type-required |
| `prepare_inner` | `Value::from` | [286](../../src/request.rs#L286), [336](../../src/request.rs#L336), [392](../../src/request.rs#L392) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `anthropic_max_tokens` | [286](../../src/request.rs#L286) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `input.continuation_id.is_some` | [287](../../src/request.rs#L287) | receiver-type-required |
| `prepare_inner` | `dialect.server_managed` | [287](../../src/request.rs#L287) | receiver-type-required |
| `prepare_inner` | `"stateless adapter cannot receive continuation_id".to_owned` | [289](../../src/request.rs#L289) | receiver-type-required |
| `prepare_inner` | `"/responses".to_owned` | [294](../../src/request.rs#L294) | receiver-type-required |
| `prepare_inner` | `"/messages".to_owned` | [298](../../src/request.rs#L298) | receiver-type-required |
| `prepare_inner` | `serde_json::Map::from_iter` | [307](../../src/request.rs#L307) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `"contents".to_owned` | [309](../../src/request.rs#L309) | receiver-type-required |
| `prepare_inner` | `Value::Array` | [310](../../src/request.rs#L310) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `render_google` | [310](../../src/request.rs#L310) | [provider::request::render_google](../../src/request.rs#L1642) |
| `prepare_inner` | `"tools".to_owned` | [312](../../src/request.rs#L312) | receiver-type-required |
| `prepare_inner` | `render_tools` | [312](../../src/request.rs#L312) | [provider::request::render_tools](../../src/request.rs#L1924) |
| `prepare_inner` | `system.is_empty` | [314](../../src/request.rs#L314) | receiver-type-required |
| `prepare_inner` | `generation_body.insert` | [315](../../src/request.rs#L315) | receiver-type-required |
| `prepare_inner` | `"systemInstruction".to_owned` | [316](../../src/request.rs#L316) | receiver-type-required |
| `prepare_inner` | `Value::Object` | [320](../../src/request.rs#L320) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `"/interactions".to_owned` | [323](../../src/request.rs#L323) | receiver-type-required |
| `prepare_inner` | `"/chat/completions".to_owned` | [327](../../src/request.rs#L327) | receiver-type-required |
| `prepare_inner` | `resolved.max_output_tokens` | [332](../../src/request.rs#L332), [377](../../src/request.rs#L377) | receiver-type-required |
| `prepare_inner` | `body.as_object_mut()             .expect("chat body is an object")             .insert` | [334](../../src/request.rs#L334), [339](../../src/request.rs#L339) | receiver-type-required |
| `prepare_inner` | `body.as_object_mut()             .expect` | [334](../../src/request.rs#L334), [339](../../src/request.rs#L339), [344](../../src/request.rs#L344), [366](../../src/request.rs#L366) | receiver-type-required |
| `prepare_inner` | `body.as_object_mut` | [334](../../src/request.rs#L334), [339](../../src/request.rs#L339), [344](../../src/request.rs#L344), [353](../../src/request.rs#L353), [366](../../src/request.rs#L366) | receiver-type-required |
| `prepare_inner` | `"max_tokens".to_owned` | [336](../../src/request.rs#L336) | receiver-type-required |
| `prepare_inner` | `"stream_options".to_owned` | [341](../../src/request.rs#L341) | receiver-type-required |
| `prepare_inner` | `body.as_object_mut()             .expect("Responses body is an object")             .insert` | [344](../../src/request.rs#L344) | receiver-type-required |
| `prepare_inner` | `"store".to_owned` | [346](../../src/request.rs#L346) | receiver-type-required |
| `prepare_inner` | `Value::Bool` | [346](../../src/request.rs#L346) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `attach_anthropic_breakpoints` | [352](../../src/request.rs#L352) | [provider::request::attach_anthropic_breakpoints](../../src/request.rs#L1189) |
| `prepare_inner` | `body.as_object_mut().expect` | [353](../../src/request.rs#L353) | receiver-type-required |
| `prepare_inner` | `resolved.refusal_fallback` | [354](../../src/request.rs#L354), [502](../../src/request.rs#L502) | receiver-type-required |
| `prepare_inner` | `object.insert` | [355](../../src/request.rs#L355) | receiver-type-required |
| `prepare_inner` | `"fallbacks".to_owned` | [355](../../src/request.rs#L355) | receiver-type-required |
| `prepare_inner` | `Value::String` | [355](../../src/request.rs#L355), [368](../../src/request.rs#L368) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `"default".to_owned` | [355](../../src/request.rs#L355) | receiver-type-required |
| `prepare_inner` | `body.as_object_mut()             .expect("adapter request bodies are objects")             .insert` | [366](../../src/request.rs#L366) | receiver-type-required |
| `prepare_inner` | `field.to_owned` | [368](../../src/request.rs#L368) | receiver-type-required |
| `prepare_inner` | `continuation.clone` | [368](../../src/request.rs#L368) | receiver-type-required |
| `prepare_inner` | `merge_controls` | [370](../../src/request.rs#L370) | [provider::request::merge_controls](../../src/request.rs#L1222) |
| `prepare_inner` | `google_builtin_tools.is_empty` | [371](../../src/request.rs#L371) | receiver-type-required |
| `prepare_inner` | `append_google_builtin_tools` | [372](../../src/request.rs#L372) | [provider::request::append_google_builtin_tools](../../src/request.rs#L714) |
| `prepare_inner` | `body             .as_object_mut()             .expect("Google body is an object")             .entry(config_key.to_owned())             .or_insert_with` | [384](../../src/request.rs#L384) | receiver-type-required |
| `prepare_inner` | `body             .as_object_mut()             .expect("Google body is an object")             .entry` | [384](../../src/request.rs#L384) | receiver-type-required |
| `prepare_inner` | `body             .as_object_mut()             .expect` | [384](../../src/request.rs#L384) | receiver-type-required |
| `prepare_inner` | `body             .as_object_mut` | [384](../../src/request.rs#L384) | receiver-type-required |
| `prepare_inner` | `config_key.to_owned` | [387](../../src/request.rs#L387) | receiver-type-required |
| `prepare_inner` | `config             .as_object_mut()             .ok_or_else(&#124;&#124; invalid(format!("{config_key} must be an object")))?             .insert` | [389](../../src/request.rs#L389) | receiver-type-required |
| `prepare_inner` | `config             .as_object_mut()             .ok_or_else` | [389](../../src/request.rs#L389) | receiver-type-required |
| `prepare_inner` | `config             .as_object_mut` | [389](../../src/request.rs#L389) | receiver-type-required |
| `prepare_inner` | `field_key.to_owned` | [392](../../src/request.rs#L392) | receiver-type-required |
| `prepare_inner` | `apply_title_output_cap` | [395](../../src/request.rs#L395) | [provider::request::apply_title_output_cap](../../src/request.rs#L1094) |
| `prepare_inner` | `tools.as_array().is_none_or` | [414](../../src/request.rs#L414) | receiver-type-required |
| `prepare_inner` | `tools.as_array` | [414](../../src/request.rs#L414) | receiver-type-required |
| `prepare_inner` | `body.pointer("/thinking/type").and_then` | [431](../../src/request.rs#L431) | receiver-type-required |
| `prepare_inner` | `body.pointer` | [431](../../src/request.rs#L431) | receiver-type-required |
| `prepare_inner` | `resolved.forced_tool_choice` | [432](../../src/request.rs#L432) | receiver-type-required |
| `prepare_inner` | `body                     .as_object_mut()                     .expect("Interactions body is an object")                     .entry("generation_config".to_owned())                     .or_insert_with` | [452](../../src/request.rs#L452) | receiver-type-required |
| `prepare_inner` | `body                     .as_object_mut()                     .expect("Interactions body is an object")                     .entry` | [452](../../src/request.rs#L452) | receiver-type-required |
| `prepare_inner` | `body                     .as_object_mut()                     .expect` | [452](../../src/request.rs#L452) | receiver-type-required |
| `prepare_inner` | `body                     .as_object_mut` | [452](../../src/request.rs#L452) | receiver-type-required |
| `prepare_inner` | `"generation_config".to_owned` | [455](../../src/request.rs#L455) | receiver-type-required |
| `prepare_inner` | `config                     .as_object_mut()                     .ok_or_else(&#124;&#124; invalid("generation_config must be an object"))?                     .insert` | [457](../../src/request.rs#L457) | receiver-type-required |
| `prepare_inner` | `config                     .as_object_mut()                     .ok_or_else` | [457](../../src/request.rs#L457) | receiver-type-required |
| `prepare_inner` | `config                     .as_object_mut` | [457](../../src/request.rs#L457) | receiver-type-required |
| `prepare_inner` | `"tool_choice".to_owned` | [460](../../src/request.rs#L460) | receiver-type-required |
| `prepare_inner` | `item                 .get("content")                 .and_then(Value::as_array)                 .into_iter()                 .flatten` | [466](../../src/request.rs#L466) | receiver-type-required |
| `prepare_inner` | `item                 .get("content")                 .and_then(Value::as_array)                 .into_iter` | [466](../../src/request.rs#L466) | receiver-type-required |
| `prepare_inner` | `item                 .get("content")                 .and_then` | [466](../../src/request.rs#L466) | receiver-type-required |
| `prepare_inner` | `item                 .get` | [466](../../src/request.rs#L466) | receiver-type-required |
| `prepare_inner` | `native                         .references                         .iter()                         .any` | [474](../../src/request.rs#L474) | receiver-type-required |
| `prepare_inner` | `native                         .references                         .iter` | [474](../../src/request.rs#L474) | receiver-type-required |
| `prepare_inner` | `crate::native_deferred::apply` | [485](../../src/request.rs#L485) | [provider::native_deferred::apply](../../src/native_deferred.rs#L36) |
| `prepare_inner` | `encode_request_body` | [487](../../src/request.rs#L487) | [provider::request::encode_request_body](../../src/request.rs#L545) |
| `prepare_inner` | `BTreeMap::from` | [488](../../src/request.rs#L488) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `"accept".to_owned` | [490](../../src/request.rs#L490) | receiver-type-required |
| `prepare_inner` | `if input.stream {                 "text/event-stream"             } else {                 "application/json"             }             .to_owned` | [491](../../src/request.rs#L491) | receiver-type-required |
| `prepare_inner` | `"content-type".to_owned` | [498](../../src/request.rs#L498) | receiver-type-required |
| `prepare_inner` | `"application/json".to_owned` | [498](../../src/request.rs#L498) | receiver-type-required |
| `prepare_inner` | `headers_without_secret.insert` | [501](../../src/request.rs#L501), [503](../../src/request.rs#L503) | receiver-type-required |
| `prepare_inner` | `"anthropic-version".to_owned` | [501](../../src/request.rs#L501) | receiver-type-required |
| `prepare_inner` | `"2023-06-01".to_owned` | [501](../../src/request.rs#L501) | receiver-type-required |
| `prepare_inner` | `"anthropic-beta".to_owned` | [504](../../src/request.rs#L504), [512](../../src/request.rs#L512) | receiver-type-required |
| `prepare_inner` | `"server-side-fallback-2026-07-01".to_owned` | [505](../../src/request.rs#L505) | receiver-type-required |
| `prepare_inner` | `headers_without_secret             .entry("anthropic-beta".to_owned())             .or_default` | [511](../../src/request.rs#L511) | receiver-type-required |
| `prepare_inner` | `headers_without_secret             .entry` | [511](../../src/request.rs#L511) | receiver-type-required |
| `prepare_inner` | `beta.is_empty` | [514](../../src/request.rs#L514) | receiver-type-required |
| `prepare_inner` | `beta.push` | [515](../../src/request.rs#L515) | receiver-type-required |
| `prepare_inner` | `beta.push_str` | [517](../../src/request.rs#L517) | receiver-type-required |
| `prepare_inner` | `provider_request_digest_for_dialect` | [519](../../src/request.rs#L519) | [provider::request::provider_request_digest_for_dialect](../../src/request.rs#L609) |
| `prepare_inner` | `dialect.as_str` | [520](../../src/request.rs#L520) | receiver-type-required |
| `prepare_inner` | `adapter.capabilities` | [527](../../src/request.rs#L527) | receiver-type-required |
| `prepare_inner` | `capabilities         .query_by_identity         .then` | [528](../../src/request.rs#L528) | receiver-type-required |
| `prepare_inner` | `provider_query_key` | [530](../../src/request.rs#L530) | [provider::request::provider_query_key](../../src/request.rs#L644) |
| `prepare_inner` | `Ok` | [531](../../src/request.rs#L531) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `"POST".to_owned` | [532](../../src/request.rs#L532) | receiver-type-required |
| `prepare_inner` | `u64::try_from(body.len()).unwrap_or` | [537](../../src/request.rs#L537) | receiver-type-required |
| `prepare_inner` | `u64::try_from` | [537](../../src/request.rs#L537) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `body.len` | [537](../../src/request.rs#L537) | receiver-type-required |
| `encode_request_body` | `serde_json_canonicalizer::to_vec(body)             .map_err` | [550](../../src/request.rs#L550) | receiver-type-required |
| `encode_request_body` | `serde_json_canonicalizer::to_vec` | [550](../../src/request.rs#L550), [590](../../src/request.rs#L590) | external-constructor-callback-or-unresolved |
| `encode_request_body` | `PrepareError::InvalidJson` | [551](../../src/request.rs#L551), [586](../../src/request.rs#L586), [591](../../src/request.rs#L591) | external-constructor-callback-or-unresolved |
| `encode_request_body` | `error.to_string` | [551](../../src/request.rs#L551), [586](../../src/request.rs#L586), [591](../../src/request.rs#L591) | receiver-type-required |
| `encode_request_body` | `body         .as_object()         .ok_or_else` | [553](../../src/request.rs#L553) | receiver-type-required |
| `encode_request_body` | `body         .as_object` | [553](../../src/request.rs#L553) | receiver-type-required |
| `encode_request_body` | `invalid` | [555](../../src/request.rs#L555), [569](../../src/request.rs#L569) | [provider::request::invalid](../../src/request.rs#L2469) |
| `encode_request_body` | `object.keys().any` | [568](../../src/request.rs#L568) | receiver-type-required |
| `encode_request_body` | `object.keys` | [568](../../src/request.rs#L568) | receiver-type-required |
| `encode_request_body` | `order.contains` | [568](../../src/request.rs#L568) | receiver-type-required |
| `encode_request_body` | `key.as_str` | [568](../../src/request.rs#L568) | receiver-type-required |
| `encode_request_body` | `Err` | [569](../../src/request.rs#L569) | external-constructor-callback-or-unresolved |
| `encode_request_body` | `object.get` | [577](../../src/request.rs#L577) | receiver-type-required |
| `encode_request_body` | `bytes.push` | [581](../../src/request.rs#L581), [588](../../src/request.rs#L588), [594](../../src/request.rs#L594) | receiver-type-required |
| `encode_request_body` | `bytes.extend_from_slice` | [584](../../src/request.rs#L584), [589](../../src/request.rs#L589) | receiver-type-required |
| `encode_request_body` | `serde_json::to_vec(key)                 .map_err` | [585](../../src/request.rs#L585) | receiver-type-required |
| `encode_request_body` | `serde_json::to_vec` | [585](../../src/request.rs#L585) | external-constructor-callback-or-unresolved |
| `encode_request_body` | `serde_json_canonicalizer::to_vec(value)                 .map_err` | [590](../../src/request.rs#L590) | receiver-type-required |
| `encode_request_body` | `Ok` | [595](../../src/request.rs#L595) | external-constructor-callback-or-unresolved |
| `provider_request_digest` | `provider_request_digest_for_dialect` | [606](../../src/request.rs#L606) | [provider::request::provider_request_digest_for_dialect](../../src/request.rs#L609) |
| `provider_request_digest` | `adapter.as_str` | [606](../../src/request.rs#L606) | receiver-type-required |
| `provider_request_digest_for_dialect` | `headers         .keys()         .any` | [617](../../src/request.rs#L617) | receiver-type-required |
| `provider_request_digest_for_dialect` | `headers         .keys` | [617](../../src/request.rs#L617) | receiver-type-required |
| `provider_request_digest_for_dialect` | `name.to_ascii_lowercase` | [619](../../src/request.rs#L619) | receiver-type-required |
| `provider_request_digest_for_dialect` | `Err` | [621](../../src/request.rs#L621) | external-constructor-callback-or-unresolved |
| `provider_request_digest_for_dialect` | `PrepareError::InvalidJson` | [621](../../src/request.rs#L621), [626](../../src/request.rs#L626) | external-constructor-callback-or-unresolved |
| `provider_request_digest_for_dialect` | `"header names must be lowercase".to_owned` | [622](../../src/request.rs#L622) | receiver-type-required |
| `provider_request_digest_for_dialect` | `serde_json_canonicalizer::to_vec(headers)         .map_err` | [625](../../src/request.rs#L625) | receiver-type-required |
| `provider_request_digest_for_dialect` | `serde_json_canonicalizer::to_vec` | [625](../../src/request.rs#L625) | external-constructor-callback-or-unresolved |
| `provider_request_digest_for_dialect` | `error.to_string` | [626](../../src/request.rs#L626) | receiver-type-required |
| `provider_request_digest_for_dialect` | `Sha256::new` | [627](../../src/request.rs#L627) | external-constructor-callback-or-unresolved |
| `provider_request_digest_for_dialect` | `hasher.update` | [628](../../src/request.rs#L628), [629](../../src/request.rs#L629), [630](../../src/request.rs#L630), [631](../../src/request.rs#L631), [632](../../src/request.rs#L632), [633](../../src/request.rs#L633), [634](../../src/request.rs#L634), [635](../../src/request.rs#L635), [636](../../src/request.rs#L636), [637](../../src/request.rs#L637), [638](../../src/request.rs#L638), [639](../../src/request.rs#L639) | receiver-type-required |
| `provider_request_digest_for_dialect` | `dialect_id.as_bytes` | [629](../../src/request.rs#L629) | receiver-type-required |
| `provider_request_digest_for_dialect` | `method.to_ascii_uppercase().as_bytes` | [631](../../src/request.rs#L631) | receiver-type-required |
| `provider_request_digest_for_dialect` | `method.to_ascii_uppercase` | [631](../../src/request.rs#L631) | receiver-type-required |
| `provider_request_digest_for_dialect` | `final_url.as_bytes` | [633](../../src/request.rs#L633) | receiver-type-required |
| `provider_request_digest_for_dialect` | `model.as_bytes` | [635](../../src/request.rs#L635) | receiver-type-required |
| `provider_request_digest_for_dialect` | `Ok` | [640](../../src/request.rs#L640) | external-constructor-callback-or-unresolved |
| `provider_query_key` | `Sha256::new` | [645](../../src/request.rs#L645) | external-constructor-callback-or-unresolved |
| `provider_query_key` | `hasher.update` | [646](../../src/request.rs#L646), [647](../../src/request.rs#L647) | receiver-type-required |
| `provider_query_key` | `attempt_id.as_bytes` | [647](../../src/request.rs#L647) | receiver-type-required |
| `value` | `serde_json::to_value(value).expect` | [652](../../src/request.rs#L652) | receiver-type-required |
| `value` | `serde_json::to_value` | [652](../../src/request.rs#L652) | external-constructor-callback-or-unresolved |
| `values` | `values.iter().map(value).collect` | [656](../../src/request.rs#L656) | receiver-type-required |
| `values` | `values.iter().map` | [656](../../src/request.rs#L656) | receiver-type-required |
| `values` | `values.iter` | [656](../../src/request.rs#L656) | receiver-type-required |
| `anthropic_max_tokens` | `profile.max_output_tokens` | [670](../../src/request.rs#L670) | receiver-type-required |
| `anthropic_max_tokens` | `base.max` | [680](../../src/request.rs#L680) | receiver-type-required |
| `anthropic_max_tokens` | `budget.saturating_add` | [680](../../src/request.rs#L680) | receiver-type-required |
| `anthropic_budget_for_effort` | `Ok` | [687](../../src/request.rs#L687), [688](../../src/request.rs#L688), [689](../../src/request.rs#L689), [690](../../src/request.rs#L690) | external-constructor-callback-or-unresolved |
| `anthropic_budget_for_effort` | `Err` | [691](../../src/request.rs#L691) | external-constructor-callback-or-unresolved |
| `anthropic_budget_for_effort` | `invalid` | [691](../../src/request.rs#L691) | [provider::request::invalid](../../src/request.rs#L2469) |
| `extract_google_builtin_tools` | `Vec::new` | [700](../../src/request.rs#L700) | external-constructor-callback-or-unresolved |
| `extract_google_builtin_tools` | `controls.remove` | [702](../../src/request.rs#L702) | receiver-type-required |
| `extract_google_builtin_tools` | `value.as_bool` | [705](../../src/request.rs#L705) | receiver-type-required |
| `extract_google_builtin_tools` | `enabled.push` | [706](../../src/request.rs#L706) | receiver-type-required |
| `extract_google_builtin_tools` | `Err` | [708](../../src/request.rs#L708) | external-constructor-callback-or-unresolved |
| `extract_google_builtin_tools` | `invalid` | [708](../../src/request.rs#L708) | [provider::request::invalid](../../src/request.rs#L2469) |
| `extract_google_builtin_tools` | `Ok` | [711](../../src/request.rs#L711) | external-constructor-callback-or-unresolved |
| `append_google_builtin_tools` | `body         .as_object_mut()         .ok_or_else(&#124;&#124; invalid("provider request body must be an object"))?         .entry("tools".to_owned())         .or_insert_with(&#124;&#124; Value::Array(Vec::new()))         .as_array_mut()         .ok_or_else` | [719](../../src/request.rs#L719) | receiver-type-required |
| `append_google_builtin_tools` | `body         .as_object_mut()         .ok_or_else(&#124;&#124; invalid("provider request body must be an object"))?         .entry("tools".to_owned())         .or_insert_with(&#124;&#124; Value::Array(Vec::new()))         .as_array_mut` | [719](../../src/request.rs#L719) | receiver-type-required |
| `append_google_builtin_tools` | `body         .as_object_mut()         .ok_or_else(&#124;&#124; invalid("provider request body must be an object"))?         .entry("tools".to_owned())         .or_insert_with` | [719](../../src/request.rs#L719) | receiver-type-required |
| `append_google_builtin_tools` | `body         .as_object_mut()         .ok_or_else(&#124;&#124; invalid("provider request body must be an object"))?         .entry` | [719](../../src/request.rs#L719) | receiver-type-required |
| `append_google_builtin_tools` | `body         .as_object_mut()         .ok_or_else` | [719](../../src/request.rs#L719) | receiver-type-required |
| `append_google_builtin_tools` | `body         .as_object_mut` | [719](../../src/request.rs#L719) | receiver-type-required |
| `append_google_builtin_tools` | `invalid` | [721](../../src/request.rs#L721), [725](../../src/request.rs#L725) | [provider::request::invalid](../../src/request.rs#L2469) |
| `append_google_builtin_tools` | `"tools".to_owned` | [722](../../src/request.rs#L722) | receiver-type-required |
| `append_google_builtin_tools` | `Value::Array` | [723](../../src/request.rs#L723) | external-constructor-callback-or-unresolved |
| `append_google_builtin_tools` | `Vec::new` | [723](../../src/request.rs#L723) | external-constructor-callback-or-unresolved |
| `append_google_builtin_tools` | `array.push` | [734](../../src/request.rs#L734) | receiver-type-required |
| `append_google_builtin_tools` | `Ok` | [736](../../src/request.rs#L736) | external-constructor-callback-or-unresolved |
| `parse_media_resolution` | `Ok` | [741](../../src/request.rs#L741), [747](../../src/request.rs#L747), [748](../../src/request.rs#L748), [749](../../src/request.rs#L749) | external-constructor-callback-or-unresolved |
| `parse_media_resolution` | `value.as_str` | [743](../../src/request.rs#L743) | receiver-type-required |
| `parse_media_resolution` | `Err` | [744](../../src/request.rs#L744), [750](../../src/request.rs#L750) | external-constructor-callback-or-unresolved |
| `parse_media_resolution` | `invalid` | [744](../../src/request.rs#L744), [750](../../src/request.rs#L750) | [provider::request::invalid](../../src/request.rs#L2469) |
| `parse_media_resolution` | `Some` | [747](../../src/request.rs#L747), [748](../../src/request.rs#L748), [749](../../src/request.rs#L749) | external-constructor-callback-or-unresolved |
| `apply_dialect_controls` | `parse_media_resolution` | [774](../../src/request.rs#L774) | [provider::request::parse_media_resolution](../../src/request.rs#L739) |
| `apply_dialect_controls` | `controls.remove("media_resolution").as_ref` | [774](../../src/request.rs#L774) | receiver-type-required |
| `apply_dialect_controls` | `controls.remove` | [774](../../src/request.rs#L774) | receiver-type-required |
| `apply_dialect_controls` | `controls             .remove("response_json_schema")             .map(&#124;schema&#124; {                 if schema.is_object() {                     Ok(schema)                 } else {                     Err(invalid("response_json_schema must be a JSON schema object"))                 }             })             .transpose` | [782](../../src/request.rs#L782) | receiver-type-required |
| `apply_dialect_controls` | `controls             .remove("response_json_schema")             .map` | [782](../../src/request.rs#L782) | receiver-type-required |
| `apply_dialect_controls` | `controls             .remove` | [782](../../src/request.rs#L782), [796](../../src/request.rs#L796) | receiver-type-required |
| `apply_dialect_controls` | `schema.is_object` | [785](../../src/request.rs#L785) | receiver-type-required |
| `apply_dialect_controls` | `Ok` | [786](../../src/request.rs#L786), [995](../../src/request.rs#L995) | external-constructor-callback-or-unresolved |
| `apply_dialect_controls` | `Err` | [788](../../src/request.rs#L788), [903](../../src/request.rs#L903), [911](../../src/request.rs#L911), [916](../../src/request.rs#L916), [934](../../src/request.rs#L934) | external-constructor-callback-or-unresolved |
| `apply_dialect_controls` | `invalid` | [788](../../src/request.rs#L788), [801](../../src/request.rs#L801), [821](../../src/request.rs#L821), [828](../../src/request.rs#L828), [903](../../src/request.rs#L903), [911](../../src/request.rs#L911), [916](../../src/request.rs#L916), [934](../../src/request.rs#L934), [962](../../src/request.rs#L962), [979](../../src/request.rs#L979) | [provider::request::invalid](../../src/request.rs#L2469) |
| `apply_dialect_controls` | `controls             .remove("background")             .map(&#124;value&#124; {                 value                     .as_bool()                     .ok_or_else(&#124;&#124; invalid("background must be a boolean"))             })             .transpose` | [796](../../src/request.rs#L796) | receiver-type-required |
| `apply_dialect_controls` | `controls             .remove("background")             .map` | [796](../../src/request.rs#L796) | receiver-type-required |
| `apply_dialect_controls` | `value                     .as_bool()                     .ok_or_else` | [799](../../src/request.rs#L799) | receiver-type-required |
| `apply_dialect_controls` | `value                     .as_bool` | [799](../../src/request.rs#L799) | receiver-type-required |
| `apply_dialect_controls` | `controls.is_empty` | [810](../../src/request.rs#L810) | receiver-type-required |
| `apply_dialect_controls` | `unsupported_controls` | [811](../../src/request.rs#L811) | [provider::request::unsupported_controls](../../src/request.rs#L1166) |
| `apply_dialect_controls` | `apply_reasoning_disabled` | [814](../../src/request.rs#L814) | [provider::request::apply_reasoning_disabled](../../src/request.rs#L1032) |
| `apply_dialect_controls` | `reasoning_effort.is_some` | [814](../../src/request.rs#L814) | receiver-type-required |
| `apply_dialect_controls` | `reasoning_effort             .as_ref()             .map(&#124;value&#124; {                 let value = value                     .as_str()                     .ok_or_else(&#124;&#124; invalid("reasoning_effort must be a string"))?;                 profile                     .reasoning_efforts()                     .iter()                     .any(&#124;item&#124; item == value)                     .then_some(value)                     .ok_or_else(&#124;&#124; {                         invalid(format!(                             "reasoning_effort {value} is unsupported by exact dialect {}",                             dialect.as_str()                         ))                     })             })             .transpose` | [816](../../src/request.rs#L816) | receiver-type-required |
| `apply_dialect_controls` | `reasoning_effort             .as_ref()             .map` | [816](../../src/request.rs#L816) | receiver-type-required |
| `apply_dialect_controls` | `reasoning_effort             .as_ref` | [816](../../src/request.rs#L816) | receiver-type-required |
| `apply_dialect_controls` | `value                     .as_str()                     .ok_or_else` | [819](../../src/request.rs#L819) | receiver-type-required |
| `apply_dialect_controls` | `value                     .as_str` | [819](../../src/request.rs#L819) | receiver-type-required |
| `apply_dialect_controls` | `profile                     .reasoning_efforts()                     .iter()                     .any(&#124;item&#124; item == value)                     .then_some(value)                     .ok_or_else` | [822](../../src/request.rs#L822) | receiver-type-required |
| `apply_dialect_controls` | `profile                     .reasoning_efforts()                     .iter()                     .any(&#124;item&#124; item == value)                     .then_some` | [822](../../src/request.rs#L822) | receiver-type-required |
| `apply_dialect_controls` | `profile                     .reasoning_efforts()                     .iter()                     .any` | [822](../../src/request.rs#L822) | receiver-type-required |
| `apply_dialect_controls` | `profile                     .reasoning_efforts()                     .iter` | [822](../../src/request.rs#L822) | receiver-type-required |
| `apply_dialect_controls` | `profile                     .reasoning_efforts` | [822](../../src/request.rs#L822) | receiver-type-required |
| `apply_dialect_controls` | `effort.is_some` | [836](../../src/request.rs#L836), [839](../../src/request.rs#L839), [843](../../src/request.rs#L843), [846](../../src/request.rs#L846) | receiver-type-required |
| `apply_dialect_controls` | `controls.insert` | [837](../../src/request.rs#L837), [840](../../src/request.rs#L840), [841](../../src/request.rs#L841), [844](../../src/request.rs#L844), [847](../../src/request.rs#L847), [848](../../src/request.rs#L848), [860](../../src/request.rs#L860), [865](../../src/request.rs#L865), [871](../../src/request.rs#L871), [879](../../src/request.rs#L879), [880](../../src/request.rs#L880), [921](../../src/request.rs#L921), [929](../../src/request.rs#L929), [941](../../src/request.rs#L941), [946](../../src/request.rs#L946), [983](../../src/request.rs#L983), [989](../../src/request.rs#L989) | receiver-type-required |
| `apply_dialect_controls` | `"reasoning".to_owned` | [837](../../src/request.rs#L837) | receiver-type-required |
| `apply_dialect_controls` | `"reasoning_effort".to_owned` | [840](../../src/request.rs#L840), [844](../../src/request.rs#L844), [847](../../src/request.rs#L847) | receiver-type-required |
| `apply_dialect_controls` | `"thinking".to_owned` | [841](../../src/request.rs#L841), [849](../../src/request.rs#L849), [861](../../src/request.rs#L861), [872](../../src/request.rs#L872), [879](../../src/request.rs#L879) | receiver-type-required |
| `apply_dialect_controls` | `profile.thinking_wire` | [854](../../src/request.rs#L854), [889](../../src/request.rs#L889) | receiver-type-required |
| `apply_dialect_controls` | `"output_config".to_owned` | [865](../../src/request.rs#L865), [880](../../src/request.rs#L880) | receiver-type-required |
| `apply_dialect_controls` | `anthropic_budget_for_effort` | [870](../../src/request.rs#L870) | [provider::request::anthropic_budget_for_effort](../../src/request.rs#L685) |
| `apply_dialect_controls` | `"generationConfig".to_owned` | [922](../../src/request.rs#L922), [930](../../src/request.rs#L930), [959](../../src/request.rs#L959) | receiver-type-required |
| `apply_dialect_controls` | `profile.reasoning_efforts().is_empty` | [933](../../src/request.rs#L933), [945](../../src/request.rs#L945) | receiver-type-required |
| `apply_dialect_controls` | `profile.reasoning_efforts` | [933](../../src/request.rs#L933), [945](../../src/request.rs#L945) | receiver-type-required |
| `apply_dialect_controls` | `"generation_config".to_owned` | [942](../../src/request.rs#L942), [947](../../src/request.rs#L947), [976](../../src/request.rs#L976) | receiver-type-required |
| `apply_dialect_controls` | `google_media_resolution.is_some` | [956](../../src/request.rs#L956) | receiver-type-required |
| `apply_dialect_controls` | `google_json_schema.is_some` | [956](../../src/request.rs#L956) | receiver-type-required |
| `apply_dialect_controls` | `controls             .entry("generationConfig".to_owned())             .or_insert_with(&#124;&#124; json!({}))             .as_object_mut()             .ok_or_else` | [958](../../src/request.rs#L958) | receiver-type-required |
| `apply_dialect_controls` | `controls             .entry("generationConfig".to_owned())             .or_insert_with(&#124;&#124; json!({}))             .as_object_mut` | [958](../../src/request.rs#L958) | receiver-type-required |
| `apply_dialect_controls` | `controls             .entry("generationConfig".to_owned())             .or_insert_with` | [958](../../src/request.rs#L958) | receiver-type-required |
| `apply_dialect_controls` | `controls             .entry` | [958](../../src/request.rs#L958) | receiver-type-required |
| `apply_dialect_controls` | `config.insert` | [964](../../src/request.rs#L964), [970](../../src/request.rs#L970), [971](../../src/request.rs#L971), [980](../../src/request.rs#L980) | receiver-type-required |
| `apply_dialect_controls` | `"mediaResolution".to_owned` | [965](../../src/request.rs#L965) | receiver-type-required |
| `apply_dialect_controls` | `"responseMimeType".to_owned` | [970](../../src/request.rs#L970) | receiver-type-required |
| `apply_dialect_controls` | `"responseJsonSchema".to_owned` | [971](../../src/request.rs#L971) | receiver-type-required |
| `apply_dialect_controls` | `controls                 .entry("generation_config".to_owned())                 .or_insert_with(&#124;&#124; json!({}))                 .as_object_mut()                 .ok_or_else` | [975](../../src/request.rs#L975) | receiver-type-required |
| `apply_dialect_controls` | `controls                 .entry("generation_config".to_owned())                 .or_insert_with(&#124;&#124; json!({}))                 .as_object_mut` | [975](../../src/request.rs#L975) | receiver-type-required |
| `apply_dialect_controls` | `controls                 .entry("generation_config".to_owned())                 .or_insert_with` | [975](../../src/request.rs#L975) | receiver-type-required |
| `apply_dialect_controls` | `controls                 .entry` | [975](../../src/request.rs#L975) | receiver-type-required |
| `apply_dialect_controls` | `"media_resolution".to_owned` | [980](../../src/request.rs#L980) | receiver-type-required |
| `apply_dialect_controls` | `"response_format".to_owned` | [984](../../src/request.rs#L984) | receiver-type-required |
| `apply_dialect_controls` | `"background".to_owned` | [989](../../src/request.rs#L989) | receiver-type-required |
| `apply_dialect_controls` | `Value::Bool` | [989](../../src/request.rs#L989) | external-constructor-callback-or-unresolved |
| `apply_dialect_controls` | `profile.pro_reasoning` | [992](../../src/request.rs#L992) | receiver-type-required |
| `apply_dialect_controls` | `controls.entry("reasoning").or_insert_with` | [993](../../src/request.rs#L993) | receiver-type-required |
| `apply_dialect_controls` | `controls.entry` | [993](../../src/request.rs#L993) | receiver-type-required |
| `supports_google_title_off_switch` | `profile.thinking_wire` | [1000](../../src/request.rs#L1000) | receiver-type-required |
| `supports_google_title_off_switch` | `profile.wire_model().starts_with` | [1002](../../src/request.rs#L1002) | receiver-type-required |
| `supports_google_title_off_switch` | `profile.wire_model` | [1002](../../src/request.rs#L1002) | receiver-type-required |
| `supports_google_title_off_switch` | `profile.target.route.exact_sku.starts_with` | [1003](../../src/request.rs#L1003) | receiver-type-required |
| `supports_google_title_off_switch` | `profile                 .reasoning_efforts()                 .iter()                 .any` | [1005](../../src/request.rs#L1005) | receiver-type-required |
| `supports_google_title_off_switch` | `profile                 .reasoning_efforts()                 .iter` | [1005](../../src/request.rs#L1005) | receiver-type-required |
| `supports_google_title_off_switch` | `profile                 .reasoning_efforts` | [1005](../../src/request.rs#L1005) | receiver-type-required |
| `supports_google_title_off_switch` | `profile             .reasoning_efforts()             .iter()             .any` | [1011](../../src/request.rs#L1011) | receiver-type-required |
| `supports_google_title_off_switch` | `profile             .reasoning_efforts()             .iter` | [1011](../../src/request.rs#L1011) | receiver-type-required |
| `supports_google_title_off_switch` | `profile             .reasoning_efforts` | [1011](../../src/request.rs#L1011) | receiver-type-required |
| `is_non_reasoning_profile` | `profile.reasoning_efforts().is_empty` | [1020](../../src/request.rs#L1020) | receiver-type-required |
| `is_non_reasoning_profile` | `profile.reasoning_efforts` | [1020](../../src/request.rs#L1020) | receiver-type-required |
| `is_non_reasoning_profile` | `profile.default_reasoning_effort().is_none` | [1021](../../src/request.rs#L1021) | receiver-type-required |
| `is_non_reasoning_profile` | `profile.default_reasoning_effort` | [1021](../../src/request.rs#L1021) | receiver-type-required |
| `is_non_reasoning_profile` | `profile.thinking_wire().is_none` | [1022](../../src/request.rs#L1022) | receiver-type-required |
| `is_non_reasoning_profile` | `profile.thinking_wire` | [1022](../../src/request.rs#L1022) | receiver-type-required |
| `is_non_reasoning_profile` | `profile.pro_reasoning` | [1023](../../src/request.rs#L1023) | receiver-type-required |
| `apply_reasoning_disabled` | `Err` | [1038](../../src/request.rs#L1038), [1077](../../src/request.rs#L1077) | external-constructor-callback-or-unresolved |
| `apply_reasoning_disabled` | `invalid` | [1038](../../src/request.rs#L1038), [1077](../../src/request.rs#L1077) | [provider::request::invalid](../../src/request.rs#L2469) |
| `apply_reasoning_disabled` | `controls.insert` | [1045](../../src/request.rs#L1045), [1048](../../src/request.rs#L1048), [1060](../../src/request.rs#L1060), [1066](../../src/request.rs#L1066) | receiver-type-required |
| `apply_reasoning_disabled` | `"reasoning".to_owned` | [1045](../../src/request.rs#L1045) | receiver-type-required |
| `apply_reasoning_disabled` | `"thinking".to_owned` | [1048](../../src/request.rs#L1048) | receiver-type-required |
| `apply_reasoning_disabled` | `supports_google_title_off_switch` | [1050](../../src/request.rs#L1050), [1065](../../src/request.rs#L1065) | [provider::request::supports_google_title_off_switch](../../src/request.rs#L998) |
| `apply_reasoning_disabled` | `profile.thinking_wire` | [1051](../../src/request.rs#L1051) | receiver-type-required |
| `apply_reasoning_disabled` | `"generationConfig".to_owned` | [1061](../../src/request.rs#L1061) | receiver-type-required |
| `apply_reasoning_disabled` | `"generation_config".to_owned` | [1067](../../src/request.rs#L1067) | receiver-type-required |
| `apply_reasoning_disabled` | `is_non_reasoning_profile` | [1071](../../src/request.rs#L1071) | [provider::request::is_non_reasoning_profile](../../src/request.rs#L1019) |
| `apply_reasoning_disabled` | `Ok` | [1083](../../src/request.rs#L1083) | external-constructor-callback-or-unresolved |
| `apply_title_output_cap` | `body         .as_object_mut()         .ok_or_else` | [1100](../../src/request.rs#L1100) | receiver-type-required |
| `apply_title_output_cap` | `body         .as_object_mut` | [1100](../../src/request.rs#L1100) | receiver-type-required |
| `apply_title_output_cap` | `invalid` | [1102](../../src/request.rs#L1102), [1119](../../src/request.rs#L1119), [1131](../../src/request.rs#L1131), [1150](../../src/request.rs#L1150), [1157](../../src/request.rs#L1157) | [provider::request::invalid](../../src/request.rs#L2469) |
| `apply_title_output_cap` | `object.insert` | [1105](../../src/request.rs#L1105), [1112](../../src/request.rs#L1112), [1140](../../src/request.rs#L1140), [1147](../../src/request.rs#L1147) | receiver-type-required |
| `apply_title_output_cap` | `"max_output_tokens".to_owned` | [1105](../../src/request.rs#L1105), [1136](../../src/request.rs#L1136), [1140](../../src/request.rs#L1140) | receiver-type-required |
| `apply_title_output_cap` | `Value::from` | [1105](../../src/request.rs#L1105), [1112](../../src/request.rs#L1112), [1124](../../src/request.rs#L1124), [1136](../../src/request.rs#L1136), [1140](../../src/request.rs#L1140), [1147](../../src/request.rs#L1147) | external-constructor-callback-or-unresolved |
| `apply_title_output_cap` | `object                 .get("max_tokens")                 .and_then(Value::as_u64)                 .map_or` | [1108](../../src/request.rs#L1108) | receiver-type-required |
| `apply_title_output_cap` | `object                 .get("max_tokens")                 .and_then` | [1108](../../src/request.rs#L1108) | receiver-type-required |
| `apply_title_output_cap` | `object                 .get` | [1108](../../src/request.rs#L1108) | receiver-type-required |
| `apply_title_output_cap` | `c.min` | [1111](../../src/request.rs#L1111), [1123](../../src/request.rs#L1123), [1135](../../src/request.rs#L1135), [1146](../../src/request.rs#L1146) | receiver-type-required |
| `apply_title_output_cap` | `"max_tokens".to_owned` | [1112](../../src/request.rs#L1112), [1147](../../src/request.rs#L1147) | receiver-type-required |
| `apply_title_output_cap` | `supports_google_title_off_switch` | [1114](../../src/request.rs#L1114), [1126](../../src/request.rs#L1126) | [provider::request::supports_google_title_off_switch](../../src/request.rs#L998) |
| `apply_title_output_cap` | `object                 .entry("generationConfig".to_owned())                 .or_insert_with(&#124;&#124; json!({}))                 .as_object_mut()                 .ok_or_else` | [1115](../../src/request.rs#L1115) | receiver-type-required |
| `apply_title_output_cap` | `object                 .entry("generationConfig".to_owned())                 .or_insert_with(&#124;&#124; json!({}))                 .as_object_mut` | [1115](../../src/request.rs#L1115) | receiver-type-required |
| `apply_title_output_cap` | `object                 .entry("generationConfig".to_owned())                 .or_insert_with` | [1115](../../src/request.rs#L1115) | receiver-type-required |
| `apply_title_output_cap` | `object                 .entry` | [1115](../../src/request.rs#L1115), [1127](../../src/request.rs#L1127) | receiver-type-required |
| `apply_title_output_cap` | `"generationConfig".to_owned` | [1116](../../src/request.rs#L1116) | receiver-type-required |
| `apply_title_output_cap` | `config                 .get("maxOutputTokens")                 .and_then(Value::as_u64)                 .map_or` | [1120](../../src/request.rs#L1120) | receiver-type-required |
| `apply_title_output_cap` | `config                 .get("maxOutputTokens")                 .and_then` | [1120](../../src/request.rs#L1120) | receiver-type-required |
| `apply_title_output_cap` | `config                 .get` | [1120](../../src/request.rs#L1120), [1132](../../src/request.rs#L1132) | receiver-type-required |
| `apply_title_output_cap` | `config.insert` | [1124](../../src/request.rs#L1124), [1136](../../src/request.rs#L1136) | receiver-type-required |
| `apply_title_output_cap` | `"maxOutputTokens".to_owned` | [1124](../../src/request.rs#L1124) | receiver-type-required |
| `apply_title_output_cap` | `object                 .entry("generation_config".to_owned())                 .or_insert_with(&#124;&#124; json!({}))                 .as_object_mut()                 .ok_or_else` | [1127](../../src/request.rs#L1127) | receiver-type-required |
| `apply_title_output_cap` | `object                 .entry("generation_config".to_owned())                 .or_insert_with(&#124;&#124; json!({}))                 .as_object_mut` | [1127](../../src/request.rs#L1127) | receiver-type-required |
| `apply_title_output_cap` | `object                 .entry("generation_config".to_owned())                 .or_insert_with` | [1127](../../src/request.rs#L1127) | receiver-type-required |
| `apply_title_output_cap` | `"generation_config".to_owned` | [1128](../../src/request.rs#L1128) | receiver-type-required |
| `apply_title_output_cap` | `config                 .get("max_output_tokens")                 .and_then(Value::as_u64)                 .map_or` | [1132](../../src/request.rs#L1132) | receiver-type-required |
| `apply_title_output_cap` | `config                 .get("max_output_tokens")                 .and_then` | [1132](../../src/request.rs#L1132) | receiver-type-required |
| `apply_title_output_cap` | `is_non_reasoning_profile` | [1138](../../src/request.rs#L1138) | [provider::request::is_non_reasoning_profile](../../src/request.rs#L1019) |
| `apply_title_output_cap` | `dialect.family` | [1138](../../src/request.rs#L1138) | receiver-type-required |
| `apply_title_output_cap` | `object                     .get("max_tokens")                     .and_then(Value::as_u64)                     .map_or` | [1143](../../src/request.rs#L1143) | receiver-type-required |
| `apply_title_output_cap` | `object                     .get("max_tokens")                     .and_then` | [1143](../../src/request.rs#L1143) | receiver-type-required |
| `apply_title_output_cap` | `object                     .get` | [1143](../../src/request.rs#L1143) | receiver-type-required |
| `apply_title_output_cap` | `Err` | [1150](../../src/request.rs#L1150), [1157](../../src/request.rs#L1157) | external-constructor-callback-or-unresolved |
| `apply_title_output_cap` | `Ok` | [1163](../../src/request.rs#L1163) | external-constructor-callback-or-unresolved |
| `unsupported_controls` | `Err` | [1170](../../src/request.rs#L1170) | external-constructor-callback-or-unresolved |
| `unsupported_controls` | `invalid` | [1170](../../src/request.rs#L1170) | [provider::request::invalid](../../src/request.rs#L2469) |
| `attach_anthropic_breakpoints` | `body         .get_mut("tools")         .and_then(Value::as_array_mut)         .and_then` | [1191](../../src/request.rs#L1191) | receiver-type-required |
| `attach_anthropic_breakpoints` | `body         .get_mut("tools")         .and_then` | [1191](../../src/request.rs#L1191) | receiver-type-required |
| `attach_anthropic_breakpoints` | `body         .get_mut` | [1191](../../src/request.rs#L1191), [1200](../../src/request.rs#L1200) | receiver-type-required |
| `attach_anthropic_breakpoints` | `tools.last_mut` | [1194](../../src/request.rs#L1194) | receiver-type-required |
| `attach_anthropic_breakpoints` | `tool.as_object_mut()             .ok_or_else(&#124;&#124; invalid("tool declaration must be an object"))?             .insert` | [1196](../../src/request.rs#L1196) | receiver-type-required |
| `attach_anthropic_breakpoints` | `tool.as_object_mut()             .ok_or_else` | [1196](../../src/request.rs#L1196) | receiver-type-required |
| `attach_anthropic_breakpoints` | `tool.as_object_mut` | [1196](../../src/request.rs#L1196) | receiver-type-required |
| `attach_anthropic_breakpoints` | `invalid` | [1197](../../src/request.rs#L1197), [1215](../../src/request.rs#L1215) | [provider::request::invalid](../../src/request.rs#L2469) |
| `attach_anthropic_breakpoints` | `"cache_control".to_owned` | [1198](../../src/request.rs#L1198), [1216](../../src/request.rs#L1216) | receiver-type-required |
| `attach_anthropic_breakpoints` | `marker.clone` | [1198](../../src/request.rs#L1198) | receiver-type-required |
| `attach_anthropic_breakpoints` | `body         .get_mut("messages")         .and_then(Value::as_array_mut)         .and_then(&#124;messages&#124; messages.last_mut())         .and_then(&#124;message&#124; message.get_mut("content"))         .and_then(Value::as_array_mut)         .and_then` | [1200](../../src/request.rs#L1200) | receiver-type-required |
| `attach_anthropic_breakpoints` | `body         .get_mut("messages")         .and_then(Value::as_array_mut)         .and_then(&#124;messages&#124; messages.last_mut())         .and_then(&#124;message&#124; message.get_mut("content"))         .and_then` | [1200](../../src/request.rs#L1200) | receiver-type-required |
| `attach_anthropic_breakpoints` | `body         .get_mut("messages")         .and_then(Value::as_array_mut)         .and_then(&#124;messages&#124; messages.last_mut())         .and_then` | [1200](../../src/request.rs#L1200) | receiver-type-required |
| `attach_anthropic_breakpoints` | `body         .get_mut("messages")         .and_then(Value::as_array_mut)         .and_then` | [1200](../../src/request.rs#L1200) | receiver-type-required |
| `attach_anthropic_breakpoints` | `body         .get_mut("messages")         .and_then` | [1200](../../src/request.rs#L1200) | receiver-type-required |
| `attach_anthropic_breakpoints` | `messages.last_mut` | [1203](../../src/request.rs#L1203) | receiver-type-required |
| `attach_anthropic_breakpoints` | `message.get_mut` | [1204](../../src/request.rs#L1204) | receiver-type-required |
| `attach_anthropic_breakpoints` | `content.last_mut` | [1206](../../src/request.rs#L1206) | receiver-type-required |
| `attach_anthropic_breakpoints` | `block                 .as_object_mut()                 .ok_or_else(&#124;&#124; invalid("content block must be an object"))?                 .insert` | [1213](../../src/request.rs#L1213) | receiver-type-required |
| `attach_anthropic_breakpoints` | `block                 .as_object_mut()                 .ok_or_else` | [1213](../../src/request.rs#L1213) | receiver-type-required |
| `attach_anthropic_breakpoints` | `block                 .as_object_mut` | [1213](../../src/request.rs#L1213) | receiver-type-required |
| `attach_anthropic_breakpoints` | `Ok` | [1219](../../src/request.rs#L1219) | external-constructor-callback-or-unresolved |
| `merge_controls` | `body         .as_object_mut()         .ok_or_else` | [1226](../../src/request.rs#L1226) | receiver-type-required |
| `merge_controls` | `body         .as_object_mut` | [1226](../../src/request.rs#L1226) | receiver-type-required |
| `merge_controls` | `PrepareError::InvalidJson` | [1228](../../src/request.rs#L1228), [1231](../../src/request.rs#L1231) | external-constructor-callback-or-unresolved |
| `merge_controls` | `"request body is not an object".to_owned` | [1228](../../src/request.rs#L1228) | receiver-type-required |
| `merge_controls` | `object.contains_key` | [1230](../../src/request.rs#L1230) | receiver-type-required |
| `merge_controls` | `Err` | [1231](../../src/request.rs#L1231) | external-constructor-callback-or-unresolved |
| `merge_controls` | `object.insert` | [1235](../../src/request.rs#L1235) | receiver-type-required |
| `merge_controls` | `Ok` | [1237](../../src/request.rs#L1237) | external-constructor-callback-or-unresolved |
| `render_responses` | `Vec::new` | [1241](../../src/request.rs#L1241), [1249](../../src/request.rs#L1249) | external-constructor-callback-or-unresolved |
| `render_responses` | `sealed_fragments` | [1243](../../src/request.rs#L1243) | [provider::request::sealed_fragments](../../src/request.rs#L2349) |
| `render_responses` | `output.extend` | [1244](../../src/request.rs#L1244) | receiver-type-required |
| `render_responses` | `item_role` | [1247](../../src/request.rs#L1247) | [provider::request::item_role](../../src/request.rs#L2342) |
| `render_responses` | `item_content` | [1248](../../src/request.rs#L1248) | [provider::request::item_content](../../src/request.rs#L2419) |
| `render_responses` | `block_type` | [1251](../../src/request.rs#L1251) | [provider::request::block_type](../../src/request.rs#L2426) |
| `render_responses` | `blocks.push` | [1252](../../src/request.rs#L1252), [1267](../../src/request.rs#L1267), [1275](../../src/request.rs#L1275), [1280](../../src/request.rs#L1280), [1286](../../src/request.rs#L1286) | receiver-type-required |
| `render_responses` | `output.push` | [1256](../../src/request.rs#L1256), [1262](../../src/request.rs#L1262), [1294](../../src/request.rs#L1294) | receiver-type-required |
| `render_responses` | `required_text(block, "mime")?.starts_with` | [1272](../../src/request.rs#L1272) | receiver-type-required |
| `render_responses` | `required_text` | [1272](../../src/request.rs#L1272) | [provider::request::required_text](../../src/request.rs#L2433) |
| `render_responses` | `dialect.input_blocks().contains` | [1273](../../src/request.rs#L1273), [1280](../../src/request.rs#L1280) | receiver-type-required |
| `render_responses` | `dialect.input_blocks` | [1273](../../src/request.rs#L1273), [1280](../../src/request.rs#L1280) | receiver-type-required |
| `render_responses` | `Err` | [1290](../../src/request.rs#L1290) | external-constructor-callback-or-unresolved |
| `render_responses` | `invalid` | [1290](../../src/request.rs#L1290) | [provider::request::invalid](../../src/request.rs#L2469) |
| `render_responses` | `blocks.is_empty` | [1293](../../src/request.rs#L1293) | receiver-type-required |
| `render_responses` | `Ok` | [1297](../../src/request.rs#L1297) | external-constructor-callback-or-unresolved |
| `render_anthropic` | `Vec::new` | [1301](../../src/request.rs#L1301), [1308](../../src/request.rs#L1308), [1371](../../src/request.rs#L1371) | external-constructor-callback-or-unresolved |
| `render_anthropic` | `sealed_fragments` | [1303](../../src/request.rs#L1303) | [provider::request::sealed_fragments](../../src/request.rs#L2349) |
| `render_anthropic` | `messages.push` | [1304](../../src/request.rs#L1304), [1365](../../src/request.rs#L1365) | receiver-type-required |
| `render_anthropic` | `item_role` | [1307](../../src/request.rs#L1307) | [provider::request::item_role](../../src/request.rs#L2342) |
| `render_anthropic` | `item_content` | [1309](../../src/request.rs#L1309) | [provider::request::item_content](../../src/request.rs#L2419) |
| `render_anthropic` | `block_type` | [1310](../../src/request.rs#L1310) | [provider::request::block_type](../../src/request.rs#L2426) |
| `render_anthropic` | `blocks.push` | [1312](../../src/request.rs#L1312), [1314](../../src/request.rs#L1314), [1332](../../src/request.rs#L1332), [1338](../../src/request.rs#L1338), [1343](../../src/request.rs#L1343), [1349](../../src/request.rs#L1349), [1355](../../src/request.rs#L1355) | receiver-type-required |
| `render_anthropic` | `dialect.supports_reasoning_blocks` | [1314](../../src/request.rs#L1314) | receiver-type-required |
| `render_anthropic` | `Err` | [1318](../../src/request.rs#L1318), [1327](../../src/request.rs#L1327), [1361](../../src/request.rs#L1361) | external-constructor-callback-or-unresolved |
| `render_anthropic` | `invalid` | [1318](../../src/request.rs#L1318), [1327](../../src/request.rs#L1327), [1361](../../src/request.rs#L1361) | [provider::request::invalid](../../src/request.rs#L2469) |
| `render_anthropic` | `required_text` | [1324](../../src/request.rs#L1324) | [provider::request::required_text](../../src/request.rs#L2433) |
| `render_anthropic` | `mime.starts_with` | [1325](../../src/request.rs#L1325) | receiver-type-required |
| `render_anthropic` | `dialect.input_blocks().contains` | [1326](../../src/request.rs#L1326), [1336](../../src/request.rs#L1336) | receiver-type-required |
| `render_anthropic` | `dialect.input_blocks` | [1326](../../src/request.rs#L1326), [1336](../../src/request.rs#L1336) | receiver-type-required |
| `render_anthropic` | `merged.last().is_some_and` | [1373](../../src/request.rs#L1373) | receiver-type-required |
| `render_anthropic` | `merged.last` | [1373](../../src/request.rs#L1373) | receiver-type-required |
| `render_anthropic` | `merged.last_mut().unwrap()["content"]                 .as_array_mut()                 .unwrap()                 .extend` | [1374](../../src/request.rs#L1374) | receiver-type-required |
| `render_anthropic` | `merged.last_mut().unwrap()["content"]                 .as_array_mut()                 .unwrap` | [1374](../../src/request.rs#L1374) | receiver-type-required |
| `render_anthropic` | `merged.last_mut().unwrap()["content"]                 .as_array_mut` | [1374](../../src/request.rs#L1374) | receiver-type-required |
| `render_anthropic` | `merged.last_mut().unwrap` | [1374](../../src/request.rs#L1374) | receiver-type-required |
| `render_anthropic` | `merged.last_mut` | [1374](../../src/request.rs#L1374) | receiver-type-required |
| `render_anthropic` | `message["content"].as_array().unwrap().iter().cloned` | [1377](../../src/request.rs#L1377) | receiver-type-required |
| `render_anthropic` | `message["content"].as_array().unwrap().iter` | [1377](../../src/request.rs#L1377) | receiver-type-required |
| `render_anthropic` | `message["content"].as_array().unwrap` | [1377](../../src/request.rs#L1377) | receiver-type-required |
| `render_anthropic` | `message["content"].as_array` | [1377](../../src/request.rs#L1377) | receiver-type-required |
| `render_anthropic` | `merged.push` | [1379](../../src/request.rs#L1379) | receiver-type-required |
| `render_anthropic` | `message["content"]                 .as_array_mut()                 .unwrap()                 .sort_by_key` | [1384](../../src/request.rs#L1384) | receiver-type-required |
| `render_anthropic` | `message["content"]                 .as_array_mut()                 .unwrap` | [1384](../../src/request.rs#L1384) | receiver-type-required |
| `render_anthropic` | `message["content"]                 .as_array_mut` | [1384](../../src/request.rs#L1384) | receiver-type-required |
| `render_anthropic` | `Ok` | [1390](../../src/request.rs#L1390) | external-constructor-callback-or-unresolved |
| `render_chat` | `Vec::new` | [1398](../../src/request.rs#L1398), [1412](../../src/request.rs#L1412), [1453](../../src/request.rs#L1453) | external-constructor-callback-or-unresolved |
| `render_chat` | `system.is_empty` | [1399](../../src/request.rs#L1399) | receiver-type-required |
| `render_chat` | `messages.push` | [1400](../../src/request.rs#L1400), [1404](../../src/request.rs#L1404), [1450](../../src/request.rs#L1450), [1461](../../src/request.rs#L1461), [1471](../../src/request.rs#L1471), [1476](../../src/request.rs#L1476), [1510](../../src/request.rs#L1510), [1525](../../src/request.rs#L1525) | receiver-type-required |
| `render_chat` | `sealed_fragment_value` | [1403](../../src/request.rs#L1403) | [provider::request::sealed_fragment_value](../../src/request.rs#L2360) |
| `render_chat` | `item_role` | [1407](../../src/request.rs#L1407) | [provider::request::item_role](../../src/request.rs#L2342) |
| `render_chat` | `item_content` | [1408](../../src/request.rs#L1408) | [provider::request::item_content](../../src/request.rs#L2419) |
| `render_chat` | `String::new` | [1410](../../src/request.rs#L1410), [1411](../../src/request.rs#L1411) | external-constructor-callback-or-unresolved |
| `render_chat` | `block_type` | [1414](../../src/request.rs#L1414), [1480](../../src/request.rs#L1480) | [provider::request::block_type](../../src/request.rs#L2426) |
| `render_chat` | `text.push_str` | [1415](../../src/request.rs#L1415), [1433](../../src/request.rs#L1433) | receiver-type-required |
| `render_chat` | `required_text` | [1415](../../src/request.rs#L1415), [1423](../../src/request.rs#L1423), [1495](../../src/request.rs#L1495) | [provider::request::required_text](../../src/request.rs#L2433) |
| `render_chat` | `dialect.supports_reasoning_blocks` | [1417](../../src/request.rs#L1417), [1486](../../src/request.rs#L1486) | receiver-type-required |
| `render_chat` | `Err` | [1418](../../src/request.rs#L1418), [1434](../../src/request.rs#L1434), [1487](../../src/request.rs#L1487), [1492](../../src/request.rs#L1492), [1531](../../src/request.rs#L1531) | external-constructor-callback-or-unresolved |
| `render_chat` | `invalid` | [1418](../../src/request.rs#L1418), [1434](../../src/request.rs#L1434), [1487](../../src/request.rs#L1487), [1492](../../src/request.rs#L1492), [1531](../../src/request.rs#L1531) | [provider::request::invalid](../../src/request.rs#L2469) |
| `render_chat` | `reasoning.push_str` | [1423](../../src/request.rs#L1423) | receiver-type-required |
| `render_chat` | `tool_calls.push` | [1425](../../src/request.rs#L1425) | receiver-type-required |
| `render_chat` | `degraded_file_text` | [1433](../../src/request.rs#L1433) | [provider::request::degraded_file_text](../../src/request.rs#L2382) |
| `render_chat` | `text.is_empty` | [1437](../../src/request.rs#L1437) | receiver-type-required |
| `render_chat` | `tool_calls.is_empty` | [1437](../../src/request.rs#L1437), [1447](../../src/request.rs#L1447) | receiver-type-required |
| `render_chat` | `Value::String` | [1440](../../src/request.rs#L1440), [1445](../../src/request.rs#L1445) | external-constructor-callback-or-unresolved |
| `render_chat` | `message.as_object_mut().expect` | [1443](../../src/request.rs#L1443) | receiver-type-required |
| `render_chat` | `message.as_object_mut` | [1443](../../src/request.rs#L1443) | receiver-type-required |
| `render_chat` | `reasoning.is_empty` | [1444](../../src/request.rs#L1444) | receiver-type-required |
| `render_chat` | `object.insert` | [1445](../../src/request.rs#L1445), [1448](../../src/request.rs#L1448) | receiver-type-required |
| `render_chat` | `"reasoning_content".to_owned` | [1445](../../src/request.rs#L1445) | receiver-type-required |
| `render_chat` | `"tool_calls".to_owned` | [1448](../../src/request.rs#L1448) | receiver-type-required |
| `render_chat` | `Value::Array` | [1448](../../src/request.rs#L1448) | external-constructor-callback-or-unresolved |
| `render_chat` | `parts.is_empty` | [1457](../../src/request.rs#L1457) | receiver-type-required |
| `render_chat` | `parts                         .drain(..)                         .filter_map(&#124;p&#124; p.get("text").and_then(Value::as_str).map(str::to_owned))                         .collect::<Vec<_>>()                         .join` | [1466](../../src/request.rs#L1466) | receiver-type-required |
| `render_chat` | `parts                         .drain(..)                         .filter_map(&#124;p&#124; p.get("text").and_then(Value::as_str).map(str::to_owned))                         .collect::<Vec<_>>` | [1466](../../src/request.rs#L1466) | receiver-type-required |
| `render_chat` | `parts                         .drain(..)                         .filter_map` | [1466](../../src/request.rs#L1466) | receiver-type-required |
| `render_chat` | `parts                         .drain` | [1466](../../src/request.rs#L1466) | receiver-type-required |
| `render_chat` | `p.get("text").and_then(Value::as_str).map` | [1468](../../src/request.rs#L1468) | receiver-type-required |
| `render_chat` | `p.get("text").and_then` | [1468](../../src/request.rs#L1468) | receiver-type-required |
| `render_chat` | `p.get` | [1468](../../src/request.rs#L1468) | receiver-type-required |
| `render_chat` | `content.is_empty` | [1475](../../src/request.rs#L1475) | receiver-type-required |
| `render_chat` | `user_parts.push` | [1481](../../src/request.rs#L1481), [1499](../../src/request.rs#L1499), [1504](../../src/request.rs#L1504) | receiver-type-required |
| `render_chat` | `required_text(block, "mime")?.starts_with` | [1495](../../src/request.rs#L1495) | receiver-type-required |
| `render_chat` | `dialect.input_blocks().contains` | [1496](../../src/request.rs#L1496) | receiver-type-required |
| `render_chat` | `dialect.input_blocks` | [1496](../../src/request.rs#L1496) | receiver-type-required |
| `render_chat` | `flush_user_parts` | [1509](../../src/request.rs#L1509), [1524](../../src/request.rs#L1524), [1534](../../src/request.rs#L1534) | external-constructor-callback-or-unresolved |
| `render_chat` | `Ok` | [1536](../../src/request.rs#L1536) | external-constructor-callback-or-unresolved |
| `render_google_file_part` | `required_text` | [1540](../../src/request.rs#L1540) | [provider::request::required_text](../../src/request.rs#L2433) |
| `render_google_file_part` | `parse_media_resolution` | [1541](../../src/request.rs#L1541) | [provider::request::parse_media_resolution](../../src/request.rs#L739) |
| `render_google_file_part` | `block.get` | [1541](../../src/request.rs#L1541), [1550](../../src/request.rs#L1550) | receiver-type-required |
| `render_google_file_part` | `mime.starts_with` | [1542](../../src/request.rs#L1542) | receiver-type-required |
| `render_google_file_part` | `dialect.input_blocks().contains` | [1543](../../src/request.rs#L1543), [1545](../../src/request.rs#L1545) | receiver-type-required |
| `render_google_file_part` | `dialect.input_blocks` | [1543](../../src/request.rs#L1543), [1545](../../src/request.rs#L1545) | receiver-type-required |
| `render_google_file_part` | `Ok` | [1548](../../src/request.rs#L1548), [1567](../../src/request.rs#L1567) | external-constructor-callback-or-unresolved |
| `render_google_file_part` | `block.get("data").and_then` | [1550](../../src/request.rs#L1550) | receiver-type-required |
| `render_google_file_part` | `serde_json::Map::from_iter` | [1551](../../src/request.rs#L1551), [1556](../../src/request.rs#L1556) | external-constructor-callback-or-unresolved |
| `render_google_file_part` | `"inlineData".to_owned` | [1552](../../src/request.rs#L1552) | receiver-type-required |
| `render_google_file_part` | `"fileData".to_owned` | [1557](../../src/request.rs#L1557) | receiver-type-required |
| `render_google_file_part` | `part.insert` | [1562](../../src/request.rs#L1562) | receiver-type-required |
| `render_google_file_part` | `"mediaResolution".to_owned` | [1563](../../src/request.rs#L1563) | receiver-type-required |
| `render_google_file_part` | `Value::Object` | [1567](../../src/request.rs#L1567) | external-constructor-callback-or-unresolved |
| `render_google_tool_result` | `required_text` | [1571](../../src/request.rs#L1571), [1572](../../src/request.rs#L1572) | [provider::request::required_text](../../src/request.rs#L2433) |
| `render_google_tool_result` | `Vec::new` | [1573](../../src/request.rs#L1573), [1608](../../src/request.rs#L1608) | external-constructor-callback-or-unresolved |
| `render_google_tool_result` | `block.get` | [1575](../../src/request.rs#L1575), [1598](../../src/request.rs#L1598) | receiver-type-required |
| `render_google_tool_result` | `items                 .as_array()                 .ok_or_else` | [1576](../../src/request.rs#L1576) | receiver-type-required |
| `render_google_tool_result` | `items                 .as_array` | [1576](../../src/request.rs#L1576) | receiver-type-required |
| `render_google_tool_result` | `invalid` | [1578](../../src/request.rs#L1578), [1593](../../src/request.rs#L1593), [1629](../../src/request.rs#L1629) | [provider::request::invalid](../../src/request.rs#L2469) |
| `render_google_tool_result` | `item.get("type").and_then` | [1580](../../src/request.rs#L1580) | receiver-type-required |
| `render_google_tool_result` | `item.get` | [1580](../../src/request.rs#L1580), [1587](../../src/request.rs#L1587), [1590](../../src/request.rs#L1590) | receiver-type-required |
| `render_google_tool_result` | `media_parts.push` | [1582](../../src/request.rs#L1582), [1585](../../src/request.rs#L1585), [1588](../../src/request.rs#L1588), [1591](../../src/request.rs#L1591), [1614](../../src/request.rs#L1614) | receiver-type-required |
| `render_google_tool_result` | `render_google_file_part` | [1582](../../src/request.rs#L1582), [1588](../../src/request.rs#L1588), [1614](../../src/request.rs#L1614) | [provider::request::render_google_file_part](../../src/request.rs#L1539) |
| `render_google_tool_result` | `item.get("mime").is_some` | [1587](../../src/request.rs#L1587) | receiver-type-required |
| `render_google_tool_result` | `item.get("inlineData").is_some` | [1590](../../src/request.rs#L1590) | receiver-type-required |
| `render_google_tool_result` | `item.get("fileData").is_some` | [1590](../../src/request.rs#L1590) | receiver-type-required |
| `render_google_tool_result` | `item.clone` | [1591](../../src/request.rs#L1591), [1616](../../src/request.rs#L1616) | receiver-type-required |
| `render_google_tool_result` | `Err` | [1593](../../src/request.rs#L1593), [1629](../../src/request.rs#L1629) | external-constructor-callback-or-unresolved |
| `render_google_tool_result` | `media_parts.is_empty` | [1599](../../src/request.rs#L1599), [1626](../../src/request.rs#L1626), [1636](../../src/request.rs#L1636) | receiver-type-required |
| `render_google_tool_result` | `result_value.and_then` | [1601](../../src/request.rs#L1601) | receiver-type-required |
| `render_google_tool_result` | `items.iter().any` | [1602](../../src/request.rs#L1602) | receiver-type-required |
| `render_google_tool_result` | `items.iter` | [1602](../../src/request.rs#L1602) | receiver-type-required |
| `render_google_tool_result` | `remaining.push` | [1616](../../src/request.rs#L1616) | receiver-type-required |
| `render_google_tool_result` | `remaining.is_empty` | [1619](../../src/request.rs#L1619) | receiver-type-required |
| `render_google_tool_result` | `google_function_response` | [1622](../../src/request.rs#L1622), [1625](../../src/request.rs#L1625) | [provider::request::google_function_response](../../src/request.rs#L1703) |
| `render_google_tool_result` | `Value::Array` | [1622](../../src/request.rs#L1622), [1637](../../src/request.rs#L1637) | external-constructor-callback-or-unresolved |
| `render_google_tool_result` | `result.clone` | [1625](../../src/request.rs#L1625) | receiver-type-required |
| `render_google_tool_result` | `serde_json::Map::from_iter` | [1631](../../src/request.rs#L1631) | external-constructor-callback-or-unresolved |
| `render_google_tool_result` | `"id".to_owned` | [1632](../../src/request.rs#L1632) | receiver-type-required |
| `render_google_tool_result` | `Value::String` | [1632](../../src/request.rs#L1632), [1633](../../src/request.rs#L1633) | external-constructor-callback-or-unresolved |
| `render_google_tool_result` | `"name".to_owned` | [1633](../../src/request.rs#L1633) | receiver-type-required |
| `render_google_tool_result` | `"response".to_owned` | [1634](../../src/request.rs#L1634) | receiver-type-required |
| `render_google_tool_result` | `function_response.insert` | [1637](../../src/request.rs#L1637) | receiver-type-required |
| `render_google_tool_result` | `"parts".to_owned` | [1637](../../src/request.rs#L1637) | receiver-type-required |
| `render_google_tool_result` | `Ok` | [1639](../../src/request.rs#L1639) | external-constructor-callback-or-unresolved |
| `render_google` | `Vec::new` | [1643](../../src/request.rs#L1643), [1650](../../src/request.rs#L1650), [1681](../../src/request.rs#L1681) | external-constructor-callback-or-unresolved |
| `render_google` | `sealed_fragment_value` | [1645](../../src/request.rs#L1645) | [provider::request::sealed_fragment_value](../../src/request.rs#L2360) |
| `render_google` | `contents.push` | [1646](../../src/request.rs#L1646), [1675](../../src/request.rs#L1675) | receiver-type-required |
| `render_google` | `item_role` | [1649](../../src/request.rs#L1649) | [provider::request::item_role](../../src/request.rs#L2342) |
| `render_google` | `item_content` | [1651](../../src/request.rs#L1651) | [provider::request::item_content](../../src/request.rs#L2419) |
| `render_google` | `block_type` | [1652](../../src/request.rs#L1652) | [provider::request::block_type](../../src/request.rs#L2426) |
| `render_google` | `parts.push` | [1654](../../src/request.rs#L1654), [1657](../../src/request.rs#L1657), [1665](../../src/request.rs#L1665), [1666](../../src/request.rs#L1666), [1671](../../src/request.rs#L1671) | receiver-type-required |
| `render_google` | `dialect.supports_reasoning_blocks` | [1656](../../src/request.rs#L1656) | receiver-type-required |
| `render_google` | `Err` | [1660](../../src/request.rs#L1660), [1672](../../src/request.rs#L1672) | external-constructor-callback-or-unresolved |
| `render_google` | `invalid` | [1660](../../src/request.rs#L1660), [1672](../../src/request.rs#L1672) | [provider::request::invalid](../../src/request.rs#L2469) |
| `render_google` | `render_google_file_part` | [1665](../../src/request.rs#L1665) | [provider::request::render_google_file_part](../../src/request.rs#L1539) |
| `render_google` | `render_google_tool_result` | [1671](../../src/request.rs#L1671) | [provider::request::render_google_tool_result](../../src/request.rs#L1570) |
| `render_google` | `merged.last().is_some_and` | [1683](../../src/request.rs#L1683) | receiver-type-required |
| `render_google` | `merged.last` | [1683](../../src/request.rs#L1683) | receiver-type-required |
| `render_google` | `merged.last_mut().unwrap()["parts"]                 .as_array_mut()                 .unwrap()                 .extend` | [1684](../../src/request.rs#L1684) | receiver-type-required |
| `render_google` | `merged.last_mut().unwrap()["parts"]                 .as_array_mut()                 .unwrap` | [1684](../../src/request.rs#L1684) | receiver-type-required |
| `render_google` | `merged.last_mut().unwrap()["parts"]                 .as_array_mut` | [1684](../../src/request.rs#L1684) | receiver-type-required |
| `render_google` | `merged.last_mut().unwrap` | [1684](../../src/request.rs#L1684) | receiver-type-required |
| `render_google` | `merged.last_mut` | [1684](../../src/request.rs#L1684) | receiver-type-required |
| `render_google` | `entry["parts"].as_array().unwrap().iter().cloned` | [1687](../../src/request.rs#L1687) | receiver-type-required |
| `render_google` | `entry["parts"].as_array().unwrap().iter` | [1687](../../src/request.rs#L1687) | receiver-type-required |
| `render_google` | `entry["parts"].as_array().unwrap` | [1687](../../src/request.rs#L1687) | receiver-type-required |
| `render_google` | `entry["parts"].as_array` | [1687](../../src/request.rs#L1687) | receiver-type-required |
| `render_google` | `merged.push` | [1689](../../src/request.rs#L1689) | receiver-type-required |
| `render_google` | `entry["parts"]                 .as_array_mut()                 .unwrap()                 .sort_by_key` | [1694](../../src/request.rs#L1694) | receiver-type-required |
| `render_google` | `entry["parts"]                 .as_array_mut()                 .unwrap` | [1694](../../src/request.rs#L1694) | receiver-type-required |
| `render_google` | `entry["parts"]                 .as_array_mut` | [1694](../../src/request.rs#L1694) | receiver-type-required |
| `render_google` | `part.get("functionResponse").is_none` | [1697](../../src/request.rs#L1697) | receiver-type-required |
| `render_google` | `part.get` | [1697](../../src/request.rs#L1697) | receiver-type-required |
| `render_google` | `Ok` | [1700](../../src/request.rs#L1700) | external-constructor-callback-or-unresolved |
| `google_function_response` | `result.is_object` | [1704](../../src/request.rs#L1704) | receiver-type-required |
| `render_interactions_file_part` | `required_text` | [1712](../../src/request.rs#L1712), [1736](../../src/request.rs#L1736) | [provider::request::required_text](../../src/request.rs#L2433) |
| `render_interactions_file_part` | `parse_media_resolution` | [1713](../../src/request.rs#L1713) | [provider::request::parse_media_resolution](../../src/request.rs#L739) |
| `render_interactions_file_part` | `block.get` | [1713](../../src/request.rs#L1713), [1724](../../src/request.rs#L1724) | receiver-type-required |
| `render_interactions_file_part` | `mime.starts_with` | [1714](../../src/request.rs#L1714) | receiver-type-required |
| `render_interactions_file_part` | `dialect.input_blocks().contains` | [1714](../../src/request.rs#L1714), [1716](../../src/request.rs#L1716) | receiver-type-required |
| `render_interactions_file_part` | `dialect.input_blocks` | [1714](../../src/request.rs#L1714), [1716](../../src/request.rs#L1716) | receiver-type-required |
| `render_interactions_file_part` | `Some` | [1715](../../src/request.rs#L1715), [1717](../../src/request.rs#L1717) | external-constructor-callback-or-unresolved |
| `render_interactions_file_part` | `Ok` | [1722](../../src/request.rs#L1722), [1743](../../src/request.rs#L1743) | external-constructor-callback-or-unresolved |
| `render_interactions_file_part` | `block.get("data").and_then` | [1724](../../src/request.rs#L1724) | receiver-type-required |
| `render_interactions_file_part` | `serde_json::Map::from_iter` | [1725](../../src/request.rs#L1725), [1731](../../src/request.rs#L1731) | external-constructor-callback-or-unresolved |
| `render_interactions_file_part` | `"data".to_owned` | [1726](../../src/request.rs#L1726) | receiver-type-required |
| `render_interactions_file_part` | `Value::String` | [1726](../../src/request.rs#L1726), [1727](../../src/request.rs#L1727), [1728](../../src/request.rs#L1728), [1732](../../src/request.rs#L1732), [1733](../../src/request.rs#L1733), [1736](../../src/request.rs#L1736) | external-constructor-callback-or-unresolved |
| `render_interactions_file_part` | `data.to_owned` | [1726](../../src/request.rs#L1726) | receiver-type-required |
| `render_interactions_file_part` | `"mime_type".to_owned` | [1727](../../src/request.rs#L1727), [1732](../../src/request.rs#L1732) | receiver-type-required |
| `render_interactions_file_part` | `"type".to_owned` | [1728](../../src/request.rs#L1728), [1733](../../src/request.rs#L1733) | receiver-type-required |
| `render_interactions_file_part` | `kind.to_owned` | [1728](../../src/request.rs#L1728), [1733](../../src/request.rs#L1733) | receiver-type-required |
| `render_interactions_file_part` | `"uri".to_owned` | [1735](../../src/request.rs#L1735) | receiver-type-required |
| `render_interactions_file_part` | `part.insert` | [1741](../../src/request.rs#L1741) | receiver-type-required |
| `render_interactions_file_part` | `"resolution".to_owned` | [1741](../../src/request.rs#L1741) | receiver-type-required |
| `render_interactions_file_part` | `Value::Object` | [1743](../../src/request.rs#L1743) | external-constructor-callback-or-unresolved |
| `render_interactions_tool_result` | `required_text` | [1750](../../src/request.rs#L1750), [1751](../../src/request.rs#L1751) | [provider::request::required_text](../../src/request.rs#L2433) |
| `render_interactions_tool_result` | `Vec::new` | [1752](../../src/request.rs#L1752), [1778](../../src/request.rs#L1778) | external-constructor-callback-or-unresolved |
| `render_interactions_tool_result` | `block.get` | [1754](../../src/request.rs#L1754), [1780](../../src/request.rs#L1780), [1804](../../src/request.rs#L1804) | receiver-type-required |
| `render_interactions_tool_result` | `items                 .as_array()                 .ok_or_else` | [1755](../../src/request.rs#L1755) | receiver-type-required |
| `render_interactions_tool_result` | `items                 .as_array` | [1755](../../src/request.rs#L1755) | receiver-type-required |
| `render_interactions_tool_result` | `invalid` | [1757](../../src/request.rs#L1757), [1773](../../src/request.rs#L1773), [1813](../../src/request.rs#L1813) | [provider::request::invalid](../../src/request.rs#L2469) |
| `render_interactions_tool_result` | `item.get("type").and_then` | [1759](../../src/request.rs#L1759), [1789](../../src/request.rs#L1789) | receiver-type-required |
| `render_interactions_tool_result` | `item.get` | [1759](../../src/request.rs#L1759), [1760](../../src/request.rs#L1760), [1763](../../src/request.rs#L1763), [1770](../../src/request.rs#L1770), [1789](../../src/request.rs#L1789) | receiver-type-required |
| `render_interactions_tool_result` | `item.get("mime").is_some` | [1760](../../src/request.rs#L1760), [1770](../../src/request.rs#L1770) | receiver-type-required |
| `render_interactions_tool_result` | `extra_items.push` | [1761](../../src/request.rs#L1761), [1764](../../src/request.rs#L1764), [1771](../../src/request.rs#L1771) | receiver-type-required |
| `render_interactions_tool_result` | `render_interactions_file_part` | [1761](../../src/request.rs#L1761), [1771](../../src/request.rs#L1771), [1791](../../src/request.rs#L1791) | [provider::request::render_interactions_file_part](../../src/request.rs#L1711) |
| `render_interactions_tool_result` | `item.get("mime_type").is_some` | [1763](../../src/request.rs#L1763) | receiver-type-required |
| `render_interactions_tool_result` | `item.clone` | [1764](../../src/request.rs#L1764) | receiver-type-required |
| `render_interactions_tool_result` | `extra_items                             .push` | [1767](../../src/request.rs#L1767) | receiver-type-required |
| `render_interactions_tool_result` | `Err` | [1773](../../src/request.rs#L1773), [1813](../../src/request.rs#L1813) | external-constructor-callback-or-unresolved |
| `render_interactions_tool_result` | `extra_items.is_empty` | [1779](../../src/request.rs#L1779) | receiver-type-required |
| `render_interactions_tool_result` | `block.get("result").and_then` | [1780](../../src/request.rs#L1780) | receiver-type-required |
| `render_interactions_tool_result` | `items.iter().any` | [1781](../../src/request.rs#L1781) | receiver-type-required |
| `render_interactions_tool_result` | `items.iter` | [1781](../../src/request.rs#L1781) | receiver-type-required |
| `render_interactions_tool_result` | `result_items.push` | [1791](../../src/request.rs#L1791), [1797](../../src/request.rs#L1797), [1805](../../src/request.rs#L1805) | receiver-type-required |
| `render_interactions_tool_result` | `result_items                         .push` | [1794](../../src/request.rs#L1794) | receiver-type-required |
| `render_interactions_tool_result` | `block.get("result").is_some` | [1804](../../src/request.rs#L1804) | receiver-type-required |
| `render_interactions_tool_result` | `result_items.extend` | [1810](../../src/request.rs#L1810) | receiver-type-required |
| `render_interactions_tool_result` | `result_items.is_empty` | [1812](../../src/request.rs#L1812) | receiver-type-required |
| `render_interactions_tool_result` | `Ok` | [1815](../../src/request.rs#L1815) | external-constructor-callback-or-unresolved |
| `render_interactions` | `Vec::new` | [1837](../../src/request.rs#L1837) | external-constructor-callback-or-unresolved |
| `render_interactions` | `sealed_fragments` | [1839](../../src/request.rs#L1839) | [provider::request::sealed_fragments](../../src/request.rs#L2349) |
| `render_interactions` | `steps.extend` | [1840](../../src/request.rs#L1840) | receiver-type-required |
| `render_interactions` | `item_role` | [1843](../../src/request.rs#L1843) | [provider::request::item_role](../../src/request.rs#L2342) |
| `render_interactions` | `item_content` | [1844](../../src/request.rs#L1844) | [provider::request::item_content](../../src/request.rs#L2419) |
| `render_interactions` | `block_type` | [1845](../../src/request.rs#L1845) | [provider::request::block_type](../../src/request.rs#L2426) |
| `render_interactions` | `steps.push` | [1848](../../src/request.rs#L1848), [1852](../../src/request.rs#L1852), [1856](../../src/request.rs#L1856), [1866](../../src/request.rs#L1866), [1870](../../src/request.rs#L1870), [1878](../../src/request.rs#L1878) | receiver-type-required |
| `render_interactions` | `dialect.supports_reasoning_blocks` | [1856](../../src/request.rs#L1856) | receiver-type-required |
| `render_interactions` | `Err` | [1861](../../src/request.rs#L1861), [1879](../../src/request.rs#L1879), [1895](../../src/request.rs#L1895) | external-constructor-callback-or-unresolved |
| `render_interactions` | `invalid` | [1861](../../src/request.rs#L1861), [1879](../../src/request.rs#L1879), [1895](../../src/request.rs#L1895) | [provider::request::invalid](../../src/request.rs#L2469) |
| `render_interactions` | `render_interactions_tool_result` | [1878](../../src/request.rs#L1878) | [provider::request::render_interactions_tool_result](../../src/request.rs#L1746) |
| `render_interactions` | `steps             .iter()             .filter(&#124;step&#124; step["type"] == "function_call")             .map(&#124;step&#124; required_text(step, "id"))             .collect::<Result<std::collections::BTreeSet<_>, _>>` | [1884](../../src/request.rs#L1884) | receiver-type-required |
| `render_interactions` | `steps             .iter()             .filter(&#124;step&#124; step["type"] == "function_call")             .map` | [1884](../../src/request.rs#L1884) | receiver-type-required |
| `render_interactions` | `steps             .iter()             .filter` | [1884](../../src/request.rs#L1884), [1889](../../src/request.rs#L1889) | receiver-type-required |
| `render_interactions` | `steps             .iter` | [1884](../../src/request.rs#L1884), [1889](../../src/request.rs#L1889) | receiver-type-required |
| `render_interactions` | `required_text` | [1887](../../src/request.rs#L1887), [1892](../../src/request.rs#L1892) | [provider::request::required_text](../../src/request.rs#L2433) |
| `render_interactions` | `steps             .iter()             .filter(&#124;step&#124; step["type"] == "function_result")             .map(&#124;step&#124; required_text(step, "call_id"))             .collect::<Result<std::collections::BTreeSet<_>, _>>` | [1889](../../src/request.rs#L1889) | receiver-type-required |
| `render_interactions` | `steps             .iter()             .filter(&#124;step&#124; step["type"] == "function_result")             .map` | [1889](../../src/request.rs#L1889) | receiver-type-required |
| `render_interactions` | `step["type"].as_str` | [1900](../../src/request.rs#L1900) | receiver-type-required |
| `render_interactions` | `Ok` | [1921](../../src/request.rs#L1921) | external-constructor-callback-or-unresolved |
| `render_tools` | `dialect.family` | [1925](../../src/request.rs#L1925) | receiver-type-required |
| `render_tools` | `tools         .as_array()         .ok_or_else` | [1926](../../src/request.rs#L1926) | receiver-type-required |
| `render_tools` | `tools         .as_array` | [1926](../../src/request.rs#L1926) | receiver-type-required |
| `render_tools` | `invalid` | [1928](../../src/request.rs#L1928) | [provider::request::invalid](../../src/request.rs#L2469) |
| `render_tools` | `Vec::new` | [1929](../../src/request.rs#L1929) | external-constructor-callback-or-unresolved |
| `render_tools` | `required_text` | [1931](../../src/request.rs#L1931), [1932](../../src/request.rs#L1932) | [provider::request::required_text](../../src/request.rs#L2433) |
| `render_tools` | `normalize_tool_parameters` | [1933](../../src/request.rs#L1933) | [provider::request::normalize_tool_parameters](../../src/request.rs#L1974) |
| `render_tools` | `required_value` | [1933](../../src/request.rs#L1933) | [provider::request::required_value](../../src/request.rs#L2442) |
| `render_tools` | `kimi_nullable_constraints` | [1935](../../src/request.rs#L1935) | [provider::request::kimi_nullable_constraints](../../src/request.rs#L2069) |
| `render_tools` | `validate_tool_schema` | [1939](../../src/request.rs#L1939) | [provider::request::validate_tool_schema](../../src/request.rs#L2299) |
| `render_tools` | `contains_composition_constraints` | [1943](../../src/request.rs#L1943) | [provider::request::contains_composition_constraints](../../src/request.rs#L2186) |
| `render_tools` | `contains_non_strict_object` | [1944](../../src/request.rs#L1944) | [provider::request::contains_non_strict_object](../../src/request.rs#L2201) |
| `render_tools` | `rendered.push` | [1945](../../src/request.rs#L1945) | receiver-type-required |
| `render_tools` | `anthropic_strict_subset` | [1951](../../src/request.rs#L1951) | [provider::request::anthropic_strict_subset](../../src/request.rs#L2003) |
| `render_tools` | `Ok` | [1962](../../src/request.rs#L1962) | external-constructor-callback-or-unresolved |
| `render_tools` | `rendered.is_empty` | [1963](../../src/request.rs#L1963) | receiver-type-required |
| `render_tools` | `Value::Array` | [1966](../../src/request.rs#L1966) | external-constructor-callback-or-unresolved |
| `normalize_tool_parameters` | `schema.remove` | [1978](../../src/request.rs#L1978), [1979](../../src/request.rs#L1979) | receiver-type-required |
| `normalize_tool_parameters` | `schema.entry("properties").or_insert_with` | [1980](../../src/request.rs#L1980) | receiver-type-required |
| `normalize_tool_parameters` | `schema.entry` | [1980](../../src/request.rs#L1980), [1981](../../src/request.rs#L1981) | receiver-type-required |
| `normalize_tool_parameters` | `schema.entry("required").or_insert_with` | [1981](../../src/request.rs#L1981) | receiver-type-required |
| `normalize_tool_parameters` | `Value::Object` | [1982](../../src/request.rs#L1982) | external-constructor-callback-or-unresolved |
| `anthropic_strict_subset` | `items.iter().all` | [2005](../../src/request.rs#L2005) | receiver-type-required |
| `anthropic_strict_subset` | `items.iter` | [2005](../../src/request.rs#L2005) | receiver-type-required |
| `anthropic_strict_subset` | `object                 .keys()                 .any` | [2007](../../src/request.rs#L2007) | receiver-type-required |
| `anthropic_strict_subset` | `object                 .keys` | [2007](../../src/request.rs#L2007) | receiver-type-required |
| `anthropic_strict_subset` | `ANTHROPIC_STRICT_UNSUPPORTED.contains` | [2009](../../src/request.rs#L2009) | receiver-type-required |
| `anthropic_strict_subset` | `key.as_str` | [2009](../../src/request.rs#L2009), [2013](../../src/request.rs#L2013) | receiver-type-required |
| `anthropic_strict_subset` | `object.iter().all` | [2013](../../src/request.rs#L2013) | receiver-type-required |
| `anthropic_strict_subset` | `object.iter` | [2013](../../src/request.rs#L2013) | receiver-type-required |
| `anthropic_strict_subset` | `value                     .as_object()                     .is_none_or` | [2016](../../src/request.rs#L2016) | receiver-type-required |
| `anthropic_strict_subset` | `value                     .as_object` | [2016](../../src/request.rs#L2016) | receiver-type-required |
| `anthropic_strict_subset` | `members.values().all` | [2018](../../src/request.rs#L2018) | receiver-type-required |
| `anthropic_strict_subset` | `members.values` | [2018](../../src/request.rs#L2018) | receiver-type-required |
| `anthropic_strict_subset` | `anthropic_strict_subset` | [2019](../../src/request.rs#L2019) | [provider::request::anthropic_strict_subset](../../src/request.rs#L2003) |
| `anthropic_root_conditional` | `schema.as_object_mut` | [2031](../../src/request.rs#L2031) | receiver-type-required |
| `anthropic_root_conditional` | `root         .get("allOf")         .and_then(Value::as_array)         .filter(&#124;branches&#124; branches.len() == 1)         .and_then(&#124;branches&#124; branches[0].as_object())         .filter(&#124;branch&#124; {             branch.contains_key("if")                 && branch.contains_key("then")                 && branch                     .keys()                     .all(&#124;key&#124; matches!(key.as_str(), "if" &#124; "then" &#124; "else"))                 && ["if", "then", "else"]                     .iter()                     .all(&#124;key&#124; !root.contains_key(*key))         })         .cloned` | [2034](../../src/request.rs#L2034) | receiver-type-required |
| `anthropic_root_conditional` | `root         .get("allOf")         .and_then(Value::as_array)         .filter(&#124;branches&#124; branches.len() == 1)         .and_then(&#124;branches&#124; branches[0].as_object())         .filter` | [2034](../../src/request.rs#L2034) | receiver-type-required |
| `anthropic_root_conditional` | `root         .get("allOf")         .and_then(Value::as_array)         .filter(&#124;branches&#124; branches.len() == 1)         .and_then` | [2034](../../src/request.rs#L2034) | receiver-type-required |
| `anthropic_root_conditional` | `root         .get("allOf")         .and_then(Value::as_array)         .filter` | [2034](../../src/request.rs#L2034) | receiver-type-required |
| `anthropic_root_conditional` | `root         .get("allOf")         .and_then` | [2034](../../src/request.rs#L2034) | receiver-type-required |
| `anthropic_root_conditional` | `root         .get` | [2034](../../src/request.rs#L2034) | receiver-type-required |
| `anthropic_root_conditional` | `branches.len` | [2037](../../src/request.rs#L2037) | receiver-type-required |
| `anthropic_root_conditional` | `branches[0].as_object` | [2038](../../src/request.rs#L2038) | receiver-type-required |
| `anthropic_root_conditional` | `branch.contains_key` | [2040](../../src/request.rs#L2040), [2041](../../src/request.rs#L2041) | receiver-type-required |
| `anthropic_root_conditional` | `branch                     .keys()                     .all` | [2042](../../src/request.rs#L2042) | receiver-type-required |
| `anthropic_root_conditional` | `branch                     .keys` | [2042](../../src/request.rs#L2042) | receiver-type-required |
| `anthropic_root_conditional` | `["if", "then", "else"]                     .iter()                     .all` | [2045](../../src/request.rs#L2045) | receiver-type-required |
| `anthropic_root_conditional` | `["if", "then", "else"]                     .iter` | [2045](../../src/request.rs#L2045) | receiver-type-required |
| `anthropic_root_conditional` | `root.contains_key` | [2047](../../src/request.rs#L2047), [2055](../../src/request.rs#L2055) | receiver-type-required |
| `anthropic_root_conditional` | `root.remove` | [2051](../../src/request.rs#L2051), [2059](../../src/request.rs#L2059) | receiver-type-required |
| `anthropic_root_conditional` | `root.extend` | [2052](../../src/request.rs#L2052) | receiver-type-required |
| `anthropic_root_conditional` | `["allOf", "oneOf", "anyOf"]         .iter()         .any` | [2053](../../src/request.rs#L2053) | receiver-type-required |
| `anthropic_root_conditional` | `["allOf", "oneOf", "anyOf"]         .iter` | [2053](../../src/request.rs#L2053) | receiver-type-required |
| `anthropic_root_conditional` | `serde_json::Map::new` | [2057](../../src/request.rs#L2057) | external-constructor-callback-or-unresolved |
| `anthropic_root_conditional` | `constraints.insert` | [2060](../../src/request.rs#L2060) | receiver-type-required |
| `anthropic_root_conditional` | `key.to_owned` | [2060](../../src/request.rs#L2060) | receiver-type-required |
| `anthropic_root_conditional` | `root.insert` | [2063](../../src/request.rs#L2063), [2064](../../src/request.rs#L2064) | receiver-type-required |
| `anthropic_root_conditional` | `"if".to_owned` | [2063](../../src/request.rs#L2063) | receiver-type-required |
| `anthropic_root_conditional` | `"then".to_owned` | [2064](../../src/request.rs#L2064) | receiver-type-required |
| `anthropic_root_conditional` | `Value::Object` | [2064](../../src/request.rs#L2064) | external-constructor-callback-or-unresolved |
| `kimi_nullable_constraints` | `kimi_nullable_constraints` | [2073](../../src/request.rs#L2073), [2078](../../src/request.rs#L2078) | [provider::request::kimi_nullable_constraints](../../src/request.rs#L2069) |
| `kimi_nullable_constraints` | `item.take` | [2073](../../src/request.rs#L2073) | receiver-type-required |
| `kimi_nullable_constraints` | `object.values_mut` | [2077](../../src/request.rs#L2077) | receiver-type-required |
| `kimi_nullable_constraints` | `child.take` | [2078](../../src/request.rs#L2078) | receiver-type-required |
| `kimi_nullable_constraints` | `object                 .get("type")                 .and_then(Value::as_array)                 .filter(&#124;types&#124; types.len() == 2 && types.iter().any(&#124;t&#124; t == "null"))                 .and_then(&#124;types&#124; types.iter().find(&#124;t&#124; *t != "null"))                 .and_then(Value::as_str)                 .map` | [2080](../../src/request.rs#L2080) | receiver-type-required |
| `kimi_nullable_constraints` | `object                 .get("type")                 .and_then(Value::as_array)                 .filter(&#124;types&#124; types.len() == 2 && types.iter().any(&#124;t&#124; t == "null"))                 .and_then(&#124;types&#124; types.iter().find(&#124;t&#124; *t != "null"))                 .and_then` | [2080](../../src/request.rs#L2080) | receiver-type-required |
| `kimi_nullable_constraints` | `object                 .get("type")                 .and_then(Value::as_array)                 .filter(&#124;types&#124; types.len() == 2 && types.iter().any(&#124;t&#124; t == "null"))                 .and_then` | [2080](../../src/request.rs#L2080) | receiver-type-required |
| `kimi_nullable_constraints` | `object                 .get("type")                 .and_then(Value::as_array)                 .filter` | [2080](../../src/request.rs#L2080) | receiver-type-required |
| `kimi_nullable_constraints` | `object                 .get("type")                 .and_then` | [2080](../../src/request.rs#L2080) | receiver-type-required |
| `kimi_nullable_constraints` | `object                 .get` | [2080](../../src/request.rs#L2080) | receiver-type-required |
| `kimi_nullable_constraints` | `types.len` | [2083](../../src/request.rs#L2083) | receiver-type-required |
| `kimi_nullable_constraints` | `types.iter().any` | [2083](../../src/request.rs#L2083) | receiver-type-required |
| `kimi_nullable_constraints` | `types.iter` | [2083](../../src/request.rs#L2083), [2084](../../src/request.rs#L2084) | receiver-type-required |
| `kimi_nullable_constraints` | `types.iter().find` | [2084](../../src/request.rs#L2084) | receiver-type-required |
| `kimi_nullable_constraints` | `concrete.as_deref` | [2087](../../src/request.rs#L2087) | receiver-type-required |
| `kimi_nullable_constraints` | `keys.iter().any` | [2117](../../src/request.rs#L2117) | receiver-type-required |
| `kimi_nullable_constraints` | `keys.iter` | [2117](../../src/request.rs#L2117) | receiver-type-required |
| `kimi_nullable_constraints` | `object.contains_key` | [2117](../../src/request.rs#L2117), [2118](../../src/request.rs#L2118) | receiver-type-required |
| `kimi_nullable_constraints` | `Err` | [2119](../../src/request.rs#L2119) | external-constructor-callback-or-unresolved |
| `kimi_nullable_constraints` | `invalid` | [2119](../../src/request.rs#L2119) | [provider::request::invalid](../../src/request.rs#L2469) |
| `kimi_nullable_constraints` | `serde_json::Map::new` | [2123](../../src/request.rs#L2123) | external-constructor-callback-or-unresolved |
| `kimi_nullable_constraints` | `branch.insert` | [2124](../../src/request.rs#L2124), [2127](../../src/request.rs#L2127) | receiver-type-required |
| `kimi_nullable_constraints` | `"type".into` | [2124](../../src/request.rs#L2124) | receiver-type-required |
| `kimi_nullable_constraints` | `object.remove` | [2126](../../src/request.rs#L2126), [2130](../../src/request.rs#L2130) | receiver-type-required |
| `kimi_nullable_constraints` | `(*key).into` | [2127](../../src/request.rs#L2127) | receiver-type-required |
| `kimi_nullable_constraints` | `object.insert` | [2131](../../src/request.rs#L2131) | receiver-type-required |
| `kimi_nullable_constraints` | `"anyOf".into` | [2131](../../src/request.rs#L2131) | receiver-type-required |
| `kimi_nullable_constraints` | `Ok` | [2136](../../src/request.rs#L2136) | external-constructor-callback-or-unresolved |
| `kimi_nullable_bounds_preserve_null_enum_and_reject_composition_collision` | `kimi_nullable_constraints(input).unwrap` | [2146](../../src/request.rs#L2146) | receiver-type-required |
| `kimi_nullable_bounds_preserve_null_enum_and_reject_composition_collision` | `kimi_nullable_constraints` | [2146](../../src/request.rs#L2146) | external-constructor-callback-or-unresolved |
| `only_isolated_single_conditional_is_hoisted_without_losing_constraints` | `anthropic_root_conditional` | [2166](../../src/request.rs#L2166), [2180](../../src/request.rs#L2180) | external-constructor-callback-or-unresolved |
| `only_isolated_single_conditional_is_hoisted_without_losing_constraints` | `schema.clone` | [2166](../../src/request.rs#L2166) | receiver-type-required |
| `only_isolated_single_conditional_is_hoisted_without_losing_constraints` | `unsafe_schema.clone` | [2180](../../src/request.rs#L2180) | receiver-type-required |
| `contains_composition_constraints` | `object.iter().any` | [2188](../../src/request.rs#L2188) | receiver-type-required |
| `contains_composition_constraints` | `object.iter` | [2188](../../src/request.rs#L2188) | receiver-type-required |
| `contains_composition_constraints` | `contains_composition_constraints` | [2192](../../src/request.rs#L2192) | [provider::request::contains_composition_constraints](../../src/request.rs#L2186) |
| `contains_composition_constraints` | `values.iter().any` | [2194](../../src/request.rs#L2194) | receiver-type-required |
| `contains_composition_constraints` | `values.iter` | [2194](../../src/request.rs#L2194) | receiver-type-required |
| `contains_non_strict_object` | `object.get("type").and_then` | [2204](../../src/request.rs#L2204) | receiver-type-required |
| `contains_non_strict_object` | `object.get` | [2204](../../src/request.rs#L2204), [2207](../../src/request.rs#L2207), [2208](../../src/request.rs#L2208), [2209](../../src/request.rs#L2209) | receiver-type-required |
| `contains_non_strict_object` | `Some` | [2204](../../src/request.rs#L2204), [2209](../../src/request.rs#L2209), [2217](../../src/request.rs#L2217) | external-constructor-callback-or-unresolved |
| `contains_non_strict_object` | `object.contains_key` | [2205](../../src/request.rs#L2205) | receiver-type-required |
| `contains_non_strict_object` | `object.get("properties").and_then` | [2207](../../src/request.rs#L2207) | receiver-type-required |
| `contains_non_strict_object` | `object.get("required").and_then` | [2208](../../src/request.rs#L2208) | receiver-type-required |
| `contains_non_strict_object` | `Value::Bool` | [2209](../../src/request.rs#L2209) | external-constructor-callback-or-unresolved |
| `contains_non_strict_object` | `properties                         .zip(required)                         .is_none_or` | [2210](../../src/request.rs#L2210) | receiver-type-required |
| `contains_non_strict_object` | `properties                         .zip` | [2210](../../src/request.rs#L2210) | receiver-type-required |
| `contains_non_strict_object` | `properties.len` | [2213](../../src/request.rs#L2213) | receiver-type-required |
| `contains_non_strict_object` | `required.len` | [2213](../../src/request.rs#L2213) | receiver-type-required |
| `contains_non_strict_object` | `properties.keys().any` | [2214](../../src/request.rs#L2214) | receiver-type-required |
| `contains_non_strict_object` | `properties.keys` | [2214](../../src/request.rs#L2214) | receiver-type-required |
| `contains_non_strict_object` | `required                                         .iter()                                         .any` | [2215](../../src/request.rs#L2215) | receiver-type-required |
| `contains_non_strict_object` | `required                                         .iter` | [2215](../../src/request.rs#L2215) | receiver-type-required |
| `contains_non_strict_object` | `value.as_str` | [2217](../../src/request.rs#L2217) | receiver-type-required |
| `contains_non_strict_object` | `key.as_str` | [2217](../../src/request.rs#L2217) | receiver-type-required |
| `contains_non_strict_object` | `object.values().any` | [2224](../../src/request.rs#L2224) | receiver-type-required |
| `contains_non_strict_object` | `object.values` | [2224](../../src/request.rs#L2224) | receiver-type-required |
| `contains_non_strict_object` | `values.iter().any` | [2226](../../src/request.rs#L2226) | receiver-type-required |
| `contains_non_strict_object` | `values.iter` | [2226](../../src/request.rs#L2226) | receiver-type-required |
| `mcp_schema_metadata_and_omitted_empty_required_render_without_losing_constraints` | `render_tools(             DialectId::OpenaiResponsesV1,             &json!([{"name":"mcp__fixture__get_capabilities","description":"Inspect",                 "parameters":schema}]),         )         .expect` | [2243](../../src/request.rs#L2243) | receiver-type-required |
| `mcp_schema_metadata_and_omitted_empty_required_render_without_losing_constraints` | `render_tools` | [2243](../../src/request.rs#L2243) | external-constructor-callback-or-unresolved |
| `unique_items_in_nullable_array_preserves_constraints_without_strict_mode` | `render_tools(                 dialect,                 &json!([{"name":"ask_user_questions","description":"ask","parameters":parameters}]),             )             .unwrap` | [2262](../../src/request.rs#L2262) | receiver-type-required |
| `unique_items_in_nullable_array_preserves_constraints_without_strict_mode` | `render_tools` | [2262](../../src/request.rs#L2262) | external-constructor-callback-or-unresolved |
| `unique_items_in_nullable_array_preserves_constraints_without_strict_mode` | `rendered[0].get("function").unwrap_or` | [2267](../../src/request.rs#L2267) | receiver-type-required |
| `unique_items_in_nullable_array_preserves_constraints_without_strict_mode` | `rendered[0].get` | [2267](../../src/request.rs#L2267) | receiver-type-required |
| `optional_fields_keep_their_schema_and_disable_strict_mode` | `render_tools(                 dialect,                 &json!([{"name":"context_get","description":"read", "parameters":optional}]),             )             .unwrap` | [2279](../../src/request.rs#L2279) | receiver-type-required |
| `optional_fields_keep_their_schema_and_disable_strict_mode` | `render_tools` | [2279](../../src/request.rs#L2279) | external-constructor-callback-or-unresolved |
| `optional_fields_keep_their_schema_and_disable_strict_mode` | `rendered[0].get("function").unwrap_or` | [2284](../../src/request.rs#L2284) | receiver-type-required |
| `optional_fields_keep_their_schema_and_disable_strict_mode` | `rendered[0].get` | [2284](../../src/request.rs#L2284) | receiver-type-required |
| `optional_fields_keep_their_schema_and_disable_strict_mode` | `optional.clone` | [2291](../../src/request.rs#L2291) | receiver-type-required |
| `validate_tool_schema` | `schema         .as_object()         .ok_or_else` | [2300](../../src/request.rs#L2300) | receiver-type-required |
| `validate_tool_schema` | `schema         .as_object` | [2300](../../src/request.rs#L2300) | receiver-type-required |
| `validate_tool_schema` | `invalid` | [2302](../../src/request.rs#L2302), [2304](../../src/request.rs#L2304), [2309](../../src/request.rs#L2309), [2313](../../src/request.rs#L2313), [2318](../../src/request.rs#L2318), [2328](../../src/request.rs#L2328), [2335](../../src/request.rs#L2335) | [provider::request::invalid](../../src/request.rs#L2469) |
| `validate_tool_schema` | `object.get("type").and_then` | [2303](../../src/request.rs#L2303) | receiver-type-required |
| `validate_tool_schema` | `object.get` | [2303](../../src/request.rs#L2303), [2330](../../src/request.rs#L2330) | receiver-type-required |
| `validate_tool_schema` | `Some` | [2303](../../src/request.rs#L2303) | external-constructor-callback-or-unresolved |
| `validate_tool_schema` | `Err` | [2304](../../src/request.rs#L2304), [2318](../../src/request.rs#L2318), [2328](../../src/request.rs#L2328), [2335](../../src/request.rs#L2335) | external-constructor-callback-or-unresolved |
| `validate_tool_schema` | `object         .get("properties")         .and_then(Value::as_object)         .ok_or_else` | [2306](../../src/request.rs#L2306) | receiver-type-required |
| `validate_tool_schema` | `object         .get("properties")         .and_then` | [2306](../../src/request.rs#L2306) | receiver-type-required |
| `validate_tool_schema` | `object         .get` | [2306](../../src/request.rs#L2306), [2310](../../src/request.rs#L2310) | receiver-type-required |
| `validate_tool_schema` | `object         .get("required")         .and_then(Value::as_array)         .ok_or_else` | [2310](../../src/request.rs#L2310) | receiver-type-required |
| `validate_tool_schema` | `object         .get("required")         .and_then` | [2310](../../src/request.rs#L2310) | receiver-type-required |
| `validate_tool_schema` | `required.iter().any` | [2314](../../src/request.rs#L2314) | receiver-type-required |
| `validate_tool_schema` | `required.iter` | [2314](../../src/request.rs#L2314) | receiver-type-required |
| `validate_tool_schema` | `name.as_str()             .is_none_or` | [2315](../../src/request.rs#L2315) | receiver-type-required |
| `validate_tool_schema` | `name.as_str` | [2315](../../src/request.rs#L2315) | receiver-type-required |
| `validate_tool_schema` | `name.is_empty` | [2316](../../src/request.rs#L2316) | receiver-type-required |
| `validate_tool_schema` | `properties.contains_key` | [2316](../../src/request.rs#L2316) | receiver-type-required |
| `validate_tool_schema` | `object.keys().any` | [2322](../../src/request.rs#L2322) | receiver-type-required |
| `validate_tool_schema` | `object.keys` | [2322](../../src/request.rs#L2322) | receiver-type-required |
| `validate_tool_schema` | `rules             .as_array()             .is_some_and` | [2331](../../src/request.rs#L2331) | receiver-type-required |
| `validate_tool_schema` | `rules             .as_array` | [2331](../../src/request.rs#L2331) | receiver-type-required |
| `validate_tool_schema` | `rules.is_empty` | [2333](../../src/request.rs#L2333) | receiver-type-required |
| `validate_tool_schema` | `rules.iter().all` | [2333](../../src/request.rs#L2333) | receiver-type-required |
| `validate_tool_schema` | `rules.iter` | [2333](../../src/request.rs#L2333) | receiver-type-required |
| `validate_tool_schema` | `Ok` | [2339](../../src/request.rs#L2339) | external-constructor-callback-or-unresolved |
| `item_role` | `item.get("role")         .and_then(Value::as_str)         .filter(&#124;role&#124; matches!(*role, "user" &#124; "assistant" &#124; "tool"))         .ok_or_else` | [2343](../../src/request.rs#L2343) | receiver-type-required |
| `item_role` | `item.get("role")         .and_then(Value::as_str)         .filter` | [2343](../../src/request.rs#L2343) | receiver-type-required |
| `item_role` | `item.get("role")         .and_then` | [2343](../../src/request.rs#L2343) | receiver-type-required |
| `item_role` | `item.get` | [2343](../../src/request.rs#L2343) | receiver-type-required |
| `item_role` | `invalid` | [2346](../../src/request.rs#L2346) | [provider::request::invalid](../../src/request.rs#L2469) |
| `sealed_fragments` | `sealed_fragment_value` | [2350](../../src/request.rs#L2350) | [provider::request::sealed_fragment_value](../../src/request.rs#L2360) |
| `sealed_fragments` | `Ok` | [2351](../../src/request.rs#L2351) | external-constructor-callback-or-unresolved |
| `sealed_fragments` | `value         .as_array()         .cloned()         .map(Some)         .ok_or_else` | [2353](../../src/request.rs#L2353) | receiver-type-required |
| `sealed_fragments` | `value         .as_array()         .cloned()         .map` | [2353](../../src/request.rs#L2353) | receiver-type-required |
| `sealed_fragments` | `value         .as_array()         .cloned` | [2353](../../src/request.rs#L2353) | receiver-type-required |
| `sealed_fragments` | `value         .as_array` | [2353](../../src/request.rs#L2353) | receiver-type-required |
| `sealed_fragments` | `invalid` | [2357](../../src/request.rs#L2357) | [provider::request::invalid](../../src/request.rs#L2469) |
| `sealed_fragment_value` | `item.get("role").and_then` | [2361](../../src/request.rs#L2361) | receiver-type-required |
| `sealed_fragment_value` | `item.get` | [2361](../../src/request.rs#L2361), [2364](../../src/request.rs#L2364), [2367](../../src/request.rs#L2367) | receiver-type-required |
| `sealed_fragment_value` | `Some` | [2361](../../src/request.rs#L2361), [2364](../../src/request.rs#L2364) | external-constructor-callback-or-unresolved |
| `sealed_fragment_value` | `Ok` | [2362](../../src/request.rs#L2362) | external-constructor-callback-or-unresolved |
| `sealed_fragment_value` | `item.get("adapter").and_then` | [2364](../../src/request.rs#L2364) | receiver-type-required |
| `sealed_fragment_value` | `dialect.as_str` | [2364](../../src/request.rs#L2364) | receiver-type-required |
| `sealed_fragment_value` | `Err` | [2365](../../src/request.rs#L2365) | external-constructor-callback-or-unresolved |
| `sealed_fragment_value` | `invalid` | [2365](../../src/request.rs#L2365), [2370](../../src/request.rs#L2370) | [provider::request::invalid](../../src/request.rs#L2469) |
| `sealed_fragment_value` | `item.get("fragments")         .cloned()         .map(Some)         .ok_or_else` | [2367](../../src/request.rs#L2367) | receiver-type-required |
| `sealed_fragment_value` | `item.get("fragments")         .cloned()         .map` | [2367](../../src/request.rs#L2367) | receiver-type-required |
| `sealed_fragment_value` | `item.get("fragments")         .cloned` | [2367](../../src/request.rs#L2367) | receiver-type-required |
| `degraded_file_text` | `required_text` | [2384](../../src/request.rs#L2384), [2391](../../src/request.rs#L2391), [2393](../../src/request.rs#L2393) | [provider::request::required_text](../../src/request.rs#L2433) |
| `degraded_file_text` | `mime.starts_with` | [2385](../../src/request.rs#L2385) | receiver-type-required |
| `degraded_file_text` | `Err` | [2386](../../src/request.rs#L2386) | external-constructor-callback-or-unresolved |
| `degraded_file_text` | `invalid` | [2386](../../src/request.rs#L2386), [2394](../../src/request.rs#L2394) | [provider::request::invalid](../../src/request.rs#L2469) |
| `degraded_file_text` | `required_text(block, "name").unwrap_or_else` | [2391](../../src/request.rs#L2391) | receiver-type-required |
| `degraded_file_text` | `"attachment".to_owned` | [2391](../../src/request.rs#L2391) | receiver-type-required |
| `degraded_file_text` | `base64::engine::general_purpose::STANDARD         .decode(required_text(block, "data")?)         .map_err` | [2392](../../src/request.rs#L2392) | receiver-type-required |
| `degraded_file_text` | `base64::engine::general_purpose::STANDARD         .decode` | [2392](../../src/request.rs#L2392) | receiver-type-required |
| `degraded_file_text` | `block         .get("bytes")         .and_then(Value::as_u64)         .unwrap_or` | [2395](../../src/request.rs#L2395) | receiver-type-required |
| `degraded_file_text` | `block         .get("bytes")         .and_then` | [2395](../../src/request.rs#L2395) | receiver-type-required |
| `degraded_file_text` | `block         .get` | [2395](../../src/request.rs#L2395) | receiver-type-required |
| `degraded_file_text` | `decoded.len` | [2398](../../src/request.rs#L2398), [2399](../../src/request.rs#L2399) | receiver-type-required |
| `degraded_file_text` | `std::str::from_utf8` | [2400](../../src/request.rs#L2400) | external-constructor-callback-or-unresolved |
| `degraded_file_text` | `Ok` | [2402](../../src/request.rs#L2402), [2406](../../src/request.rs#L2406) | external-constructor-callback-or-unresolved |
| `data_url` | `Ok` | [2412](../../src/request.rs#L2412) | external-constructor-callback-or-unresolved |
| `item_content` | `item.get("content")         .and_then(Value::as_array)         .map(Vec::as_slice)         .ok_or_else` | [2420](../../src/request.rs#L2420) | receiver-type-required |
| `item_content` | `item.get("content")         .and_then(Value::as_array)         .map` | [2420](../../src/request.rs#L2420) | receiver-type-required |
| `item_content` | `item.get("content")         .and_then` | [2420](../../src/request.rs#L2420) | receiver-type-required |
| `item_content` | `item.get` | [2420](../../src/request.rs#L2420) | receiver-type-required |
| `item_content` | `invalid` | [2423](../../src/request.rs#L2423) | [provider::request::invalid](../../src/request.rs#L2469) |
| `block_type` | `block         .get("type")         .and_then(Value::as_str)         .ok_or_else` | [2427](../../src/request.rs#L2427) | receiver-type-required |
| `block_type` | `block         .get("type")         .and_then` | [2427](../../src/request.rs#L2427) | receiver-type-required |
| `block_type` | `block         .get` | [2427](../../src/request.rs#L2427) | receiver-type-required |
| `block_type` | `invalid` | [2430](../../src/request.rs#L2430) | [provider::request::invalid](../../src/request.rs#L2469) |
| `required_text` | `value         .get(field)         .and_then(Value::as_str)         .filter(&#124;value&#124; !value.is_empty())         .map(str::to_owned)         .ok_or_else` | [2434](../../src/request.rs#L2434) | receiver-type-required |
| `required_text` | `value         .get(field)         .and_then(Value::as_str)         .filter(&#124;value&#124; !value.is_empty())         .map` | [2434](../../src/request.rs#L2434) | receiver-type-required |
| `required_text` | `value         .get(field)         .and_then(Value::as_str)         .filter` | [2434](../../src/request.rs#L2434) | receiver-type-required |
| `required_text` | `value         .get(field)         .and_then` | [2434](../../src/request.rs#L2434) | receiver-type-required |
| `required_text` | `value         .get` | [2434](../../src/request.rs#L2434) | receiver-type-required |
| `required_text` | `value.is_empty` | [2437](../../src/request.rs#L2437) | receiver-type-required |
| `required_text` | `invalid` | [2439](../../src/request.rs#L2439) | [provider::request::invalid](../../src/request.rs#L2469) |
| `required_value` | `value         .get(field)         .cloned()         .ok_or_else` | [2443](../../src/request.rs#L2443) | receiver-type-required |
| `required_value` | `value         .get(field)         .cloned` | [2443](../../src/request.rs#L2443) | receiver-type-required |
| `required_value` | `value         .get` | [2443](../../src/request.rs#L2443) | receiver-type-required |
| `required_value` | `invalid` | [2446](../../src/request.rs#L2446) | [provider::request::invalid](../../src/request.rs#L2469) |
| `tool_result_text` | `block.get` | [2453](../../src/request.rs#L2453) | receiver-type-required |
| `tool_result_text` | `result.and_then(Value::as_array).map` | [2454](../../src/request.rs#L2454) | receiver-type-required |
| `tool_result_text` | `result.and_then` | [2454](../../src/request.rs#L2454) | receiver-type-required |
| `tool_result_text` | `only.get("type").and_then` | [2455](../../src/request.rs#L2455) | receiver-type-required |
| `tool_result_text` | `only.get` | [2455](../../src/request.rs#L2455), [2456](../../src/request.rs#L2456) | receiver-type-required |
| `tool_result_text` | `Some` | [2455](../../src/request.rs#L2455) | external-constructor-callback-or-unresolved |
| `tool_result_text` | `only.get("text").and_then` | [2456](../../src/request.rs#L2456) | receiver-type-required |
| `tool_result_text` | `Ok` | [2458](../../src/request.rs#L2458) | external-constructor-callback-or-unresolved |
| `tool_result_text` | `text.to_owned` | [2458](../../src/request.rs#L2458) | receiver-type-required |
| `tool_result_text` | `canonical_argument_string` | [2460](../../src/request.rs#L2460) | [provider::request::canonical_argument_string](../../src/request.rs#L2463) |
| `canonical_argument_string` | `value.ok_or_else` | [2464](../../src/request.rs#L2464) | receiver-type-required |
| `canonical_argument_string` | `invalid` | [2464](../../src/request.rs#L2464) | [provider::request::invalid](../../src/request.rs#L2469) |
| `canonical_argument_string` | `serde_json_canonicalizer::to_string(value)         .map_err` | [2465](../../src/request.rs#L2465) | receiver-type-required |
| `canonical_argument_string` | `serde_json_canonicalizer::to_string` | [2465](../../src/request.rs#L2465) | external-constructor-callback-or-unresolved |
| `canonical_argument_string` | `PrepareError::InvalidJson` | [2466](../../src/request.rs#L2466) | external-constructor-callback-or-unresolved |
| `canonical_argument_string` | `error.to_string` | [2466](../../src/request.rs#L2466) | receiver-type-required |
| `invalid` | `PrepareError::InvalidJson` | [2470](../../src/request.rs#L2470) | external-constructor-callback-or-unresolved |
| `invalid` | `message.into` | [2470](../../src/request.rs#L2470) | receiver-type-required |
| `pdf_on_anthropic_is_still_a_document` | `render_anthropic(             &user(file("application/pdf", "x.pdf", b"%PDF")),             DialectId::AnthropicMessagesV1,         )         .unwrap` | [2491](../../src/request.rs#L2491) | receiver-type-required |
| `pdf_on_anthropic_is_still_a_document` | `render_anthropic` | [2491](../../src/request.rs#L2491) | external-constructor-callback-or-unresolved |
| `pdf_on_anthropic_is_still_a_document` | `user` | [2492](../../src/request.rs#L2492) | [provider::request::file_degradation_tests::user](../../src/request.rs#L2478) |
| `pdf_on_anthropic_is_still_a_document` | `file` | [2492](../../src/request.rs#L2492) | [provider::request::file_degradation_tests::file](../../src/request.rs#L2482) |
| `text_file_on_anthropic_degrades_to_fenced_text` | `render_anthropic(             &user(file("text/plain", "notes.txt", b"line one\nline two")),             DialectId::AnthropicMessagesV1,         )         .unwrap` | [2505](../../src/request.rs#L2505) | receiver-type-required |
| `text_file_on_anthropic_degrades_to_fenced_text` | `render_anthropic` | [2505](../../src/request.rs#L2505) | external-constructor-callback-or-unresolved |
| `text_file_on_anthropic_degrades_to_fenced_text` | `user` | [2506](../../src/request.rs#L2506) | [provider::request::file_degradation_tests::user](../../src/request.rs#L2478) |
| `text_file_on_anthropic_degrades_to_fenced_text` | `file` | [2506](../../src/request.rs#L2506) | [provider::request::file_degradation_tests::file](../../src/request.rs#L2482) |
| `binary_file_on_chat_completions_degrades_to_the_stub` | `render_chat(             &user(file(                 "application/octet-stream",                 "blob.bin",                 &[0xff, 0xfe, 0x00],             )),             "",             DialectId::OpenaiChatV1,         )         .unwrap` | [2518](../../src/request.rs#L2518) | receiver-type-required |
| `binary_file_on_chat_completions_degrades_to_the_stub` | `render_chat` | [2518](../../src/request.rs#L2518) | external-constructor-callback-or-unresolved |
| `binary_file_on_chat_completions_degrades_to_the_stub` | `user` | [2519](../../src/request.rs#L2519) | [provider::request::file_degradation_tests::user](../../src/request.rs#L2478) |
| `binary_file_on_chat_completions_degrades_to_the_stub` | `file` | [2519](../../src/request.rs#L2519) | [provider::request::file_degradation_tests::file](../../src/request.rs#L2482) |
| `oversized_utf8_file_degrades_to_the_stub` | `render_chat(             &user(file("text/plain", "big.txt", &big)),             "",             DialectId::DeepseekChatV1,         )         .unwrap` | [2537](../../src/request.rs#L2537) | receiver-type-required |
| `oversized_utf8_file_degrades_to_the_stub` | `render_chat` | [2537](../../src/request.rs#L2537), [2548](../../src/request.rs#L2548) | external-constructor-callback-or-unresolved |
| `oversized_utf8_file_degrades_to_the_stub` | `user` | [2538](../../src/request.rs#L2538), [2549](../../src/request.rs#L2549) | [provider::request::file_degradation_tests::user](../../src/request.rs#L2478) |
| `oversized_utf8_file_degrades_to_the_stub` | `file` | [2538](../../src/request.rs#L2538), [2549](../../src/request.rs#L2549) | [provider::request::file_degradation_tests::file](../../src/request.rs#L2482) |
| `oversized_utf8_file_degrades_to_the_stub` | `render_chat(             &user(file("text/plain", "max.txt", &exact)),             "",             DialectId::DeepseekChatV1,         )         .unwrap` | [2548](../../src/request.rs#L2548) | receiver-type-required |
| `text_file_on_responses_is_delivered_as_input_file` | `render_responses(             &user(file("text/plain", "notes.txt", b"hi")),             DialectId::OpenaiResponsesV1,         )         .unwrap` | [2564](../../src/request.rs#L2564) | receiver-type-required |
| `text_file_on_responses_is_delivered_as_input_file` | `render_responses` | [2564](../../src/request.rs#L2564), [2576](../../src/request.rs#L2576) | external-constructor-callback-or-unresolved |
| `text_file_on_responses_is_delivered_as_input_file` | `user` | [2565](../../src/request.rs#L2565), [2577](../../src/request.rs#L2577) | [provider::request::file_degradation_tests::user](../../src/request.rs#L2478) |
| `text_file_on_responses_is_delivered_as_input_file` | `file` | [2565](../../src/request.rs#L2565), [2577](../../src/request.rs#L2577) | [provider::request::file_degradation_tests::file](../../src/request.rs#L2482) |
| `text_file_on_responses_is_delivered_as_input_file` | `render_responses(             &user(file("text/plain", "notes.txt", b"hi")),             DialectId::DeepseekResponsesV1,         )         .unwrap` | [2576](../../src/request.rs#L2576) | receiver-type-required |
| `google_and_interactions_degrade_in_their_native_text_forms` | `render_google(             &user(file("text/csv", "t.csv", b"a,b")),             DialectId::GoogleGenerationV1,         )         .unwrap` | [2589](../../src/request.rs#L2589) | receiver-type-required |
| `google_and_interactions_degrade_in_their_native_text_forms` | `render_google` | [2589](../../src/request.rs#L2589) | external-constructor-callback-or-unresolved |
| `google_and_interactions_degrade_in_their_native_text_forms` | `user` | [2590](../../src/request.rs#L2590), [2599](../../src/request.rs#L2599) | [provider::request::file_degradation_tests::user](../../src/request.rs#L2478) |
| `google_and_interactions_degrade_in_their_native_text_forms` | `file` | [2590](../../src/request.rs#L2590), [2599](../../src/request.rs#L2599) | [provider::request::file_degradation_tests::file](../../src/request.rs#L2482) |
| `google_and_interactions_degrade_in_their_native_text_forms` | `render_interactions(             &user(file("text/csv", "t.csv", b"a,b")),             DialectId::GoogleInteractionsV1,             true,         )         .unwrap` | [2598](../../src/request.rs#L2598) | receiver-type-required |
| `google_and_interactions_degrade_in_their_native_text_forms` | `render_interactions` | [2598](../../src/request.rs#L2598) | external-constructor-callback-or-unresolved |
| `image_files_are_never_degraded` | `render_chat(             &user(file("image/png", "p.png", b"\x89PNG")),             "",             DialectId::OllamaChatV1,         )         .unwrap_err` | [2612](../../src/request.rs#L2612) | receiver-type-required |
| `image_files_are_never_degraded` | `render_chat` | [2612](../../src/request.rs#L2612), [2624](../../src/request.rs#L2624) | external-constructor-callback-or-unresolved |
| `image_files_are_never_degraded` | `user` | [2613](../../src/request.rs#L2613), [2625](../../src/request.rs#L2625) | [provider::request::file_degradation_tests::user](../../src/request.rs#L2478) |
| `image_files_are_never_degraded` | `file` | [2613](../../src/request.rs#L2613), [2625](../../src/request.rs#L2625) | [provider::request::file_degradation_tests::file](../../src/request.rs#L2482) |
| `image_files_are_never_degraded` | `render_chat(             &user(file("image/png", "p.png", b"\x89PNG")),             "",             DialectId::DeepseekChatV1,         )         .unwrap` | [2624](../../src/request.rs#L2624) | receiver-type-required |
| `a_bounded_schema_is_offered_to_anthropic_without_the_strict_claim` | `render_tools(             DialectId::AnthropicMessagesV1,             &json!([                 {"name":"apply_patch","description":"d","parameters":bounded},                 {"name":"think","description":"d","parameters":plain}             ]),         )         .expect` | [2670](../../src/request.rs#L2670) | receiver-type-required |
| `a_bounded_schema_is_offered_to_anthropic_without_the_strict_claim` | `render_tools` | [2670](../../src/request.rs#L2670) | external-constructor-callback-or-unresolved |
| `host_state_between_call_and_result_does_not_break_anthropic_adjacency` | `render_anthropic(&[             json!({"role":"assistant","content":[{"type":"tool_call","call_id":"task-1","name":"task","arguments":{}}]}),             json!({"role":"user","content":[{"type":"text","text":"delegation state"}]}),             json!({"role":"tool","content":[{"type":"tool_result","call_id":"task-1","result":{"outcome":"completed"}}]}),             json!({"role":"assistant","content":[{"type":"text","text":"done"}]}),             json!({"role":"user","content":[{"type":"text","text":"next turn"}]}),         ], DialectId::AnthropicMessagesV1).unwrap` | [2691](../../src/request.rs#L2691) | receiver-type-required |
| `host_state_between_call_and_result_does_not_break_anthropic_adjacency` | `render_anthropic` | [2691](../../src/request.rs#L2691) | external-constructor-callback-or-unresolved |
