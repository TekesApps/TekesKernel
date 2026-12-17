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
| [provider::request::encode_request_body](../../src/request.rs#L565) | function_item | `private` |  |
| [provider::request::provider_request_digest](../../src/request.rs#L618) | function_item | `pub` |  |
| [provider::request::provider_request_digest_for_dialect](../../src/request.rs#L629) | function_item | `pub` |  |
| [provider::request::provider_query_key](../../src/request.rs#L664) | function_item | `pub` |  |
| [provider::request::value](../../src/request.rs#L671) | function_item | `private` |  |
| [provider::request::values](../../src/request.rs#L675) | function_item | `private` |  |
| [provider::request::anthropic_max_tokens](../../src/request.rs#L685) | function_item | `private` |  |
| [provider::request::anthropic_budget_for_effort](../../src/request.rs#L705) | function_item | `private` |  |
| [provider::request::extract_google_media_resolution](../../src/request.rs#L717) | function_item | `private` |  |
| [provider::request::extract_google_builtin_tools](../../src/request.rs#L723) | function_item | `private` |  |
| [provider::request::append_google_builtin_tools](../../src/request.rs#L740) | function_item | `private` |  |
| [provider::request::parse_media_resolution](../../src/request.rs#L782) | function_item | `private` |  |
| [provider::request::google_media_resolution_enum](../../src/request.rs#L797) | function_item | `private` |  |
| [provider::request::apply_dialect_controls](../../src/request.rs#L806) | function_item | `private` |  |
| [provider::request::supports_google_title_off_switch](../../src/request.rs#L1026) | function_item | `private` |  |
| [provider::request::is_non_reasoning_profile](../../src/request.rs#L1047) | function_item | `private` |  |
| [provider::request::apply_reasoning_disabled](../../src/request.rs#L1060) | function_item | `private` |  |
| [provider::request::apply_title_output_cap](../../src/request.rs#L1122) | function_item | `private` |  |
| [provider::request::unsupported_controls](../../src/request.rs#L1194) | function_item | `private` |  |
| [provider::request::attach_anthropic_breakpoints](../../src/request.rs#L1217) | function_item | `private` |  |
| [provider::request::merge_controls](../../src/request.rs#L1250) | function_item | `private` |  |
| [provider::request::render_responses](../../src/request.rs#L1268) | function_item | `private` |  |
| [provider::request::render_anthropic](../../src/request.rs#L1328) | function_item | `private` |  |
| [provider::request::render_chat](../../src/request.rs#L1421) | function_item | `private` |  |
| [provider::request::render_google_file_part](../../src/request.rs#L1567) | function_item | `private` |  |
| [provider::request::render_google_tool_result](../../src/request.rs#L1598) | function_item | `private` |  |
| [provider::request::render_google](../../src/request.rs#L1670) | function_item | `private` |  |
| [provider::request::google_function_response](../../src/request.rs#L1731) | function_item | `private` |  |
| [provider::request::render_interactions_file_part](../../src/request.rs#L1739) | function_item | `private` |  |
| [provider::request::render_interactions_tool_result](../../src/request.rs#L1779) | function_item | `private` |  |
| [provider::request::render_interactions](../../src/request.rs#L1885) | function_item | `private` |  |
| [provider::request::render_tools](../../src/request.rs#L1982) | function_item | `private` |  |
| [provider::request::normalize_tool_parameters](../../src/request.rs#L2032) | function_item | `private` |  |
| [provider::request::ANTHROPIC_STRICT_UNSUPPORTED](../../src/request.rs#L2049) | const_item | `private` |  |
| [provider::request::anthropic_strict_subset](../../src/request.rs#L2061) | function_item | `private` |  |
| [provider::request::anthropic_root_conditional](../../src/request.rs#L2088) | function_item | `private` |  |
| [provider::request::kimi_nullable_constraints](../../src/request.rs#L2127) | function_item | `private` |  |
| [provider::request::anthropic_conditional_tests::kimi_nullable_bounds_preserve_null_enum_and_reject_composition_collision](../../src/request.rs#L2202) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::anthropic_conditional_tests::only_isolated_single_conditional_is_hoisted_without_losing_constraints](../../src/request.rs#L2221) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::contains_composition_constraints](../../src/request.rs#L2244) | function_item | `private` |  |
| [provider::request::contains_non_strict_object](../../src/request.rs#L2259) | function_item | `private` |  |
| [provider::request::strict_optional_tests::mcp_schema_metadata_and_omitted_empty_required_render_without_losing_constraints](../../src/request.rs#L2294) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::strict_optional_tests::unique_items_in_nullable_array_preserves_constraints_without_strict_mode](../../src/request.rs#L2315) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::strict_optional_tests::optional_fields_keep_their_schema_and_disable_strict_mode](../../src/request.rs#L2332) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::validate_tool_schema](../../src/request.rs#L2357) | function_item | `private` |  |
| [provider::request::item_role](../../src/request.rs#L2400) | function_item | `private` |  |
| [provider::request::sealed_fragments](../../src/request.rs#L2407) | function_item | `private` |  |
| [provider::request::sealed_fragment_value](../../src/request.rs#L2418) | function_item | `private` |  |
| [provider::request::DEGRADED_FILE_TEXT_LIMIT](../../src/request.rs#L2433) | const_item | `private` |  |
| [provider::request::degraded_file_text](../../src/request.rs#L2440) | function_item | `private` |  |
| [provider::request::data_url](../../src/request.rs#L2469) | function_item | `private` |  |
| [provider::request::item_content](../../src/request.rs#L2477) | function_item | `private` |  |
| [provider::request::block_type](../../src/request.rs#L2484) | function_item | `private` |  |
| [provider::request::required_text](../../src/request.rs#L2491) | function_item | `private` |  |
| [provider::request::required_value](../../src/request.rs#L2500) | function_item | `private` |  |
| [provider::request::tool_result_text](../../src/request.rs#L2510) | function_item | `private` |  |
| [provider::request::canonical_argument_string](../../src/request.rs#L2521) | function_item | `private` |  |
| [provider::request::invalid](../../src/request.rs#L2527) | function_item | `private` |  |
| [provider::request::file_degradation_tests::user](../../src/request.rs#L2536) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::file_degradation_tests::file](../../src/request.rs#L2540) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::file_degradation_tests::pdf_on_anthropic_is_still_a_document](../../src/request.rs#L2548) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::file_degradation_tests::text_file_on_anthropic_degrades_to_fenced_text](../../src/request.rs#L2562) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::file_degradation_tests::binary_file_on_chat_completions_degrades_to_the_stub](../../src/request.rs#L2575) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::file_degradation_tests::oversized_utf8_file_degrades_to_the_stub](../../src/request.rs#L2593) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::file_degradation_tests::text_file_on_responses_is_delivered_as_input_file](../../src/request.rs#L2621) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::file_degradation_tests::google_and_interactions_degrade_in_their_native_text_forms](../../src/request.rs#L2646) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::file_degradation_tests::image_files_are_never_degraded](../../src/request.rs#L2670) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::anthropic_tool_adjacency_tests::a_bounded_schema_is_offered_to_anthropic_without_the_strict_claim](../../src/request.rs#L2710) | function_item | `private` | test; #[cfg(test)] |
| [provider::request::anthropic_tool_adjacency_tests::host_state_between_call_and_result_does_not_break_anthropic_adjacency](../../src/request.rs#L2749) | function_item | `private` | test; #[cfg(test)] |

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

<details><summary>Functions 1–20: 30 direct edges</summary>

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
  n14["provider::request::AdapterId::as_str"]
  n15["provider::request::invalid"]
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
  n26["provider::request::extract_google_media_resolution"]
  n27["provider::request::extract_google_builtin_tools"]
  n28["provider::request::append_google_builtin_tools"]
  n29["provider::request::parse_media_resolution"]
  n30["provider::request::apply_dialect_controls"]
  n6 --> n7
  n7 --> n13
  n8 --> n13
  n9 --> n0
  n9 --> n12
  n9 --> n15
  n9 --> n20
  n13 --> n0
  n13 --> n1
  n13 --> n2
  n13 --> n4
  n13 --> n5
  n13 --> n10
  n13 --> n11
  n13 --> n12
  n13 --> n15
  n13 --> n17
  n13 --> n20
  n13 --> n21
  n13 --> n22
  n13 --> n23
  n13 --> n26
  n13 --> n27
  n13 --> n28
  n13 --> n30
  n17 --> n15
  n19 --> n20
  n25 --> n15
  n26 --> n29
  n27 --> n15
```

</details>

<details><summary>Functions 21–40: 51 direct edges</summary>

```mermaid
flowchart TD
  n0["provider::request::supports_google_title_off_switch"]
  n1["provider::request::is_non_reasoning_profile"]
  n2["provider::request::apply_reasoning_disabled"]
  n3["provider::request::apply_title_output_cap"]
  n4["provider::request::unsupported_controls"]
  n5["provider::request::attach_anthropic_breakpoints"]
  n6["provider::request::merge_controls"]
  n7["provider::request::render_responses"]
  n8["provider::request::render_anthropic"]
  n9["provider::request::render_chat"]
  n10["provider::request::render_google_file_part"]
  n11["provider::request::render_google_tool_result"]
  n12["provider::request::render_google"]
  n13["provider::request::google_function_response"]
  n14["provider::request::render_interactions_file_part"]
  n15["provider::request::render_interactions_tool_result"]
  n16["provider::request::item_role"]
  n17["provider::request::sealed_fragments"]
  n18["provider::request::sealed_fragment_value"]
  n19["provider::request::degraded_file_text"]
  n20["provider::request::item_content"]
  n21["provider::request::block_type"]
  n22["provider::request::required_text"]
  n23["provider::request::invalid"]
  n24["provider::request::anthropic_budget_for_effort"]
  n25["provider::request::append_google_builtin_tools"]
  n26["provider::request::parse_media_resolution"]
  n27["provider::request::google_media_resolution_enum"]
  n28["provider::request::apply_dialect_controls"]
  n2 --> n0
  n2 --> n1
  n2 --> n23
  n3 --> n0
  n3 --> n1
  n3 --> n23
  n4 --> n23
  n5 --> n23
  n7 --> n16
  n7 --> n17
  n7 --> n20
  n7 --> n21
  n7 --> n22
  n7 --> n23
  n8 --> n16
  n8 --> n17
  n8 --> n20
  n8 --> n21
  n8 --> n22
  n8 --> n23
  n9 --> n16
  n9 --> n18
  n9 --> n19
  n9 --> n20
  n9 --> n21
  n9 --> n22
  n9 --> n23
  n10 --> n22
  n10 --> n26
  n11 --> n10
  n11 --> n13
  n11 --> n22
  n11 --> n23
  n12 --> n10
  n12 --> n11
  n12 --> n16
  n12 --> n18
  n12 --> n20
  n12 --> n21
  n12 --> n23
  n14 --> n22
  n14 --> n26
  n15 --> n14
  n15 --> n22
  n15 --> n23
  n25 --> n23
  n26 --> n23
  n28 --> n2
  n28 --> n4
  n28 --> n23
  n28 --> n24
```

</details>

<details><summary>Functions 41–60: 33 direct edges</summary>

```mermaid
flowchart TD
  n0["provider::request::render_interactions_tool_result"]
  n1["provider::request::render_interactions"]
  n2["provider::request::render_tools"]
  n3["provider::request::normalize_tool_parameters"]
  n4["provider::request::anthropic_strict_subset"]
  n5["provider::request::anthropic_root_conditional"]
  n6["provider::request::kimi_nullable_constraints"]
  n7["provider::request::contains_composition_constraints"]
  n8["provider::request::contains_non_strict_object"]
  n9["provider::request::validate_tool_schema"]
  n10["provider::request::item_role"]
  n11["provider::request::sealed_fragments"]
  n12["provider::request::sealed_fragment_value"]
  n13["provider::request::degraded_file_text"]
  n14["provider::request::data_url"]
  n15["provider::request::item_content"]
  n16["provider::request::block_type"]
  n17["provider::request::required_text"]
  n18["provider::request::required_value"]
  n19["provider::request::tool_result_text"]
  n20["provider::request::canonical_argument_string"]
  n21["provider::request::invalid"]
  n1 --> n0
  n1 --> n10
  n1 --> n11
  n1 --> n15
  n1 --> n16
  n1 --> n17
  n1 --> n21
  n2 --> n3
  n2 --> n4
  n2 --> n6
  n2 --> n7
  n2 --> n8
  n2 --> n9
  n2 --> n17
  n2 --> n18
  n2 --> n21
  n4 --> n4
  n6 --> n6
  n6 --> n21
  n7 --> n7
  n9 --> n21
  n10 --> n21
  n11 --> n12
  n11 --> n21
  n12 --> n21
  n13 --> n17
  n13 --> n21
  n15 --> n21
  n16 --> n21
  n17 --> n21
  n18 --> n21
  n19 --> n20
  n20 --> n21
```

</details>

<details><summary>Functions 61–61: 0 direct edges</summary>

```mermaid
flowchart TD
  n0["provider::request::invalid"]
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
| `prepare_interaction_poll` | `invalid` | [173](../../src/request.rs#L173) | [provider::request::invalid](../../src/request.rs#L2527) |
| `prepare_interaction_poll` | `BTreeMap::from` | [177](../../src/request.rs#L177) | external-constructor-callback-or-unresolved |
| `prepare_interaction_poll` | `"accept".to_owned` | [177](../../src/request.rs#L177) | receiver-type-required |
| `prepare_interaction_poll` | `"application/json".to_owned` | [177](../../src/request.rs#L177) | receiver-type-required |
| `prepare_interaction_poll` | `provider_request_digest_for_dialect` | [178](../../src/request.rs#L178) | [provider::request::provider_request_digest_for_dialect](../../src/request.rs#L629) |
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
| `prepare_inner` | `value` | [221](../../src/request.rs#L221), [249](../../src/request.rs#L249) | [provider::request::value](../../src/request.rs#L671) |
| `prepare_inner` | `profile.get` | [222](../../src/request.rs#L222), [232](../../src/request.rs#L232) | receiver-type-required |
| `prepare_inner` | `Some` | [223](../../src/request.rs#L223), [233](../../src/request.rs#L233), [440](../../src/request.rs#L440) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `serde_json::to_value(&input.target)                 .map_err` | [224](../../src/request.rs#L224) | receiver-type-required |
| `prepare_inner` | `serde_json::to_value` | [224](../../src/request.rs#L224) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `PrepareError::InvalidJson` | [225](../../src/request.rs#L225), [297](../../src/request.rs#L297) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `Err` | [228](../../src/request.rs#L228), [235](../../src/request.rs#L235), [254](../../src/request.rs#L254), [297](../../src/request.rs#L297), [424](../../src/request.rs#L424), [499](../../src/request.rs#L499) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `"epoch target does not match request target".to_owned` | [229](../../src/request.rs#L229) | receiver-type-required |
| `prepare_inner` | `profile.get("serializer_revision").and_then` | [232](../../src/request.rs#L232) | receiver-type-required |
| `prepare_inner` | `"epoch serializer revision does not match request target".to_owned` | [236](../../src/request.rs#L236) | receiver-type-required |
| `prepare_inner` | `profile         .get("system")         .and_then(Value::as_str)         .unwrap_or_default` | [239](../../src/request.rs#L239) | receiver-type-required |
| `prepare_inner` | `profile         .get("system")         .and_then` | [239](../../src/request.rs#L239) | receiver-type-required |
| `prepare_inner` | `profile         .get` | [239](../../src/request.rs#L239), [243](../../src/request.rs#L243) | receiver-type-required |
| `prepare_inner` | `profile         .get("controls")         .and_then(Value::as_object)         .cloned()         .unwrap_or_default` | [243](../../src/request.rs#L243) | receiver-type-required |
| `prepare_inner` | `profile         .get("controls")         .and_then(Value::as_object)         .cloned` | [243](../../src/request.rs#L243) | receiver-type-required |
| `prepare_inner` | `profile         .get("controls")         .and_then` | [243](../../src/request.rs#L243) | receiver-type-required |
| `prepare_inner` | `values` | [248](../../src/request.rs#L248) | [provider::request::values](../../src/request.rs#L675) |
| `prepare_inner` | `controls.remove` | [250](../../src/request.rs#L250), [251](../../src/request.rs#L251) | receiver-type-required |
| `prepare_inner` | `invalid` | [254](../../src/request.rs#L254), [264](../../src/request.rs#L264), [400](../../src/request.rs#L400), [424](../../src/request.rs#L424), [463](../../src/request.rs#L463), [479](../../src/request.rs#L479), [499](../../src/request.rs#L499) | [provider::request::invalid](../../src/request.rs#L2527) |
| `prepare_inner` | `controls         .remove("title_max_output_tokens")         .map(&#124;value&#124; {             value                 .as_u64()                 .filter(&#124;cap&#124; *cap > 0)                 .ok_or_else(&#124;&#124; invalid("title_max_output_tokens must be a positive integer"))         })         .transpose` | [258](../../src/request.rs#L258) | receiver-type-required |
| `prepare_inner` | `controls         .remove("title_max_output_tokens")         .map` | [258](../../src/request.rs#L258) | receiver-type-required |
| `prepare_inner` | `controls         .remove` | [258](../../src/request.rs#L258) | receiver-type-required |
| `prepare_inner` | `value                 .as_u64()                 .filter(&#124;cap&#124; *cap > 0)                 .ok_or_else` | [261](../../src/request.rs#L261) | receiver-type-required |
| `prepare_inner` | `value                 .as_u64()                 .filter` | [261](../../src/request.rs#L261) | receiver-type-required |
| `prepare_inner` | `value                 .as_u64` | [261](../../src/request.rs#L261) | receiver-type-required |
| `prepare_inner` | `extract_google_media_resolution` | [271](../../src/request.rs#L271) | [provider::request::extract_google_media_resolution](../../src/request.rs#L717) |
| `prepare_inner` | `extract_google_builtin_tools` | [279](../../src/request.rs#L279) | [provider::request::extract_google_builtin_tools](../../src/request.rs#L723) |
| `prepare_inner` | `Vec::new` | [281](../../src/request.rs#L281) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `apply_dialect_controls` | [283](../../src/request.rs#L283) | [provider::request::apply_dialect_controls](../../src/request.rs#L806) |
| `prepare_inner` | `controls         .get("thinking")         .and_then(&#124;thinking&#124; thinking.get("budget_tokens"))         .and_then` | [290](../../src/request.rs#L290) | receiver-type-required |
| `prepare_inner` | `controls         .get("thinking")         .and_then` | [290](../../src/request.rs#L290) | receiver-type-required |
| `prepare_inner` | `controls         .get` | [290](../../src/request.rs#L290) | receiver-type-required |
| `prepare_inner` | `thinking.get` | [292](../../src/request.rs#L292) | receiver-type-required |
| `prepare_inner` | `Value::from` | [295](../../src/request.rs#L295), [345](../../src/request.rs#L345), [401](../../src/request.rs#L401) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `anthropic_max_tokens` | [295](../../src/request.rs#L295) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `input.continuation_id.is_some` | [296](../../src/request.rs#L296) | receiver-type-required |
| `prepare_inner` | `dialect.server_managed` | [296](../../src/request.rs#L296) | receiver-type-required |
| `prepare_inner` | `"stateless adapter cannot receive continuation_id".to_owned` | [298](../../src/request.rs#L298) | receiver-type-required |
| `prepare_inner` | `"/responses".to_owned` | [303](../../src/request.rs#L303) | receiver-type-required |
| `prepare_inner` | `"/messages".to_owned` | [307](../../src/request.rs#L307) | receiver-type-required |
| `prepare_inner` | `serde_json::Map::from_iter` | [316](../../src/request.rs#L316) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `"contents".to_owned` | [318](../../src/request.rs#L318) | receiver-type-required |
| `prepare_inner` | `Value::Array` | [319](../../src/request.rs#L319) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `render_google` | [319](../../src/request.rs#L319) | [provider::request::render_google](../../src/request.rs#L1670) |
| `prepare_inner` | `"tools".to_owned` | [321](../../src/request.rs#L321) | receiver-type-required |
| `prepare_inner` | `render_tools` | [321](../../src/request.rs#L321) | [provider::request::render_tools](../../src/request.rs#L1982) |
| `prepare_inner` | `system.is_empty` | [323](../../src/request.rs#L323) | receiver-type-required |
| `prepare_inner` | `generation_body.insert` | [324](../../src/request.rs#L324) | receiver-type-required |
| `prepare_inner` | `"systemInstruction".to_owned` | [325](../../src/request.rs#L325) | receiver-type-required |
| `prepare_inner` | `Value::Object` | [329](../../src/request.rs#L329) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `"/interactions".to_owned` | [332](../../src/request.rs#L332) | receiver-type-required |
| `prepare_inner` | `"/chat/completions".to_owned` | [336](../../src/request.rs#L336) | receiver-type-required |
| `prepare_inner` | `resolved.max_output_tokens` | [341](../../src/request.rs#L341), [386](../../src/request.rs#L386) | receiver-type-required |
| `prepare_inner` | `body.as_object_mut()             .expect("chat body is an object")             .insert` | [343](../../src/request.rs#L343), [348](../../src/request.rs#L348) | receiver-type-required |
| `prepare_inner` | `body.as_object_mut()             .expect` | [343](../../src/request.rs#L343), [348](../../src/request.rs#L348), [353](../../src/request.rs#L353), [375](../../src/request.rs#L375) | receiver-type-required |
| `prepare_inner` | `body.as_object_mut` | [343](../../src/request.rs#L343), [348](../../src/request.rs#L348), [353](../../src/request.rs#L353), [362](../../src/request.rs#L362), [375](../../src/request.rs#L375) | receiver-type-required |
| `prepare_inner` | `"max_tokens".to_owned` | [345](../../src/request.rs#L345) | receiver-type-required |
| `prepare_inner` | `"stream_options".to_owned` | [350](../../src/request.rs#L350) | receiver-type-required |
| `prepare_inner` | `body.as_object_mut()             .expect("Responses body is an object")             .insert` | [353](../../src/request.rs#L353) | receiver-type-required |
| `prepare_inner` | `"store".to_owned` | [355](../../src/request.rs#L355) | receiver-type-required |
| `prepare_inner` | `Value::Bool` | [355](../../src/request.rs#L355) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `attach_anthropic_breakpoints` | [361](../../src/request.rs#L361) | [provider::request::attach_anthropic_breakpoints](../../src/request.rs#L1217) |
| `prepare_inner` | `body.as_object_mut().expect` | [362](../../src/request.rs#L362) | receiver-type-required |
| `prepare_inner` | `resolved.refusal_fallback` | [363](../../src/request.rs#L363), [522](../../src/request.rs#L522) | receiver-type-required |
| `prepare_inner` | `object.insert` | [364](../../src/request.rs#L364) | receiver-type-required |
| `prepare_inner` | `"fallbacks".to_owned` | [364](../../src/request.rs#L364) | receiver-type-required |
| `prepare_inner` | `Value::String` | [364](../../src/request.rs#L364), [377](../../src/request.rs#L377) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `"default".to_owned` | [364](../../src/request.rs#L364) | receiver-type-required |
| `prepare_inner` | `body.as_object_mut()             .expect("adapter request bodies are objects")             .insert` | [375](../../src/request.rs#L375) | receiver-type-required |
| `prepare_inner` | `field.to_owned` | [377](../../src/request.rs#L377) | receiver-type-required |
| `prepare_inner` | `continuation.clone` | [377](../../src/request.rs#L377) | receiver-type-required |
| `prepare_inner` | `merge_controls` | [379](../../src/request.rs#L379) | [provider::request::merge_controls](../../src/request.rs#L1250) |
| `prepare_inner` | `google_builtin_tools.is_empty` | [380](../../src/request.rs#L380) | receiver-type-required |
| `prepare_inner` | `append_google_builtin_tools` | [381](../../src/request.rs#L381) | [provider::request::append_google_builtin_tools](../../src/request.rs#L740) |
| `prepare_inner` | `body             .as_object_mut()             .expect("Google body is an object")             .entry(config_key.to_owned())             .or_insert_with` | [393](../../src/request.rs#L393) | receiver-type-required |
| `prepare_inner` | `body             .as_object_mut()             .expect("Google body is an object")             .entry` | [393](../../src/request.rs#L393) | receiver-type-required |
| `prepare_inner` | `body             .as_object_mut()             .expect` | [393](../../src/request.rs#L393) | receiver-type-required |
| `prepare_inner` | `body             .as_object_mut` | [393](../../src/request.rs#L393) | receiver-type-required |
| `prepare_inner` | `config_key.to_owned` | [396](../../src/request.rs#L396) | receiver-type-required |
| `prepare_inner` | `config             .as_object_mut()             .ok_or_else(&#124;&#124; invalid(format!("{config_key} must be an object")))?             .insert` | [398](../../src/request.rs#L398) | receiver-type-required |
| `prepare_inner` | `config             .as_object_mut()             .ok_or_else` | [398](../../src/request.rs#L398) | receiver-type-required |
| `prepare_inner` | `config             .as_object_mut` | [398](../../src/request.rs#L398) | receiver-type-required |
| `prepare_inner` | `field_key.to_owned` | [401](../../src/request.rs#L401) | receiver-type-required |
| `prepare_inner` | `apply_title_output_cap` | [404](../../src/request.rs#L404) | [provider::request::apply_title_output_cap](../../src/request.rs#L1122) |
| `prepare_inner` | `tools.as_array().is_none_or` | [423](../../src/request.rs#L423) | receiver-type-required |
| `prepare_inner` | `tools.as_array` | [423](../../src/request.rs#L423) | receiver-type-required |
| `prepare_inner` | `body.pointer("/thinking/type").and_then` | [440](../../src/request.rs#L440) | receiver-type-required |
| `prepare_inner` | `body.pointer` | [440](../../src/request.rs#L440) | receiver-type-required |
| `prepare_inner` | `resolved.forced_tool_choice` | [441](../../src/request.rs#L441) | receiver-type-required |
| `prepare_inner` | `body                     .as_object_mut()                     .expect("Generation body is an object")                     .entry("toolConfig".to_owned())                     .or_insert_with` | [456](../../src/request.rs#L456) | receiver-type-required |
| `prepare_inner` | `body                     .as_object_mut()                     .expect("Generation body is an object")                     .entry` | [456](../../src/request.rs#L456) | receiver-type-required |
| `prepare_inner` | `body                     .as_object_mut()                     .expect` | [456](../../src/request.rs#L456), [472](../../src/request.rs#L472) | receiver-type-required |
| `prepare_inner` | `body                     .as_object_mut` | [456](../../src/request.rs#L456), [472](../../src/request.rs#L472) | receiver-type-required |
| `prepare_inner` | `"toolConfig".to_owned` | [459](../../src/request.rs#L459) | receiver-type-required |
| `prepare_inner` | `tool_config                     .as_object_mut()                     .ok_or_else(&#124;&#124; invalid("toolConfig must be an object"))?                     .insert` | [461](../../src/request.rs#L461) | receiver-type-required |
| `prepare_inner` | `tool_config                     .as_object_mut()                     .ok_or_else` | [461](../../src/request.rs#L461) | receiver-type-required |
| `prepare_inner` | `tool_config                     .as_object_mut` | [461](../../src/request.rs#L461) | receiver-type-required |
| `prepare_inner` | `"functionCallingConfig".to_owned` | [464](../../src/request.rs#L464) | receiver-type-required |
| `prepare_inner` | `body                     .as_object_mut()                     .expect("Interactions body is an object")                     .entry("generation_config".to_owned())                     .or_insert_with` | [472](../../src/request.rs#L472) | receiver-type-required |
| `prepare_inner` | `body                     .as_object_mut()                     .expect("Interactions body is an object")                     .entry` | [472](../../src/request.rs#L472) | receiver-type-required |
| `prepare_inner` | `"generation_config".to_owned` | [475](../../src/request.rs#L475) | receiver-type-required |
| `prepare_inner` | `config                     .as_object_mut()                     .ok_or_else(&#124;&#124; invalid("generation_config must be an object"))?                     .insert` | [477](../../src/request.rs#L477) | receiver-type-required |
| `prepare_inner` | `config                     .as_object_mut()                     .ok_or_else` | [477](../../src/request.rs#L477) | receiver-type-required |
| `prepare_inner` | `config                     .as_object_mut` | [477](../../src/request.rs#L477) | receiver-type-required |
| `prepare_inner` | `"tool_choice".to_owned` | [480](../../src/request.rs#L480) | receiver-type-required |
| `prepare_inner` | `item                 .get("content")                 .and_then(Value::as_array)                 .into_iter()                 .flatten` | [486](../../src/request.rs#L486) | receiver-type-required |
| `prepare_inner` | `item                 .get("content")                 .and_then(Value::as_array)                 .into_iter` | [486](../../src/request.rs#L486) | receiver-type-required |
| `prepare_inner` | `item                 .get("content")                 .and_then` | [486](../../src/request.rs#L486) | receiver-type-required |
| `prepare_inner` | `item                 .get` | [486](../../src/request.rs#L486) | receiver-type-required |
| `prepare_inner` | `native                         .references                         .iter()                         .any` | [494](../../src/request.rs#L494) | receiver-type-required |
| `prepare_inner` | `native                         .references                         .iter` | [494](../../src/request.rs#L494) | receiver-type-required |
| `prepare_inner` | `crate::native_deferred::apply` | [505](../../src/request.rs#L505) | [provider::native_deferred::apply](../../src/native_deferred.rs#L36) |
| `prepare_inner` | `encode_request_body` | [507](../../src/request.rs#L507) | [provider::request::encode_request_body](../../src/request.rs#L565) |
| `prepare_inner` | `BTreeMap::from` | [508](../../src/request.rs#L508) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `"accept".to_owned` | [510](../../src/request.rs#L510) | receiver-type-required |
| `prepare_inner` | `if input.stream {                 "text/event-stream"             } else {                 "application/json"             }             .to_owned` | [511](../../src/request.rs#L511) | receiver-type-required |
| `prepare_inner` | `"content-type".to_owned` | [518](../../src/request.rs#L518) | receiver-type-required |
| `prepare_inner` | `"application/json".to_owned` | [518](../../src/request.rs#L518) | receiver-type-required |
| `prepare_inner` | `headers_without_secret.insert` | [521](../../src/request.rs#L521), [523](../../src/request.rs#L523) | receiver-type-required |
| `prepare_inner` | `"anthropic-version".to_owned` | [521](../../src/request.rs#L521) | receiver-type-required |
| `prepare_inner` | `"2023-06-01".to_owned` | [521](../../src/request.rs#L521) | receiver-type-required |
| `prepare_inner` | `"anthropic-beta".to_owned` | [524](../../src/request.rs#L524), [532](../../src/request.rs#L532) | receiver-type-required |
| `prepare_inner` | `"server-side-fallback-2026-07-01".to_owned` | [525](../../src/request.rs#L525) | receiver-type-required |
| `prepare_inner` | `headers_without_secret             .entry("anthropic-beta".to_owned())             .or_default` | [531](../../src/request.rs#L531) | receiver-type-required |
| `prepare_inner` | `headers_without_secret             .entry` | [531](../../src/request.rs#L531) | receiver-type-required |
| `prepare_inner` | `beta.is_empty` | [534](../../src/request.rs#L534) | receiver-type-required |
| `prepare_inner` | `beta.push` | [535](../../src/request.rs#L535) | receiver-type-required |
| `prepare_inner` | `beta.push_str` | [537](../../src/request.rs#L537) | receiver-type-required |
| `prepare_inner` | `provider_request_digest_for_dialect` | [539](../../src/request.rs#L539) | [provider::request::provider_request_digest_for_dialect](../../src/request.rs#L629) |
| `prepare_inner` | `dialect.as_str` | [540](../../src/request.rs#L540) | receiver-type-required |
| `prepare_inner` | `adapter.capabilities` | [547](../../src/request.rs#L547) | receiver-type-required |
| `prepare_inner` | `capabilities         .query_by_identity         .then` | [548](../../src/request.rs#L548) | receiver-type-required |
| `prepare_inner` | `provider_query_key` | [550](../../src/request.rs#L550) | [provider::request::provider_query_key](../../src/request.rs#L664) |
| `prepare_inner` | `Ok` | [551](../../src/request.rs#L551) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `"POST".to_owned` | [552](../../src/request.rs#L552) | receiver-type-required |
| `prepare_inner` | `u64::try_from(body.len()).unwrap_or` | [557](../../src/request.rs#L557) | receiver-type-required |
| `prepare_inner` | `u64::try_from` | [557](../../src/request.rs#L557) | external-constructor-callback-or-unresolved |
| `prepare_inner` | `body.len` | [557](../../src/request.rs#L557) | receiver-type-required |
| `encode_request_body` | `serde_json_canonicalizer::to_vec(body)             .map_err` | [570](../../src/request.rs#L570) | receiver-type-required |
| `encode_request_body` | `serde_json_canonicalizer::to_vec` | [570](../../src/request.rs#L570), [610](../../src/request.rs#L610) | external-constructor-callback-or-unresolved |
| `encode_request_body` | `PrepareError::InvalidJson` | [571](../../src/request.rs#L571), [606](../../src/request.rs#L606), [611](../../src/request.rs#L611) | external-constructor-callback-or-unresolved |
| `encode_request_body` | `error.to_string` | [571](../../src/request.rs#L571), [606](../../src/request.rs#L606), [611](../../src/request.rs#L611) | receiver-type-required |
| `encode_request_body` | `body         .as_object()         .ok_or_else` | [573](../../src/request.rs#L573) | receiver-type-required |
| `encode_request_body` | `body         .as_object` | [573](../../src/request.rs#L573) | receiver-type-required |
| `encode_request_body` | `invalid` | [575](../../src/request.rs#L575), [589](../../src/request.rs#L589) | [provider::request::invalid](../../src/request.rs#L2527) |
| `encode_request_body` | `object.keys().any` | [588](../../src/request.rs#L588) | receiver-type-required |
| `encode_request_body` | `object.keys` | [588](../../src/request.rs#L588) | receiver-type-required |
| `encode_request_body` | `order.contains` | [588](../../src/request.rs#L588) | receiver-type-required |
| `encode_request_body` | `key.as_str` | [588](../../src/request.rs#L588) | receiver-type-required |
| `encode_request_body` | `Err` | [589](../../src/request.rs#L589) | external-constructor-callback-or-unresolved |
| `encode_request_body` | `object.get` | [597](../../src/request.rs#L597) | receiver-type-required |
| `encode_request_body` | `bytes.push` | [601](../../src/request.rs#L601), [608](../../src/request.rs#L608), [614](../../src/request.rs#L614) | receiver-type-required |
| `encode_request_body` | `bytes.extend_from_slice` | [604](../../src/request.rs#L604), [609](../../src/request.rs#L609) | receiver-type-required |
| `encode_request_body` | `serde_json::to_vec(key)                 .map_err` | [605](../../src/request.rs#L605) | receiver-type-required |
| `encode_request_body` | `serde_json::to_vec` | [605](../../src/request.rs#L605) | external-constructor-callback-or-unresolved |
| `encode_request_body` | `serde_json_canonicalizer::to_vec(value)                 .map_err` | [610](../../src/request.rs#L610) | receiver-type-required |
| `encode_request_body` | `Ok` | [615](../../src/request.rs#L615) | external-constructor-callback-or-unresolved |
| `provider_request_digest` | `provider_request_digest_for_dialect` | [626](../../src/request.rs#L626) | [provider::request::provider_request_digest_for_dialect](../../src/request.rs#L629) |
| `provider_request_digest` | `adapter.as_str` | [626](../../src/request.rs#L626) | receiver-type-required |
| `provider_request_digest_for_dialect` | `headers         .keys()         .any` | [637](../../src/request.rs#L637) | receiver-type-required |
| `provider_request_digest_for_dialect` | `headers         .keys` | [637](../../src/request.rs#L637) | receiver-type-required |
| `provider_request_digest_for_dialect` | `name.to_ascii_lowercase` | [639](../../src/request.rs#L639) | receiver-type-required |
| `provider_request_digest_for_dialect` | `Err` | [641](../../src/request.rs#L641) | external-constructor-callback-or-unresolved |
| `provider_request_digest_for_dialect` | `PrepareError::InvalidJson` | [641](../../src/request.rs#L641), [646](../../src/request.rs#L646) | external-constructor-callback-or-unresolved |
| `provider_request_digest_for_dialect` | `"header names must be lowercase".to_owned` | [642](../../src/request.rs#L642) | receiver-type-required |
| `provider_request_digest_for_dialect` | `serde_json_canonicalizer::to_vec(headers)         .map_err` | [645](../../src/request.rs#L645) | receiver-type-required |
| `provider_request_digest_for_dialect` | `serde_json_canonicalizer::to_vec` | [645](../../src/request.rs#L645) | external-constructor-callback-or-unresolved |
| `provider_request_digest_for_dialect` | `error.to_string` | [646](../../src/request.rs#L646) | receiver-type-required |
| `provider_request_digest_for_dialect` | `Sha256::new` | [647](../../src/request.rs#L647) | external-constructor-callback-or-unresolved |
| `provider_request_digest_for_dialect` | `hasher.update` | [648](../../src/request.rs#L648), [649](../../src/request.rs#L649), [650](../../src/request.rs#L650), [651](../../src/request.rs#L651), [652](../../src/request.rs#L652), [653](../../src/request.rs#L653), [654](../../src/request.rs#L654), [655](../../src/request.rs#L655), [656](../../src/request.rs#L656), [657](../../src/request.rs#L657), [658](../../src/request.rs#L658), [659](../../src/request.rs#L659) | receiver-type-required |
| `provider_request_digest_for_dialect` | `dialect_id.as_bytes` | [649](../../src/request.rs#L649) | receiver-type-required |
| `provider_request_digest_for_dialect` | `method.to_ascii_uppercase().as_bytes` | [651](../../src/request.rs#L651) | receiver-type-required |
| `provider_request_digest_for_dialect` | `method.to_ascii_uppercase` | [651](../../src/request.rs#L651) | receiver-type-required |
| `provider_request_digest_for_dialect` | `final_url.as_bytes` | [653](../../src/request.rs#L653) | receiver-type-required |
| `provider_request_digest_for_dialect` | `model.as_bytes` | [655](../../src/request.rs#L655) | receiver-type-required |
| `provider_request_digest_for_dialect` | `Ok` | [660](../../src/request.rs#L660) | external-constructor-callback-or-unresolved |
| `provider_query_key` | `Sha256::new` | [665](../../src/request.rs#L665) | external-constructor-callback-or-unresolved |
| `provider_query_key` | `hasher.update` | [666](../../src/request.rs#L666), [667](../../src/request.rs#L667) | receiver-type-required |
| `provider_query_key` | `attempt_id.as_bytes` | [667](../../src/request.rs#L667) | receiver-type-required |
| `value` | `serde_json::to_value(value).expect` | [672](../../src/request.rs#L672) | receiver-type-required |
| `value` | `serde_json::to_value` | [672](../../src/request.rs#L672) | external-constructor-callback-or-unresolved |
| `values` | `values.iter().map(value).collect` | [676](../../src/request.rs#L676) | receiver-type-required |
| `values` | `values.iter().map` | [676](../../src/request.rs#L676) | receiver-type-required |
| `values` | `values.iter` | [676](../../src/request.rs#L676) | receiver-type-required |
| `anthropic_max_tokens` | `profile.max_output_tokens` | [690](../../src/request.rs#L690) | receiver-type-required |
| `anthropic_max_tokens` | `base.max` | [700](../../src/request.rs#L700) | receiver-type-required |
| `anthropic_max_tokens` | `budget.saturating_add` | [700](../../src/request.rs#L700) | receiver-type-required |
| `anthropic_budget_for_effort` | `Ok` | [707](../../src/request.rs#L707), [708](../../src/request.rs#L708), [709](../../src/request.rs#L709), [710](../../src/request.rs#L710) | external-constructor-callback-or-unresolved |
| `anthropic_budget_for_effort` | `Err` | [711](../../src/request.rs#L711) | external-constructor-callback-or-unresolved |
| `anthropic_budget_for_effort` | `invalid` | [711](../../src/request.rs#L711) | [provider::request::invalid](../../src/request.rs#L2527) |
| `extract_google_media_resolution` | `parse_media_resolution` | [720](../../src/request.rs#L720) | [provider::request::parse_media_resolution](../../src/request.rs#L782) |
| `extract_google_media_resolution` | `controls.remove("media_resolution").as_ref` | [720](../../src/request.rs#L720) | receiver-type-required |
| `extract_google_media_resolution` | `controls.remove` | [720](../../src/request.rs#L720) | receiver-type-required |
| `extract_google_builtin_tools` | `Vec::new` | [726](../../src/request.rs#L726) | external-constructor-callback-or-unresolved |
| `extract_google_builtin_tools` | `controls.remove` | [728](../../src/request.rs#L728) | receiver-type-required |
| `extract_google_builtin_tools` | `value.as_bool` | [731](../../src/request.rs#L731) | receiver-type-required |
| `extract_google_builtin_tools` | `enabled.push` | [732](../../src/request.rs#L732) | receiver-type-required |
| `extract_google_builtin_tools` | `Err` | [734](../../src/request.rs#L734) | external-constructor-callback-or-unresolved |
| `extract_google_builtin_tools` | `invalid` | [734](../../src/request.rs#L734) | [provider::request::invalid](../../src/request.rs#L2527) |
| `extract_google_builtin_tools` | `Ok` | [737](../../src/request.rs#L737) | external-constructor-callback-or-unresolved |
| `append_google_builtin_tools` | `body         .as_object_mut()         .ok_or_else` | [745](../../src/request.rs#L745) | receiver-type-required |
| `append_google_builtin_tools` | `body         .as_object_mut` | [745](../../src/request.rs#L745) | receiver-type-required |
| `append_google_builtin_tools` | `invalid` | [747](../../src/request.rs#L747), [752](../../src/request.rs#L752), [773](../../src/request.rs#L773) | [provider::request::invalid](../../src/request.rs#L2527) |
| `append_google_builtin_tools` | `body_obj         .entry("tools".to_owned())         .or_insert_with(&#124;&#124; Value::Array(Vec::new()))         .as_array_mut()         .ok_or_else` | [748](../../src/request.rs#L748) | receiver-type-required |
| `append_google_builtin_tools` | `body_obj         .entry("tools".to_owned())         .or_insert_with(&#124;&#124; Value::Array(Vec::new()))         .as_array_mut` | [748](../../src/request.rs#L748) | receiver-type-required |
| `append_google_builtin_tools` | `body_obj         .entry("tools".to_owned())         .or_insert_with` | [748](../../src/request.rs#L748) | receiver-type-required |
| `append_google_builtin_tools` | `body_obj         .entry` | [748](../../src/request.rs#L748) | receiver-type-required |
| `append_google_builtin_tools` | `"tools".to_owned` | [749](../../src/request.rs#L749) | receiver-type-required |
| `append_google_builtin_tools` | `Value::Array` | [750](../../src/request.rs#L750) | external-constructor-callback-or-unresolved |
| `append_google_builtin_tools` | `Vec::new` | [750](../../src/request.rs#L750) | external-constructor-callback-or-unresolved |
| `append_google_builtin_tools` | `tools.is_empty` | [754](../../src/request.rs#L754) | receiver-type-required |
| `append_google_builtin_tools` | `array             .iter()             .any` | [755](../../src/request.rs#L755) | receiver-type-required |
| `append_google_builtin_tools` | `array             .iter` | [755](../../src/request.rs#L755) | receiver-type-required |
| `append_google_builtin_tools` | `entry.get("functionDeclarations").is_some` | [757](../../src/request.rs#L757) | receiver-type-required |
| `append_google_builtin_tools` | `entry.get` | [757](../../src/request.rs#L757) | receiver-type-required |
| `append_google_builtin_tools` | `array.push` | [766](../../src/request.rs#L766) | receiver-type-required |
| `append_google_builtin_tools` | `body_obj             .entry("toolConfig".to_owned())             .or_insert_with(&#124;&#124; json!({}))             .as_object_mut()             .ok_or_else` | [769](../../src/request.rs#L769) | receiver-type-required |
| `append_google_builtin_tools` | `body_obj             .entry("toolConfig".to_owned())             .or_insert_with(&#124;&#124; json!({}))             .as_object_mut` | [769](../../src/request.rs#L769) | receiver-type-required |
| `append_google_builtin_tools` | `body_obj             .entry("toolConfig".to_owned())             .or_insert_with` | [769](../../src/request.rs#L769) | receiver-type-required |
| `append_google_builtin_tools` | `body_obj             .entry` | [769](../../src/request.rs#L769) | receiver-type-required |
| `append_google_builtin_tools` | `"toolConfig".to_owned` | [770](../../src/request.rs#L770) | receiver-type-required |
| `append_google_builtin_tools` | `tool_config.insert` | [774](../../src/request.rs#L774) | receiver-type-required |
| `append_google_builtin_tools` | `"includeServerSideToolInvocations".to_owned` | [775](../../src/request.rs#L775) | receiver-type-required |
| `append_google_builtin_tools` | `Value::Bool` | [776](../../src/request.rs#L776) | external-constructor-callback-or-unresolved |
| `append_google_builtin_tools` | `Ok` | [779](../../src/request.rs#L779) | external-constructor-callback-or-unresolved |
| `parse_media_resolution` | `Ok` | [784](../../src/request.rs#L784), [790](../../src/request.rs#L790), [791](../../src/request.rs#L791), [792](../../src/request.rs#L792) | external-constructor-callback-or-unresolved |
| `parse_media_resolution` | `value.as_str` | [786](../../src/request.rs#L786) | receiver-type-required |
| `parse_media_resolution` | `Err` | [787](../../src/request.rs#L787), [793](../../src/request.rs#L793) | external-constructor-callback-or-unresolved |
| `parse_media_resolution` | `invalid` | [787](../../src/request.rs#L787), [793](../../src/request.rs#L793) | [provider::request::invalid](../../src/request.rs#L2527) |
| `parse_media_resolution` | `Some` | [790](../../src/request.rs#L790), [791](../../src/request.rs#L791), [792](../../src/request.rs#L792) | external-constructor-callback-or-unresolved |
| `apply_dialect_controls` | `controls             .remove("response_json_schema")             .map(&#124;schema&#124; {                 if schema.is_object() {                     Ok(schema)                 } else {                     Err(invalid("response_json_schema must be a JSON schema object"))                 }             })             .transpose` | [818](../../src/request.rs#L818) | receiver-type-required |
| `apply_dialect_controls` | `controls             .remove("response_json_schema")             .map` | [818](../../src/request.rs#L818) | receiver-type-required |
| `apply_dialect_controls` | `controls             .remove` | [818](../../src/request.rs#L818), [832](../../src/request.rs#L832) | receiver-type-required |
| `apply_dialect_controls` | `schema.is_object` | [821](../../src/request.rs#L821) | receiver-type-required |
| `apply_dialect_controls` | `Ok` | [822](../../src/request.rs#L822), [1023](../../src/request.rs#L1023) | external-constructor-callback-or-unresolved |
| `apply_dialect_controls` | `Err` | [824](../../src/request.rs#L824), [939](../../src/request.rs#L939), [947](../../src/request.rs#L947), [952](../../src/request.rs#L952), [970](../../src/request.rs#L970) | external-constructor-callback-or-unresolved |
| `apply_dialect_controls` | `invalid` | [824](../../src/request.rs#L824), [837](../../src/request.rs#L837), [857](../../src/request.rs#L857), [864](../../src/request.rs#L864), [939](../../src/request.rs#L939), [947](../../src/request.rs#L947), [952](../../src/request.rs#L952), [970](../../src/request.rs#L970), [998](../../src/request.rs#L998) | [provider::request::invalid](../../src/request.rs#L2527) |
| `apply_dialect_controls` | `controls             .remove("background")             .map(&#124;value&#124; {                 value                     .as_bool()                     .ok_or_else(&#124;&#124; invalid("background must be a boolean"))             })             .transpose` | [832](../../src/request.rs#L832) | receiver-type-required |
| `apply_dialect_controls` | `controls             .remove("background")             .map` | [832](../../src/request.rs#L832) | receiver-type-required |
| `apply_dialect_controls` | `value                     .as_bool()                     .ok_or_else` | [835](../../src/request.rs#L835) | receiver-type-required |
| `apply_dialect_controls` | `value                     .as_bool` | [835](../../src/request.rs#L835) | receiver-type-required |
| `apply_dialect_controls` | `controls.is_empty` | [846](../../src/request.rs#L846) | receiver-type-required |
| `apply_dialect_controls` | `unsupported_controls` | [847](../../src/request.rs#L847) | [provider::request::unsupported_controls](../../src/request.rs#L1194) |
| `apply_dialect_controls` | `apply_reasoning_disabled` | [850](../../src/request.rs#L850) | [provider::request::apply_reasoning_disabled](../../src/request.rs#L1060) |
| `apply_dialect_controls` | `reasoning_effort.is_some` | [850](../../src/request.rs#L850) | receiver-type-required |
| `apply_dialect_controls` | `reasoning_effort             .as_ref()             .map(&#124;value&#124; {                 let value = value                     .as_str()                     .ok_or_else(&#124;&#124; invalid("reasoning_effort must be a string"))?;                 profile                     .reasoning_efforts()                     .iter()                     .any(&#124;item&#124; item == value)                     .then_some(value)                     .ok_or_else(&#124;&#124; {                         invalid(format!(                             "reasoning_effort {value} is unsupported by exact dialect {}",                             dialect.as_str()                         ))                     })             })             .transpose` | [852](../../src/request.rs#L852) | receiver-type-required |
| `apply_dialect_controls` | `reasoning_effort             .as_ref()             .map` | [852](../../src/request.rs#L852) | receiver-type-required |
| `apply_dialect_controls` | `reasoning_effort             .as_ref` | [852](../../src/request.rs#L852) | receiver-type-required |
| `apply_dialect_controls` | `value                     .as_str()                     .ok_or_else` | [855](../../src/request.rs#L855) | receiver-type-required |
| `apply_dialect_controls` | `value                     .as_str` | [855](../../src/request.rs#L855) | receiver-type-required |
| `apply_dialect_controls` | `profile                     .reasoning_efforts()                     .iter()                     .any(&#124;item&#124; item == value)                     .then_some(value)                     .ok_or_else` | [858](../../src/request.rs#L858) | receiver-type-required |
| `apply_dialect_controls` | `profile                     .reasoning_efforts()                     .iter()                     .any(&#124;item&#124; item == value)                     .then_some` | [858](../../src/request.rs#L858) | receiver-type-required |
| `apply_dialect_controls` | `profile                     .reasoning_efforts()                     .iter()                     .any` | [858](../../src/request.rs#L858) | receiver-type-required |
| `apply_dialect_controls` | `profile                     .reasoning_efforts()                     .iter` | [858](../../src/request.rs#L858) | receiver-type-required |
| `apply_dialect_controls` | `profile                     .reasoning_efforts` | [858](../../src/request.rs#L858) | receiver-type-required |
| `apply_dialect_controls` | `effort.is_some` | [872](../../src/request.rs#L872), [875](../../src/request.rs#L875), [879](../../src/request.rs#L879), [882](../../src/request.rs#L882) | receiver-type-required |
| `apply_dialect_controls` | `controls.insert` | [873](../../src/request.rs#L873), [876](../../src/request.rs#L876), [877](../../src/request.rs#L877), [880](../../src/request.rs#L880), [883](../../src/request.rs#L883), [884](../../src/request.rs#L884), [896](../../src/request.rs#L896), [901](../../src/request.rs#L901), [907](../../src/request.rs#L907), [915](../../src/request.rs#L915), [916](../../src/request.rs#L916), [957](../../src/request.rs#L957), [965](../../src/request.rs#L965), [977](../../src/request.rs#L977), [982](../../src/request.rs#L982), [1011](../../src/request.rs#L1011), [1017](../../src/request.rs#L1017) | receiver-type-required |
| `apply_dialect_controls` | `"reasoning".to_owned` | [873](../../src/request.rs#L873) | receiver-type-required |
| `apply_dialect_controls` | `"reasoning_effort".to_owned` | [876](../../src/request.rs#L876), [880](../../src/request.rs#L880), [883](../../src/request.rs#L883) | receiver-type-required |
| `apply_dialect_controls` | `"thinking".to_owned` | [877](../../src/request.rs#L877), [885](../../src/request.rs#L885), [897](../../src/request.rs#L897), [908](../../src/request.rs#L908), [915](../../src/request.rs#L915) | receiver-type-required |
| `apply_dialect_controls` | `profile.thinking_wire` | [890](../../src/request.rs#L890), [925](../../src/request.rs#L925) | receiver-type-required |
| `apply_dialect_controls` | `"output_config".to_owned` | [901](../../src/request.rs#L901), [916](../../src/request.rs#L916) | receiver-type-required |
| `apply_dialect_controls` | `anthropic_budget_for_effort` | [906](../../src/request.rs#L906) | [provider::request::anthropic_budget_for_effort](../../src/request.rs#L705) |
| `apply_dialect_controls` | `"generationConfig".to_owned` | [958](../../src/request.rs#L958), [966](../../src/request.rs#L966), [995](../../src/request.rs#L995) | receiver-type-required |
| `apply_dialect_controls` | `profile.reasoning_efforts().is_empty` | [969](../../src/request.rs#L969), [981](../../src/request.rs#L981) | receiver-type-required |
| `apply_dialect_controls` | `profile.reasoning_efforts` | [969](../../src/request.rs#L969), [981](../../src/request.rs#L981) | receiver-type-required |
| `apply_dialect_controls` | `"generation_config".to_owned` | [978](../../src/request.rs#L978), [983](../../src/request.rs#L983) | receiver-type-required |
| `apply_dialect_controls` | `google_media_resolution.is_some` | [992](../../src/request.rs#L992) | receiver-type-required |
| `apply_dialect_controls` | `google_json_schema.is_some` | [992](../../src/request.rs#L992) | receiver-type-required |
| `apply_dialect_controls` | `controls             .entry("generationConfig".to_owned())             .or_insert_with(&#124;&#124; json!({}))             .as_object_mut()             .ok_or_else` | [994](../../src/request.rs#L994) | receiver-type-required |
| `apply_dialect_controls` | `controls             .entry("generationConfig".to_owned())             .or_insert_with(&#124;&#124; json!({}))             .as_object_mut` | [994](../../src/request.rs#L994) | receiver-type-required |
| `apply_dialect_controls` | `controls             .entry("generationConfig".to_owned())             .or_insert_with` | [994](../../src/request.rs#L994) | receiver-type-required |
| `apply_dialect_controls` | `controls             .entry` | [994](../../src/request.rs#L994) | receiver-type-required |
| `apply_dialect_controls` | `config.insert` | [1000](../../src/request.rs#L1000), [1006](../../src/request.rs#L1006), [1007](../../src/request.rs#L1007) | receiver-type-required |
| `apply_dialect_controls` | `"mediaResolution".to_owned` | [1001](../../src/request.rs#L1001) | receiver-type-required |
| `apply_dialect_controls` | `"responseMimeType".to_owned` | [1006](../../src/request.rs#L1006) | receiver-type-required |
| `apply_dialect_controls` | `"responseJsonSchema".to_owned` | [1007](../../src/request.rs#L1007) | receiver-type-required |
| `apply_dialect_controls` | `"response_format".to_owned` | [1012](../../src/request.rs#L1012) | receiver-type-required |
| `apply_dialect_controls` | `"background".to_owned` | [1017](../../src/request.rs#L1017) | receiver-type-required |
| `apply_dialect_controls` | `Value::Bool` | [1017](../../src/request.rs#L1017) | external-constructor-callback-or-unresolved |
| `apply_dialect_controls` | `profile.pro_reasoning` | [1020](../../src/request.rs#L1020) | receiver-type-required |
| `apply_dialect_controls` | `controls.entry("reasoning").or_insert_with` | [1021](../../src/request.rs#L1021) | receiver-type-required |
| `apply_dialect_controls` | `controls.entry` | [1021](../../src/request.rs#L1021) | receiver-type-required |
| `supports_google_title_off_switch` | `profile.thinking_wire` | [1028](../../src/request.rs#L1028) | receiver-type-required |
| `supports_google_title_off_switch` | `profile.wire_model().starts_with` | [1030](../../src/request.rs#L1030) | receiver-type-required |
| `supports_google_title_off_switch` | `profile.wire_model` | [1030](../../src/request.rs#L1030) | receiver-type-required |
| `supports_google_title_off_switch` | `profile.target.route.exact_sku.starts_with` | [1031](../../src/request.rs#L1031) | receiver-type-required |
| `supports_google_title_off_switch` | `profile                 .reasoning_efforts()                 .iter()                 .any` | [1033](../../src/request.rs#L1033) | receiver-type-required |
| `supports_google_title_off_switch` | `profile                 .reasoning_efforts()                 .iter` | [1033](../../src/request.rs#L1033) | receiver-type-required |
| `supports_google_title_off_switch` | `profile                 .reasoning_efforts` | [1033](../../src/request.rs#L1033) | receiver-type-required |
| `supports_google_title_off_switch` | `profile             .reasoning_efforts()             .iter()             .any` | [1039](../../src/request.rs#L1039) | receiver-type-required |
| `supports_google_title_off_switch` | `profile             .reasoning_efforts()             .iter` | [1039](../../src/request.rs#L1039) | receiver-type-required |
| `supports_google_title_off_switch` | `profile             .reasoning_efforts` | [1039](../../src/request.rs#L1039) | receiver-type-required |
| `is_non_reasoning_profile` | `profile.reasoning_efforts().is_empty` | [1048](../../src/request.rs#L1048) | receiver-type-required |
| `is_non_reasoning_profile` | `profile.reasoning_efforts` | [1048](../../src/request.rs#L1048) | receiver-type-required |
| `is_non_reasoning_profile` | `profile.default_reasoning_effort().is_none` | [1049](../../src/request.rs#L1049) | receiver-type-required |
| `is_non_reasoning_profile` | `profile.default_reasoning_effort` | [1049](../../src/request.rs#L1049) | receiver-type-required |
| `is_non_reasoning_profile` | `profile.thinking_wire().is_none` | [1050](../../src/request.rs#L1050) | receiver-type-required |
| `is_non_reasoning_profile` | `profile.thinking_wire` | [1050](../../src/request.rs#L1050) | receiver-type-required |
| `is_non_reasoning_profile` | `profile.pro_reasoning` | [1051](../../src/request.rs#L1051) | receiver-type-required |
| `apply_reasoning_disabled` | `Err` | [1066](../../src/request.rs#L1066), [1105](../../src/request.rs#L1105) | external-constructor-callback-or-unresolved |
| `apply_reasoning_disabled` | `invalid` | [1066](../../src/request.rs#L1066), [1105](../../src/request.rs#L1105) | [provider::request::invalid](../../src/request.rs#L2527) |
| `apply_reasoning_disabled` | `controls.insert` | [1073](../../src/request.rs#L1073), [1076](../../src/request.rs#L1076), [1088](../../src/request.rs#L1088), [1094](../../src/request.rs#L1094) | receiver-type-required |
| `apply_reasoning_disabled` | `"reasoning".to_owned` | [1073](../../src/request.rs#L1073) | receiver-type-required |
| `apply_reasoning_disabled` | `"thinking".to_owned` | [1076](../../src/request.rs#L1076) | receiver-type-required |
| `apply_reasoning_disabled` | `supports_google_title_off_switch` | [1078](../../src/request.rs#L1078), [1093](../../src/request.rs#L1093) | [provider::request::supports_google_title_off_switch](../../src/request.rs#L1026) |
| `apply_reasoning_disabled` | `profile.thinking_wire` | [1079](../../src/request.rs#L1079) | receiver-type-required |
| `apply_reasoning_disabled` | `"generationConfig".to_owned` | [1089](../../src/request.rs#L1089) | receiver-type-required |
| `apply_reasoning_disabled` | `"generation_config".to_owned` | [1095](../../src/request.rs#L1095) | receiver-type-required |
| `apply_reasoning_disabled` | `is_non_reasoning_profile` | [1099](../../src/request.rs#L1099) | [provider::request::is_non_reasoning_profile](../../src/request.rs#L1047) |
| `apply_reasoning_disabled` | `Ok` | [1111](../../src/request.rs#L1111) | external-constructor-callback-or-unresolved |
| `apply_title_output_cap` | `body         .as_object_mut()         .ok_or_else` | [1128](../../src/request.rs#L1128) | receiver-type-required |
| `apply_title_output_cap` | `body         .as_object_mut` | [1128](../../src/request.rs#L1128) | receiver-type-required |
| `apply_title_output_cap` | `invalid` | [1130](../../src/request.rs#L1130), [1147](../../src/request.rs#L1147), [1159](../../src/request.rs#L1159), [1178](../../src/request.rs#L1178), [1185](../../src/request.rs#L1185) | [provider::request::invalid](../../src/request.rs#L2527) |
| `apply_title_output_cap` | `object.insert` | [1133](../../src/request.rs#L1133), [1140](../../src/request.rs#L1140), [1168](../../src/request.rs#L1168), [1175](../../src/request.rs#L1175) | receiver-type-required |
| `apply_title_output_cap` | `"max_output_tokens".to_owned` | [1133](../../src/request.rs#L1133), [1164](../../src/request.rs#L1164), [1168](../../src/request.rs#L1168) | receiver-type-required |
| `apply_title_output_cap` | `Value::from` | [1133](../../src/request.rs#L1133), [1140](../../src/request.rs#L1140), [1152](../../src/request.rs#L1152), [1164](../../src/request.rs#L1164), [1168](../../src/request.rs#L1168), [1175](../../src/request.rs#L1175) | external-constructor-callback-or-unresolved |
| `apply_title_output_cap` | `object                 .get("max_tokens")                 .and_then(Value::as_u64)                 .map_or` | [1136](../../src/request.rs#L1136) | receiver-type-required |
| `apply_title_output_cap` | `object                 .get("max_tokens")                 .and_then` | [1136](../../src/request.rs#L1136) | receiver-type-required |
| `apply_title_output_cap` | `object                 .get` | [1136](../../src/request.rs#L1136) | receiver-type-required |
| `apply_title_output_cap` | `c.min` | [1139](../../src/request.rs#L1139), [1151](../../src/request.rs#L1151), [1163](../../src/request.rs#L1163), [1174](../../src/request.rs#L1174) | receiver-type-required |
| `apply_title_output_cap` | `"max_tokens".to_owned` | [1140](../../src/request.rs#L1140), [1175](../../src/request.rs#L1175) | receiver-type-required |
| `apply_title_output_cap` | `supports_google_title_off_switch` | [1142](../../src/request.rs#L1142), [1154](../../src/request.rs#L1154) | [provider::request::supports_google_title_off_switch](../../src/request.rs#L1026) |
| `apply_title_output_cap` | `object                 .entry("generationConfig".to_owned())                 .or_insert_with(&#124;&#124; json!({}))                 .as_object_mut()                 .ok_or_else` | [1143](../../src/request.rs#L1143) | receiver-type-required |
| `apply_title_output_cap` | `object                 .entry("generationConfig".to_owned())                 .or_insert_with(&#124;&#124; json!({}))                 .as_object_mut` | [1143](../../src/request.rs#L1143) | receiver-type-required |
| `apply_title_output_cap` | `object                 .entry("generationConfig".to_owned())                 .or_insert_with` | [1143](../../src/request.rs#L1143) | receiver-type-required |
| `apply_title_output_cap` | `object                 .entry` | [1143](../../src/request.rs#L1143), [1155](../../src/request.rs#L1155) | receiver-type-required |
| `apply_title_output_cap` | `"generationConfig".to_owned` | [1144](../../src/request.rs#L1144) | receiver-type-required |
| `apply_title_output_cap` | `config                 .get("maxOutputTokens")                 .and_then(Value::as_u64)                 .map_or` | [1148](../../src/request.rs#L1148) | receiver-type-required |
| `apply_title_output_cap` | `config                 .get("maxOutputTokens")                 .and_then` | [1148](../../src/request.rs#L1148) | receiver-type-required |
| `apply_title_output_cap` | `config                 .get` | [1148](../../src/request.rs#L1148), [1160](../../src/request.rs#L1160) | receiver-type-required |
| `apply_title_output_cap` | `config.insert` | [1152](../../src/request.rs#L1152), [1164](../../src/request.rs#L1164) | receiver-type-required |
| `apply_title_output_cap` | `"maxOutputTokens".to_owned` | [1152](../../src/request.rs#L1152) | receiver-type-required |
| `apply_title_output_cap` | `object                 .entry("generation_config".to_owned())                 .or_insert_with(&#124;&#124; json!({}))                 .as_object_mut()                 .ok_or_else` | [1155](../../src/request.rs#L1155) | receiver-type-required |
| `apply_title_output_cap` | `object                 .entry("generation_config".to_owned())                 .or_insert_with(&#124;&#124; json!({}))                 .as_object_mut` | [1155](../../src/request.rs#L1155) | receiver-type-required |
| `apply_title_output_cap` | `object                 .entry("generation_config".to_owned())                 .or_insert_with` | [1155](../../src/request.rs#L1155) | receiver-type-required |
| `apply_title_output_cap` | `"generation_config".to_owned` | [1156](../../src/request.rs#L1156) | receiver-type-required |
| `apply_title_output_cap` | `config                 .get("max_output_tokens")                 .and_then(Value::as_u64)                 .map_or` | [1160](../../src/request.rs#L1160) | receiver-type-required |
| `apply_title_output_cap` | `config                 .get("max_output_tokens")                 .and_then` | [1160](../../src/request.rs#L1160) | receiver-type-required |
| `apply_title_output_cap` | `is_non_reasoning_profile` | [1166](../../src/request.rs#L1166) | [provider::request::is_non_reasoning_profile](../../src/request.rs#L1047) |
| `apply_title_output_cap` | `dialect.family` | [1166](../../src/request.rs#L1166) | receiver-type-required |
| `apply_title_output_cap` | `object                     .get("max_tokens")                     .and_then(Value::as_u64)                     .map_or` | [1171](../../src/request.rs#L1171) | receiver-type-required |
| `apply_title_output_cap` | `object                     .get("max_tokens")                     .and_then` | [1171](../../src/request.rs#L1171) | receiver-type-required |
| `apply_title_output_cap` | `object                     .get` | [1171](../../src/request.rs#L1171) | receiver-type-required |
| `apply_title_output_cap` | `Err` | [1178](../../src/request.rs#L1178), [1185](../../src/request.rs#L1185) | external-constructor-callback-or-unresolved |
| `apply_title_output_cap` | `Ok` | [1191](../../src/request.rs#L1191) | external-constructor-callback-or-unresolved |
| `unsupported_controls` | `Err` | [1198](../../src/request.rs#L1198) | external-constructor-callback-or-unresolved |
| `unsupported_controls` | `invalid` | [1198](../../src/request.rs#L1198) | [provider::request::invalid](../../src/request.rs#L2527) |
| `attach_anthropic_breakpoints` | `body         .get_mut("tools")         .and_then(Value::as_array_mut)         .and_then` | [1219](../../src/request.rs#L1219) | receiver-type-required |
| `attach_anthropic_breakpoints` | `body         .get_mut("tools")         .and_then` | [1219](../../src/request.rs#L1219) | receiver-type-required |
| `attach_anthropic_breakpoints` | `body         .get_mut` | [1219](../../src/request.rs#L1219), [1228](../../src/request.rs#L1228) | receiver-type-required |
| `attach_anthropic_breakpoints` | `tools.last_mut` | [1222](../../src/request.rs#L1222) | receiver-type-required |
| `attach_anthropic_breakpoints` | `tool.as_object_mut()             .ok_or_else(&#124;&#124; invalid("tool declaration must be an object"))?             .insert` | [1224](../../src/request.rs#L1224) | receiver-type-required |
| `attach_anthropic_breakpoints` | `tool.as_object_mut()             .ok_or_else` | [1224](../../src/request.rs#L1224) | receiver-type-required |
| `attach_anthropic_breakpoints` | `tool.as_object_mut` | [1224](../../src/request.rs#L1224) | receiver-type-required |
| `attach_anthropic_breakpoints` | `invalid` | [1225](../../src/request.rs#L1225), [1243](../../src/request.rs#L1243) | [provider::request::invalid](../../src/request.rs#L2527) |
| `attach_anthropic_breakpoints` | `"cache_control".to_owned` | [1226](../../src/request.rs#L1226), [1244](../../src/request.rs#L1244) | receiver-type-required |
| `attach_anthropic_breakpoints` | `marker.clone` | [1226](../../src/request.rs#L1226) | receiver-type-required |
| `attach_anthropic_breakpoints` | `body         .get_mut("messages")         .and_then(Value::as_array_mut)         .and_then(&#124;messages&#124; messages.last_mut())         .and_then(&#124;message&#124; message.get_mut("content"))         .and_then(Value::as_array_mut)         .and_then` | [1228](../../src/request.rs#L1228) | receiver-type-required |
| `attach_anthropic_breakpoints` | `body         .get_mut("messages")         .and_then(Value::as_array_mut)         .and_then(&#124;messages&#124; messages.last_mut())         .and_then(&#124;message&#124; message.get_mut("content"))         .and_then` | [1228](../../src/request.rs#L1228) | receiver-type-required |
| `attach_anthropic_breakpoints` | `body         .get_mut("messages")         .and_then(Value::as_array_mut)         .and_then(&#124;messages&#124; messages.last_mut())         .and_then` | [1228](../../src/request.rs#L1228) | receiver-type-required |
| `attach_anthropic_breakpoints` | `body         .get_mut("messages")         .and_then(Value::as_array_mut)         .and_then` | [1228](../../src/request.rs#L1228) | receiver-type-required |
| `attach_anthropic_breakpoints` | `body         .get_mut("messages")         .and_then` | [1228](../../src/request.rs#L1228) | receiver-type-required |
| `attach_anthropic_breakpoints` | `messages.last_mut` | [1231](../../src/request.rs#L1231) | receiver-type-required |
| `attach_anthropic_breakpoints` | `message.get_mut` | [1232](../../src/request.rs#L1232) | receiver-type-required |
| `attach_anthropic_breakpoints` | `content.last_mut` | [1234](../../src/request.rs#L1234) | receiver-type-required |
| `attach_anthropic_breakpoints` | `block                 .as_object_mut()                 .ok_or_else(&#124;&#124; invalid("content block must be an object"))?                 .insert` | [1241](../../src/request.rs#L1241) | receiver-type-required |
| `attach_anthropic_breakpoints` | `block                 .as_object_mut()                 .ok_or_else` | [1241](../../src/request.rs#L1241) | receiver-type-required |
| `attach_anthropic_breakpoints` | `block                 .as_object_mut` | [1241](../../src/request.rs#L1241) | receiver-type-required |
| `attach_anthropic_breakpoints` | `Ok` | [1247](../../src/request.rs#L1247) | external-constructor-callback-or-unresolved |
| `merge_controls` | `body         .as_object_mut()         .ok_or_else` | [1254](../../src/request.rs#L1254) | receiver-type-required |
| `merge_controls` | `body         .as_object_mut` | [1254](../../src/request.rs#L1254) | receiver-type-required |
| `merge_controls` | `PrepareError::InvalidJson` | [1256](../../src/request.rs#L1256), [1259](../../src/request.rs#L1259) | external-constructor-callback-or-unresolved |
| `merge_controls` | `"request body is not an object".to_owned` | [1256](../../src/request.rs#L1256) | receiver-type-required |
| `merge_controls` | `object.contains_key` | [1258](../../src/request.rs#L1258) | receiver-type-required |
| `merge_controls` | `Err` | [1259](../../src/request.rs#L1259) | external-constructor-callback-or-unresolved |
| `merge_controls` | `object.insert` | [1263](../../src/request.rs#L1263) | receiver-type-required |
| `merge_controls` | `Ok` | [1265](../../src/request.rs#L1265) | external-constructor-callback-or-unresolved |
| `render_responses` | `Vec::new` | [1269](../../src/request.rs#L1269), [1277](../../src/request.rs#L1277) | external-constructor-callback-or-unresolved |
| `render_responses` | `sealed_fragments` | [1271](../../src/request.rs#L1271) | [provider::request::sealed_fragments](../../src/request.rs#L2407) |
| `render_responses` | `output.extend` | [1272](../../src/request.rs#L1272) | receiver-type-required |
| `render_responses` | `item_role` | [1275](../../src/request.rs#L1275) | [provider::request::item_role](../../src/request.rs#L2400) |
| `render_responses` | `item_content` | [1276](../../src/request.rs#L1276) | [provider::request::item_content](../../src/request.rs#L2477) |
| `render_responses` | `block_type` | [1279](../../src/request.rs#L1279) | [provider::request::block_type](../../src/request.rs#L2484) |
| `render_responses` | `blocks.push` | [1280](../../src/request.rs#L1280), [1295](../../src/request.rs#L1295), [1303](../../src/request.rs#L1303), [1308](../../src/request.rs#L1308), [1314](../../src/request.rs#L1314) | receiver-type-required |
| `render_responses` | `output.push` | [1284](../../src/request.rs#L1284), [1290](../../src/request.rs#L1290), [1322](../../src/request.rs#L1322) | receiver-type-required |
| `render_responses` | `required_text(block, "mime")?.starts_with` | [1300](../../src/request.rs#L1300) | receiver-type-required |
| `render_responses` | `required_text` | [1300](../../src/request.rs#L1300) | [provider::request::required_text](../../src/request.rs#L2491) |
| `render_responses` | `dialect.input_blocks().contains` | [1301](../../src/request.rs#L1301), [1308](../../src/request.rs#L1308) | receiver-type-required |
| `render_responses` | `dialect.input_blocks` | [1301](../../src/request.rs#L1301), [1308](../../src/request.rs#L1308) | receiver-type-required |
| `render_responses` | `Err` | [1318](../../src/request.rs#L1318) | external-constructor-callback-or-unresolved |
| `render_responses` | `invalid` | [1318](../../src/request.rs#L1318) | [provider::request::invalid](../../src/request.rs#L2527) |
| `render_responses` | `blocks.is_empty` | [1321](../../src/request.rs#L1321) | receiver-type-required |
| `render_responses` | `Ok` | [1325](../../src/request.rs#L1325) | external-constructor-callback-or-unresolved |
| `render_anthropic` | `Vec::new` | [1329](../../src/request.rs#L1329), [1336](../../src/request.rs#L1336), [1399](../../src/request.rs#L1399) | external-constructor-callback-or-unresolved |
| `render_anthropic` | `sealed_fragments` | [1331](../../src/request.rs#L1331) | [provider::request::sealed_fragments](../../src/request.rs#L2407) |
| `render_anthropic` | `messages.push` | [1332](../../src/request.rs#L1332), [1393](../../src/request.rs#L1393) | receiver-type-required |
| `render_anthropic` | `item_role` | [1335](../../src/request.rs#L1335) | [provider::request::item_role](../../src/request.rs#L2400) |
| `render_anthropic` | `item_content` | [1337](../../src/request.rs#L1337) | [provider::request::item_content](../../src/request.rs#L2477) |
| `render_anthropic` | `block_type` | [1338](../../src/request.rs#L1338) | [provider::request::block_type](../../src/request.rs#L2484) |
| `render_anthropic` | `blocks.push` | [1340](../../src/request.rs#L1340), [1342](../../src/request.rs#L1342), [1360](../../src/request.rs#L1360), [1366](../../src/request.rs#L1366), [1371](../../src/request.rs#L1371), [1377](../../src/request.rs#L1377), [1383](../../src/request.rs#L1383) | receiver-type-required |
| `render_anthropic` | `dialect.supports_reasoning_blocks` | [1342](../../src/request.rs#L1342) | receiver-type-required |
| `render_anthropic` | `Err` | [1346](../../src/request.rs#L1346), [1355](../../src/request.rs#L1355), [1389](../../src/request.rs#L1389) | external-constructor-callback-or-unresolved |
| `render_anthropic` | `invalid` | [1346](../../src/request.rs#L1346), [1355](../../src/request.rs#L1355), [1389](../../src/request.rs#L1389) | [provider::request::invalid](../../src/request.rs#L2527) |
| `render_anthropic` | `required_text` | [1352](../../src/request.rs#L1352) | [provider::request::required_text](../../src/request.rs#L2491) |
| `render_anthropic` | `mime.starts_with` | [1353](../../src/request.rs#L1353) | receiver-type-required |
| `render_anthropic` | `dialect.input_blocks().contains` | [1354](../../src/request.rs#L1354), [1364](../../src/request.rs#L1364) | receiver-type-required |
| `render_anthropic` | `dialect.input_blocks` | [1354](../../src/request.rs#L1354), [1364](../../src/request.rs#L1364) | receiver-type-required |
| `render_anthropic` | `merged.last().is_some_and` | [1401](../../src/request.rs#L1401) | receiver-type-required |
| `render_anthropic` | `merged.last` | [1401](../../src/request.rs#L1401) | receiver-type-required |
| `render_anthropic` | `merged.last_mut().unwrap()["content"]                 .as_array_mut()                 .unwrap()                 .extend` | [1402](../../src/request.rs#L1402) | receiver-type-required |
| `render_anthropic` | `merged.last_mut().unwrap()["content"]                 .as_array_mut()                 .unwrap` | [1402](../../src/request.rs#L1402) | receiver-type-required |
| `render_anthropic` | `merged.last_mut().unwrap()["content"]                 .as_array_mut` | [1402](../../src/request.rs#L1402) | receiver-type-required |
| `render_anthropic` | `merged.last_mut().unwrap` | [1402](../../src/request.rs#L1402) | receiver-type-required |
| `render_anthropic` | `merged.last_mut` | [1402](../../src/request.rs#L1402) | receiver-type-required |
| `render_anthropic` | `message["content"].as_array().unwrap().iter().cloned` | [1405](../../src/request.rs#L1405) | receiver-type-required |
| `render_anthropic` | `message["content"].as_array().unwrap().iter` | [1405](../../src/request.rs#L1405) | receiver-type-required |
| `render_anthropic` | `message["content"].as_array().unwrap` | [1405](../../src/request.rs#L1405) | receiver-type-required |
| `render_anthropic` | `message["content"].as_array` | [1405](../../src/request.rs#L1405) | receiver-type-required |
| `render_anthropic` | `merged.push` | [1407](../../src/request.rs#L1407) | receiver-type-required |
| `render_anthropic` | `message["content"]                 .as_array_mut()                 .unwrap()                 .sort_by_key` | [1412](../../src/request.rs#L1412) | receiver-type-required |
| `render_anthropic` | `message["content"]                 .as_array_mut()                 .unwrap` | [1412](../../src/request.rs#L1412) | receiver-type-required |
| `render_anthropic` | `message["content"]                 .as_array_mut` | [1412](../../src/request.rs#L1412) | receiver-type-required |
| `render_anthropic` | `Ok` | [1418](../../src/request.rs#L1418) | external-constructor-callback-or-unresolved |
| `render_chat` | `Vec::new` | [1426](../../src/request.rs#L1426), [1440](../../src/request.rs#L1440), [1481](../../src/request.rs#L1481) | external-constructor-callback-or-unresolved |
| `render_chat` | `system.is_empty` | [1427](../../src/request.rs#L1427) | receiver-type-required |
| `render_chat` | `messages.push` | [1428](../../src/request.rs#L1428), [1432](../../src/request.rs#L1432), [1478](../../src/request.rs#L1478), [1489](../../src/request.rs#L1489), [1499](../../src/request.rs#L1499), [1504](../../src/request.rs#L1504), [1538](../../src/request.rs#L1538), [1553](../../src/request.rs#L1553) | receiver-type-required |
| `render_chat` | `sealed_fragment_value` | [1431](../../src/request.rs#L1431) | [provider::request::sealed_fragment_value](../../src/request.rs#L2418) |
| `render_chat` | `item_role` | [1435](../../src/request.rs#L1435) | [provider::request::item_role](../../src/request.rs#L2400) |
| `render_chat` | `item_content` | [1436](../../src/request.rs#L1436) | [provider::request::item_content](../../src/request.rs#L2477) |
| `render_chat` | `String::new` | [1438](../../src/request.rs#L1438), [1439](../../src/request.rs#L1439) | external-constructor-callback-or-unresolved |
| `render_chat` | `block_type` | [1442](../../src/request.rs#L1442), [1508](../../src/request.rs#L1508) | [provider::request::block_type](../../src/request.rs#L2484) |
| `render_chat` | `text.push_str` | [1443](../../src/request.rs#L1443), [1461](../../src/request.rs#L1461) | receiver-type-required |
| `render_chat` | `required_text` | [1443](../../src/request.rs#L1443), [1451](../../src/request.rs#L1451), [1523](../../src/request.rs#L1523) | [provider::request::required_text](../../src/request.rs#L2491) |
| `render_chat` | `dialect.supports_reasoning_blocks` | [1445](../../src/request.rs#L1445), [1514](../../src/request.rs#L1514) | receiver-type-required |
| `render_chat` | `Err` | [1446](../../src/request.rs#L1446), [1462](../../src/request.rs#L1462), [1515](../../src/request.rs#L1515), [1520](../../src/request.rs#L1520), [1559](../../src/request.rs#L1559) | external-constructor-callback-or-unresolved |
| `render_chat` | `invalid` | [1446](../../src/request.rs#L1446), [1462](../../src/request.rs#L1462), [1515](../../src/request.rs#L1515), [1520](../../src/request.rs#L1520), [1559](../../src/request.rs#L1559) | [provider::request::invalid](../../src/request.rs#L2527) |
| `render_chat` | `reasoning.push_str` | [1451](../../src/request.rs#L1451) | receiver-type-required |
| `render_chat` | `tool_calls.push` | [1453](../../src/request.rs#L1453) | receiver-type-required |
| `render_chat` | `degraded_file_text` | [1461](../../src/request.rs#L1461) | [provider::request::degraded_file_text](../../src/request.rs#L2440) |
| `render_chat` | `text.is_empty` | [1465](../../src/request.rs#L1465) | receiver-type-required |
| `render_chat` | `tool_calls.is_empty` | [1465](../../src/request.rs#L1465), [1475](../../src/request.rs#L1475) | receiver-type-required |
| `render_chat` | `Value::String` | [1468](../../src/request.rs#L1468), [1473](../../src/request.rs#L1473) | external-constructor-callback-or-unresolved |
| `render_chat` | `message.as_object_mut().expect` | [1471](../../src/request.rs#L1471) | receiver-type-required |
| `render_chat` | `message.as_object_mut` | [1471](../../src/request.rs#L1471) | receiver-type-required |
| `render_chat` | `reasoning.is_empty` | [1472](../../src/request.rs#L1472) | receiver-type-required |
| `render_chat` | `object.insert` | [1473](../../src/request.rs#L1473), [1476](../../src/request.rs#L1476) | receiver-type-required |
| `render_chat` | `"reasoning_content".to_owned` | [1473](../../src/request.rs#L1473) | receiver-type-required |
| `render_chat` | `"tool_calls".to_owned` | [1476](../../src/request.rs#L1476) | receiver-type-required |
| `render_chat` | `Value::Array` | [1476](../../src/request.rs#L1476) | external-constructor-callback-or-unresolved |
| `render_chat` | `parts.is_empty` | [1485](../../src/request.rs#L1485) | receiver-type-required |
| `render_chat` | `parts                         .drain(..)                         .filter_map(&#124;p&#124; p.get("text").and_then(Value::as_str).map(str::to_owned))                         .collect::<Vec<_>>()                         .join` | [1494](../../src/request.rs#L1494) | receiver-type-required |
| `render_chat` | `parts                         .drain(..)                         .filter_map(&#124;p&#124; p.get("text").and_then(Value::as_str).map(str::to_owned))                         .collect::<Vec<_>>` | [1494](../../src/request.rs#L1494) | receiver-type-required |
| `render_chat` | `parts                         .drain(..)                         .filter_map` | [1494](../../src/request.rs#L1494) | receiver-type-required |
| `render_chat` | `parts                         .drain` | [1494](../../src/request.rs#L1494) | receiver-type-required |
| `render_chat` | `p.get("text").and_then(Value::as_str).map` | [1496](../../src/request.rs#L1496) | receiver-type-required |
| `render_chat` | `p.get("text").and_then` | [1496](../../src/request.rs#L1496) | receiver-type-required |
| `render_chat` | `p.get` | [1496](../../src/request.rs#L1496) | receiver-type-required |
| `render_chat` | `content.is_empty` | [1503](../../src/request.rs#L1503) | receiver-type-required |
| `render_chat` | `user_parts.push` | [1509](../../src/request.rs#L1509), [1527](../../src/request.rs#L1527), [1532](../../src/request.rs#L1532) | receiver-type-required |
| `render_chat` | `required_text(block, "mime")?.starts_with` | [1523](../../src/request.rs#L1523) | receiver-type-required |
| `render_chat` | `dialect.input_blocks().contains` | [1524](../../src/request.rs#L1524) | receiver-type-required |
| `render_chat` | `dialect.input_blocks` | [1524](../../src/request.rs#L1524) | receiver-type-required |
| `render_chat` | `flush_user_parts` | [1537](../../src/request.rs#L1537), [1552](../../src/request.rs#L1552), [1562](../../src/request.rs#L1562) | external-constructor-callback-or-unresolved |
| `render_chat` | `Ok` | [1564](../../src/request.rs#L1564) | external-constructor-callback-or-unresolved |
| `render_google_file_part` | `required_text` | [1568](../../src/request.rs#L1568) | [provider::request::required_text](../../src/request.rs#L2491) |
| `render_google_file_part` | `parse_media_resolution` | [1569](../../src/request.rs#L1569) | [provider::request::parse_media_resolution](../../src/request.rs#L782) |
| `render_google_file_part` | `block.get` | [1569](../../src/request.rs#L1569), [1578](../../src/request.rs#L1578) | receiver-type-required |
| `render_google_file_part` | `mime.starts_with` | [1570](../../src/request.rs#L1570) | receiver-type-required |
| `render_google_file_part` | `dialect.input_blocks().contains` | [1571](../../src/request.rs#L1571), [1573](../../src/request.rs#L1573) | receiver-type-required |
| `render_google_file_part` | `dialect.input_blocks` | [1571](../../src/request.rs#L1571), [1573](../../src/request.rs#L1573) | receiver-type-required |
| `render_google_file_part` | `Ok` | [1576](../../src/request.rs#L1576), [1595](../../src/request.rs#L1595) | external-constructor-callback-or-unresolved |
| `render_google_file_part` | `block.get("data").and_then` | [1578](../../src/request.rs#L1578) | receiver-type-required |
| `render_google_file_part` | `serde_json::Map::from_iter` | [1579](../../src/request.rs#L1579), [1584](../../src/request.rs#L1584) | external-constructor-callback-or-unresolved |
| `render_google_file_part` | `"inlineData".to_owned` | [1580](../../src/request.rs#L1580) | receiver-type-required |
| `render_google_file_part` | `"fileData".to_owned` | [1585](../../src/request.rs#L1585) | receiver-type-required |
| `render_google_file_part` | `part.insert` | [1590](../../src/request.rs#L1590) | receiver-type-required |
| `render_google_file_part` | `"mediaResolution".to_owned` | [1591](../../src/request.rs#L1591) | receiver-type-required |
| `render_google_file_part` | `Value::Object` | [1595](../../src/request.rs#L1595) | external-constructor-callback-or-unresolved |
| `render_google_tool_result` | `required_text` | [1599](../../src/request.rs#L1599), [1600](../../src/request.rs#L1600) | [provider::request::required_text](../../src/request.rs#L2491) |
| `render_google_tool_result` | `Vec::new` | [1601](../../src/request.rs#L1601), [1636](../../src/request.rs#L1636) | external-constructor-callback-or-unresolved |
| `render_google_tool_result` | `block.get` | [1603](../../src/request.rs#L1603), [1626](../../src/request.rs#L1626) | receiver-type-required |
| `render_google_tool_result` | `items                 .as_array()                 .ok_or_else` | [1604](../../src/request.rs#L1604) | receiver-type-required |
| `render_google_tool_result` | `items                 .as_array` | [1604](../../src/request.rs#L1604) | receiver-type-required |
| `render_google_tool_result` | `invalid` | [1606](../../src/request.rs#L1606), [1621](../../src/request.rs#L1621), [1657](../../src/request.rs#L1657) | [provider::request::invalid](../../src/request.rs#L2527) |
| `render_google_tool_result` | `item.get("type").and_then` | [1608](../../src/request.rs#L1608) | receiver-type-required |
| `render_google_tool_result` | `item.get` | [1608](../../src/request.rs#L1608), [1615](../../src/request.rs#L1615), [1618](../../src/request.rs#L1618) | receiver-type-required |
| `render_google_tool_result` | `media_parts.push` | [1610](../../src/request.rs#L1610), [1613](../../src/request.rs#L1613), [1616](../../src/request.rs#L1616), [1619](../../src/request.rs#L1619), [1642](../../src/request.rs#L1642) | receiver-type-required |
| `render_google_tool_result` | `render_google_file_part` | [1610](../../src/request.rs#L1610), [1616](../../src/request.rs#L1616), [1642](../../src/request.rs#L1642) | [provider::request::render_google_file_part](../../src/request.rs#L1567) |
| `render_google_tool_result` | `item.get("mime").is_some` | [1615](../../src/request.rs#L1615) | receiver-type-required |
| `render_google_tool_result` | `item.get("inlineData").is_some` | [1618](../../src/request.rs#L1618) | receiver-type-required |
| `render_google_tool_result` | `item.get("fileData").is_some` | [1618](../../src/request.rs#L1618) | receiver-type-required |
| `render_google_tool_result` | `item.clone` | [1619](../../src/request.rs#L1619), [1644](../../src/request.rs#L1644) | receiver-type-required |
| `render_google_tool_result` | `Err` | [1621](../../src/request.rs#L1621), [1657](../../src/request.rs#L1657) | external-constructor-callback-or-unresolved |
| `render_google_tool_result` | `media_parts.is_empty` | [1627](../../src/request.rs#L1627), [1654](../../src/request.rs#L1654), [1664](../../src/request.rs#L1664) | receiver-type-required |
| `render_google_tool_result` | `result_value.and_then` | [1629](../../src/request.rs#L1629) | receiver-type-required |
| `render_google_tool_result` | `items.iter().any` | [1630](../../src/request.rs#L1630) | receiver-type-required |
| `render_google_tool_result` | `items.iter` | [1630](../../src/request.rs#L1630) | receiver-type-required |
| `render_google_tool_result` | `remaining.push` | [1644](../../src/request.rs#L1644) | receiver-type-required |
| `render_google_tool_result` | `remaining.is_empty` | [1647](../../src/request.rs#L1647) | receiver-type-required |
| `render_google_tool_result` | `google_function_response` | [1650](../../src/request.rs#L1650), [1653](../../src/request.rs#L1653) | [provider::request::google_function_response](../../src/request.rs#L1731) |
| `render_google_tool_result` | `Value::Array` | [1650](../../src/request.rs#L1650), [1665](../../src/request.rs#L1665) | external-constructor-callback-or-unresolved |
| `render_google_tool_result` | `result.clone` | [1653](../../src/request.rs#L1653) | receiver-type-required |
| `render_google_tool_result` | `serde_json::Map::from_iter` | [1659](../../src/request.rs#L1659) | external-constructor-callback-or-unresolved |
| `render_google_tool_result` | `"id".to_owned` | [1660](../../src/request.rs#L1660) | receiver-type-required |
| `render_google_tool_result` | `Value::String` | [1660](../../src/request.rs#L1660), [1661](../../src/request.rs#L1661) | external-constructor-callback-or-unresolved |
| `render_google_tool_result` | `"name".to_owned` | [1661](../../src/request.rs#L1661) | receiver-type-required |
| `render_google_tool_result` | `"response".to_owned` | [1662](../../src/request.rs#L1662) | receiver-type-required |
| `render_google_tool_result` | `function_response.insert` | [1665](../../src/request.rs#L1665) | receiver-type-required |
| `render_google_tool_result` | `"parts".to_owned` | [1665](../../src/request.rs#L1665) | receiver-type-required |
| `render_google_tool_result` | `Ok` | [1667](../../src/request.rs#L1667) | external-constructor-callback-or-unresolved |
| `render_google` | `Vec::new` | [1671](../../src/request.rs#L1671), [1678](../../src/request.rs#L1678), [1709](../../src/request.rs#L1709) | external-constructor-callback-or-unresolved |
| `render_google` | `sealed_fragment_value` | [1673](../../src/request.rs#L1673) | [provider::request::sealed_fragment_value](../../src/request.rs#L2418) |
| `render_google` | `contents.push` | [1674](../../src/request.rs#L1674), [1703](../../src/request.rs#L1703) | receiver-type-required |
| `render_google` | `item_role` | [1677](../../src/request.rs#L1677) | [provider::request::item_role](../../src/request.rs#L2400) |
| `render_google` | `item_content` | [1679](../../src/request.rs#L1679) | [provider::request::item_content](../../src/request.rs#L2477) |
| `render_google` | `block_type` | [1680](../../src/request.rs#L1680) | [provider::request::block_type](../../src/request.rs#L2484) |
| `render_google` | `parts.push` | [1682](../../src/request.rs#L1682), [1685](../../src/request.rs#L1685), [1693](../../src/request.rs#L1693), [1694](../../src/request.rs#L1694), [1699](../../src/request.rs#L1699) | receiver-type-required |
| `render_google` | `dialect.supports_reasoning_blocks` | [1684](../../src/request.rs#L1684) | receiver-type-required |
| `render_google` | `Err` | [1688](../../src/request.rs#L1688), [1700](../../src/request.rs#L1700) | external-constructor-callback-or-unresolved |
| `render_google` | `invalid` | [1688](../../src/request.rs#L1688), [1700](../../src/request.rs#L1700) | [provider::request::invalid](../../src/request.rs#L2527) |
| `render_google` | `render_google_file_part` | [1693](../../src/request.rs#L1693) | [provider::request::render_google_file_part](../../src/request.rs#L1567) |
| `render_google` | `render_google_tool_result` | [1699](../../src/request.rs#L1699) | [provider::request::render_google_tool_result](../../src/request.rs#L1598) |
| `render_google` | `merged.last().is_some_and` | [1711](../../src/request.rs#L1711) | receiver-type-required |
| `render_google` | `merged.last` | [1711](../../src/request.rs#L1711) | receiver-type-required |
| `render_google` | `merged.last_mut().unwrap()["parts"]                 .as_array_mut()                 .unwrap()                 .extend` | [1712](../../src/request.rs#L1712) | receiver-type-required |
| `render_google` | `merged.last_mut().unwrap()["parts"]                 .as_array_mut()                 .unwrap` | [1712](../../src/request.rs#L1712) | receiver-type-required |
| `render_google` | `merged.last_mut().unwrap()["parts"]                 .as_array_mut` | [1712](../../src/request.rs#L1712) | receiver-type-required |
| `render_google` | `merged.last_mut().unwrap` | [1712](../../src/request.rs#L1712) | receiver-type-required |
| `render_google` | `merged.last_mut` | [1712](../../src/request.rs#L1712) | receiver-type-required |
| `render_google` | `entry["parts"].as_array().unwrap().iter().cloned` | [1715](../../src/request.rs#L1715) | receiver-type-required |
| `render_google` | `entry["parts"].as_array().unwrap().iter` | [1715](../../src/request.rs#L1715) | receiver-type-required |
| `render_google` | `entry["parts"].as_array().unwrap` | [1715](../../src/request.rs#L1715) | receiver-type-required |
| `render_google` | `entry["parts"].as_array` | [1715](../../src/request.rs#L1715) | receiver-type-required |
| `render_google` | `merged.push` | [1717](../../src/request.rs#L1717) | receiver-type-required |
| `render_google` | `entry["parts"]                 .as_array_mut()                 .unwrap()                 .sort_by_key` | [1722](../../src/request.rs#L1722) | receiver-type-required |
| `render_google` | `entry["parts"]                 .as_array_mut()                 .unwrap` | [1722](../../src/request.rs#L1722) | receiver-type-required |
| `render_google` | `entry["parts"]                 .as_array_mut` | [1722](../../src/request.rs#L1722) | receiver-type-required |
| `render_google` | `part.get("functionResponse").is_none` | [1725](../../src/request.rs#L1725) | receiver-type-required |
| `render_google` | `part.get` | [1725](../../src/request.rs#L1725) | receiver-type-required |
| `render_google` | `Ok` | [1728](../../src/request.rs#L1728) | external-constructor-callback-or-unresolved |
| `google_function_response` | `result.is_object` | [1732](../../src/request.rs#L1732) | receiver-type-required |
| `render_interactions_file_part` | `required_text` | [1744](../../src/request.rs#L1744), [1769](../../src/request.rs#L1769) | [provider::request::required_text](../../src/request.rs#L2491) |
| `render_interactions_file_part` | `parse_media_resolution(block.get("media_resolution"))?.or` | [1746](../../src/request.rs#L1746) | receiver-type-required |
| `render_interactions_file_part` | `parse_media_resolution` | [1746](../../src/request.rs#L1746) | [provider::request::parse_media_resolution](../../src/request.rs#L782) |
| `render_interactions_file_part` | `block.get` | [1746](../../src/request.rs#L1746), [1757](../../src/request.rs#L1757) | receiver-type-required |
| `render_interactions_file_part` | `mime.starts_with` | [1747](../../src/request.rs#L1747) | receiver-type-required |
| `render_interactions_file_part` | `dialect.input_blocks().contains` | [1747](../../src/request.rs#L1747), [1749](../../src/request.rs#L1749) | receiver-type-required |
| `render_interactions_file_part` | `dialect.input_blocks` | [1747](../../src/request.rs#L1747), [1749](../../src/request.rs#L1749) | receiver-type-required |
| `render_interactions_file_part` | `Some` | [1748](../../src/request.rs#L1748), [1750](../../src/request.rs#L1750) | external-constructor-callback-or-unresolved |
| `render_interactions_file_part` | `Ok` | [1755](../../src/request.rs#L1755), [1776](../../src/request.rs#L1776) | external-constructor-callback-or-unresolved |
| `render_interactions_file_part` | `block.get("data").and_then` | [1757](../../src/request.rs#L1757) | receiver-type-required |
| `render_interactions_file_part` | `serde_json::Map::from_iter` | [1758](../../src/request.rs#L1758), [1764](../../src/request.rs#L1764) | external-constructor-callback-or-unresolved |
| `render_interactions_file_part` | `"data".to_owned` | [1759](../../src/request.rs#L1759) | receiver-type-required |
| `render_interactions_file_part` | `Value::String` | [1759](../../src/request.rs#L1759), [1760](../../src/request.rs#L1760), [1761](../../src/request.rs#L1761), [1765](../../src/request.rs#L1765), [1766](../../src/request.rs#L1766), [1769](../../src/request.rs#L1769) | external-constructor-callback-or-unresolved |
| `render_interactions_file_part` | `data.to_owned` | [1759](../../src/request.rs#L1759) | receiver-type-required |
| `render_interactions_file_part` | `"mime_type".to_owned` | [1760](../../src/request.rs#L1760), [1765](../../src/request.rs#L1765) | receiver-type-required |
| `render_interactions_file_part` | `"type".to_owned` | [1761](../../src/request.rs#L1761), [1766](../../src/request.rs#L1766) | receiver-type-required |
| `render_interactions_file_part` | `kind.to_owned` | [1761](../../src/request.rs#L1761), [1766](../../src/request.rs#L1766) | receiver-type-required |
| `render_interactions_file_part` | `"uri".to_owned` | [1768](../../src/request.rs#L1768) | receiver-type-required |
| `render_interactions_file_part` | `part.insert` | [1774](../../src/request.rs#L1774) | receiver-type-required |
| `render_interactions_file_part` | `"resolution".to_owned` | [1774](../../src/request.rs#L1774) | receiver-type-required |
| `render_interactions_file_part` | `Value::Object` | [1776](../../src/request.rs#L1776) | external-constructor-callback-or-unresolved |
| `render_interactions_tool_result` | `required_text` | [1784](../../src/request.rs#L1784), [1785](../../src/request.rs#L1785) | [provider::request::required_text](../../src/request.rs#L2491) |
| `render_interactions_tool_result` | `Vec::new` | [1786](../../src/request.rs#L1786), [1827](../../src/request.rs#L1827) | external-constructor-callback-or-unresolved |
| `render_interactions_tool_result` | `block.get` | [1788](../../src/request.rs#L1788), [1829](../../src/request.rs#L1829), [1857](../../src/request.rs#L1857) | receiver-type-required |
| `render_interactions_tool_result` | `items                 .as_array()                 .ok_or_else` | [1789](../../src/request.rs#L1789) | receiver-type-required |
| `render_interactions_tool_result` | `items                 .as_array` | [1789](../../src/request.rs#L1789) | receiver-type-required |
| `render_interactions_tool_result` | `invalid` | [1791](../../src/request.rs#L1791), [1822](../../src/request.rs#L1822), [1866](../../src/request.rs#L1866) | [provider::request::invalid](../../src/request.rs#L2527) |
| `render_interactions_tool_result` | `item.get("type").and_then` | [1793](../../src/request.rs#L1793), [1838](../../src/request.rs#L1838) | receiver-type-required |
| `render_interactions_tool_result` | `item.get` | [1793](../../src/request.rs#L1793), [1794](../../src/request.rs#L1794), [1801](../../src/request.rs#L1801), [1815](../../src/request.rs#L1815), [1838](../../src/request.rs#L1838) | receiver-type-required |
| `render_interactions_tool_result` | `item.get("mime").is_some` | [1794](../../src/request.rs#L1794), [1815](../../src/request.rs#L1815) | receiver-type-required |
| `render_interactions_tool_result` | `extra_items.push` | [1795](../../src/request.rs#L1795), [1809](../../src/request.rs#L1809), [1816](../../src/request.rs#L1816) | receiver-type-required |
| `render_interactions_tool_result` | `render_interactions_file_part` | [1795](../../src/request.rs#L1795), [1816](../../src/request.rs#L1816), [1840](../../src/request.rs#L1840) | [provider::request::render_interactions_file_part](../../src/request.rs#L1739) |
| `render_interactions_tool_result` | `item.get("mime_type").is_some` | [1801](../../src/request.rs#L1801) | receiver-type-required |
| `render_interactions_tool_result` | `item.clone` | [1802](../../src/request.rs#L1802) | receiver-type-required |
| `render_interactions_tool_result` | `cloned.get("resolution").is_none` | [1803](../../src/request.rs#L1803) | receiver-type-required |
| `render_interactions_tool_result` | `cloned.get` | [1803](../../src/request.rs#L1803) | receiver-type-required |
| `render_interactions_tool_result` | `cloned.as_object_mut` | [1805](../../src/request.rs#L1805) | receiver-type-required |
| `render_interactions_tool_result` | `obj.insert` | [1807](../../src/request.rs#L1807) | receiver-type-required |
| `render_interactions_tool_result` | `"resolution".to_owned` | [1807](../../src/request.rs#L1807) | receiver-type-required |
| `render_interactions_tool_result` | `extra_items                             .push` | [1812](../../src/request.rs#L1812) | receiver-type-required |
| `render_interactions_tool_result` | `Err` | [1822](../../src/request.rs#L1822), [1866](../../src/request.rs#L1866) | external-constructor-callback-or-unresolved |
| `render_interactions_tool_result` | `extra_items.is_empty` | [1828](../../src/request.rs#L1828) | receiver-type-required |
| `render_interactions_tool_result` | `block.get("result").and_then` | [1829](../../src/request.rs#L1829) | receiver-type-required |
| `render_interactions_tool_result` | `items.iter().any` | [1830](../../src/request.rs#L1830) | receiver-type-required |
| `render_interactions_tool_result` | `items.iter` | [1830](../../src/request.rs#L1830) | receiver-type-required |
| `render_interactions_tool_result` | `result_items.push` | [1840](../../src/request.rs#L1840), [1850](../../src/request.rs#L1850), [1858](../../src/request.rs#L1858) | receiver-type-required |
| `render_interactions_tool_result` | `result_items                         .push` | [1847](../../src/request.rs#L1847) | receiver-type-required |
| `render_interactions_tool_result` | `block.get("result").is_some` | [1857](../../src/request.rs#L1857) | receiver-type-required |
| `render_interactions_tool_result` | `result_items.extend` | [1863](../../src/request.rs#L1863) | receiver-type-required |
| `render_interactions_tool_result` | `result_items.is_empty` | [1865](../../src/request.rs#L1865) | receiver-type-required |
| `render_interactions_tool_result` | `Ok` | [1868](../../src/request.rs#L1868) | external-constructor-callback-or-unresolved |
| `render_interactions` | `Vec::new` | [1891](../../src/request.rs#L1891) | external-constructor-callback-or-unresolved |
| `render_interactions` | `sealed_fragments` | [1893](../../src/request.rs#L1893) | [provider::request::sealed_fragments](../../src/request.rs#L2407) |
| `render_interactions` | `steps.extend` | [1894](../../src/request.rs#L1894) | receiver-type-required |
| `render_interactions` | `item_role` | [1897](../../src/request.rs#L1897) | [provider::request::item_role](../../src/request.rs#L2400) |
| `render_interactions` | `item_content` | [1898](../../src/request.rs#L1898) | [provider::request::item_content](../../src/request.rs#L2477) |
| `render_interactions` | `block_type` | [1899](../../src/request.rs#L1899) | [provider::request::block_type](../../src/request.rs#L2484) |
| `render_interactions` | `steps.push` | [1902](../../src/request.rs#L1902), [1906](../../src/request.rs#L1906), [1910](../../src/request.rs#L1910), [1920](../../src/request.rs#L1920), [1924](../../src/request.rs#L1924), [1932](../../src/request.rs#L1932) | receiver-type-required |
| `render_interactions` | `dialect.supports_reasoning_blocks` | [1910](../../src/request.rs#L1910) | receiver-type-required |
| `render_interactions` | `Err` | [1915](../../src/request.rs#L1915), [1937](../../src/request.rs#L1937), [1953](../../src/request.rs#L1953) | external-constructor-callback-or-unresolved |
| `render_interactions` | `invalid` | [1915](../../src/request.rs#L1915), [1937](../../src/request.rs#L1937), [1953](../../src/request.rs#L1953) | [provider::request::invalid](../../src/request.rs#L2527) |
| `render_interactions` | `render_interactions_tool_result` | [1932](../../src/request.rs#L1932) | [provider::request::render_interactions_tool_result](../../src/request.rs#L1779) |
| `render_interactions` | `steps             .iter()             .filter(&#124;step&#124; step["type"] == "function_call")             .map(&#124;step&#124; required_text(step, "id"))             .collect::<Result<std::collections::BTreeSet<_>, _>>` | [1942](../../src/request.rs#L1942) | receiver-type-required |
| `render_interactions` | `steps             .iter()             .filter(&#124;step&#124; step["type"] == "function_call")             .map` | [1942](../../src/request.rs#L1942) | receiver-type-required |
| `render_interactions` | `steps             .iter()             .filter` | [1942](../../src/request.rs#L1942), [1947](../../src/request.rs#L1947) | receiver-type-required |
| `render_interactions` | `steps             .iter` | [1942](../../src/request.rs#L1942), [1947](../../src/request.rs#L1947) | receiver-type-required |
| `render_interactions` | `required_text` | [1945](../../src/request.rs#L1945), [1950](../../src/request.rs#L1950) | [provider::request::required_text](../../src/request.rs#L2491) |
| `render_interactions` | `steps             .iter()             .filter(&#124;step&#124; step["type"] == "function_result")             .map(&#124;step&#124; required_text(step, "call_id"))             .collect::<Result<std::collections::BTreeSet<_>, _>>` | [1947](../../src/request.rs#L1947) | receiver-type-required |
| `render_interactions` | `steps             .iter()             .filter(&#124;step&#124; step["type"] == "function_result")             .map` | [1947](../../src/request.rs#L1947) | receiver-type-required |
| `render_interactions` | `step["type"].as_str` | [1958](../../src/request.rs#L1958) | receiver-type-required |
| `render_interactions` | `Ok` | [1979](../../src/request.rs#L1979) | external-constructor-callback-or-unresolved |
| `render_tools` | `dialect.family` | [1983](../../src/request.rs#L1983) | receiver-type-required |
| `render_tools` | `tools         .as_array()         .ok_or_else` | [1984](../../src/request.rs#L1984) | receiver-type-required |
| `render_tools` | `tools         .as_array` | [1984](../../src/request.rs#L1984) | receiver-type-required |
| `render_tools` | `invalid` | [1986](../../src/request.rs#L1986) | [provider::request::invalid](../../src/request.rs#L2527) |
| `render_tools` | `Vec::new` | [1987](../../src/request.rs#L1987) | external-constructor-callback-or-unresolved |
| `render_tools` | `required_text` | [1989](../../src/request.rs#L1989), [1990](../../src/request.rs#L1990) | [provider::request::required_text](../../src/request.rs#L2491) |
| `render_tools` | `normalize_tool_parameters` | [1991](../../src/request.rs#L1991) | [provider::request::normalize_tool_parameters](../../src/request.rs#L2032) |
| `render_tools` | `required_value` | [1991](../../src/request.rs#L1991) | [provider::request::required_value](../../src/request.rs#L2500) |
| `render_tools` | `kimi_nullable_constraints` | [1993](../../src/request.rs#L1993) | [provider::request::kimi_nullable_constraints](../../src/request.rs#L2127) |
| `render_tools` | `validate_tool_schema` | [1997](../../src/request.rs#L1997) | [provider::request::validate_tool_schema](../../src/request.rs#L2357) |
| `render_tools` | `contains_composition_constraints` | [2001](../../src/request.rs#L2001) | [provider::request::contains_composition_constraints](../../src/request.rs#L2244) |
| `render_tools` | `contains_non_strict_object` | [2002](../../src/request.rs#L2002) | [provider::request::contains_non_strict_object](../../src/request.rs#L2259) |
| `render_tools` | `rendered.push` | [2003](../../src/request.rs#L2003) | receiver-type-required |
| `render_tools` | `anthropic_strict_subset` | [2009](../../src/request.rs#L2009) | [provider::request::anthropic_strict_subset](../../src/request.rs#L2061) |
| `render_tools` | `Ok` | [2020](../../src/request.rs#L2020) | external-constructor-callback-or-unresolved |
| `render_tools` | `rendered.is_empty` | [2021](../../src/request.rs#L2021) | receiver-type-required |
| `render_tools` | `Value::Array` | [2024](../../src/request.rs#L2024) | external-constructor-callback-or-unresolved |
| `normalize_tool_parameters` | `schema.remove` | [2036](../../src/request.rs#L2036), [2037](../../src/request.rs#L2037) | receiver-type-required |
| `normalize_tool_parameters` | `schema.entry("properties").or_insert_with` | [2038](../../src/request.rs#L2038) | receiver-type-required |
| `normalize_tool_parameters` | `schema.entry` | [2038](../../src/request.rs#L2038), [2039](../../src/request.rs#L2039) | receiver-type-required |
| `normalize_tool_parameters` | `schema.entry("required").or_insert_with` | [2039](../../src/request.rs#L2039) | receiver-type-required |
| `normalize_tool_parameters` | `Value::Object` | [2040](../../src/request.rs#L2040) | external-constructor-callback-or-unresolved |
| `anthropic_strict_subset` | `items.iter().all` | [2063](../../src/request.rs#L2063) | receiver-type-required |
| `anthropic_strict_subset` | `items.iter` | [2063](../../src/request.rs#L2063) | receiver-type-required |
| `anthropic_strict_subset` | `object                 .keys()                 .any` | [2065](../../src/request.rs#L2065) | receiver-type-required |
| `anthropic_strict_subset` | `object                 .keys` | [2065](../../src/request.rs#L2065) | receiver-type-required |
| `anthropic_strict_subset` | `ANTHROPIC_STRICT_UNSUPPORTED.contains` | [2067](../../src/request.rs#L2067) | receiver-type-required |
| `anthropic_strict_subset` | `key.as_str` | [2067](../../src/request.rs#L2067), [2071](../../src/request.rs#L2071) | receiver-type-required |
| `anthropic_strict_subset` | `object.iter().all` | [2071](../../src/request.rs#L2071) | receiver-type-required |
| `anthropic_strict_subset` | `object.iter` | [2071](../../src/request.rs#L2071) | receiver-type-required |
| `anthropic_strict_subset` | `value                     .as_object()                     .is_none_or` | [2074](../../src/request.rs#L2074) | receiver-type-required |
| `anthropic_strict_subset` | `value                     .as_object` | [2074](../../src/request.rs#L2074) | receiver-type-required |
| `anthropic_strict_subset` | `members.values().all` | [2076](../../src/request.rs#L2076) | receiver-type-required |
| `anthropic_strict_subset` | `members.values` | [2076](../../src/request.rs#L2076) | receiver-type-required |
| `anthropic_strict_subset` | `anthropic_strict_subset` | [2077](../../src/request.rs#L2077) | [provider::request::anthropic_strict_subset](../../src/request.rs#L2061) |
| `anthropic_root_conditional` | `schema.as_object_mut` | [2089](../../src/request.rs#L2089) | receiver-type-required |
| `anthropic_root_conditional` | `root         .get("allOf")         .and_then(Value::as_array)         .filter(&#124;branches&#124; branches.len() == 1)         .and_then(&#124;branches&#124; branches[0].as_object())         .filter(&#124;branch&#124; {             branch.contains_key("if")                 && branch.contains_key("then")                 && branch                     .keys()                     .all(&#124;key&#124; matches!(key.as_str(), "if" &#124; "then" &#124; "else"))                 && ["if", "then", "else"]                     .iter()                     .all(&#124;key&#124; !root.contains_key(*key))         })         .cloned` | [2092](../../src/request.rs#L2092) | receiver-type-required |
| `anthropic_root_conditional` | `root         .get("allOf")         .and_then(Value::as_array)         .filter(&#124;branches&#124; branches.len() == 1)         .and_then(&#124;branches&#124; branches[0].as_object())         .filter` | [2092](../../src/request.rs#L2092) | receiver-type-required |
| `anthropic_root_conditional` | `root         .get("allOf")         .and_then(Value::as_array)         .filter(&#124;branches&#124; branches.len() == 1)         .and_then` | [2092](../../src/request.rs#L2092) | receiver-type-required |
| `anthropic_root_conditional` | `root         .get("allOf")         .and_then(Value::as_array)         .filter` | [2092](../../src/request.rs#L2092) | receiver-type-required |
| `anthropic_root_conditional` | `root         .get("allOf")         .and_then` | [2092](../../src/request.rs#L2092) | receiver-type-required |
| `anthropic_root_conditional` | `root         .get` | [2092](../../src/request.rs#L2092) | receiver-type-required |
| `anthropic_root_conditional` | `branches.len` | [2095](../../src/request.rs#L2095) | receiver-type-required |
| `anthropic_root_conditional` | `branches[0].as_object` | [2096](../../src/request.rs#L2096) | receiver-type-required |
| `anthropic_root_conditional` | `branch.contains_key` | [2098](../../src/request.rs#L2098), [2099](../../src/request.rs#L2099) | receiver-type-required |
| `anthropic_root_conditional` | `branch                     .keys()                     .all` | [2100](../../src/request.rs#L2100) | receiver-type-required |
| `anthropic_root_conditional` | `branch                     .keys` | [2100](../../src/request.rs#L2100) | receiver-type-required |
| `anthropic_root_conditional` | `["if", "then", "else"]                     .iter()                     .all` | [2103](../../src/request.rs#L2103) | receiver-type-required |
| `anthropic_root_conditional` | `["if", "then", "else"]                     .iter` | [2103](../../src/request.rs#L2103) | receiver-type-required |
| `anthropic_root_conditional` | `root.contains_key` | [2105](../../src/request.rs#L2105), [2113](../../src/request.rs#L2113) | receiver-type-required |
| `anthropic_root_conditional` | `root.remove` | [2109](../../src/request.rs#L2109), [2117](../../src/request.rs#L2117) | receiver-type-required |
| `anthropic_root_conditional` | `root.extend` | [2110](../../src/request.rs#L2110) | receiver-type-required |
| `anthropic_root_conditional` | `["allOf", "oneOf", "anyOf"]         .iter()         .any` | [2111](../../src/request.rs#L2111) | receiver-type-required |
| `anthropic_root_conditional` | `["allOf", "oneOf", "anyOf"]         .iter` | [2111](../../src/request.rs#L2111) | receiver-type-required |
| `anthropic_root_conditional` | `serde_json::Map::new` | [2115](../../src/request.rs#L2115) | external-constructor-callback-or-unresolved |
| `anthropic_root_conditional` | `constraints.insert` | [2118](../../src/request.rs#L2118) | receiver-type-required |
| `anthropic_root_conditional` | `key.to_owned` | [2118](../../src/request.rs#L2118) | receiver-type-required |
| `anthropic_root_conditional` | `root.insert` | [2121](../../src/request.rs#L2121), [2122](../../src/request.rs#L2122) | receiver-type-required |
| `anthropic_root_conditional` | `"if".to_owned` | [2121](../../src/request.rs#L2121) | receiver-type-required |
| `anthropic_root_conditional` | `"then".to_owned` | [2122](../../src/request.rs#L2122) | receiver-type-required |
| `anthropic_root_conditional` | `Value::Object` | [2122](../../src/request.rs#L2122) | external-constructor-callback-or-unresolved |
| `kimi_nullable_constraints` | `kimi_nullable_constraints` | [2131](../../src/request.rs#L2131), [2136](../../src/request.rs#L2136) | [provider::request::kimi_nullable_constraints](../../src/request.rs#L2127) |
| `kimi_nullable_constraints` | `item.take` | [2131](../../src/request.rs#L2131) | receiver-type-required |
| `kimi_nullable_constraints` | `object.values_mut` | [2135](../../src/request.rs#L2135) | receiver-type-required |
| `kimi_nullable_constraints` | `child.take` | [2136](../../src/request.rs#L2136) | receiver-type-required |
| `kimi_nullable_constraints` | `object                 .get("type")                 .and_then(Value::as_array)                 .filter(&#124;types&#124; types.len() == 2 && types.iter().any(&#124;t&#124; t == "null"))                 .and_then(&#124;types&#124; types.iter().find(&#124;t&#124; *t != "null"))                 .and_then(Value::as_str)                 .map` | [2138](../../src/request.rs#L2138) | receiver-type-required |
| `kimi_nullable_constraints` | `object                 .get("type")                 .and_then(Value::as_array)                 .filter(&#124;types&#124; types.len() == 2 && types.iter().any(&#124;t&#124; t == "null"))                 .and_then(&#124;types&#124; types.iter().find(&#124;t&#124; *t != "null"))                 .and_then` | [2138](../../src/request.rs#L2138) | receiver-type-required |
| `kimi_nullable_constraints` | `object                 .get("type")                 .and_then(Value::as_array)                 .filter(&#124;types&#124; types.len() == 2 && types.iter().any(&#124;t&#124; t == "null"))                 .and_then` | [2138](../../src/request.rs#L2138) | receiver-type-required |
| `kimi_nullable_constraints` | `object                 .get("type")                 .and_then(Value::as_array)                 .filter` | [2138](../../src/request.rs#L2138) | receiver-type-required |
| `kimi_nullable_constraints` | `object                 .get("type")                 .and_then` | [2138](../../src/request.rs#L2138) | receiver-type-required |
| `kimi_nullable_constraints` | `object                 .get` | [2138](../../src/request.rs#L2138) | receiver-type-required |
| `kimi_nullable_constraints` | `types.len` | [2141](../../src/request.rs#L2141) | receiver-type-required |
| `kimi_nullable_constraints` | `types.iter().any` | [2141](../../src/request.rs#L2141) | receiver-type-required |
| `kimi_nullable_constraints` | `types.iter` | [2141](../../src/request.rs#L2141), [2142](../../src/request.rs#L2142) | receiver-type-required |
| `kimi_nullable_constraints` | `types.iter().find` | [2142](../../src/request.rs#L2142) | receiver-type-required |
| `kimi_nullable_constraints` | `concrete.as_deref` | [2145](../../src/request.rs#L2145) | receiver-type-required |
| `kimi_nullable_constraints` | `keys.iter().any` | [2175](../../src/request.rs#L2175) | receiver-type-required |
| `kimi_nullable_constraints` | `keys.iter` | [2175](../../src/request.rs#L2175) | receiver-type-required |
| `kimi_nullable_constraints` | `object.contains_key` | [2175](../../src/request.rs#L2175), [2176](../../src/request.rs#L2176) | receiver-type-required |
| `kimi_nullable_constraints` | `Err` | [2177](../../src/request.rs#L2177) | external-constructor-callback-or-unresolved |
| `kimi_nullable_constraints` | `invalid` | [2177](../../src/request.rs#L2177) | [provider::request::invalid](../../src/request.rs#L2527) |
| `kimi_nullable_constraints` | `serde_json::Map::new` | [2181](../../src/request.rs#L2181) | external-constructor-callback-or-unresolved |
| `kimi_nullable_constraints` | `branch.insert` | [2182](../../src/request.rs#L2182), [2185](../../src/request.rs#L2185) | receiver-type-required |
| `kimi_nullable_constraints` | `"type".into` | [2182](../../src/request.rs#L2182) | receiver-type-required |
| `kimi_nullable_constraints` | `object.remove` | [2184](../../src/request.rs#L2184), [2188](../../src/request.rs#L2188) | receiver-type-required |
| `kimi_nullable_constraints` | `(*key).into` | [2185](../../src/request.rs#L2185) | receiver-type-required |
| `kimi_nullable_constraints` | `object.insert` | [2189](../../src/request.rs#L2189) | receiver-type-required |
| `kimi_nullable_constraints` | `"anyOf".into` | [2189](../../src/request.rs#L2189) | receiver-type-required |
| `kimi_nullable_constraints` | `Ok` | [2194](../../src/request.rs#L2194) | external-constructor-callback-or-unresolved |
| `kimi_nullable_bounds_preserve_null_enum_and_reject_composition_collision` | `kimi_nullable_constraints(input).unwrap` | [2204](../../src/request.rs#L2204) | receiver-type-required |
| `kimi_nullable_bounds_preserve_null_enum_and_reject_composition_collision` | `kimi_nullable_constraints` | [2204](../../src/request.rs#L2204) | external-constructor-callback-or-unresolved |
| `only_isolated_single_conditional_is_hoisted_without_losing_constraints` | `anthropic_root_conditional` | [2224](../../src/request.rs#L2224), [2238](../../src/request.rs#L2238) | external-constructor-callback-or-unresolved |
| `only_isolated_single_conditional_is_hoisted_without_losing_constraints` | `schema.clone` | [2224](../../src/request.rs#L2224) | receiver-type-required |
| `only_isolated_single_conditional_is_hoisted_without_losing_constraints` | `unsafe_schema.clone` | [2238](../../src/request.rs#L2238) | receiver-type-required |
| `contains_composition_constraints` | `object.iter().any` | [2246](../../src/request.rs#L2246) | receiver-type-required |
| `contains_composition_constraints` | `object.iter` | [2246](../../src/request.rs#L2246) | receiver-type-required |
| `contains_composition_constraints` | `contains_composition_constraints` | [2250](../../src/request.rs#L2250) | [provider::request::contains_composition_constraints](../../src/request.rs#L2244) |
| `contains_composition_constraints` | `values.iter().any` | [2252](../../src/request.rs#L2252) | receiver-type-required |
| `contains_composition_constraints` | `values.iter` | [2252](../../src/request.rs#L2252) | receiver-type-required |
| `contains_non_strict_object` | `object.get("type").and_then` | [2262](../../src/request.rs#L2262) | receiver-type-required |
| `contains_non_strict_object` | `object.get` | [2262](../../src/request.rs#L2262), [2265](../../src/request.rs#L2265), [2266](../../src/request.rs#L2266), [2267](../../src/request.rs#L2267) | receiver-type-required |
| `contains_non_strict_object` | `Some` | [2262](../../src/request.rs#L2262), [2267](../../src/request.rs#L2267), [2275](../../src/request.rs#L2275) | external-constructor-callback-or-unresolved |
| `contains_non_strict_object` | `object.contains_key` | [2263](../../src/request.rs#L2263) | receiver-type-required |
| `contains_non_strict_object` | `object.get("properties").and_then` | [2265](../../src/request.rs#L2265) | receiver-type-required |
| `contains_non_strict_object` | `object.get("required").and_then` | [2266](../../src/request.rs#L2266) | receiver-type-required |
| `contains_non_strict_object` | `Value::Bool` | [2267](../../src/request.rs#L2267) | external-constructor-callback-or-unresolved |
| `contains_non_strict_object` | `properties                         .zip(required)                         .is_none_or` | [2268](../../src/request.rs#L2268) | receiver-type-required |
| `contains_non_strict_object` | `properties                         .zip` | [2268](../../src/request.rs#L2268) | receiver-type-required |
| `contains_non_strict_object` | `properties.len` | [2271](../../src/request.rs#L2271) | receiver-type-required |
| `contains_non_strict_object` | `required.len` | [2271](../../src/request.rs#L2271) | receiver-type-required |
| `contains_non_strict_object` | `properties.keys().any` | [2272](../../src/request.rs#L2272) | receiver-type-required |
| `contains_non_strict_object` | `properties.keys` | [2272](../../src/request.rs#L2272) | receiver-type-required |
| `contains_non_strict_object` | `required                                         .iter()                                         .any` | [2273](../../src/request.rs#L2273) | receiver-type-required |
| `contains_non_strict_object` | `required                                         .iter` | [2273](../../src/request.rs#L2273) | receiver-type-required |
| `contains_non_strict_object` | `value.as_str` | [2275](../../src/request.rs#L2275) | receiver-type-required |
| `contains_non_strict_object` | `key.as_str` | [2275](../../src/request.rs#L2275) | receiver-type-required |
| `contains_non_strict_object` | `object.values().any` | [2282](../../src/request.rs#L2282) | receiver-type-required |
| `contains_non_strict_object` | `object.values` | [2282](../../src/request.rs#L2282) | receiver-type-required |
| `contains_non_strict_object` | `values.iter().any` | [2284](../../src/request.rs#L2284) | receiver-type-required |
| `contains_non_strict_object` | `values.iter` | [2284](../../src/request.rs#L2284) | receiver-type-required |
| `mcp_schema_metadata_and_omitted_empty_required_render_without_losing_constraints` | `render_tools(             DialectId::OpenaiResponsesV1,             &json!([{"name":"mcp__fixture__get_capabilities","description":"Inspect",                 "parameters":schema}]),         )         .expect` | [2301](../../src/request.rs#L2301) | receiver-type-required |
| `mcp_schema_metadata_and_omitted_empty_required_render_without_losing_constraints` | `render_tools` | [2301](../../src/request.rs#L2301) | external-constructor-callback-or-unresolved |
| `unique_items_in_nullable_array_preserves_constraints_without_strict_mode` | `render_tools(                 dialect,                 &json!([{"name":"ask_user_questions","description":"ask","parameters":parameters}]),             )             .unwrap` | [2320](../../src/request.rs#L2320) | receiver-type-required |
| `unique_items_in_nullable_array_preserves_constraints_without_strict_mode` | `render_tools` | [2320](../../src/request.rs#L2320) | external-constructor-callback-or-unresolved |
| `unique_items_in_nullable_array_preserves_constraints_without_strict_mode` | `rendered[0].get("function").unwrap_or` | [2325](../../src/request.rs#L2325) | receiver-type-required |
| `unique_items_in_nullable_array_preserves_constraints_without_strict_mode` | `rendered[0].get` | [2325](../../src/request.rs#L2325) | receiver-type-required |
| `optional_fields_keep_their_schema_and_disable_strict_mode` | `render_tools(                 dialect,                 &json!([{"name":"context_get","description":"read", "parameters":optional}]),             )             .unwrap` | [2337](../../src/request.rs#L2337) | receiver-type-required |
| `optional_fields_keep_their_schema_and_disable_strict_mode` | `render_tools` | [2337](../../src/request.rs#L2337) | external-constructor-callback-or-unresolved |
| `optional_fields_keep_their_schema_and_disable_strict_mode` | `rendered[0].get("function").unwrap_or` | [2342](../../src/request.rs#L2342) | receiver-type-required |
| `optional_fields_keep_their_schema_and_disable_strict_mode` | `rendered[0].get` | [2342](../../src/request.rs#L2342) | receiver-type-required |
| `optional_fields_keep_their_schema_and_disable_strict_mode` | `optional.clone` | [2349](../../src/request.rs#L2349) | receiver-type-required |
| `validate_tool_schema` | `schema         .as_object()         .ok_or_else` | [2358](../../src/request.rs#L2358) | receiver-type-required |
| `validate_tool_schema` | `schema         .as_object` | [2358](../../src/request.rs#L2358) | receiver-type-required |
| `validate_tool_schema` | `invalid` | [2360](../../src/request.rs#L2360), [2362](../../src/request.rs#L2362), [2367](../../src/request.rs#L2367), [2371](../../src/request.rs#L2371), [2376](../../src/request.rs#L2376), [2386](../../src/request.rs#L2386), [2393](../../src/request.rs#L2393) | [provider::request::invalid](../../src/request.rs#L2527) |
| `validate_tool_schema` | `object.get("type").and_then` | [2361](../../src/request.rs#L2361) | receiver-type-required |
| `validate_tool_schema` | `object.get` | [2361](../../src/request.rs#L2361), [2388](../../src/request.rs#L2388) | receiver-type-required |
| `validate_tool_schema` | `Some` | [2361](../../src/request.rs#L2361) | external-constructor-callback-or-unresolved |
| `validate_tool_schema` | `Err` | [2362](../../src/request.rs#L2362), [2376](../../src/request.rs#L2376), [2386](../../src/request.rs#L2386), [2393](../../src/request.rs#L2393) | external-constructor-callback-or-unresolved |
| `validate_tool_schema` | `object         .get("properties")         .and_then(Value::as_object)         .ok_or_else` | [2364](../../src/request.rs#L2364) | receiver-type-required |
| `validate_tool_schema` | `object         .get("properties")         .and_then` | [2364](../../src/request.rs#L2364) | receiver-type-required |
| `validate_tool_schema` | `object         .get` | [2364](../../src/request.rs#L2364), [2368](../../src/request.rs#L2368) | receiver-type-required |
| `validate_tool_schema` | `object         .get("required")         .and_then(Value::as_array)         .ok_or_else` | [2368](../../src/request.rs#L2368) | receiver-type-required |
| `validate_tool_schema` | `object         .get("required")         .and_then` | [2368](../../src/request.rs#L2368) | receiver-type-required |
| `validate_tool_schema` | `required.iter().any` | [2372](../../src/request.rs#L2372) | receiver-type-required |
| `validate_tool_schema` | `required.iter` | [2372](../../src/request.rs#L2372) | receiver-type-required |
| `validate_tool_schema` | `name.as_str()             .is_none_or` | [2373](../../src/request.rs#L2373) | receiver-type-required |
| `validate_tool_schema` | `name.as_str` | [2373](../../src/request.rs#L2373) | receiver-type-required |
| `validate_tool_schema` | `name.is_empty` | [2374](../../src/request.rs#L2374) | receiver-type-required |
| `validate_tool_schema` | `properties.contains_key` | [2374](../../src/request.rs#L2374) | receiver-type-required |
| `validate_tool_schema` | `object.keys().any` | [2380](../../src/request.rs#L2380) | receiver-type-required |
| `validate_tool_schema` | `object.keys` | [2380](../../src/request.rs#L2380) | receiver-type-required |
| `validate_tool_schema` | `rules             .as_array()             .is_some_and` | [2389](../../src/request.rs#L2389) | receiver-type-required |
| `validate_tool_schema` | `rules             .as_array` | [2389](../../src/request.rs#L2389) | receiver-type-required |
| `validate_tool_schema` | `rules.is_empty` | [2391](../../src/request.rs#L2391) | receiver-type-required |
| `validate_tool_schema` | `rules.iter().all` | [2391](../../src/request.rs#L2391) | receiver-type-required |
| `validate_tool_schema` | `rules.iter` | [2391](../../src/request.rs#L2391) | receiver-type-required |
| `validate_tool_schema` | `Ok` | [2397](../../src/request.rs#L2397) | external-constructor-callback-or-unresolved |
| `item_role` | `item.get("role")         .and_then(Value::as_str)         .filter(&#124;role&#124; matches!(*role, "user" &#124; "assistant" &#124; "tool"))         .ok_or_else` | [2401](../../src/request.rs#L2401) | receiver-type-required |
| `item_role` | `item.get("role")         .and_then(Value::as_str)         .filter` | [2401](../../src/request.rs#L2401) | receiver-type-required |
| `item_role` | `item.get("role")         .and_then` | [2401](../../src/request.rs#L2401) | receiver-type-required |
| `item_role` | `item.get` | [2401](../../src/request.rs#L2401) | receiver-type-required |
| `item_role` | `invalid` | [2404](../../src/request.rs#L2404) | [provider::request::invalid](../../src/request.rs#L2527) |
| `sealed_fragments` | `sealed_fragment_value` | [2408](../../src/request.rs#L2408) | [provider::request::sealed_fragment_value](../../src/request.rs#L2418) |
| `sealed_fragments` | `Ok` | [2409](../../src/request.rs#L2409) | external-constructor-callback-or-unresolved |
| `sealed_fragments` | `value         .as_array()         .cloned()         .map(Some)         .ok_or_else` | [2411](../../src/request.rs#L2411) | receiver-type-required |
| `sealed_fragments` | `value         .as_array()         .cloned()         .map` | [2411](../../src/request.rs#L2411) | receiver-type-required |
| `sealed_fragments` | `value         .as_array()         .cloned` | [2411](../../src/request.rs#L2411) | receiver-type-required |
| `sealed_fragments` | `value         .as_array` | [2411](../../src/request.rs#L2411) | receiver-type-required |
| `sealed_fragments` | `invalid` | [2415](../../src/request.rs#L2415) | [provider::request::invalid](../../src/request.rs#L2527) |
| `sealed_fragment_value` | `item.get("role").and_then` | [2419](../../src/request.rs#L2419) | receiver-type-required |
| `sealed_fragment_value` | `item.get` | [2419](../../src/request.rs#L2419), [2422](../../src/request.rs#L2422), [2425](../../src/request.rs#L2425) | receiver-type-required |
| `sealed_fragment_value` | `Some` | [2419](../../src/request.rs#L2419), [2422](../../src/request.rs#L2422) | external-constructor-callback-or-unresolved |
| `sealed_fragment_value` | `Ok` | [2420](../../src/request.rs#L2420) | external-constructor-callback-or-unresolved |
| `sealed_fragment_value` | `item.get("adapter").and_then` | [2422](../../src/request.rs#L2422) | receiver-type-required |
| `sealed_fragment_value` | `dialect.as_str` | [2422](../../src/request.rs#L2422) | receiver-type-required |
| `sealed_fragment_value` | `Err` | [2423](../../src/request.rs#L2423) | external-constructor-callback-or-unresolved |
| `sealed_fragment_value` | `invalid` | [2423](../../src/request.rs#L2423), [2428](../../src/request.rs#L2428) | [provider::request::invalid](../../src/request.rs#L2527) |
| `sealed_fragment_value` | `item.get("fragments")         .cloned()         .map(Some)         .ok_or_else` | [2425](../../src/request.rs#L2425) | receiver-type-required |
| `sealed_fragment_value` | `item.get("fragments")         .cloned()         .map` | [2425](../../src/request.rs#L2425) | receiver-type-required |
| `sealed_fragment_value` | `item.get("fragments")         .cloned` | [2425](../../src/request.rs#L2425) | receiver-type-required |
| `degraded_file_text` | `required_text` | [2442](../../src/request.rs#L2442), [2449](../../src/request.rs#L2449), [2451](../../src/request.rs#L2451) | [provider::request::required_text](../../src/request.rs#L2491) |
| `degraded_file_text` | `mime.starts_with` | [2443](../../src/request.rs#L2443) | receiver-type-required |
| `degraded_file_text` | `Err` | [2444](../../src/request.rs#L2444) | external-constructor-callback-or-unresolved |
| `degraded_file_text` | `invalid` | [2444](../../src/request.rs#L2444), [2452](../../src/request.rs#L2452) | [provider::request::invalid](../../src/request.rs#L2527) |
| `degraded_file_text` | `required_text(block, "name").unwrap_or_else` | [2449](../../src/request.rs#L2449) | receiver-type-required |
| `degraded_file_text` | `"attachment".to_owned` | [2449](../../src/request.rs#L2449) | receiver-type-required |
| `degraded_file_text` | `base64::engine::general_purpose::STANDARD         .decode(required_text(block, "data")?)         .map_err` | [2450](../../src/request.rs#L2450) | receiver-type-required |
| `degraded_file_text` | `base64::engine::general_purpose::STANDARD         .decode` | [2450](../../src/request.rs#L2450) | receiver-type-required |
| `degraded_file_text` | `block         .get("bytes")         .and_then(Value::as_u64)         .unwrap_or` | [2453](../../src/request.rs#L2453) | receiver-type-required |
| `degraded_file_text` | `block         .get("bytes")         .and_then` | [2453](../../src/request.rs#L2453) | receiver-type-required |
| `degraded_file_text` | `block         .get` | [2453](../../src/request.rs#L2453) | receiver-type-required |
| `degraded_file_text` | `decoded.len` | [2456](../../src/request.rs#L2456), [2457](../../src/request.rs#L2457) | receiver-type-required |
| `degraded_file_text` | `std::str::from_utf8` | [2458](../../src/request.rs#L2458) | external-constructor-callback-or-unresolved |
| `degraded_file_text` | `Ok` | [2460](../../src/request.rs#L2460), [2464](../../src/request.rs#L2464) | external-constructor-callback-or-unresolved |
| `data_url` | `Ok` | [2470](../../src/request.rs#L2470) | external-constructor-callback-or-unresolved |
| `item_content` | `item.get("content")         .and_then(Value::as_array)         .map(Vec::as_slice)         .ok_or_else` | [2478](../../src/request.rs#L2478) | receiver-type-required |
| `item_content` | `item.get("content")         .and_then(Value::as_array)         .map` | [2478](../../src/request.rs#L2478) | receiver-type-required |
| `item_content` | `item.get("content")         .and_then` | [2478](../../src/request.rs#L2478) | receiver-type-required |
| `item_content` | `item.get` | [2478](../../src/request.rs#L2478) | receiver-type-required |
| `item_content` | `invalid` | [2481](../../src/request.rs#L2481) | [provider::request::invalid](../../src/request.rs#L2527) |
| `block_type` | `block         .get("type")         .and_then(Value::as_str)         .ok_or_else` | [2485](../../src/request.rs#L2485) | receiver-type-required |
| `block_type` | `block         .get("type")         .and_then` | [2485](../../src/request.rs#L2485) | receiver-type-required |
| `block_type` | `block         .get` | [2485](../../src/request.rs#L2485) | receiver-type-required |
| `block_type` | `invalid` | [2488](../../src/request.rs#L2488) | [provider::request::invalid](../../src/request.rs#L2527) |
| `required_text` | `value         .get(field)         .and_then(Value::as_str)         .filter(&#124;value&#124; !value.is_empty())         .map(str::to_owned)         .ok_or_else` | [2492](../../src/request.rs#L2492) | receiver-type-required |
| `required_text` | `value         .get(field)         .and_then(Value::as_str)         .filter(&#124;value&#124; !value.is_empty())         .map` | [2492](../../src/request.rs#L2492) | receiver-type-required |
| `required_text` | `value         .get(field)         .and_then(Value::as_str)         .filter` | [2492](../../src/request.rs#L2492) | receiver-type-required |
| `required_text` | `value         .get(field)         .and_then` | [2492](../../src/request.rs#L2492) | receiver-type-required |
| `required_text` | `value         .get` | [2492](../../src/request.rs#L2492) | receiver-type-required |
| `required_text` | `value.is_empty` | [2495](../../src/request.rs#L2495) | receiver-type-required |
| `required_text` | `invalid` | [2497](../../src/request.rs#L2497) | [provider::request::invalid](../../src/request.rs#L2527) |
| `required_value` | `value         .get(field)         .cloned()         .ok_or_else` | [2501](../../src/request.rs#L2501) | receiver-type-required |
| `required_value` | `value         .get(field)         .cloned` | [2501](../../src/request.rs#L2501) | receiver-type-required |
| `required_value` | `value         .get` | [2501](../../src/request.rs#L2501) | receiver-type-required |
| `required_value` | `invalid` | [2504](../../src/request.rs#L2504) | [provider::request::invalid](../../src/request.rs#L2527) |
| `tool_result_text` | `block.get` | [2511](../../src/request.rs#L2511) | receiver-type-required |
| `tool_result_text` | `result.and_then(Value::as_array).map` | [2512](../../src/request.rs#L2512) | receiver-type-required |
| `tool_result_text` | `result.and_then` | [2512](../../src/request.rs#L2512) | receiver-type-required |
| `tool_result_text` | `only.get("type").and_then` | [2513](../../src/request.rs#L2513) | receiver-type-required |
| `tool_result_text` | `only.get` | [2513](../../src/request.rs#L2513), [2514](../../src/request.rs#L2514) | receiver-type-required |
| `tool_result_text` | `Some` | [2513](../../src/request.rs#L2513) | external-constructor-callback-or-unresolved |
| `tool_result_text` | `only.get("text").and_then` | [2514](../../src/request.rs#L2514) | receiver-type-required |
| `tool_result_text` | `Ok` | [2516](../../src/request.rs#L2516) | external-constructor-callback-or-unresolved |
| `tool_result_text` | `text.to_owned` | [2516](../../src/request.rs#L2516) | receiver-type-required |
| `tool_result_text` | `canonical_argument_string` | [2518](../../src/request.rs#L2518) | [provider::request::canonical_argument_string](../../src/request.rs#L2521) |
| `canonical_argument_string` | `value.ok_or_else` | [2522](../../src/request.rs#L2522) | receiver-type-required |
| `canonical_argument_string` | `invalid` | [2522](../../src/request.rs#L2522) | [provider::request::invalid](../../src/request.rs#L2527) |
| `canonical_argument_string` | `serde_json_canonicalizer::to_string(value)         .map_err` | [2523](../../src/request.rs#L2523) | receiver-type-required |
| `canonical_argument_string` | `serde_json_canonicalizer::to_string` | [2523](../../src/request.rs#L2523) | external-constructor-callback-or-unresolved |
| `canonical_argument_string` | `PrepareError::InvalidJson` | [2524](../../src/request.rs#L2524) | external-constructor-callback-or-unresolved |
| `canonical_argument_string` | `error.to_string` | [2524](../../src/request.rs#L2524) | receiver-type-required |
| `invalid` | `PrepareError::InvalidJson` | [2528](../../src/request.rs#L2528) | external-constructor-callback-or-unresolved |
| `invalid` | `message.into` | [2528](../../src/request.rs#L2528) | receiver-type-required |
| `pdf_on_anthropic_is_still_a_document` | `render_anthropic(             &user(file("application/pdf", "x.pdf", b"%PDF")),             DialectId::AnthropicMessagesV1,         )         .unwrap` | [2549](../../src/request.rs#L2549) | receiver-type-required |
| `pdf_on_anthropic_is_still_a_document` | `render_anthropic` | [2549](../../src/request.rs#L2549) | external-constructor-callback-or-unresolved |
| `pdf_on_anthropic_is_still_a_document` | `user` | [2550](../../src/request.rs#L2550) | [provider::request::file_degradation_tests::user](../../src/request.rs#L2536) |
| `pdf_on_anthropic_is_still_a_document` | `file` | [2550](../../src/request.rs#L2550) | [provider::request::file_degradation_tests::file](../../src/request.rs#L2540) |
| `text_file_on_anthropic_degrades_to_fenced_text` | `render_anthropic(             &user(file("text/plain", "notes.txt", b"line one\nline two")),             DialectId::AnthropicMessagesV1,         )         .unwrap` | [2563](../../src/request.rs#L2563) | receiver-type-required |
| `text_file_on_anthropic_degrades_to_fenced_text` | `render_anthropic` | [2563](../../src/request.rs#L2563) | external-constructor-callback-or-unresolved |
| `text_file_on_anthropic_degrades_to_fenced_text` | `user` | [2564](../../src/request.rs#L2564) | [provider::request::file_degradation_tests::user](../../src/request.rs#L2536) |
| `text_file_on_anthropic_degrades_to_fenced_text` | `file` | [2564](../../src/request.rs#L2564) | [provider::request::file_degradation_tests::file](../../src/request.rs#L2540) |
| `binary_file_on_chat_completions_degrades_to_the_stub` | `render_chat(             &user(file(                 "application/octet-stream",                 "blob.bin",                 &[0xff, 0xfe, 0x00],             )),             "",             DialectId::OpenaiChatV1,         )         .unwrap` | [2576](../../src/request.rs#L2576) | receiver-type-required |
| `binary_file_on_chat_completions_degrades_to_the_stub` | `render_chat` | [2576](../../src/request.rs#L2576) | external-constructor-callback-or-unresolved |
| `binary_file_on_chat_completions_degrades_to_the_stub` | `user` | [2577](../../src/request.rs#L2577) | [provider::request::file_degradation_tests::user](../../src/request.rs#L2536) |
| `binary_file_on_chat_completions_degrades_to_the_stub` | `file` | [2577](../../src/request.rs#L2577) | [provider::request::file_degradation_tests::file](../../src/request.rs#L2540) |
| `oversized_utf8_file_degrades_to_the_stub` | `render_chat(             &user(file("text/plain", "big.txt", &big)),             "",             DialectId::DeepseekChatV1,         )         .unwrap` | [2595](../../src/request.rs#L2595) | receiver-type-required |
| `oversized_utf8_file_degrades_to_the_stub` | `render_chat` | [2595](../../src/request.rs#L2595), [2606](../../src/request.rs#L2606) | external-constructor-callback-or-unresolved |
| `oversized_utf8_file_degrades_to_the_stub` | `user` | [2596](../../src/request.rs#L2596), [2607](../../src/request.rs#L2607) | [provider::request::file_degradation_tests::user](../../src/request.rs#L2536) |
| `oversized_utf8_file_degrades_to_the_stub` | `file` | [2596](../../src/request.rs#L2596), [2607](../../src/request.rs#L2607) | [provider::request::file_degradation_tests::file](../../src/request.rs#L2540) |
| `oversized_utf8_file_degrades_to_the_stub` | `render_chat(             &user(file("text/plain", "max.txt", &exact)),             "",             DialectId::DeepseekChatV1,         )         .unwrap` | [2606](../../src/request.rs#L2606) | receiver-type-required |
| `text_file_on_responses_is_delivered_as_input_file` | `render_responses(             &user(file("text/plain", "notes.txt", b"hi")),             DialectId::OpenaiResponsesV1,         )         .unwrap` | [2622](../../src/request.rs#L2622) | receiver-type-required |
| `text_file_on_responses_is_delivered_as_input_file` | `render_responses` | [2622](../../src/request.rs#L2622), [2634](../../src/request.rs#L2634) | external-constructor-callback-or-unresolved |
| `text_file_on_responses_is_delivered_as_input_file` | `user` | [2623](../../src/request.rs#L2623), [2635](../../src/request.rs#L2635) | [provider::request::file_degradation_tests::user](../../src/request.rs#L2536) |
| `text_file_on_responses_is_delivered_as_input_file` | `file` | [2623](../../src/request.rs#L2623), [2635](../../src/request.rs#L2635) | [provider::request::file_degradation_tests::file](../../src/request.rs#L2540) |
| `text_file_on_responses_is_delivered_as_input_file` | `render_responses(             &user(file("text/plain", "notes.txt", b"hi")),             DialectId::DeepseekResponsesV1,         )         .unwrap` | [2634](../../src/request.rs#L2634) | receiver-type-required |
| `google_and_interactions_degrade_in_their_native_text_forms` | `render_google(             &user(file("text/csv", "t.csv", b"a,b")),             DialectId::GoogleGenerationV1,         )         .unwrap` | [2647](../../src/request.rs#L2647) | receiver-type-required |
| `google_and_interactions_degrade_in_their_native_text_forms` | `render_google` | [2647](../../src/request.rs#L2647) | external-constructor-callback-or-unresolved |
| `google_and_interactions_degrade_in_their_native_text_forms` | `user` | [2648](../../src/request.rs#L2648), [2657](../../src/request.rs#L2657) | [provider::request::file_degradation_tests::user](../../src/request.rs#L2536) |
| `google_and_interactions_degrade_in_their_native_text_forms` | `file` | [2648](../../src/request.rs#L2648), [2657](../../src/request.rs#L2657) | [provider::request::file_degradation_tests::file](../../src/request.rs#L2540) |
| `google_and_interactions_degrade_in_their_native_text_forms` | `render_interactions(             &user(file("text/csv", "t.csv", b"a,b")),             DialectId::GoogleInteractionsV1,             true,             None,         )         .unwrap` | [2656](../../src/request.rs#L2656) | receiver-type-required |
| `google_and_interactions_degrade_in_their_native_text_forms` | `render_interactions` | [2656](../../src/request.rs#L2656) | external-constructor-callback-or-unresolved |
| `image_files_are_never_degraded` | `render_chat(             &user(file("image/png", "p.png", b"\x89PNG")),             "",             DialectId::OllamaChatV1,         )         .unwrap_err` | [2671](../../src/request.rs#L2671) | receiver-type-required |
| `image_files_are_never_degraded` | `render_chat` | [2671](../../src/request.rs#L2671), [2683](../../src/request.rs#L2683) | external-constructor-callback-or-unresolved |
| `image_files_are_never_degraded` | `user` | [2672](../../src/request.rs#L2672), [2684](../../src/request.rs#L2684) | [provider::request::file_degradation_tests::user](../../src/request.rs#L2536) |
| `image_files_are_never_degraded` | `file` | [2672](../../src/request.rs#L2672), [2684](../../src/request.rs#L2684) | [provider::request::file_degradation_tests::file](../../src/request.rs#L2540) |
| `image_files_are_never_degraded` | `render_chat(             &user(file("image/png", "p.png", b"\x89PNG")),             "",             DialectId::DeepseekChatV1,         )         .unwrap` | [2683](../../src/request.rs#L2683) | receiver-type-required |
| `a_bounded_schema_is_offered_to_anthropic_without_the_strict_claim` | `render_tools(             DialectId::AnthropicMessagesV1,             &json!([                 {"name":"apply_patch","description":"d","parameters":bounded},                 {"name":"think","description":"d","parameters":plain}             ]),         )         .expect` | [2729](../../src/request.rs#L2729) | receiver-type-required |
| `a_bounded_schema_is_offered_to_anthropic_without_the_strict_claim` | `render_tools` | [2729](../../src/request.rs#L2729) | external-constructor-callback-or-unresolved |
| `host_state_between_call_and_result_does_not_break_anthropic_adjacency` | `render_anthropic(&[             json!({"role":"assistant","content":[{"type":"tool_call","call_id":"task-1","name":"task","arguments":{}}]}),             json!({"role":"user","content":[{"type":"text","text":"delegation state"}]}),             json!({"role":"tool","content":[{"type":"tool_result","call_id":"task-1","result":{"outcome":"completed"}}]}),             json!({"role":"assistant","content":[{"type":"text","text":"done"}]}),             json!({"role":"user","content":[{"type":"text","text":"next turn"}]}),         ], DialectId::AnthropicMessagesV1).unwrap` | [2750](../../src/request.rs#L2750) | receiver-type-required |
| `host_state_between_call_and_result_does_not_break_anthropic_adjacency` | `render_anthropic` | [2750](../../src/request.rs#L2750) | external-constructor-callback-or-unresolved |
