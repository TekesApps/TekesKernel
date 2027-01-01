# provider::normalize

[Package atlas](index.md) · [Source](../../src/normalize.rs)

## Declarations

Visibility is the declaration spelling; trait members and reexports require their enclosing interface. `cfg` is not evaluated.

| Symbol | Kind | Visibility | Test / cfg |
|---|---|---|---|
| [provider::normalize::ContentBlock](../../src/normalize.rs#L10) | enum_item | `pub` |  |
| [provider::normalize::ToolCall](../../src/normalize.rs#L16) | struct_item | `pub` |  |
| [provider::normalize::Usage](../../src/normalize.rs#L23) | struct_item | `pub` |  |
| [provider::normalize::FinishReason](../../src/normalize.rs#L39) | enum_item | `pub` |  |
| [provider::normalize::ProviderTerminal](../../src/normalize.rs#L52) | struct_item | `pub` |  |
| [provider::normalize::ProviderTerminal::is_final_answer](../../src/normalize.rs#L81) | function_item | `pub` |  |
| [provider::normalize::ProviderFailure](../../src/normalize.rs#L129) | enum_item | `pub` |  |
| [provider::normalize::ProviderCompletion](../../src/normalize.rs#L162) | enum_item | `pub` |  |
| [provider::normalize::ProviderFrame](../../src/normalize.rs#L168) | enum_item | `pub` |  |
| [provider::normalize::partial_fragment_call_ids](../../src/normalize.rs#L189) | function_item | `pub` |  |
| [provider::normalize::top_level_error_envelope](../../src/normalize.rs#L236) | function_item | `private` |  |
| [provider::normalize::normalize_response](../../src/normalize.rs#L249) | function_item | `pub` |  |
| [provider::normalize::normalize_dialect_response](../../src/normalize.rs#L283) | function_item | `pub` |  |
| [provider::normalize::validate_responses_output_container](../../src/normalize.rs#L351) | function_item | `private` |  |
| [provider::normalize::validate_exact_anthropic_payload](../../src/normalize.rs#L358) | function_item | `private` |  |
| [provider::normalize::repair_response_argument_strings](../../src/normalize.rs#L371) | function_item | `private` |  |
| [provider::normalize::repair_tool_arguments](../../src/normalize.rs#L408) | function_item | `pub` |  |
| [provider::normalize::repair_bare_object_values](../../src/normalize.rs#L431) | function_item | `private` |  |
| [provider::normalize::repair_bare_object_values::skip_whitespace](../../src/normalize.rs#L436) | function_item | `private` |  |
| [provider::normalize::repair_bare_object_values::copy_quoted](../../src/normalize.rs#L443) | function_item | `private` |  |
| [provider::normalize::repair_bare_object_values::starts_next_field](../../src/normalize.rs#L465) | function_item | `private` |  |
| [provider::normalize::repair_bare_object_values::only_whitespace_after](../../src/normalize.rs#L490) | function_item | `private` |  |
| [provider::normalize::repair_bare_object_values::scan_balanced](../../src/normalize.rs#L496) | function_item | `private` |  |
| [provider::normalize::repair_bare_object_values::consume_value](../../src/normalize.rs#L531) | function_item | `private` |  |
| [provider::normalize::repair_terminal_tool_arguments](../../src/normalize.rs#L632) | function_item | `private` |  |
| [provider::normalize::is_context_overflow](../../src/normalize.rs#L653) | function_item | `private` |  |
| [provider::normalize::interactions_status_outcome](../../src/normalize.rs#L697) | function_item | `private` |  |
| [provider::normalize::responses_incomplete_finish_reason](../../src/normalize.rs#L760) | function_item | `private` |  |
| [provider::normalize::responses_failed_error](../../src/normalize.rs#L781) | function_item | `private` |  |
| [provider::normalize::normalize_sse_stream](../../src/normalize.rs#L795) | function_item | `pub` |  |
| [provider::normalize::normalize_dialect_sse_stream](../../src/normalize.rs#L806) | function_item | `pub` |  |
| [provider::normalize::ProviderStreamDecoder](../../src/normalize.rs#L817) | struct_item | `pub` |  |
| [provider::normalize::ProviderStreamDecoder::new](../../src/normalize.rs#L828) | function_item | `pub` |  |
| [provider::normalize::ProviderStreamDecoder::for_dialect](../../src/normalize.rs#L840) | function_item | `pub` |  |
| [provider::normalize::ProviderStreamDecoder::completed_events](../../src/normalize.rs#L852) | function_item | `pub` |  |
| [provider::normalize::ProviderStreamDecoder::completed_fragments](../../src/normalize.rs#L863) | function_item | `pub` |  |
| [provider::normalize::ProviderStreamDecoder::push](../../src/normalize.rs#L868) | function_item | `pub` |  |
| [provider::normalize::ProviderStreamDecoder::finish](../../src/normalize.rs#L875) | function_item | `pub` |  |
| [provider::normalize::ProviderStreamDecoder::consume](../../src/normalize.rs#L887) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator](../../src/normalize.rs#L903) | struct_item | `private` |  |
| [provider::normalize::PartialCall](../../src/normalize.rs#L929) | struct_item | `private` |  |
| [provider::normalize::validate_completed_response_call](../../src/normalize.rs#L937) | function_item | `private` |  |
| [provider::normalize::INVALID_ARGUMENTS_KEY](../../src/normalize.rs#L963) | const_item | `pub` |  |
| [provider::normalize::invalid_arguments_sentinel](../../src/normalize.rs#L965) | function_item | `pub` |  |
| [provider::normalize::invalid_arguments_detail](../../src/normalize.rs#L976) | function_item | `pub` |  |
| [provider::normalize::resolve_call_arguments_or_sentinel](../../src/normalize.rs#L989) | function_item | `private` |  |
| [provider::normalize::resolve_call_arguments](../../src/normalize.rs#L996) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::mark_call_ready](../../src/normalize.rs#L1019) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::completed_fragments](../../src/normalize.rs#L1045) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::consume](../../src/normalize.rs#L1094) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::responses](../../src/normalize.rs#L1154) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::interactions](../../src/normalize.rs#L1389) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::record_native_search_call](../../src/normalize.rs#L1599) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::anthropic](../../src/normalize.rs#L1624) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::chat](../../src/normalize.rs#L1757) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::google](../../src/normalize.rs#L1869) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::record_stream_error](../../src/normalize.rs#L1942) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::push_text](../../src/normalize.rs#L1952) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::push_reasoning](../../src/normalize.rs#L1957) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::finish](../../src/normalize.rs#L1962) | function_item | `private` |  |
| [provider::normalize::sealed_from_normalized](../../src/normalize.rs#L2150) | function_item | `private` |  |
| [provider::normalize::complete_responses_fragments](../../src/normalize.rs#L2210) | function_item | `private` |  |
| [provider::normalize::append_string_field](../../src/normalize.rs#L2260) | function_item | `private` |  |
| [provider::normalize::append_map_string](../../src/normalize.rs#L2270) | function_item | `private` |  |
| [provider::normalize::append_interaction_content](../../src/normalize.rs#L2289) | function_item | `private` |  |
| [provider::normalize::merge_delta_fields](../../src/normalize.rs#L2308) | function_item | `private` |  |
| [provider::normalize::merge_object_delta](../../src/normalize.rs#L2332) | function_item | `private` |  |
| [provider::normalize::merge_chat_tool_delta](../../src/normalize.rs#L2349) | function_item | `private` |  |
| [provider::normalize::upsert_response_part](../../src/normalize.rs#L2386) | function_item | `private` |  |
| [provider::normalize::append_response_part_text](../../src/normalize.rs#L2413) | function_item | `private` |  |
| [provider::normalize::append_response_part_refusal](../../src/normalize.rs#L2422) | function_item | `private` |  |
| [provider::normalize::append_response_part_field](../../src/normalize.rs#L2430) | function_item | `private` |  |
| [provider::normalize::is_google_trailing_metadata](../../src/normalize.rs#L2461) | function_item | `private` |  |
| [provider::normalize::message_part_refusal](../../src/normalize.rs#L2478) | function_item | `private` |  |
| [provider::normalize::extract_responses_refusal](../../src/normalize.rs#L2489) | function_item | `private` |  |
| [provider::normalize::required_usize](../../src/normalize.rs#L2500) | function_item | `private` |  |
| [provider::normalize::optional_usize](../../src/normalize.rs#L2508) | function_item | `private` |  |
| [provider::normalize::required_index](../../src/normalize.rs#L2519) | function_item | `private` |  |
| [provider::normalize::merge_usage](../../src/normalize.rs#L2523) | function_item | `private` |  |
| [provider::normalize::finish_from_reason](../../src/normalize.rs#L2542) | function_item | `private` |  |
| [provider::normalize::normalize_legacy_result](../../src/normalize.rs#L2582) | function_item | `private` |  |
| [provider::normalize::native_search_call](../../src/normalize.rs#L2652) | function_item | `private` |  |
| [provider::normalize::normalize_responses](../../src/normalize.rs#L2675) | function_item | `private` |  |
| [provider::normalize::normalize_interactions](../../src/normalize.rs#L2772) | function_item | `private` |  |
| [provider::normalize::normalize_anthropic](../../src/normalize.rs#L2864) | function_item | `private` |  |
| [provider::normalize::normalize_chat](../../src/normalize.rs#L2920) | function_item | `private` |  |
| [provider::normalize::google_function_call_id](../../src/normalize.rs#L2968) | function_item | `private` |  |
| [provider::normalize::normalize_google](../../src/normalize.rs#L2980) | function_item | `private` |  |
| [provider::normalize::terminal](../../src/normalize.rs#L3057) | function_item | `private` |  |
| [provider::normalize::usage_from_legacy](../../src/normalize.rs#L3092) | function_item | `private` |  |
| [provider::normalize::usage_from_any](../../src/normalize.rs#L3103) | function_item | `private` |  |
| [provider::normalize::first_numeric](../../src/normalize.rs#L3156) | function_item | `private` |  |
| [provider::normalize::reasoning_usage_tests::streaming_usage_follows_content_and_keeps_zero_and_partial_reports](../../src/normalize.rs#L3166) | function_item | `private` | test; #[cfg(test)] |
| [provider::normalize::reasoning_usage_tests::reported_reasoning_survives_partial_usage_without_inventing_missing_values](../../src/normalize.rs#L3189) | function_item | `private` | test; #[cfg(test)] |
| [provider::normalize::numeric_string](../../src/normalize.rs#L3227) | function_item | `private` |  |
| [provider::normalize::parse_arguments](../../src/normalize.rs#L3235) | function_item | `private` |  |
| [provider::normalize::parse_ijson](../../src/normalize.rs#L3249) | function_item | `private` |  |
| [provider::normalize::parse_foreign_value](../../src/normalize.rs#L3254) | function_item | `private` |  |
| [provider::normalize::validate_foreign_value](../../src/normalize.rs#L3260) | function_item | `private` |  |
| [provider::normalize::delta_string](../../src/normalize.rs#L3273) | function_item | `private` |  |
| [provider::normalize::required_string](../../src/normalize.rs#L3281) | function_item | `private` |  |
| [provider::normalize::string_at](../../src/normalize.rs#L3290) | function_item | `private` |  |
| [provider::normalize::deepseek_cache_usage_tests::top_level_cache_hits_are_retained_and_take_precedence](../../src/normalize.rs#L3302) | function_item | `private` | test; #[cfg(test)] |
| [provider::normalize::deepseek_cache_usage_tests::nested_cache_fallback_does_not_invent_missing_hits](../../src/normalize.rs#L3317) | function_item | `private` | test; #[cfg(test)] |

## Imports / reexports

| Local name | Source path | Visibility |
|---|---|---|
| `IJsonValue` | `schema::IJsonValue` | `private` |
| `Deserialize` | `serde::Deserialize` | `private` |
| `Serialize` | `serde::Serialize` | `private` |
| `Value` | `serde_json::Value` | `private` |
| `SseDecoder` | `crate::SseDecoder` | `private` |
| `AdapterId` | `crate::AdapterId` | `private` |
| `DialectId` | `crate::DialectId` | `private` |
| `*` | `super::*` | `private` |
| `json` | `serde_json::json` | `private` |
| `*` | `super::*` | `private` |

## Module declarations

| Module | Visibility | Attributes |
|---|---|---|
| `provider::normalize::reasoning_usage_tests` | `private` | #[cfg(test)] |
| `provider::normalize::deepseek_cache_usage_tests` | `private` | #[cfg(test)] |

## Function call graphs

Edges below are syntactically resolved calls only, including private functions. Graphs partition callers into groups of 20; they are not execution order. All unresolved sites are listed below and in the JSON inventory.

<details><summary>Functions 1–20: 34 direct edges</summary>

```mermaid
flowchart TD
  n0["provider::normalize::partial_fragment_call_ids"]
  n1["provider::normalize::top_level_error_envelope"]
  n2["provider::normalize::normalize_response"]
  n3["provider::normalize::finish_from_reason"]
  n4["provider::normalize::normalize_legacy_result"]
  n5["provider::normalize::normalize_responses"]
  n6["provider::normalize::normalize_interactions"]
  n7["provider::normalize::normalize_dialect_response"]
  n8["provider::normalize::normalize_anthropic"]
  n9["provider::normalize::normalize_chat"]
  n10["provider::normalize::google_function_call_id"]
  n11["provider::normalize::normalize_google"]
  n12["provider::normalize::usage_from_any"]
  n13["provider::normalize::parse_ijson"]
  n14["provider::normalize::parse_foreign_value"]
  n15["provider::normalize::validate_foreign_value"]
  n16["provider::normalize::required_string"]
  n17["provider::normalize::validate_responses_output_container"]
  n18["provider::normalize::validate_exact_anthropic_payload"]
  n19["provider::normalize::repair_response_argument_strings"]
  n20["provider::normalize::repair_tool_arguments"]
  n21["provider::normalize::repair_bare_object_values"]
  n22["provider::normalize::repair_bare_object_values::skip_whitespace"]
  n23["provider::normalize::repair_bare_object_values::copy_quoted"]
  n24["provider::normalize::repair_bare_object_values::starts_next_field"]
  n25["provider::normalize::repair_bare_object_values::only_whitespace_after"]
  n26["provider::normalize::repair_bare_object_values::scan_balanced"]
  n27["provider::normalize::repair_bare_object_values::consume_value"]
  n28["provider::normalize::repair_terminal_tool_arguments"]
  n29["provider::normalize::is_context_overflow"]
  n30["provider::normalize::interactions_status_outcome"]
  n31["provider::normalize::responses_incomplete_finish_reason"]
  n32["provider::normalize::responses_failed_error"]
  n33["provider::normalize::ProviderTerminal::is_final_answer"]
  n0 --> n10
  n0 --> n16
  n2 --> n1
  n2 --> n4
  n2 --> n5
  n2 --> n6
  n2 --> n8
  n2 --> n9
  n2 --> n11
  n2 --> n12
  n2 --> n13
  n2 --> n29
  n7 --> n1
  n7 --> n2
  n7 --> n5
  n7 --> n9
  n7 --> n11
  n7 --> n13
  n7 --> n17
  n7 --> n18
  n7 --> n19
  n7 --> n28
  n7 --> n31
  n7 --> n32
  n19 --> n20
  n20 --> n14
  n20 --> n15
  n20 --> n21
  n27 --> n23
  n27 --> n24
  n27 --> n25
  n27 --> n26
  n28 --> n20
  n30 --> n3
```

</details>

<details><summary>Functions 21–40: 52 direct edges</summary>

```mermaid
flowchart TD
  n0["provider::normalize::StreamAccumulator::mark_call_ready"]
  n1["provider::normalize::StreamAccumulator::completed_fragments"]
  n2["provider::normalize::StreamAccumulator::consume"]
  n3["provider::normalize::StreamAccumulator::responses"]
  n4["provider::normalize::StreamAccumulator::interactions"]
  n5["provider::normalize::StreamAccumulator::record_native_search_call"]
  n6["provider::normalize::StreamAccumulator::anthropic"]
  n7["provider::normalize::StreamAccumulator::chat"]
  n8["provider::normalize::StreamAccumulator::google"]
  n9["provider::normalize::StreamAccumulator::record_stream_error"]
  n10["provider::normalize::StreamAccumulator::push_text"]
  n11["provider::normalize::StreamAccumulator::push_reasoning"]
  n12["provider::normalize::append_interaction_content"]
  n13["provider::normalize::merge_delta_fields"]
  n14["provider::normalize::upsert_response_part"]
  n15["provider::normalize::append_response_part_text"]
  n16["provider::normalize::append_response_part_refusal"]
  n17["provider::normalize::is_google_trailing_metadata"]
  n18["provider::normalize::extract_responses_refusal"]
  n19["provider::normalize::optional_usize"]
  n20["provider::normalize::required_index"]
  n21["provider::normalize::finish_from_reason"]
  n22["provider::normalize::usage_from_any"]
  n23["provider::normalize::parse_ijson"]
  n24["provider::normalize::validate_foreign_value"]
  n25["provider::normalize::delta_string"]
  n26["provider::normalize::required_string"]
  n27["provider::normalize::repair_tool_arguments"]
  n28["provider::normalize::is_context_overflow"]
  n29["provider::normalize::interactions_status_outcome"]
  n30["provider::normalize::responses_incomplete_finish_reason"]
  n31["provider::normalize::responses_failed_error"]
  n32["provider::normalize::normalize_sse_stream"]
  n33["provider::normalize::normalize_dialect_sse_stream"]
  n34["provider::normalize::ProviderStreamDecoder::new"]
  n35["provider::normalize::ProviderStreamDecoder::for_dialect"]
  n36["provider::normalize::ProviderStreamDecoder::completed_events"]
  n37["provider::normalize::ProviderStreamDecoder::completed_fragments"]
  n38["provider::normalize::ProviderStreamDecoder::push"]
  n39["provider::normalize::ProviderStreamDecoder::finish"]
  n40["provider::normalize::ProviderStreamDecoder::consume"]
  n41["provider::normalize::validate_completed_response_call"]
  n42["provider::normalize::invalid_arguments_sentinel"]
  n43["provider::normalize::invalid_arguments_detail"]
  n44["provider::normalize::resolve_call_arguments_or_sentinel"]
  n45["provider::normalize::resolve_call_arguments"]
  n46["provider::sse::SseDecoder::new"]
  n0 --> n44
  n1 --> n44
  n2 --> n3
  n2 --> n4
  n2 --> n6
  n2 --> n7
  n2 --> n8
  n2 --> n17
  n2 --> n22
  n3 --> n0
  n3 --> n5
  n3 --> n9
  n3 --> n10
  n3 --> n11
  n3 --> n14
  n3 --> n15
  n3 --> n16
  n3 --> n18
  n3 --> n19
  n3 --> n21
  n3 --> n22
  n3 --> n25
  n3 --> n26
  n3 --> n30
  n3 --> n31
  n3 --> n41
  n4 --> n0
  n4 --> n9
  n4 --> n10
  n4 --> n11
  n4 --> n12
  n4 --> n13
  n4 --> n20
  n4 --> n22
  n4 --> n25
  n4 --> n26
  n4 --> n29
  n31 --> n28
  n32 --> n34
  n33 --> n35
  n34 --> n46
  n35 --> n46
  n38 --> n40
  n39 --> n40
  n40 --> n23
  n41 --> n23
  n41 --> n26
  n44 --> n42
  n44 --> n45
  n45 --> n23
  n45 --> n24
  n45 --> n27
```

</details>

<details><summary>Functions 41–60: 43 direct edges</summary>

```mermaid
flowchart TD
  n0["provider::normalize::StreamAccumulator::mark_call_ready"]
  n1["provider::normalize::StreamAccumulator::record_native_search_call"]
  n2["provider::normalize::StreamAccumulator::anthropic"]
  n3["provider::normalize::StreamAccumulator::chat"]
  n4["provider::normalize::StreamAccumulator::google"]
  n5["provider::normalize::StreamAccumulator::record_stream_error"]
  n6["provider::normalize::StreamAccumulator::push_text"]
  n7["provider::normalize::StreamAccumulator::push_reasoning"]
  n8["provider::normalize::StreamAccumulator::finish"]
  n9["provider::normalize::sealed_from_normalized"]
  n10["provider::normalize::complete_responses_fragments"]
  n11["provider::normalize::append_string_field"]
  n12["provider::normalize::append_map_string"]
  n13["provider::normalize::append_interaction_content"]
  n14["provider::normalize::merge_delta_fields"]
  n15["provider::normalize::merge_object_delta"]
  n16["provider::normalize::merge_chat_tool_delta"]
  n17["provider::normalize::top_level_error_envelope"]
  n18["provider::normalize::upsert_response_part"]
  n19["provider::normalize::append_response_part_text"]
  n20["provider::normalize::append_response_part_refusal"]
  n21["provider::normalize::append_response_part_field"]
  n22["provider::normalize::optional_usize"]
  n23["provider::normalize::required_index"]
  n24["provider::normalize::merge_usage"]
  n25["provider::normalize::finish_from_reason"]
  n26["provider::normalize::native_search_call"]
  n27["provider::normalize::normalize_responses"]
  n28["provider::normalize::google_function_call_id"]
  n29["provider::normalize::usage_from_any"]
  n30["provider::normalize::delta_string"]
  n31["provider::normalize::required_string"]
  n32["provider::normalize::is_context_overflow"]
  n33["provider::normalize::resolve_call_arguments_or_sentinel"]
  n1 --> n26
  n2 --> n0
  n2 --> n5
  n2 --> n6
  n2 --> n7
  n2 --> n11
  n2 --> n14
  n2 --> n23
  n2 --> n24
  n2 --> n25
  n2 --> n29
  n2 --> n30
  n2 --> n31
  n3 --> n0
  n3 --> n6
  n3 --> n7
  n3 --> n12
  n3 --> n16
  n3 --> n25
  n3 --> n29
  n4 --> n0
  n4 --> n5
  n4 --> n6
  n4 --> n7
  n4 --> n17
  n4 --> n25
  n4 --> n28
  n4 --> n29
  n4 --> n31
  n5 --> n32
  n8 --> n9
  n8 --> n10
  n8 --> n27
  n8 --> n33
  n10 --> n9
  n11 --> n12
  n14 --> n15
  n15 --> n15
  n16 --> n12
  n18 --> n22
  n19 --> n21
  n20 --> n21
  n21 --> n11
```

</details>

<details><summary>Functions 61–80: 35 direct edges</summary>

```mermaid
flowchart TD
  n0["provider::normalize::top_level_error_envelope"]
  n1["provider::normalize::is_google_trailing_metadata"]
  n2["provider::normalize::message_part_refusal"]
  n3["provider::normalize::extract_responses_refusal"]
  n4["provider::normalize::required_usize"]
  n5["provider::normalize::optional_usize"]
  n6["provider::normalize::required_index"]
  n7["provider::normalize::merge_usage"]
  n8["provider::normalize::finish_from_reason"]
  n9["provider::normalize::normalize_legacy_result"]
  n10["provider::normalize::native_search_call"]
  n11["provider::normalize::normalize_responses"]
  n12["provider::normalize::normalize_interactions"]
  n13["provider::normalize::normalize_anthropic"]
  n14["provider::normalize::normalize_chat"]
  n15["provider::normalize::google_function_call_id"]
  n16["provider::normalize::normalize_google"]
  n17["provider::normalize::terminal"]
  n18["provider::normalize::usage_from_legacy"]
  n19["provider::normalize::usage_from_any"]
  n20["provider::normalize::first_numeric"]
  n21["provider::normalize::numeric_string"]
  n22["provider::normalize::parse_arguments"]
  n23["provider::normalize::parse_foreign_value"]
  n24["provider::normalize::validate_foreign_value"]
  n25["provider::normalize::required_string"]
  n26["provider::normalize::string_at"]
  n27["provider::normalize::interactions_status_outcome"]
  n28["provider::normalize::responses_incomplete_finish_reason"]
  n29["provider::normalize::responses_failed_error"]
  n1 --> n0
  n6 --> n4
  n9 --> n18
  n9 --> n23
  n9 --> n25
  n9 --> n26
  n10 --> n25
  n11 --> n2
  n11 --> n10
  n11 --> n17
  n11 --> n22
  n11 --> n25
  n11 --> n28
  n11 --> n29
  n12 --> n17
  n12 --> n22
  n12 --> n25
  n12 --> n27
  n13 --> n23
  n13 --> n25
  n14 --> n17
  n14 --> n22
  n14 --> n25
  n15 --> n25
  n16 --> n15
  n16 --> n17
  n16 --> n23
  n16 --> n25
  n17 --> n8
  n17 --> n19
  n17 --> n24
  n18 --> n21
  n19 --> n20
  n19 --> n21
  n20 --> n21
```

</details>

<details><summary>Functions 81–88: 5 direct edges</summary>

```mermaid
flowchart TD
  n0["provider::normalize::numeric_string"]
  n1["provider::normalize::parse_arguments"]
  n2["provider::normalize::parse_ijson"]
  n3["provider::normalize::parse_foreign_value"]
  n4["provider::normalize::validate_foreign_value"]
  n5["provider::normalize::delta_string"]
  n6["provider::normalize::required_string"]
  n7["provider::normalize::string_at"]
  n8["provider::normalize::invalid_arguments_sentinel"]
  n9["schema::ijson::IJsonValue::parse"]
  n1 --> n3
  n1 --> n8
  n2 --> n9
  n3 --> n2
  n3 --> n4
```

</details>

## Call sites

Includes test functions (marked in declarations). Receiver-type-required sites need type analysis/manual tracing. Calls in closures are attributed to their enclosing function; their occurrence here does not mean the closure executes immediately.

| Caller | Callee expression | Source lines | Target / classification |
|---|---|---|---|
| `is_final_answer` | `self             .http_status             .is_some_and` | [82](../../src/normalize.rs#L82) | receiver-type-required |
| `is_final_answer` | `(200..300).contains` | [84](../../src/normalize.rs#L84) | receiver-type-required |
| `is_final_answer` | `self.tool_calls.is_empty` | [86](../../src/normalize.rs#L86) | receiver-type-required |
| `is_final_answer` | `self                 .content                 .iter()                 .any` | [87](../../src/normalize.rs#L87) | receiver-type-required |
| `is_final_answer` | `self                 .content                 .iter` | [87](../../src/normalize.rs#L87) | receiver-type-required |
| `is_final_answer` | `self             .sealed_fragments             .get("isFinalAnswer")             .and_then` | [94](../../src/normalize.rs#L94) | receiver-type-required |
| `is_final_answer` | `self             .sealed_fragments             .get` | [94](../../src/normalize.rs#L94) | receiver-type-required |
| `is_final_answer` | `self.sealed_fragments.as_array` | [101](../../src/normalize.rs#L101) | receiver-type-required |
| `is_final_answer` | `items                 .iter()                 .filter(&#124;item&#124; item.get("type").and_then(Value::as_str) == Some("message"))                 .collect::<Vec<_>>` | [102](../../src/normalize.rs#L102) | receiver-type-required |
| `is_final_answer` | `items                 .iter()                 .filter` | [102](../../src/normalize.rs#L102) | receiver-type-required |
| `is_final_answer` | `items                 .iter` | [102](../../src/normalize.rs#L102) | receiver-type-required |
| `is_final_answer` | `item.get("type").and_then` | [104](../../src/normalize.rs#L104) | receiver-type-required |
| `is_final_answer` | `item.get` | [104](../../src/normalize.rs#L104), [106](../../src/normalize.rs#L106), [108](../../src/normalize.rs#L108), [109](../../src/normalize.rs#L109) | receiver-type-required |
| `is_final_answer` | `Some` | [104](../../src/normalize.rs#L104), [108](../../src/normalize.rs#L108), [109](../../src/normalize.rs#L109) | external-constructor-callback-or-unresolved |
| `is_final_answer` | `messages.iter().any` | [106](../../src/normalize.rs#L106), [107](../../src/normalize.rs#L107) | receiver-type-required |
| `is_final_answer` | `messages.iter` | [106](../../src/normalize.rs#L106), [107](../../src/normalize.rs#L107) | receiver-type-required |
| `is_final_answer` | `item.get("phase").is_some` | [106](../../src/normalize.rs#L106) | receiver-type-required |
| `is_final_answer` | `item.get("phase").and_then` | [108](../../src/normalize.rs#L108) | receiver-type-required |
| `is_final_answer` | `item.get("status").and_then` | [109](../../src/normalize.rs#L109) | receiver-type-required |
| `is_final_answer` | `item                             .get("content")                             .and_then(Value::as_array)                             .is_some_and` | [110](../../src/normalize.rs#L110) | receiver-type-required |
| `is_final_answer` | `item                             .get("content")                             .and_then` | [110](../../src/normalize.rs#L110) | receiver-type-required |
| `is_final_answer` | `item                             .get` | [110](../../src/normalize.rs#L110) | receiver-type-required |
| `is_final_answer` | `parts.iter().any` | [114](../../src/normalize.rs#L114) | receiver-type-required |
| `is_final_answer` | `parts.iter` | [114](../../src/normalize.rs#L114) | receiver-type-required |
| `is_final_answer` | `part.get("text")                                         .and_then(Value::as_str)                                         .is_some_and` | [115](../../src/normalize.rs#L115) | receiver-type-required |
| `is_final_answer` | `part.get("text")                                         .and_then` | [115](../../src/normalize.rs#L115) | receiver-type-required |
| `is_final_answer` | `part.get` | [115](../../src/normalize.rs#L115) | receiver-type-required |
| `is_final_answer` | `text.trim().is_empty` | [117](../../src/normalize.rs#L117) | receiver-type-required |
| `is_final_answer` | `text.trim` | [117](../../src/normalize.rs#L117) | receiver-type-required |
| `partial_fragment_call_ids` | `std::collections::BTreeSet::new` | [193](../../src/normalize.rs#L193) | external-constructor-callback-or-unresolved |
| `partial_fragment_call_ids` | `dialect.family` | [194](../../src/normalize.rs#L194) | receiver-type-required |
| `partial_fragment_call_ids` | `partial.get("parts")?.as_array` | [196](../../src/normalize.rs#L196) | receiver-type-required |
| `partial_fragment_call_ids` | `partial.get` | [196](../../src/normalize.rs#L196) | receiver-type-required |
| `partial_fragment_call_ids` | `part.get` | [199](../../src/normalize.rs#L199) | receiver-type-required |
| `partial_fragment_call_ids` | `google_function_call_id` | [202](../../src/normalize.rs#L202) | [provider::normalize::google_function_call_id](../../src/normalize.rs#L2968) |
| `partial_fragment_call_ids` | `Some` | [202](../../src/normalize.rs#L202), [211](../../src/normalize.rs#L211), [233](../../src/normalize.rs#L233) | external-constructor-callback-or-unresolved |
| `partial_fragment_call_ids` | `ids.insert` | [203](../../src/normalize.rs#L203), [214](../../src/normalize.rs#L214), [228](../../src/normalize.rs#L228) | receiver-type-required |
| `partial_fragment_call_ids` | `partial.as_array` | [209](../../src/normalize.rs#L209), [219](../../src/normalize.rs#L219) | receiver-type-required |
| `partial_fragment_call_ids` | `item.get("type").and_then` | [211](../../src/normalize.rs#L211), [221](../../src/normalize.rs#L221) | receiver-type-required |
| `partial_fragment_call_ids` | `item.get` | [211](../../src/normalize.rs#L211), [221](../../src/normalize.rs#L221), [222](../../src/normalize.rs#L222), [223](../../src/normalize.rs#L223) | receiver-type-required |
| `partial_fragment_call_ids` | `required_string` | [212](../../src/normalize.rs#L212) | [provider::normalize::required_string](../../src/normalize.rs#L3281) |
| `partial_fragment_call_ids` | `match item.get("type").and_then(Value::as_str) {                     Some("tool_use") => item.get("id"),                     Some(_) => item.get("call_id"),                     None => None,                 }                 .and_then` | [221](../../src/normalize.rs#L221) | receiver-type-required |
| `partial_fragment_call_ids` | `id.to_owned` | [228](../../src/normalize.rs#L228) | receiver-type-required |
| `top_level_error_envelope` | `value.get("error").is_some_and` | [237](../../src/normalize.rs#L237) | receiver-type-required |
| `top_level_error_envelope` | `value.get` | [237](../../src/normalize.rs#L237) | receiver-type-required |
| `top_level_error_envelope` | `error.is_null` | [237](../../src/normalize.rs#L237), [242](../../src/normalize.rs#L242) | receiver-type-required |
| `top_level_error_envelope` | `Some` | [238](../../src/normalize.rs#L238), [244](../../src/normalize.rs#L244) | external-constructor-callback-or-unresolved |
| `top_level_error_envelope` | `value.as_array().map` | [241](../../src/normalize.rs#L241) | receiver-type-required |
| `top_level_error_envelope` | `value.as_array` | [241](../../src/normalize.rs#L241) | receiver-type-required |
| `top_level_error_envelope` | `only.get("error").is_some_and` | [242](../../src/normalize.rs#L242) | receiver-type-required |
| `top_level_error_envelope` | `only.get` | [242](../../src/normalize.rs#L242) | receiver-type-required |
| `normalize_response` | `parse_ijson` | [250](../../src/normalize.rs#L250) | [provider::normalize::parse_ijson](../../src/normalize.rs#L3249) |
| `normalize_response` | `top_level_error_envelope` | [251](../../src/normalize.rs#L251) | [provider::normalize::top_level_error_envelope](../../src/normalize.rs#L236) |
| `normalize_response` | `Ok` | [252](../../src/normalize.rs#L252) | external-constructor-callback-or-unresolved |
| `normalize_response` | `Vec::new` | [253](../../src/normalize.rs#L253), [254](../../src/normalize.rs#L254), [255](../../src/normalize.rs#L255) | external-constructor-callback-or-unresolved |
| `normalize_response` | `Value::Array` | [255](../../src/normalize.rs#L255) | external-constructor-callback-or-unresolved |
| `normalize_response` | `usage_from_any` | [257](../../src/normalize.rs#L257) | [provider::normalize::usage_from_any](../../src/normalize.rs#L3103) |
| `normalize_response` | `envelope.get` | [257](../../src/normalize.rs#L257), [264](../../src/normalize.rs#L264) | receiver-type-required |
| `normalize_response` | `is_context_overflow` | [258](../../src/normalize.rs#L258) | [provider::normalize::is_context_overflow](../../src/normalize.rs#L653) |
| `normalize_response` | `envelope.get("error").cloned` | [264](../../src/normalize.rs#L264) | receiver-type-required |
| `normalize_response` | `bytes.to_vec` | [268](../../src/normalize.rs#L268) | receiver-type-required |
| `normalize_response` | `value.get("functionCalls").is_some` | [271](../../src/normalize.rs#L271) | receiver-type-required |
| `normalize_response` | `value.get` | [271](../../src/normalize.rs#L271) | receiver-type-required |
| `normalize_response` | `value.get("isFinalAnswer").is_some` | [271](../../src/normalize.rs#L271) | receiver-type-required |
| `normalize_response` | `normalize_legacy_result` | [272](../../src/normalize.rs#L272) | [provider::normalize::normalize_legacy_result](../../src/normalize.rs#L2582) |
| `normalize_response` | `normalize_responses` | [275](../../src/normalize.rs#L275) | [provider::normalize::normalize_responses](../../src/normalize.rs#L2675) |
| `normalize_response` | `normalize_interactions` | [276](../../src/normalize.rs#L276) | [provider::normalize::normalize_interactions](../../src/normalize.rs#L2772) |
| `normalize_response` | `normalize_anthropic` | [277](../../src/normalize.rs#L277) | [provider::normalize::normalize_anthropic](../../src/normalize.rs#L2864) |
| `normalize_response` | `normalize_chat` | [278](../../src/normalize.rs#L278) | [provider::normalize::normalize_chat](../../src/normalize.rs#L2920) |
| `normalize_response` | `normalize_google` | [279](../../src/normalize.rs#L279) | [provider::normalize::normalize_google](../../src/normalize.rs#L2980) |
| `normalize_dialect_response` | `parse_ijson` | [291](../../src/normalize.rs#L291), [328](../../src/normalize.rs#L328), [342](../../src/normalize.rs#L342) | [provider::normalize::parse_ijson](../../src/normalize.rs#L3249) |
| `normalize_dialect_response` | `value.get("error").is_some_and` | [294](../../src/normalize.rs#L294) | receiver-type-required |
| `normalize_dialect_response` | `value.get` | [294](../../src/normalize.rs#L294), [310](../../src/normalize.rs#L310), [330](../../src/normalize.rs#L330), [331](../../src/normalize.rs#L331) | receiver-type-required |
| `normalize_dialect_response` | `error.is_null` | [294](../../src/normalize.rs#L294) | receiver-type-required |
| `normalize_dialect_response` | `normalize_response` | [295](../../src/normalize.rs#L295), [333](../../src/normalize.rs#L333), [345](../../src/normalize.rs#L345) | [provider::normalize::normalize_response](../../src/normalize.rs#L249) |
| `normalize_dialect_response` | `dialect.family` | [295](../../src/normalize.rs#L295), [333](../../src/normalize.rs#L333), [345](../../src/normalize.rs#L345) | receiver-type-required |
| `normalize_dialect_response` | `value             .get("output")             .and_then(Value::as_array)             .is_some_and` | [297](../../src/normalize.rs#L297) | receiver-type-required |
| `normalize_dialect_response` | `value             .get("output")             .and_then` | [297](../../src/normalize.rs#L297) | receiver-type-required |
| `normalize_dialect_response` | `value             .get` | [297](../../src/normalize.rs#L297) | receiver-type-required |
| `normalize_dialect_response` | `items.iter().any` | [300](../../src/normalize.rs#L300) | receiver-type-required |
| `normalize_dialect_response` | `items.iter` | [300](../../src/normalize.rs#L300) | receiver-type-required |
| `normalize_dialect_response` | `Err` | [302](../../src/normalize.rs#L302), [322](../../src/normalize.rs#L322), [323](../../src/normalize.rs#L323) | external-constructor-callback-or-unresolved |
| `normalize_dialect_response` | `"native client tool search requires OpenAI Responses".into` | [302](../../src/normalize.rs#L302) | receiver-type-required |
| `normalize_dialect_response` | `repair_response_argument_strings` | [304](../../src/normalize.rs#L304) | [provider::normalize::repair_response_argument_strings](../../src/normalize.rs#L371) |
| `normalize_dialect_response` | `normalize_chat` | [306](../../src/normalize.rs#L306) | [provider::normalize::normalize_chat](../../src/normalize.rs#L2920) |
| `normalize_dialect_response` | `validate_responses_output_container` | [308](../../src/normalize.rs#L308) | [provider::normalize::validate_responses_output_container](../../src/normalize.rs#L351) |
| `normalize_dialect_response` | `normalize_responses` | [309](../../src/normalize.rs#L309) | [provider::normalize::normalize_responses](../../src/normalize.rs#L2675) |
| `normalize_dialect_response` | `value.get("status").and_then` | [310](../../src/normalize.rs#L310) | receiver-type-required |
| `normalize_dialect_response` | `responses_incomplete_finish_reason` | [313](../../src/normalize.rs#L313) | [provider::normalize::responses_incomplete_finish_reason](../../src/normalize.rs#L760) |
| `normalize_dialect_response` | `Some` | [314](../../src/normalize.rs#L314), [319](../../src/normalize.rs#L319), [335](../../src/normalize.rs#L335) | external-constructor-callback-or-unresolved |
| `normalize_dialect_response` | `responses_failed_error` | [318](../../src/normalize.rs#L318) | [provider::normalize::responses_failed_error](../../src/normalize.rs#L781) |
| `normalize_dialect_response` | `"DeepSeek Responses terminal lacks status".to_owned` | [323](../../src/normalize.rs#L323) | receiver-type-required |
| `normalize_dialect_response` | `top_level_error_envelope(AdapterId::GoogleGeneration, &value).is_some` | [329](../../src/normalize.rs#L329) | receiver-type-required |
| `normalize_dialect_response` | `top_level_error_envelope` | [329](../../src/normalize.rs#L329) | [provider::normalize::top_level_error_envelope](../../src/normalize.rs#L236) |
| `normalize_dialect_response` | `value.get("functionCalls").is_some` | [330](../../src/normalize.rs#L330) | receiver-type-required |
| `normalize_dialect_response` | `value.get("isFinalAnswer").is_some` | [331](../../src/normalize.rs#L331) | receiver-type-required |
| `normalize_dialect_response` | `normalize_google` | [335](../../src/normalize.rs#L335) | [provider::normalize::normalize_google](../../src/normalize.rs#L2980) |
| `normalize_dialect_response` | `validate_exact_anthropic_payload` | [343](../../src/normalize.rs#L343) | [provider::normalize::validate_exact_anthropic_payload](../../src/normalize.rs#L358) |
| `normalize_dialect_response` | `repair_terminal_tool_arguments` | [347](../../src/normalize.rs#L347) | [provider::normalize::repair_terminal_tool_arguments](../../src/normalize.rs#L632) |
| `normalize_dialect_response` | `Ok` | [348](../../src/normalize.rs#L348) | external-constructor-callback-or-unresolved |
| `validate_responses_output_container` | `value.get("output").is_some_and` | [352](../../src/normalize.rs#L352) | receiver-type-required |
| `validate_responses_output_container` | `value.get` | [352](../../src/normalize.rs#L352) | receiver-type-required |
| `validate_responses_output_container` | `output.is_array` | [352](../../src/normalize.rs#L352) | receiver-type-required |
| `validate_responses_output_container` | `Err` | [353](../../src/normalize.rs#L353) | external-constructor-callback-or-unresolved |
| `validate_responses_output_container` | `"Responses output must be an array".to_owned` | [353](../../src/normalize.rs#L353) | receiver-type-required |
| `validate_responses_output_container` | `Ok` | [355](../../src/normalize.rs#L355) | external-constructor-callback-or-unresolved |
| `validate_exact_anthropic_payload` | `value         .get("content")         .and_then(Value::as_array)         .ok_or` | [359](../../src/normalize.rs#L359) | receiver-type-required |
| `validate_exact_anthropic_payload` | `value         .get("content")         .and_then` | [359](../../src/normalize.rs#L359) | receiver-type-required |
| `validate_exact_anthropic_payload` | `value         .get` | [359](../../src/normalize.rs#L359) | receiver-type-required |
| `validate_exact_anthropic_payload` | `part.is_object` | [364](../../src/normalize.rs#L364) | receiver-type-required |
| `validate_exact_anthropic_payload` | `part.get("type").and_then(Value::as_str).is_none` | [364](../../src/normalize.rs#L364) | receiver-type-required |
| `validate_exact_anthropic_payload` | `part.get("type").and_then` | [364](../../src/normalize.rs#L364) | receiver-type-required |
| `validate_exact_anthropic_payload` | `part.get` | [364](../../src/normalize.rs#L364) | receiver-type-required |
| `validate_exact_anthropic_payload` | `Err` | [365](../../src/normalize.rs#L365) | external-constructor-callback-or-unresolved |
| `validate_exact_anthropic_payload` | `"Anthropic content block lacks type".to_owned` | [365](../../src/normalize.rs#L365) | receiver-type-required |
| `validate_exact_anthropic_payload` | `Ok` | [368](../../src/normalize.rs#L368) | external-constructor-callback-or-unresolved |
| `repair_response_argument_strings` | `value             .get_mut("output")             .and_then(Value::as_array_mut)             .into_iter()             .flatten()             .filter_map(&#124;item&#124; item.get_mut("arguments"))             .collect::<Vec<_>>` | [373](../../src/normalize.rs#L373) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut("output")             .and_then(Value::as_array_mut)             .into_iter()             .flatten()             .filter_map` | [373](../../src/normalize.rs#L373) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut("output")             .and_then(Value::as_array_mut)             .into_iter()             .flatten` | [373](../../src/normalize.rs#L373) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut("output")             .and_then(Value::as_array_mut)             .into_iter` | [373](../../src/normalize.rs#L373) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut("output")             .and_then` | [373](../../src/normalize.rs#L373) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut` | [373](../../src/normalize.rs#L373), [381](../../src/normalize.rs#L381) | receiver-type-required |
| `repair_response_argument_strings` | `item.get_mut` | [378](../../src/normalize.rs#L378) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut("choices")             .and_then(Value::as_array_mut)             .into_iter()             .flatten()             .filter_map(&#124;choice&#124; choice.pointer_mut("/message/tool_calls"))             .filter_map(Value::as_array_mut)             .flatten()             .filter_map(&#124;call&#124; call.pointer_mut("/function/arguments"))             .collect::<Vec<_>>` | [381](../../src/normalize.rs#L381) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut("choices")             .and_then(Value::as_array_mut)             .into_iter()             .flatten()             .filter_map(&#124;choice&#124; choice.pointer_mut("/message/tool_calls"))             .filter_map(Value::as_array_mut)             .flatten()             .filter_map` | [381](../../src/normalize.rs#L381) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut("choices")             .and_then(Value::as_array_mut)             .into_iter()             .flatten()             .filter_map(&#124;choice&#124; choice.pointer_mut("/message/tool_calls"))             .filter_map(Value::as_array_mut)             .flatten` | [381](../../src/normalize.rs#L381) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut("choices")             .and_then(Value::as_array_mut)             .into_iter()             .flatten()             .filter_map(&#124;choice&#124; choice.pointer_mut("/message/tool_calls"))             .filter_map` | [381](../../src/normalize.rs#L381) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut("choices")             .and_then(Value::as_array_mut)             .into_iter()             .flatten()             .filter_map` | [381](../../src/normalize.rs#L381) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut("choices")             .and_then(Value::as_array_mut)             .into_iter()             .flatten` | [381](../../src/normalize.rs#L381) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut("choices")             .and_then(Value::as_array_mut)             .into_iter` | [381](../../src/normalize.rs#L381) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut("choices")             .and_then` | [381](../../src/normalize.rs#L381) | receiver-type-required |
| `repair_response_argument_strings` | `choice.pointer_mut` | [386](../../src/normalize.rs#L386) | receiver-type-required |
| `repair_response_argument_strings` | `call.pointer_mut` | [389](../../src/normalize.rs#L389) | receiver-type-required |
| `repair_response_argument_strings` | `argument             .as_str()             .ok_or_else` | [393](../../src/normalize.rs#L393) | receiver-type-required |
| `repair_response_argument_strings` | `argument             .as_str` | [393](../../src/normalize.rs#L393) | receiver-type-required |
| `repair_response_argument_strings` | `"DeepSeek tool arguments must be a string".to_owned` | [395](../../src/normalize.rs#L395) | receiver-type-required |
| `repair_response_argument_strings` | `repair_tool_arguments` | [398](../../src/normalize.rs#L398) | [provider::normalize::repair_tool_arguments](../../src/normalize.rs#L408) |
| `repair_response_argument_strings` | `raw.as_bytes` | [398](../../src/normalize.rs#L398) | receiver-type-required |
| `repair_response_argument_strings` | `Value::String` | [401](../../src/normalize.rs#L401) | external-constructor-callback-or-unresolved |
| `repair_response_argument_strings` | `serde_json_canonicalizer::to_string(&repaired).map_err` | [402](../../src/normalize.rs#L402) | receiver-type-required |
| `repair_response_argument_strings` | `serde_json_canonicalizer::to_string` | [402](../../src/normalize.rs#L402) | external-constructor-callback-or-unresolved |
| `repair_response_argument_strings` | `error.to_string` | [402](../../src/normalize.rs#L402) | receiver-type-required |
| `repair_response_argument_strings` | `Ok` | [405](../../src/normalize.rs#L405) | external-constructor-callback-or-unresolved |
| `repair_tool_arguments` | `bytes.len` | [409](../../src/normalize.rs#L409) | receiver-type-required |
| `repair_tool_arguments` | `Err` | [410](../../src/normalize.rs#L410), [425](../../src/normalize.rs#L425) | external-constructor-callback-or-unresolved |
| `repair_tool_arguments` | `"provider tool arguments exceed the 65536-byte repair bound".to_owned` | [410](../../src/normalize.rs#L410) | receiver-type-required |
| `repair_tool_arguments` | `parse_foreign_value` | [416](../../src/normalize.rs#L416), [420](../../src/normalize.rs#L420), [423](../../src/normalize.rs#L423) | [provider::normalize::parse_foreign_value](../../src/normalize.rs#L3254) |
| `repair_tool_arguments` | `String::from_utf8(bytes.to_vec())         .map_err` | [418](../../src/normalize.rs#L418) | receiver-type-required |
| `repair_tool_arguments` | `String::from_utf8` | [418](../../src/normalize.rs#L418) | external-constructor-callback-or-unresolved |
| `repair_tool_arguments` | `bytes.to_vec` | [418](../../src/normalize.rs#L418) | receiver-type-required |
| `repair_tool_arguments` | `"provider tool arguments are not UTF-8".to_owned` | [419](../../src/normalize.rs#L419) | receiver-type-required |
| `repair_tool_arguments` | `parse_foreign_value(repaired.as_bytes(), "tool arguments").is_err` | [420](../../src/normalize.rs#L420) | receiver-type-required |
| `repair_tool_arguments` | `repaired.as_bytes` | [420](../../src/normalize.rs#L420), [423](../../src/normalize.rs#L423) | receiver-type-required |
| `repair_tool_arguments` | `repair_bare_object_values` | [421](../../src/normalize.rs#L421) | [provider::normalize::repair_bare_object_values](../../src/normalize.rs#L431) |
| `repair_tool_arguments` | `value.is_object` | [424](../../src/normalize.rs#L424) | receiver-type-required |
| `repair_tool_arguments` | `"provider tool arguments must be an object".to_owned` | [425](../../src/normalize.rs#L425) | receiver-type-required |
| `repair_tool_arguments` | `validate_foreign_value` | [427](../../src/normalize.rs#L427) | [provider::normalize::validate_foreign_value](../../src/normalize.rs#L3260) |
| `repair_tool_arguments` | `Ok` | [428](../../src/normalize.rs#L428) | external-constructor-callback-or-unresolved |
| `repair_bare_object_values` | `input.chars().collect::<Vec<_>>` | [432](../../src/normalize.rs#L432) | receiver-type-required |
| `repair_bare_object_values` | `input.chars` | [432](../../src/normalize.rs#L432) | receiver-type-required |
| `repair_bare_object_values` | `String::with_capacity` | [434](../../src/normalize.rs#L434) | external-constructor-callback-or-unresolved |
| `repair_bare_object_values` | `input.len` | [434](../../src/normalize.rs#L434) | receiver-type-required |
| `repair_bare_object_values` | `skip_whitespace` | [591](../../src/normalize.rs#L591), [597](../../src/normalize.rs#L597), [603](../../src/normalize.rs#L603), [607](../../src/normalize.rs#L607), [613](../../src/normalize.rs#L613), [617](../../src/normalize.rs#L617) | external-constructor-callback-or-unresolved |
| `repair_bare_object_values` | `chars.get` | [592](../../src/normalize.rs#L592), [598](../../src/normalize.rs#L598), [608](../../src/normalize.rs#L608), [618](../../src/normalize.rs#L618) | receiver-type-required |
| `repair_bare_object_values` | `Some` | [592](../../src/normalize.rs#L592), [598](../../src/normalize.rs#L598), [608](../../src/normalize.rs#L608) | external-constructor-callback-or-unresolved |
| `repair_bare_object_values` | `input.to_owned` | [593](../../src/normalize.rs#L593), [605](../../src/normalize.rs#L605), [609](../../src/normalize.rs#L609), [615](../../src/normalize.rs#L615), [627](../../src/normalize.rs#L627) | receiver-type-required |
| `repair_bare_object_values` | `output.push` | [595](../../src/normalize.rs#L595), [611](../../src/normalize.rs#L611), [620](../../src/normalize.rs#L620) | receiver-type-required |
| `repair_bare_object_values` | `output.extend` | [599](../../src/normalize.rs#L599), [624](../../src/normalize.rs#L624) | receiver-type-required |
| `repair_bare_object_values` | `chars[index..].iter` | [599](../../src/normalize.rs#L599), [624](../../src/normalize.rs#L624) | receiver-type-required |
| `repair_bare_object_values` | `copy_quoted` | [604](../../src/normalize.rs#L604) | external-constructor-callback-or-unresolved |
| `repair_bare_object_values` | `consume_value` | [614](../../src/normalize.rs#L614) | external-constructor-callback-or-unresolved |
| `skip_whitespace` | `chars.get(*index).is_some_and` | [437](../../src/normalize.rs#L437) | receiver-type-required |
| `skip_whitespace` | `chars.get` | [437](../../src/normalize.rs#L437) | receiver-type-required |
| `skip_whitespace` | `value.is_whitespace` | [437](../../src/normalize.rs#L437) | receiver-type-required |
| `skip_whitespace` | `output.push` | [438](../../src/normalize.rs#L438) | receiver-type-required |
| `copy_quoted` | `chars.get` | [444](../../src/normalize.rs#L444), [449](../../src/normalize.rs#L449), [453](../../src/normalize.rs#L453) | receiver-type-required |
| `copy_quoted` | `Some` | [444](../../src/normalize.rs#L444) | external-constructor-callback-or-unresolved |
| `copy_quoted` | `output.push` | [447](../../src/normalize.rs#L447), [450](../../src/normalize.rs#L450), [456](../../src/normalize.rs#L456) | receiver-type-required |
| `copy_quoted` | `chars.get(*index).copied` | [449](../../src/normalize.rs#L449), [453](../../src/normalize.rs#L453) | receiver-type-required |
| `starts_next_field` | `chars.get(index).is_some_and` | [466](../../src/normalize.rs#L466), [484](../../src/normalize.rs#L484) | receiver-type-required |
| `starts_next_field` | `chars.get` | [466](../../src/normalize.rs#L466), [469](../../src/normalize.rs#L469), [473](../../src/normalize.rs#L473), [484](../../src/normalize.rs#L484), [487](../../src/normalize.rs#L487) | receiver-type-required |
| `starts_next_field` | `value.is_whitespace` | [466](../../src/normalize.rs#L466), [484](../../src/normalize.rs#L484) | receiver-type-required |
| `starts_next_field` | `Some` | [469](../../src/normalize.rs#L469), [487](../../src/normalize.rs#L487) | external-constructor-callback-or-unresolved |
| `starts_next_field` | `chars.get(index).copied` | [473](../../src/normalize.rs#L473) | receiver-type-required |
| `only_whitespace_after` | `chars[index.saturating_add(1)..]             .iter()             .all` | [491](../../src/normalize.rs#L491) | receiver-type-required |
| `only_whitespace_after` | `chars[index.saturating_add(1)..]             .iter` | [491](../../src/normalize.rs#L491) | receiver-type-required |
| `only_whitespace_after` | `index.saturating_add` | [491](../../src/normalize.rs#L491) | receiver-type-required |
| `only_whitespace_after` | `value.is_whitespace` | [493](../../src/normalize.rs#L493) | receiver-type-required |
| `scan_balanced` | `chars.get(*index).copied` | [502](../../src/normalize.rs#L502), [505](../../src/normalize.rs#L505) | receiver-type-required |
| `scan_balanced` | `chars.get` | [502](../../src/normalize.rs#L502), [505](../../src/normalize.rs#L505) | receiver-type-required |
| `scan_balanced` | `depth.checked_sub` | [520](../../src/normalize.rs#L520) | receiver-type-required |
| `scan_balanced` | `Some` | [523](../../src/normalize.rs#L523) | external-constructor-callback-or-unresolved |
| `scan_balanced` | `chars[start..*index].iter().collect` | [523](../../src/normalize.rs#L523) | receiver-type-required |
| `scan_balanced` | `chars[start..*index].iter` | [523](../../src/normalize.rs#L523) | receiver-type-required |
| `consume_value` | `chars.get` | [532](../../src/normalize.rs#L532), [561](../../src/normalize.rs#L561) | receiver-type-required |
| `consume_value` | `copy_quoted` | [533](../../src/normalize.rs#L533) | [provider::normalize::repair_bare_object_values::copy_quoted](../../src/normalize.rs#L443) |
| `consume_value` | `scan_balanced` | [535](../../src/normalize.rs#L535) | [provider::normalize::repair_bare_object_values::scan_balanced](../../src/normalize.rs#L496) |
| `consume_value` | `serde_json::from_str::<Value>(&fragment).is_ok` | [538](../../src/normalize.rs#L538) | receiver-type-required |
| `consume_value` | `serde_json::from_str::<Value>` | [538](../../src/normalize.rs#L538) | external-constructor-callback-or-unresolved |
| `consume_value` | `output.push_str` | [539](../../src/normalize.rs#L539), [548](../../src/normalize.rs#L548), [552](../../src/normalize.rs#L552), [584](../../src/normalize.rs#L584), [586](../../src/normalize.rs#L586) | receiver-type-required |
| `consume_value` | `fragment[1..fragment.len() - 1].trim` | [542](../../src/normalize.rs#L542) | receiver-type-required |
| `consume_value` | `fragment.len` | [542](../../src/normalize.rs#L542) | receiver-type-required |
| `consume_value` | `fragment.starts_with` | [543](../../src/normalize.rs#L543) | receiver-type-required |
| `consume_value` | `inner.is_empty` | [544](../../src/normalize.rs#L544) | receiver-type-required |
| `consume_value` | `inner.contains` | [545](../../src/normalize.rs#L545) | receiver-type-required |
| `consume_value` | `output.push` | [547](../../src/normalize.rs#L547), [549](../../src/normalize.rs#L549) | receiver-type-required |
| `consume_value` | `serde_json::to_string(inner).expect` | [548](../../src/normalize.rs#L548) | receiver-type-required |
| `consume_value` | `serde_json::to_string` | [548](../../src/normalize.rs#L548), [586](../../src/normalize.rs#L586) | external-constructor-callback-or-unresolved |
| `consume_value` | `chars.get(*index).copied` | [561](../../src/normalize.rs#L561) | receiver-type-required |
| `consume_value` | `starts_next_field` | [562](../../src/normalize.rs#L562) | [provider::normalize::repair_bare_object_values::starts_next_field](../../src/normalize.rs#L465) |
| `consume_value` | `Some` | [563](../../src/normalize.rs#L563), [567](../../src/normalize.rs#L567) | external-constructor-callback-or-unresolved |
| `consume_value` | `only_whitespace_after` | [566](../../src/normalize.rs#L566) | [provider::normalize::repair_bare_object_values::only_whitespace_after](../../src/normalize.rs#L490) |
| `consume_value` | `chars[start..end]             .iter()             .collect::<String>()             .trim()             .to_owned` | [575](../../src/normalize.rs#L575) | receiver-type-required |
| `consume_value` | `chars[start..end]             .iter()             .collect::<String>()             .trim` | [575](../../src/normalize.rs#L575) | receiver-type-required |
| `consume_value` | `chars[start..end]             .iter()             .collect::<String>` | [575](../../src/normalize.rs#L575) | receiver-type-required |
| `consume_value` | `chars[start..end]             .iter` | [575](../../src/normalize.rs#L575) | receiver-type-required |
| `consume_value` | `bare.is_empty` | [580](../../src/normalize.rs#L580) | receiver-type-required |
| `consume_value` | `bare.parse::<f64>().is_ok` | [583](../../src/normalize.rs#L583) | receiver-type-required |
| `consume_value` | `bare.parse::<f64>` | [583](../../src/normalize.rs#L583) | receiver-type-required |
| `consume_value` | `serde_json::to_string(&bare).expect` | [586](../../src/normalize.rs#L586) | receiver-type-required |
| `repair_terminal_tool_arguments` | `Ok` | [640](../../src/normalize.rs#L640), [650](../../src/normalize.rs#L650) | external-constructor-callback-or-unresolved |
| `repair_terminal_tool_arguments` | `call.arguments.get(INVALID_ARGUMENTS_KEY).is_some` | [643](../../src/normalize.rs#L643) | receiver-type-required |
| `repair_terminal_tool_arguments` | `call.arguments.get` | [643](../../src/normalize.rs#L643) | receiver-type-required |
| `repair_terminal_tool_arguments` | `serde_json_canonicalizer::to_vec(&call.arguments).map_err` | [647](../../src/normalize.rs#L647) | receiver-type-required |
| `repair_terminal_tool_arguments` | `serde_json_canonicalizer::to_vec` | [647](../../src/normalize.rs#L647) | external-constructor-callback-or-unresolved |
| `repair_terminal_tool_arguments` | `error.to_string` | [647](../../src/normalize.rs#L647) | receiver-type-required |
| `repair_terminal_tool_arguments` | `repair_tool_arguments` | [648](../../src/normalize.rs#L648) | [provider::normalize::repair_tool_arguments](../../src/normalize.rs#L408) |
| `is_context_overflow` | `value.get("error").unwrap_or` | [654](../../src/normalize.rs#L654) | receiver-type-required |
| `is_context_overflow` | `value.get` | [654](../../src/normalize.rs#L654) | receiver-type-required |
| `is_context_overflow` | `["code", "type", "status"]         .into_iter()         .filter_map(&#124;field&#124; error.get(field).and_then(Value::as_str))         .any` | [655](../../src/normalize.rs#L655) | receiver-type-required |
| `is_context_overflow` | `["code", "type", "status"]         .into_iter()         .filter_map` | [655](../../src/normalize.rs#L655) | receiver-type-required |
| `is_context_overflow` | `["code", "type", "status"]         .into_iter` | [655](../../src/normalize.rs#L655) | receiver-type-required |
| `is_context_overflow` | `error.get(field).and_then` | [657](../../src/normalize.rs#L657) | receiver-type-required |
| `is_context_overflow` | `error.get` | [657](../../src/normalize.rs#L657), [682](../../src/normalize.rs#L682), [683](../../src/normalize.rs#L683) | receiver-type-required |
| `is_context_overflow` | `error         .get("status")         .and_then(Value::as_str)         .is_some_and` | [671](../../src/normalize.rs#L671) | receiver-type-required |
| `is_context_overflow` | `error         .get("status")         .and_then` | [671](../../src/normalize.rs#L671) | receiver-type-required |
| `is_context_overflow` | `error         .get` | [671](../../src/normalize.rs#L671) | receiver-type-required |
| `is_context_overflow` | `status.eq_ignore_ascii_case` | [674](../../src/normalize.rs#L674) | receiver-type-required |
| `is_context_overflow` | `error             .get("code")             .and_then(Value::as_str)             .is_some_and` | [675](../../src/normalize.rs#L675) | receiver-type-required |
| `is_context_overflow` | `error             .get("code")             .and_then` | [675](../../src/normalize.rs#L675) | receiver-type-required |
| `is_context_overflow` | `error             .get` | [675](../../src/normalize.rs#L675), [685](../../src/normalize.rs#L685) | receiver-type-required |
| `is_context_overflow` | `code.eq_ignore_ascii_case` | [679](../../src/normalize.rs#L679), [680](../../src/normalize.rs#L680) | receiver-type-required |
| `is_context_overflow` | `error.get("code").and_then` | [682](../../src/normalize.rs#L682) | receiver-type-required |
| `is_context_overflow` | `Some` | [682](../../src/normalize.rs#L682) | external-constructor-callback-or-unresolved |
| `is_context_overflow` | `error.get("status").is_none` | [683](../../src/normalize.rs#L683) | receiver-type-required |
| `is_context_overflow` | `error             .get("message")             .and_then(Value::as_str)             .is_some_and` | [685](../../src/normalize.rs#L685) | receiver-type-required |
| `is_context_overflow` | `error             .get("message")             .and_then` | [685](../../src/normalize.rs#L685) | receiver-type-required |
| `is_context_overflow` | `message.to_ascii_lowercase` | [689](../../src/normalize.rs#L689) | receiver-type-required |
| `is_context_overflow` | `lower.contains` | [690](../../src/normalize.rs#L690), [691](../../src/normalize.rs#L691), [692](../../src/normalize.rs#L692), [693](../../src/normalize.rs#L693) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get("error")                 .or_else(&#124;&#124; outer.and_then(&#124;value&#124; value.get("error")))                 .filter(&#124;error&#124; !error.is_null())                 .cloned` | [705](../../src/normalize.rs#L705), [744](../../src/normalize.rs#L744) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get("error")                 .or_else(&#124;&#124; outer.and_then(&#124;value&#124; value.get("error")))                 .filter` | [705](../../src/normalize.rs#L705), [744](../../src/normalize.rs#L744) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get("error")                 .or_else` | [705](../../src/normalize.rs#L705), [744](../../src/normalize.rs#L744) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get` | [705](../../src/normalize.rs#L705), [718](../../src/normalize.rs#L718), [729](../../src/normalize.rs#L729), [744](../../src/normalize.rs#L744) | receiver-type-required |
| `interactions_status_outcome` | `outer.and_then` | [707](../../src/normalize.rs#L707), [746](../../src/normalize.rs#L746) | receiver-type-required |
| `interactions_status_outcome` | `value.get` | [707](../../src/normalize.rs#L707), [746](../../src/normalize.rs#L746) | receiver-type-required |
| `interactions_status_outcome` | `error.is_null` | [708](../../src/normalize.rs#L708), [747](../../src/normalize.rs#L747) | receiver-type-required |
| `interactions_status_outcome` | `error.as_ref().is_some_and` | [710](../../src/normalize.rs#L710) | receiver-type-required |
| `interactions_status_outcome` | `error.as_ref` | [710](../../src/normalize.rs#L710) | receiver-type-required |
| `interactions_status_outcome` | `Ok` | [715](../../src/normalize.rs#L715), [728](../../src/normalize.rs#L728), [734](../../src/normalize.rs#L734), [740](../../src/normalize.rs#L740), [749](../../src/normalize.rs#L749), [755](../../src/normalize.rs#L755), [756](../../src/normalize.rs#L756) | external-constructor-callback-or-unresolved |
| `interactions_status_outcome` | `container                 .get("incomplete_details")                 .and_then(&#124;details&#124; details.get("reason"))                 .or_else(&#124;&#124; container.get("incomplete_reason"))                 .or_else(&#124;&#124; container.get("reason"))                 .and_then(Value::as_str)                 .map` | [718](../../src/normalize.rs#L718) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get("incomplete_details")                 .and_then(&#124;details&#124; details.get("reason"))                 .or_else(&#124;&#124; container.get("incomplete_reason"))                 .or_else(&#124;&#124; container.get("reason"))                 .and_then` | [718](../../src/normalize.rs#L718) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get("incomplete_details")                 .and_then(&#124;details&#124; details.get("reason"))                 .or_else(&#124;&#124; container.get("incomplete_reason"))                 .or_else` | [718](../../src/normalize.rs#L718) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get("incomplete_details")                 .and_then(&#124;details&#124; details.get("reason"))                 .or_else` | [718](../../src/normalize.rs#L718) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get("incomplete_details")                 .and_then` | [718](../../src/normalize.rs#L718) | receiver-type-required |
| `interactions_status_outcome` | `details.get` | [720](../../src/normalize.rs#L720) | receiver-type-required |
| `interactions_status_outcome` | `container.get` | [721](../../src/normalize.rs#L721), [722](../../src/normalize.rs#L722) | receiver-type-required |
| `interactions_status_outcome` | `finish_from_reason(Some(&reason), has_calls)                     .unwrap_or` | [726](../../src/normalize.rs#L726) | receiver-type-required |
| `interactions_status_outcome` | `finish_from_reason` | [726](../../src/normalize.rs#L726), [756](../../src/normalize.rs#L756) | [provider::normalize::finish_from_reason](../../src/normalize.rs#L2542) |
| `interactions_status_outcome` | `Some` | [726](../../src/normalize.rs#L726), [728](../../src/normalize.rs#L728), [736](../../src/normalize.rs#L736), [751](../../src/normalize.rs#L751) | external-constructor-callback-or-unresolved |
| `interactions_status_outcome` | `container                 .get("continuation_token")                 .and_then(Value::as_str)                 .is_some_and` | [729](../../src/normalize.rs#L729) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get("continuation_token")                 .and_then` | [729](../../src/normalize.rs#L729) | receiver-type-required |
| `interactions_status_outcome` | `token.is_empty` | [732](../../src/normalize.rs#L732) | receiver-type-required |
| `interactions_status_outcome` | `"max_output_tokens".to_owned` | [736](../../src/normalize.rs#L736) | receiver-type-required |
| `interactions_status_outcome` | `"cancelled".to_owned` | [751](../../src/normalize.rs#L751) | receiver-type-required |
| `responses_incomplete_finish_reason` | `response         .get("incomplete_details")         .and_then(&#124;details&#124; details.get("reason"))         .and_then(Value::as_str)         .ok_or` | [761](../../src/normalize.rs#L761) | receiver-type-required |
| `responses_incomplete_finish_reason` | `response         .get("incomplete_details")         .and_then(&#124;details&#124; details.get("reason"))         .and_then` | [761](../../src/normalize.rs#L761) | receiver-type-required |
| `responses_incomplete_finish_reason` | `response         .get("incomplete_details")         .and_then` | [761](../../src/normalize.rs#L761) | receiver-type-required |
| `responses_incomplete_finish_reason` | `response         .get` | [761](../../src/normalize.rs#L761) | receiver-type-required |
| `responses_incomplete_finish_reason` | `details.get` | [763](../../src/normalize.rs#L763) | receiver-type-required |
| `responses_incomplete_finish_reason` | `Err` | [775](../../src/normalize.rs#L775) | external-constructor-callback-or-unresolved |
| `responses_incomplete_finish_reason` | `Ok` | [778](../../src/normalize.rs#L778) | external-constructor-callback-or-unresolved |
| `responses_incomplete_finish_reason` | `reason.to_owned` | [778](../../src/normalize.rs#L778) | receiver-type-required |
| `responses_failed_error` | `response         .get("error")         .filter(&#124;error&#124; error.is_object())         .cloned()         .ok_or` | [782](../../src/normalize.rs#L782) | receiver-type-required |
| `responses_failed_error` | `response         .get("error")         .filter(&#124;error&#124; error.is_object())         .cloned` | [782](../../src/normalize.rs#L782) | receiver-type-required |
| `responses_failed_error` | `response         .get("error")         .filter` | [782](../../src/normalize.rs#L782) | receiver-type-required |
| `responses_failed_error` | `response         .get` | [782](../../src/normalize.rs#L782) | receiver-type-required |
| `responses_failed_error` | `error.is_object` | [784](../../src/normalize.rs#L784) | receiver-type-required |
| `responses_failed_error` | `is_context_overflow` | [787](../../src/normalize.rs#L787) | [provider::normalize::is_context_overflow](../../src/normalize.rs#L653) |
| `responses_failed_error` | `Ok` | [792](../../src/normalize.rs#L792) | external-constructor-callback-or-unresolved |
| `normalize_sse_stream` | `ProviderStreamDecoder::new` | [799](../../src/normalize.rs#L799) | [provider::normalize::ProviderStreamDecoder::new](../../src/normalize.rs#L828) |
| `normalize_sse_stream` | `decoder.push` | [800](../../src/normalize.rs#L800) | receiver-type-required |
| `normalize_sse_stream` | `decoder.finish` | [801](../../src/normalize.rs#L801) | receiver-type-required |
| `normalize_sse_stream` | `frames.extend` | [802](../../src/normalize.rs#L802) | receiver-type-required |
| `normalize_sse_stream` | `Ok` | [803](../../src/normalize.rs#L803) | external-constructor-callback-or-unresolved |
| `normalize_dialect_sse_stream` | `ProviderStreamDecoder::for_dialect` | [810](../../src/normalize.rs#L810) | [provider::normalize::ProviderStreamDecoder::for_dialect](../../src/normalize.rs#L840) |
| `normalize_dialect_sse_stream` | `decoder.push` | [811](../../src/normalize.rs#L811) | receiver-type-required |
| `normalize_dialect_sse_stream` | `decoder.finish` | [812](../../src/normalize.rs#L812) | receiver-type-required |
| `normalize_dialect_sse_stream` | `frames.extend` | [813](../../src/normalize.rs#L813) | receiver-type-required |
| `normalize_dialect_sse_stream` | `Ok` | [814](../../src/normalize.rs#L814) | external-constructor-callback-or-unresolved |
| `new` | `SseDecoder::new` | [832](../../src/normalize.rs#L832) | [provider::sse::SseDecoder::new](../../src/sse.rs#L31) |
| `new` | `StreamAccumulator::default` | [833](../../src/normalize.rs#L833) | external-constructor-callback-or-unresolved |
| `new` | `Vec::new` | [834](../../src/normalize.rs#L834) | external-constructor-callback-or-unresolved |
| `for_dialect` | `dialect.family` | [842](../../src/normalize.rs#L842) | receiver-type-required |
| `for_dialect` | `Some` | [843](../../src/normalize.rs#L843) | external-constructor-callback-or-unresolved |
| `for_dialect` | `SseDecoder::new` | [844](../../src/normalize.rs#L844) | [provider::sse::SseDecoder::new](../../src/sse.rs#L31) |
| `for_dialect` | `StreamAccumulator::default` | [845](../../src/normalize.rs#L845) | external-constructor-callback-or-unresolved |
| `for_dialect` | `Vec::new` | [846](../../src/normalize.rs#L846) | external-constructor-callback-or-unresolved |
| `completed_fragments` | `self.accumulator             .completed_fragments` | [864](../../src/normalize.rs#L864) | receiver-type-required |
| `push` | `self.raw.extend_from_slice` | [869](../../src/normalize.rs#L869) | receiver-type-required |
| `push` | `self.sse.push(bytes).map_err` | [870](../../src/normalize.rs#L870) | receiver-type-required |
| `push` | `self.sse.push` | [870](../../src/normalize.rs#L870) | receiver-type-required |
| `push` | `error.to_string` | [870](../../src/normalize.rs#L870) | receiver-type-required |
| `push` | `self.consume` | [871](../../src/normalize.rs#L871) | [provider::normalize::ProviderStreamDecoder::consume](../../src/normalize.rs#L887) |
| `push` | `Ok` | [872](../../src/normalize.rs#L872) | external-constructor-callback-or-unresolved |
| `push` | `std::mem::take` | [872](../../src/normalize.rs#L872) | external-constructor-callback-or-unresolved |
| `finish` | `std::mem::take(&mut self.sse)             .finish_events()             .map_err` | [876](../../src/normalize.rs#L876) | receiver-type-required |
| `finish` | `std::mem::take(&mut self.sse)             .finish_events` | [876](../../src/normalize.rs#L876) | receiver-type-required |
| `finish` | `std::mem::take` | [876](../../src/normalize.rs#L876), [880](../../src/normalize.rs#L880) | external-constructor-callback-or-unresolved |
| `finish` | `error.to_string` | [878](../../src/normalize.rs#L878) | receiver-type-required |
| `finish` | `self.consume` | [879](../../src/normalize.rs#L879) | [provider::normalize::ProviderStreamDecoder::consume](../../src/normalize.rs#L887) |
| `finish` | `self             .accumulator             .finish` | [881](../../src/normalize.rs#L881) | receiver-type-required |
| `finish` | `Ok` | [884](../../src/normalize.rs#L884) | external-constructor-callback-or-unresolved |
| `consume` | `self.completed_events.saturating_add` | [889](../../src/normalize.rs#L889) | receiver-type-required |
| `consume` | `parse_ijson` | [894](../../src/normalize.rs#L894) | [provider::normalize::parse_ijson](../../src/normalize.rs#L3249) |
| `consume` | `event.data.as_bytes` | [894](../../src/normalize.rs#L894) | receiver-type-required |
| `consume` | `self.accumulator                 .consume` | [895](../../src/normalize.rs#L895) | receiver-type-required |
| `consume` | `Ok` | [898](../../src/normalize.rs#L898) | external-constructor-callback-or-unresolved |
| `validate_completed_response_call` | `Err` | [939](../../src/normalize.rs#L939), [953](../../src/normalize.rs#L953) | external-constructor-callback-or-unresolved |
| `validate_completed_response_call` | `"completed tool identity differs from response manifest".to_owned` | [939](../../src/normalize.rs#L939) | receiver-type-required |
| `validate_completed_response_call` | `required_string` | [941](../../src/normalize.rs#L941) | [provider::normalize::required_string](../../src/normalize.rs#L3281) |
| `validate_completed_response_call` | `parse_ijson` | [943](../../src/normalize.rs#L943), [944](../../src/normalize.rs#L944) | [provider::normalize::parse_ijson](../../src/normalize.rs#L3249) |
| `validate_completed_response_call` | `arguments.as_bytes` | [943](../../src/normalize.rs#L943) | receiver-type-required |
| `validate_completed_response_call` | `call.arguments.as_bytes` | [944](../../src/normalize.rs#L944) | receiver-type-required |
| `validate_completed_response_call` | `"completed tool arguments differ from response manifest".to_owned` | [953](../../src/normalize.rs#L953) | receiver-type-required |
| `validate_completed_response_call` | `Ok` | [955](../../src/normalize.rs#L955) | external-constructor-callback-or-unresolved |
| `invalid_arguments_sentinel` | `raw.len().min` | [966](../../src/normalize.rs#L966) | receiver-type-required |
| `invalid_arguments_sentinel` | `raw.len` | [966](../../src/normalize.rs#L966) | receiver-type-required |
| `invalid_arguments_sentinel` | `raw.is_char_boundary` | [967](../../src/normalize.rs#L967) | receiver-type-required |
| `invalid_arguments_detail` | `arguments         .get(INVALID_ARGUMENTS_KEY)?         .get` | [977](../../src/normalize.rs#L977) | receiver-type-required |
| `invalid_arguments_detail` | `arguments         .get` | [977](../../src/normalize.rs#L977) | receiver-type-required |
| `invalid_arguments_detail` | `Some` | [980](../../src/normalize.rs#L980) | external-constructor-callback-or-unresolved |
| `resolve_call_arguments_or_sentinel` | `resolve_call_arguments(call, dialect)         .unwrap_or_else` | [990](../../src/normalize.rs#L990) | receiver-type-required |
| `resolve_call_arguments_or_sentinel` | `resolve_call_arguments` | [990](../../src/normalize.rs#L990) | [provider::normalize::resolve_call_arguments](../../src/normalize.rs#L996) |
| `resolve_call_arguments_or_sentinel` | `invalid_arguments_sentinel` | [991](../../src/normalize.rs#L991) | [provider::normalize::invalid_arguments_sentinel](../../src/normalize.rs#L965) |
| `resolve_call_arguments` | `call.value_arguments.as_ref` | [997](../../src/normalize.rs#L997) | receiver-type-required |
| `resolve_call_arguments` | `call.arguments.is_empty` | [998](../../src/normalize.rs#L998) | receiver-type-required |
| `resolve_call_arguments` | `value.clone` | [999](../../src/normalize.rs#L999) | receiver-type-required |
| `resolve_call_arguments` | `repair_tool_arguments` | [1001](../../src/normalize.rs#L1001), [1006](../../src/normalize.rs#L1006) | [provider::normalize::repair_tool_arguments](../../src/normalize.rs#L408) |
| `resolve_call_arguments` | `call.arguments.as_bytes` | [1001](../../src/normalize.rs#L1001), [1003](../../src/normalize.rs#L1003), [1006](../../src/normalize.rs#L1006), [1008](../../src/normalize.rs#L1008) | receiver-type-required |
| `resolve_call_arguments` | `parse_ijson` | [1003](../../src/normalize.rs#L1003), [1008](../../src/normalize.rs#L1008) | [provider::normalize::parse_ijson](../../src/normalize.rs#L3249) |
| `resolve_call_arguments` | `validate_foreign_value` | [1010](../../src/normalize.rs#L1010) | [provider::normalize::validate_foreign_value](../../src/normalize.rs#L3260) |
| `resolve_call_arguments` | `Ok` | [1011](../../src/normalize.rs#L1011) | external-constructor-callback-or-unresolved |
| `mark_call_ready` | `self.calls.get_mut` | [1020](../../src/normalize.rs#L1020) | receiver-type-required |
| `mark_call_ready` | `Ok` | [1021](../../src/normalize.rs#L1021), [1024](../../src/normalize.rs#L1024), [1037](../../src/normalize.rs#L1037) | external-constructor-callback-or-unresolved |
| `mark_call_ready` | `call.id.is_empty` | [1026](../../src/normalize.rs#L1026) | receiver-type-required |
| `mark_call_ready` | `call.name.is_empty` | [1026](../../src/normalize.rs#L1026) | receiver-type-required |
| `mark_call_ready` | `Err` | [1027](../../src/normalize.rs#L1027) | external-constructor-callback-or-unresolved |
| `mark_call_ready` | `"completed tool arguments lack identity".to_owned` | [1027](../../src/normalize.rs#L1027) | receiver-type-required |
| `mark_call_ready` | `resolve_call_arguments_or_sentinel` | [1029](../../src/normalize.rs#L1029) | [provider::normalize::resolve_call_arguments_or_sentinel](../../src/normalize.rs#L989) |
| `mark_call_ready` | `call.id.clone` | [1032](../../src/normalize.rs#L1032) | receiver-type-required |
| `mark_call_ready` | `call.name.clone` | [1033](../../src/normalize.rs#L1033) | receiver-type-required |
| `mark_call_ready` | `self.frames.push` | [1036](../../src/normalize.rs#L1036) | receiver-type-required |
| `mark_call_ready` | `ProviderFrame::ToolCallReady` | [1036](../../src/normalize.rs#L1036) | external-constructor-callback-or-unresolved |
| `completed_fragments` | `(self.calls.values().any(&#124;call&#124; call.arguments_done)                 && !self.google_parts.is_empty())             .then` | [1047](../../src/normalize.rs#L1047) | receiver-type-required |
| `completed_fragments` | `self.calls.values().any` | [1047](../../src/normalize.rs#L1047) | receiver-type-required |
| `completed_fragments` | `self.calls.values` | [1047](../../src/normalize.rs#L1047) | receiver-type-required |
| `completed_fragments` | `self.google_parts.is_empty` | [1048](../../src/normalize.rs#L1048) | receiver-type-required |
| `completed_fragments` | `Vec::new` | [1064](../../src/normalize.rs#L1064) | external-constructor-callback-or-unresolved |
| `completed_fragments` | `self.calls.get(index).filter` | [1066](../../src/normalize.rs#L1066) | receiver-type-required |
| `completed_fragments` | `self.calls.get` | [1066](../../src/normalize.rs#L1066) | receiver-type-required |
| `completed_fragments` | `self.completed_items.contains` | [1067](../../src/normalize.rs#L1067) | receiver-type-required |
| `completed_fragments` | `call.is_none` | [1067](../../src/normalize.rs#L1067) | receiver-type-required |
| `completed_fragments` | `item.clone` | [1070](../../src/normalize.rs#L1070) | receiver-type-required |
| `completed_fragments` | `resolve_call_arguments_or_sentinel` | [1072](../../src/normalize.rs#L1072) | [provider::normalize::resolve_call_arguments_or_sentinel](../../src/normalize.rs#L989) |
| `completed_fragments` | `item.as_object_mut` | [1073](../../src/normalize.rs#L1073) | receiver-type-required |
| `completed_fragments` | `object.insert` | [1075](../../src/normalize.rs#L1075), [1079](../../src/normalize.rs#L1079), [1080](../../src/normalize.rs#L1080), [1082](../../src/normalize.rs#L1082), [1083](../../src/normalize.rs#L1083), [1084](../../src/normalize.rs#L1084), [1086](../../src/normalize.rs#L1086) | receiver-type-required |
| `completed_fragments` | `"arguments".to_owned` | [1076](../../src/normalize.rs#L1076), [1082](../../src/normalize.rs#L1082) | receiver-type-required |
| `completed_fragments` | `Value::String` | [1077](../../src/normalize.rs#L1077), [1079](../../src/normalize.rs#L1079), [1080](../../src/normalize.rs#L1080), [1083](../../src/normalize.rs#L1083), [1084](../../src/normalize.rs#L1084) | external-constructor-callback-or-unresolved |
| `completed_fragments` | `serde_json_canonicalizer::to_string(&arguments).ok` | [1077](../../src/normalize.rs#L1077) | receiver-type-required |
| `completed_fragments` | `serde_json_canonicalizer::to_string` | [1077](../../src/normalize.rs#L1077) | external-constructor-callback-or-unresolved |
| `completed_fragments` | `"call_id".to_owned` | [1079](../../src/normalize.rs#L1079) | receiver-type-required |
| `completed_fragments` | `call.id.clone` | [1079](../../src/normalize.rs#L1079), [1083](../../src/normalize.rs#L1083) | receiver-type-required |
| `completed_fragments` | `"name".to_owned` | [1080](../../src/normalize.rs#L1080), [1084](../../src/normalize.rs#L1084) | receiver-type-required |
| `completed_fragments` | `call.name.clone` | [1080](../../src/normalize.rs#L1080), [1084](../../src/normalize.rs#L1084) | receiver-type-required |
| `completed_fragments` | `"id".to_owned` | [1083](../../src/normalize.rs#L1083) | receiver-type-required |
| `completed_fragments` | `"input".to_owned` | [1086](../../src/normalize.rs#L1086) | receiver-type-required |
| `completed_fragments` | `fragments.push` | [1089](../../src/normalize.rs#L1089) | receiver-type-required |
| `completed_fragments` | `(!fragments.is_empty()).then_some` | [1091](../../src/normalize.rs#L1091) | receiver-type-required |
| `completed_fragments` | `fragments.is_empty` | [1091](../../src/normalize.rs#L1091) | receiver-type-required |
| `completed_fragments` | `Value::Array` | [1091](../../src/normalize.rs#L1091) | external-constructor-callback-or-unresolved |
| `consume` | `is_google_trailing_metadata` | [1101](../../src/normalize.rs#L1101) | [provider::normalize::is_google_trailing_metadata](../../src/normalize.rs#L2461) |
| `consume` | `Err` | [1103](../../src/normalize.rs#L1103) | external-constructor-callback-or-unresolved |
| `consume` | `"provider data follows terminal".to_owned` | [1103](../../src/normalize.rs#L1103) | receiver-type-required |
| `consume` | `self.responses` | [1106](../../src/normalize.rs#L1106) | [provider::normalize::StreamAccumulator::responses](../../src/normalize.rs#L1154) |
| `consume` | `self.interactions` | [1107](../../src/normalize.rs#L1107) | [provider::normalize::StreamAccumulator::interactions](../../src/normalize.rs#L1389) |
| `consume` | `self.anthropic` | [1108](../../src/normalize.rs#L1108) | [provider::normalize::StreamAccumulator::anthropic](../../src/normalize.rs#L1624) |
| `consume` | `self.chat` | [1109](../../src/normalize.rs#L1109) | [provider::normalize::StreamAccumulator::chat](../../src/normalize.rs#L1757) |
| `consume` | `self.google` | [1110](../../src/normalize.rs#L1110) | [provider::normalize::StreamAccumulator::google](../../src/normalize.rs#L1869) |
| `consume` | `value.get("type").and_then` | [1114](../../src/normalize.rs#L1114) | receiver-type-required |
| `consume` | `value.get` | [1114](../../src/normalize.rs#L1114), [1127](../../src/normalize.rs#L1127), [1138](../../src/normalize.rs#L1138), [1141](../../src/normalize.rs#L1141), [1143](../../src/normalize.rs#L1143), [1144](../../src/normalize.rs#L1144), [1145](../../src/normalize.rs#L1145) | receiver-type-required |
| `consume` | `value.get("response").and_then` | [1127](../../src/normalize.rs#L1127) | receiver-type-required |
| `consume` | `v.get` | [1127](../../src/normalize.rs#L1127), [1138](../../src/normalize.rs#L1138), [1141](../../src/normalize.rs#L1141) | receiver-type-required |
| `consume` | `value.get("interaction").and_then` | [1138](../../src/normalize.rs#L1138) | receiver-type-required |
| `consume` | `Some` | [1140](../../src/normalize.rs#L1140), [1143](../../src/normalize.rs#L1143) | external-constructor-callback-or-unresolved |
| `consume` | `value.get("message").and_then` | [1141](../../src/normalize.rs#L1141) | receiver-type-required |
| `consume` | `usage_from_any` | [1148](../../src/normalize.rs#L1148) | [provider::normalize::usage_from_any](../../src/normalize.rs#L3103) |
| `consume` | `self.frames.push` | [1149](../../src/normalize.rs#L1149) | receiver-type-required |
| `consume` | `ProviderFrame::UsageDelta` | [1149](../../src/normalize.rs#L1149) | external-constructor-callback-or-unresolved |
| `consume` | `Ok` | [1151](../../src/normalize.rs#L1151) | external-constructor-callback-or-unresolved |
| `responses` | `value.get("type").and_then` | [1155](../../src/normalize.rs#L1155) | receiver-type-required |
| `responses` | `value.get` | [1155](../../src/normalize.rs#L1155), [1178](../../src/normalize.rs#L1178), [1192](../../src/normalize.rs#L1192), [1198](../../src/normalize.rs#L1198), [1213](../../src/normalize.rs#L1213), [1328](../../src/normalize.rs#L1328), [1357](../../src/normalize.rs#L1357), [1364](../../src/normalize.rs#L1364) | receiver-type-required |
| `responses` | `delta_string` | [1157](../../src/normalize.rs#L1157), [1162](../../src/normalize.rs#L1162), [1167](../../src/normalize.rs#L1167), [1172](../../src/normalize.rs#L1172), [1204](../../src/normalize.rs#L1204) | [provider::normalize::delta_string](../../src/normalize.rs#L3273) |
| `responses` | `append_response_part_text` | [1158](../../src/normalize.rs#L1158), [1163](../../src/normalize.rs#L1163), [1168](../../src/normalize.rs#L1168) | [provider::normalize::append_response_part_text](../../src/normalize.rs#L2413) |
| `responses` | `self.push_text` | [1159](../../src/normalize.rs#L1159) | [provider::normalize::StreamAccumulator::push_text](../../src/normalize.rs#L1952) |
| `responses` | `self.push_reasoning` | [1164](../../src/normalize.rs#L1164), [1169](../../src/normalize.rs#L1169) | [provider::normalize::StreamAccumulator::push_reasoning](../../src/normalize.rs#L1957) |
| `responses` | `append_response_part_refusal` | [1173](../../src/normalize.rs#L1173) | [provider::normalize::append_response_part_refusal](../../src/normalize.rs#L2422) |
| `responses` | `self.refusal_text.push_str` | [1174](../../src/normalize.rs#L1174), [1180](../../src/normalize.rs#L1180) | receiver-type-required |
| `responses` | `self.refusal_text.is_empty` | [1177](../../src/normalize.rs#L1177), [1272](../../src/normalize.rs#L1272) | receiver-type-required |
| `responses` | `value.get("refusal").and_then` | [1178](../../src/normalize.rs#L1178) | receiver-type-required |
| `responses` | `value                     .get("output_index")                     .and_then(Value::as_u64)                     .unwrap_or` | [1184](../../src/normalize.rs#L1184), [1321](../../src/normalize.rs#L1321) | receiver-type-required |
| `responses` | `value                     .get("output_index")                     .and_then` | [1184](../../src/normalize.rs#L1184), [1321](../../src/normalize.rs#L1321) | receiver-type-required |
| `responses` | `value                     .get` | [1184](../../src/normalize.rs#L1184), [1245](../../src/normalize.rs#L1245), [1289](../../src/normalize.rs#L1289), [1321](../../src/normalize.rs#L1321) | receiver-type-required |
| `responses` | `self.calls.entry(index).or_default` | [1188](../../src/normalize.rs#L1188), [1220](../../src/normalize.rs#L1220), [1229](../../src/normalize.rs#L1229), [1325](../../src/normalize.rs#L1325) | receiver-type-required |
| `responses` | `self.calls.entry` | [1188](../../src/normalize.rs#L1188), [1220](../../src/normalize.rs#L1220), [1229](../../src/normalize.rs#L1229), [1325](../../src/normalize.rs#L1325) | receiver-type-required |
| `responses` | `Err` | [1190](../../src/normalize.rs#L1190), [1194](../../src/normalize.rs#L1194), [1200](../../src/normalize.rs#L1200), [1215](../../src/normalize.rs#L1215), [1227](../../src/normalize.rs#L1227), [1232](../../src/normalize.rs#L1232), [1243](../../src/normalize.rs#L1243), [1250](../../src/normalize.rs#L1250), [1302](../../src/normalize.rs#L1302), [1330](../../src/normalize.rs#L1330), [1336](../../src/normalize.rs#L1336), [1359](../../src/normalize.rs#L1359), [1366](../../src/normalize.rs#L1366), [1384](../../src/normalize.rs#L1384) | external-constructor-callback-or-unresolved |
| `responses` | `"tool arguments delta follows arguments.done".to_owned` | [1190](../../src/normalize.rs#L1190) | receiver-type-required |
| `responses` | `value.get("call_id").and_then` | [1192](../../src/normalize.rs#L1192) | receiver-type-required |
| `responses` | `call.id.is_empty` | [1193](../../src/normalize.rs#L1193), [1231](../../src/normalize.rs#L1231) | receiver-type-required |
| `responses` | `"tool identity changed during arguments stream".to_owned` | [1194](../../src/normalize.rs#L1194) | receiver-type-required |
| `responses` | `id.to_owned` | [1196](../../src/normalize.rs#L1196) | receiver-type-required |
| `responses` | `value.get("name").and_then` | [1198](../../src/normalize.rs#L1198), [1328](../../src/normalize.rs#L1328) | receiver-type-required |
| `responses` | `call.name.is_empty` | [1199](../../src/normalize.rs#L1199), [1208](../../src/normalize.rs#L1208), [1329](../../src/normalize.rs#L1329), [1343](../../src/normalize.rs#L1343) | receiver-type-required |
| `responses` | `"tool name changed during arguments stream".to_owned` | [1200](../../src/normalize.rs#L1200), [1330](../../src/normalize.rs#L1330) | receiver-type-required |
| `responses` | `name.to_owned` | [1202](../../src/normalize.rs#L1202), [1332](../../src/normalize.rs#L1332) | receiver-type-required |
| `responses` | `call.arguments.push_str` | [1205](../../src/normalize.rs#L1205) | receiver-type-required |
| `responses` | `self.frames.push` | [1206](../../src/normalize.rs#L1206), [1341](../../src/normalize.rs#L1341) | receiver-type-required |
| `responses` | `call.id.clone` | [1207](../../src/normalize.rs#L1207), [1342](../../src/normalize.rs#L1342) | receiver-type-required |
| `responses` | `(!call.name.is_empty()).then` | [1208](../../src/normalize.rs#L1208), [1343](../../src/normalize.rs#L1343) | receiver-type-required |
| `responses` | `call.name.clone` | [1208](../../src/normalize.rs#L1208), [1343](../../src/normalize.rs#L1343) | receiver-type-required |
| `responses` | `value.get("item").ok_or` | [1213](../../src/normalize.rs#L1213), [1364](../../src/normalize.rs#L1364) | receiver-type-required |
| `responses` | `item.is_object` | [1214](../../src/normalize.rs#L1214), [1365](../../src/normalize.rs#L1365) | receiver-type-required |
| `responses` | `item.get("type").and_then(Value::as_str).is_none` | [1214](../../src/normalize.rs#L1214), [1365](../../src/normalize.rs#L1365) | receiver-type-required |
| `responses` | `item.get("type").and_then` | [1214](../../src/normalize.rs#L1214), [1219](../../src/normalize.rs#L1219), [1365](../../src/normalize.rs#L1365) | receiver-type-required |
| `responses` | `item.get` | [1214](../../src/normalize.rs#L1214), [1219](../../src/normalize.rs#L1219), [1365](../../src/normalize.rs#L1365) | receiver-type-required |
| `responses` | `"output_item.added has an invalid item".to_owned` | [1215](../../src/normalize.rs#L1215) | receiver-type-required |
| `responses` | `optional_usize(value, "output_index")?.unwrap_or` | [1217](../../src/normalize.rs#L1217), [1368](../../src/normalize.rs#L1368) | receiver-type-required |
| `responses` | `optional_usize` | [1217](../../src/normalize.rs#L1217), [1368](../../src/normalize.rs#L1368) | [provider::normalize::optional_usize](../../src/normalize.rs#L2508) |
| `responses` | `self.response_items.insert` | [1218](../../src/normalize.rs#L1218), [1372](../../src/normalize.rs#L1372) | receiver-type-required |
| `responses` | `item.clone` | [1218](../../src/normalize.rs#L1218), [1372](../../src/normalize.rs#L1372) | receiver-type-required |
| `responses` | `Some` | [1219](../../src/normalize.rs#L1219), [1276](../../src/normalize.rs#L1276), [1287](../../src/normalize.rs#L1287), [1301](../../src/normalize.rs#L1301), [1305](../../src/normalize.rs#L1305), [1308](../../src/normalize.rs#L1308), [1313](../../src/normalize.rs#L1313) | external-constructor-callback-or-unresolved |
| `responses` | `required_string` | [1221](../../src/normalize.rs#L1221), [1222](../../src/normalize.rs#L1222), [1230](../../src/normalize.rs#L1230), [1334](../../src/normalize.rs#L1334) | [provider::normalize::required_string](../../src/normalize.rs#L3281) |
| `responses` | `dialect.is_some_and` | [1224](../../src/normalize.rs#L1224) | receiver-type-required |
| `responses` | `"native client tool search requires OpenAI Responses".into` | [1227](../../src/normalize.rs#L1227) | receiver-type-required |
| `responses` | `id.is_empty` | [1231](../../src/normalize.rs#L1231) | receiver-type-required |
| `responses` | `"native search call changed identity".into` | [1232](../../src/normalize.rs#L1232) | receiver-type-required |
| `responses` | `"tool_search".into` | [1235](../../src/normalize.rs#L1235) | receiver-type-required |
| `responses` | `"duplicate provider terminal".to_owned` | [1243](../../src/normalize.rs#L1243) | receiver-type-required |
| `responses` | `value                     .get("response")                     .ok_or` | [1245](../../src/normalize.rs#L1245) | receiver-type-required |
| `responses` | `response.get` | [1248](../../src/normalize.rs#L1248), [1282](../../src/normalize.rs#L1282), [1293](../../src/normalize.rs#L1293) | receiver-type-required |
| `responses` | `output.is_array` | [1249](../../src/normalize.rs#L1249) | receiver-type-required |
| `responses` | `"Responses terminal output must be an array".to_owned` | [1250](../../src/normalize.rs#L1250) | receiver-type-required |
| `responses` | `output                                 .as_array()                                 .expect("validated output")                                 .get(*index)                                 .ok_or` | [1254](../../src/normalize.rs#L1254) | receiver-type-required |
| `responses` | `output                                 .as_array()                                 .expect("validated output")                                 .get` | [1254](../../src/normalize.rs#L1254) | receiver-type-required |
| `responses` | `output                                 .as_array()                                 .expect` | [1254](../../src/normalize.rs#L1254) | receiver-type-required |
| `responses` | `output                                 .as_array` | [1254](../../src/normalize.rs#L1254) | receiver-type-required |
| `responses` | `validate_completed_response_call` | [1259](../../src/normalize.rs#L1259), [1370](../../src/normalize.rs#L1370) | [provider::normalize::validate_completed_response_call](../../src/normalize.rs#L937) |
| `responses` | `output                         .as_array()                         .expect("validated output")                         .iter()                         .enumerate` | [1262](../../src/normalize.rs#L1262) | receiver-type-required |
| `responses` | `output                         .as_array()                         .expect("validated output")                         .iter` | [1262](../../src/normalize.rs#L1262) | receiver-type-required |
| `responses` | `output                         .as_array()                         .expect` | [1262](../../src/normalize.rs#L1262) | receiver-type-required |
| `responses` | `output                         .as_array` | [1262](../../src/normalize.rs#L1262) | receiver-type-required |
| `responses` | `self.record_native_search_call` | [1269](../../src/normalize.rs#L1269), [1375](../../src/normalize.rs#L1375) | [provider::normalize::StreamAccumulator::record_native_search_call](../../src/normalize.rs#L1599) |
| `responses` | `extract_responses_refusal` | [1274](../../src/normalize.rs#L1274) | [provider::normalize::extract_responses_refusal](../../src/normalize.rs#L2489) |
| `responses` | `output.as_array().expect` | [1274](../../src/normalize.rs#L1274) | receiver-type-required |
| `responses` | `output.as_array` | [1274](../../src/normalize.rs#L1274) | receiver-type-required |
| `responses` | `output.clone` | [1276](../../src/normalize.rs#L1276) | receiver-type-required |
| `responses` | `response                     .get("id")                     .and_then(Value::as_str)                     .map` | [1278](../../src/normalize.rs#L1278) | receiver-type-required |
| `responses` | `response                     .get("id")                     .and_then` | [1278](../../src/normalize.rs#L1278) | receiver-type-required |
| `responses` | `response                     .get` | [1278](../../src/normalize.rs#L1278), [1283](../../src/normalize.rs#L1283) | receiver-type-required |
| `responses` | `usage_from_any` | [1282](../../src/normalize.rs#L1282) | [provider::normalize::usage_from_any](../../src/normalize.rs#L3103) |
| `responses` | `response                     .get("input_transformations")                     .filter` | [1283](../../src/normalize.rs#L1283) | receiver-type-required |
| `responses` | `v.is_array` | [1285](../../src/normalize.rs#L1285) | receiver-type-required |
| `responses` | `changes.clone` | [1287](../../src/normalize.rs#L1287) | receiver-type-required |
| `responses` | `value                     .get("type")                     .and_then(Value::as_str)                     .unwrap_or_default` | [1289](../../src/normalize.rs#L1289) | receiver-type-required |
| `responses` | `value                     .get("type")                     .and_then` | [1289](../../src/normalize.rs#L1289) | receiver-type-required |
| `responses` | `response.get("status").and_then` | [1293](../../src/normalize.rs#L1293) | receiver-type-required |
| `responses` | `responses_incomplete_finish_reason` | [1307](../../src/normalize.rs#L1307) | [provider::normalize::responses_incomplete_finish_reason](../../src/normalize.rs#L760) |
| `responses` | `responses_failed_error` | [1312](../../src/normalize.rs#L1312) | [provider::normalize::responses_failed_error](../../src/normalize.rs#L781) |
| `responses` | `finish_from_reason` | [1316](../../src/normalize.rs#L1316) | [provider::normalize::finish_from_reason](../../src/normalize.rs#L2542) |
| `responses` | `self.calls.is_empty` | [1316](../../src/normalize.rs#L1316) | receiver-type-required |
| `responses` | `call.arguments.is_empty` | [1335](../../src/normalize.rs#L1335), [1340](../../src/normalize.rs#L1340) | receiver-type-required |
| `responses` | `"arguments.done differs from streamed tool arguments".to_owned` | [1336](../../src/normalize.rs#L1336) | receiver-type-required |
| `responses` | `arguments.is_empty` | [1340](../../src/normalize.rs#L1340) | receiver-type-required |
| `responses` | `arguments.clone` | [1344](../../src/normalize.rs#L1344) | receiver-type-required |
| `responses` | `self.mark_call_ready` | [1351](../../src/normalize.rs#L1351) | [provider::normalize::StreamAccumulator::mark_call_ready](../../src/normalize.rs#L1019) |
| `responses` | `value.get("part").ok_or` | [1357](../../src/normalize.rs#L1357) | receiver-type-required |
| `responses` | `part.is_object` | [1358](../../src/normalize.rs#L1358) | receiver-type-required |
| `responses` | `part.get("type").and_then(Value::as_str).is_none` | [1358](../../src/normalize.rs#L1358) | receiver-type-required |
| `responses` | `part.get("type").and_then` | [1358](../../src/normalize.rs#L1358) | receiver-type-required |
| `responses` | `part.get` | [1358](../../src/normalize.rs#L1358) | receiver-type-required |
| `responses` | `"content_part event has an invalid part".to_owned` | [1359](../../src/normalize.rs#L1359) | receiver-type-required |
| `responses` | `upsert_response_part` | [1361](../../src/normalize.rs#L1361) | [provider::normalize::upsert_response_part](../../src/normalize.rs#L2386) |
| `responses` | `part.clone` | [1361](../../src/normalize.rs#L1361) | receiver-type-required |
| `responses` | `"output_item.done has an invalid item".to_owned` | [1366](../../src/normalize.rs#L1366) | receiver-type-required |
| `responses` | `self.calls.get(&index).filter` | [1369](../../src/normalize.rs#L1369) | receiver-type-required |
| `responses` | `self.calls.get` | [1369](../../src/normalize.rs#L1369) | receiver-type-required |
| `responses` | `self.completed_items.insert` | [1373](../../src/normalize.rs#L1373) | receiver-type-required |
| `responses` | `self.record_stream_error` | [1379](../../src/normalize.rs#L1379) | [provider::normalize::StreamAccumulator::record_stream_error](../../src/normalize.rs#L1942) |
| `responses` | `"provider event lacks type".to_owned` | [1384](../../src/normalize.rs#L1384) | receiver-type-required |
| `responses` | `Ok` | [1386](../../src/normalize.rs#L1386) | external-constructor-callback-or-unresolved |
| `interactions` | `value             .get("event_type")             .or_else(&#124;&#124; value.get("type"))             .and_then` | [1390](../../src/normalize.rs#L1390) | receiver-type-required |
| `interactions` | `value             .get("event_type")             .or_else` | [1390](../../src/normalize.rs#L1390) | receiver-type-required |
| `interactions` | `value             .get` | [1390](../../src/normalize.rs#L1390) | receiver-type-required |
| `interactions` | `value.get` | [1392](../../src/normalize.rs#L1392), [1416](../../src/normalize.rs#L1416), [1451](../../src/normalize.rs#L1451) | receiver-type-required |
| `interactions` | `value                     .get("interaction")                     .ok_or` | [1396](../../src/normalize.rs#L1396), [1566](../../src/normalize.rs#L1566) | receiver-type-required |
| `interactions` | `value                     .get` | [1396](../../src/normalize.rs#L1396), [1414](../../src/normalize.rs#L1414), [1566](../../src/normalize.rs#L1566) | receiver-type-required |
| `interactions` | `Some` | [1399](../../src/normalize.rs#L1399), [1445](../../src/normalize.rs#L1445), [1475](../../src/normalize.rs#L1475), [1515](../../src/normalize.rs#L1515), [1532](../../src/normalize.rs#L1532), [1578](../../src/normalize.rs#L1578), [1583](../../src/normalize.rs#L1583), [1587](../../src/normalize.rs#L1587) | external-constructor-callback-or-unresolved |
| `interactions` | `required_string` | [1399](../../src/normalize.rs#L1399), [1409](../../src/normalize.rs#L1409), [1439](../../src/normalize.rs#L1439), [1442](../../src/normalize.rs#L1442), [1497](../../src/normalize.rs#L1497), [1512](../../src/normalize.rs#L1512), [1515](../../src/normalize.rs#L1515) | [provider::normalize::required_string](../../src/normalize.rs#L3281) |
| `interactions` | `self.frames.push` | [1400](../../src/normalize.rs#L1400), [1410](../../src/normalize.rs#L1410), [1526](../../src/normalize.rs#L1526), [1541](../../src/normalize.rs#L1541) | receiver-type-required |
| `interactions` | `ProviderFrame::Status` | [1400](../../src/normalize.rs#L1400), [1410](../../src/normalize.rs#L1410) | external-constructor-callback-or-unresolved |
| `interactions` | `interaction                         .get("status")                         .and_then(Value::as_str)                         .unwrap_or("in_progress")                         .to_owned` | [1401](../../src/normalize.rs#L1401) | receiver-type-required |
| `interactions` | `interaction                         .get("status")                         .and_then(Value::as_str)                         .unwrap_or` | [1401](../../src/normalize.rs#L1401) | receiver-type-required |
| `interactions` | `interaction                         .get("status")                         .and_then` | [1401](../../src/normalize.rs#L1401) | receiver-type-required |
| `interactions` | `interaction                         .get` | [1401](../../src/normalize.rs#L1401) | receiver-type-required |
| `interactions` | `required_index` | [1413](../../src/normalize.rs#L1413), [1450](../../src/normalize.rs#L1450), [1558](../../src/normalize.rs#L1558) | [provider::normalize::required_index](../../src/normalize.rs#L2519) |
| `interactions` | `value                     .get("step")                     .or_else(&#124;&#124; value.get("content"))                     .ok_or` | [1414](../../src/normalize.rs#L1414) | receiver-type-required |
| `interactions` | `value                     .get("step")                     .or_else` | [1414](../../src/normalize.rs#L1414) | receiver-type-required |
| `interactions` | `step.get("type").and_then` | [1418](../../src/normalize.rs#L1418) | receiver-type-required |
| `interactions` | `step.get` | [1418](../../src/normalize.rs#L1418), [1423](../../src/normalize.rs#L1423), [1438](../../src/normalize.rs#L1438), [1441](../../src/normalize.rs#L1441), [1444](../../src/normalize.rs#L1444) | receiver-type-required |
| `interactions` | `Err` | [1419](../../src/normalize.rs#L1419), [1554](../../src/normalize.rs#L1554), [1564](../../src/normalize.rs#L1564), [1576](../../src/normalize.rs#L1576), [1594](../../src/normalize.rs#L1594) | external-constructor-callback-or-unresolved |
| `interactions` | `"step.start has an invalid step".to_owned` | [1419](../../src/normalize.rs#L1419) | receiver-type-required |
| `interactions` | `step.get("text").and_then` | [1423](../../src/normalize.rs#L1423) | receiver-type-required |
| `interactions` | `text.is_empty` | [1424](../../src/normalize.rs#L1424) | receiver-type-required |
| `interactions` | `append_interaction_content` | [1426](../../src/normalize.rs#L1426), [1455](../../src/normalize.rs#L1455), [1465](../../src/normalize.rs#L1465), [1477](../../src/normalize.rs#L1477), [1487](../../src/normalize.rs#L1487) | [provider::normalize::append_interaction_content](../../src/normalize.rs#L2289) |
| `interactions` | `self.push_text` | [1430](../../src/normalize.rs#L1430), [1461](../../src/normalize.rs#L1461) | [provider::normalize::StreamAccumulator::push_text](../../src/normalize.rs#L1952) |
| `interactions` | `text.to_owned` | [1430](../../src/normalize.rs#L1430) | receiver-type-required |
| `interactions` | `self.interaction_steps.insert` | [1432](../../src/normalize.rs#L1432), [1434](../../src/normalize.rs#L1434) | receiver-type-required |
| `interactions` | `step.clone` | [1434](../../src/normalize.rs#L1434) | receiver-type-required |
| `interactions` | `self.calls.entry(index).or_default` | [1437](../../src/normalize.rs#L1437), [1510](../../src/normalize.rs#L1510), [1538](../../src/normalize.rs#L1538) | receiver-type-required |
| `interactions` | `self.calls.entry` | [1437](../../src/normalize.rs#L1437), [1510](../../src/normalize.rs#L1510), [1538](../../src/normalize.rs#L1538) | receiver-type-required |
| `interactions` | `step.get("id").is_some` | [1438](../../src/normalize.rs#L1438) | receiver-type-required |
| `interactions` | `step.get("name").is_some` | [1441](../../src/normalize.rs#L1441) | receiver-type-required |
| `interactions` | `arguments.clone` | [1445](../../src/normalize.rs#L1445) | receiver-type-required |
| `interactions` | `value.get("delta").ok_or` | [1451](../../src/normalize.rs#L1451) | receiver-type-required |
| `interactions` | `delta.get("type").and_then` | [1452](../../src/normalize.rs#L1452) | receiver-type-required |
| `interactions` | `delta.get` | [1452](../../src/normalize.rs#L1452), [1474](../../src/normalize.rs#L1474), [1511](../../src/normalize.rs#L1511), [1514](../../src/normalize.rs#L1514), [1522](../../src/normalize.rs#L1522) | receiver-type-required |
| `interactions` | `delta_string` | [1454](../../src/normalize.rs#L1454), [1464](../../src/normalize.rs#L1464), [1476](../../src/normalize.rs#L1476), [1486](../../src/normalize.rs#L1486), [1537](../../src/normalize.rs#L1537) | [provider::normalize::delta_string](../../src/normalize.rs#L3273) |
| `interactions` | `self.interaction_steps.entry(index).or_insert_with` | [1456](../../src/normalize.rs#L1456), [1466](../../src/normalize.rs#L1466), [1478](../../src/normalize.rs#L1478), [1488](../../src/normalize.rs#L1488) | receiver-type-required |
| `interactions` | `self.interaction_steps.entry` | [1456](../../src/normalize.rs#L1456), [1466](../../src/normalize.rs#L1466), [1478](../../src/normalize.rs#L1478), [1488](../../src/normalize.rs#L1488) | receiver-type-required |
| `interactions` | `self.push_reasoning` | [1471](../../src/normalize.rs#L1471), [1483](../../src/normalize.rs#L1483), [1493](../../src/normalize.rs#L1493) | [provider::normalize::StreamAccumulator::push_reasoning](../../src/normalize.rs#L1957) |
| `interactions` | `content.get("type").and_then` | [1475](../../src/normalize.rs#L1475) | receiver-type-required |
| `interactions` | `content.get` | [1475](../../src/normalize.rs#L1475) | receiver-type-required |
| `interactions` | `content.clone` | [1481](../../src/normalize.rs#L1481) | receiver-type-required |
| `interactions` | `self                             .interaction_steps                             .entry(index)                             .or_insert_with` | [1498](../../src/normalize.rs#L1498) | receiver-type-required |
| `interactions` | `self                             .interaction_steps                             .entry` | [1498](../../src/normalize.rs#L1498) | receiver-type-required |
| `interactions` | `step.as_object_mut()                             .ok_or("interaction step must be an object")?                             .insert` | [1502](../../src/normalize.rs#L1502) | receiver-type-required |
| `interactions` | `step.as_object_mut()                             .ok_or` | [1502](../../src/normalize.rs#L1502) | receiver-type-required |
| `interactions` | `step.as_object_mut` | [1502](../../src/normalize.rs#L1502) | receiver-type-required |
| `interactions` | `"signature".to_owned` | [1504](../../src/normalize.rs#L1504) | receiver-type-required |
| `interactions` | `Value::String` | [1504](../../src/normalize.rs#L1504) | external-constructor-callback-or-unresolved |
| `interactions` | `self.interaction_steps                             .entry(index)                             .or_insert_with` | [1507](../../src/normalize.rs#L1507), [1549](../../src/normalize.rs#L1549) | receiver-type-required |
| `interactions` | `self.interaction_steps                             .entry` | [1507](../../src/normalize.rs#L1507), [1549](../../src/normalize.rs#L1549) | receiver-type-required |
| `interactions` | `delta.get("id").is_some` | [1511](../../src/normalize.rs#L1511) | receiver-type-required |
| `interactions` | `call.name.is_empty` | [1514](../../src/normalize.rs#L1514), [1543](../../src/normalize.rs#L1543) | receiver-type-required |
| `interactions` | `delta.get("name").is_some` | [1514](../../src/normalize.rs#L1514) | receiver-type-required |
| `interactions` | `name.clone` | [1520](../../src/normalize.rs#L1520) | receiver-type-required |
| `interactions` | `call.arguments.push_str` | [1525](../../src/normalize.rs#L1525), [1539](../../src/normalize.rs#L1539) | receiver-type-required |
| `interactions` | `call.id.clone` | [1527](../../src/normalize.rs#L1527), [1542](../../src/normalize.rs#L1542) | receiver-type-required |
| `interactions` | `piece.clone` | [1529](../../src/normalize.rs#L1529) | receiver-type-required |
| `interactions` | `value.clone` | [1532](../../src/normalize.rs#L1532) | receiver-type-required |
| `interactions` | `call.id.is_empty` | [1540](../../src/normalize.rs#L1540) | receiver-type-required |
| `interactions` | `(!call.name.is_empty()).then` | [1543](../../src/normalize.rs#L1543) | receiver-type-required |
| `interactions` | `call.name.clone` | [1543](../../src/normalize.rs#L1543) | receiver-type-required |
| `interactions` | `merge_delta_fields` | [1548](../../src/normalize.rs#L1548) | [provider::normalize::merge_delta_fields](../../src/normalize.rs#L2308) |
| `interactions` | `"interactions delta lacks type".to_owned` | [1554](../../src/normalize.rs#L1554) | receiver-type-required |
| `interactions` | `self.mark_call_ready` | [1559](../../src/normalize.rs#L1559) | [provider::normalize::StreamAccumulator::mark_call_ready](../../src/normalize.rs#L1019) |
| `interactions` | `self.completed_items.insert` | [1560](../../src/normalize.rs#L1560) | receiver-type-required |
| `interactions` | `"duplicate provider terminal".to_owned` | [1564](../../src/normalize.rs#L1564) | receiver-type-required |
| `interactions` | `interaction                     .get("id")                     .and_then(Value::as_str)                     .map(str::to_owned)                     .or` | [1569](../../src/normalize.rs#L1569) | receiver-type-required |
| `interactions` | `interaction                     .get("id")                     .and_then(Value::as_str)                     .map` | [1569](../../src/normalize.rs#L1569) | receiver-type-required |
| `interactions` | `interaction                     .get("id")                     .and_then` | [1569](../../src/normalize.rs#L1569) | receiver-type-required |
| `interactions` | `interaction                     .get` | [1569](../../src/normalize.rs#L1569) | receiver-type-required |
| `interactions` | `self.response_identity.take` | [1573](../../src/normalize.rs#L1573) | receiver-type-required |
| `interactions` | `interaction.get` | [1574](../../src/normalize.rs#L1574), [1580](../../src/normalize.rs#L1580), [1584](../../src/normalize.rs#L1584) | receiver-type-required |
| `interactions` | `steps.is_array` | [1575](../../src/normalize.rs#L1575) | receiver-type-required |
| `interactions` | `"completed interaction steps must be an array".to_owned` | [1576](../../src/normalize.rs#L1576) | receiver-type-required |
| `interactions` | `steps.clone` | [1578](../../src/normalize.rs#L1578) | receiver-type-required |
| `interactions` | `usage_from_any` | [1580](../../src/normalize.rs#L1580) | [provider::normalize::usage_from_any](../../src/normalize.rs#L3103) |
| `interactions` | `interactions_status_outcome` | [1581](../../src/normalize.rs#L1581) | [provider::normalize::interactions_status_outcome](../../src/normalize.rs#L697) |
| `interactions` | `interaction.get("status").and_then` | [1584](../../src/normalize.rs#L1584) | receiver-type-required |
| `interactions` | `self.calls.is_empty` | [1585](../../src/normalize.rs#L1585) | receiver-type-required |
| `interactions` | `self.record_stream_error` | [1592](../../src/normalize.rs#L1592) | [provider::normalize::StreamAccumulator::record_stream_error](../../src/normalize.rs#L1942) |
| `interactions` | `"provider event lacks event_type/type".to_owned` | [1594](../../src/normalize.rs#L1594) | receiver-type-required |
| `interactions` | `Ok` | [1596](../../src/normalize.rs#L1596) | external-constructor-callback-or-unresolved |
| `record_native_search_call` | `dialect.is_some_and` | [1605](../../src/normalize.rs#L1605) | receiver-type-required |
| `record_native_search_call` | `Err` | [1606](../../src/normalize.rs#L1606), [1616](../../src/normalize.rs#L1616) | external-constructor-callback-or-unresolved |
| `record_native_search_call` | `"native client tool search requires OpenAI Responses".into` | [1606](../../src/normalize.rs#L1606) | receiver-type-required |
| `record_native_search_call` | `native_search_call` | [1608](../../src/normalize.rs#L1608) | [provider::normalize::native_search_call](../../src/normalize.rs#L2652) |
| `record_native_search_call` | `serde_json_canonicalizer::to_string(&native.arguments).map_err` | [1610](../../src/normalize.rs#L1610) | receiver-type-required |
| `record_native_search_call` | `serde_json_canonicalizer::to_string` | [1610](../../src/normalize.rs#L1610) | external-constructor-callback-or-unresolved |
| `record_native_search_call` | `e.to_string` | [1610](../../src/normalize.rs#L1610) | receiver-type-required |
| `record_native_search_call` | `self.calls.entry(index).or_default` | [1611](../../src/normalize.rs#L1611) | receiver-type-required |
| `record_native_search_call` | `self.calls.entry` | [1611](../../src/normalize.rs#L1611) | receiver-type-required |
| `record_native_search_call` | `call.id.is_empty` | [1612](../../src/normalize.rs#L1612) | receiver-type-required |
| `record_native_search_call` | `call.name.is_empty` | [1613](../../src/normalize.rs#L1613) | receiver-type-required |
| `record_native_search_call` | `call.arguments.is_empty` | [1614](../../src/normalize.rs#L1614) | receiver-type-required |
| `record_native_search_call` | `"native search call changed identity or arguments".into` | [1616](../../src/normalize.rs#L1616) | receiver-type-required |
| `record_native_search_call` | `Ok` | [1621](../../src/normalize.rs#L1621) | external-constructor-callback-or-unresolved |
| `anthropic` | `value.get("type").and_then` | [1626](../../src/normalize.rs#L1626) | receiver-type-required |
| `anthropic` | `value.get` | [1626](../../src/normalize.rs#L1626), [1628](../../src/normalize.rs#L1628), [1639](../../src/normalize.rs#L1639), [1671](../../src/normalize.rs#L1671), [1730](../../src/normalize.rs#L1730), [1740](../../src/normalize.rs#L1740), [1745](../../src/normalize.rs#L1745) | receiver-type-required |
| `anthropic` | `value.get("message").ok_or` | [1628](../../src/normalize.rs#L1628) | receiver-type-required |
| `anthropic` | `message.get("id").and_then(Value::as_str).map` | [1630](../../src/normalize.rs#L1630) | receiver-type-required |
| `anthropic` | `message.get("id").and_then` | [1630](../../src/normalize.rs#L1630) | receiver-type-required |
| `anthropic` | `message.get` | [1630](../../src/normalize.rs#L1630), [1631](../../src/normalize.rs#L1631) | receiver-type-required |
| `anthropic` | `usage_from_any` | [1631](../../src/normalize.rs#L1631), [1745](../../src/normalize.rs#L1745) | [provider::normalize::usage_from_any](../../src/normalize.rs#L3103) |
| `anthropic` | `message                     .get("input_transformations")                     .filter(&#124;v&#124; v.is_array())                     .cloned` | [1632](../../src/normalize.rs#L1632) | receiver-type-required |
| `anthropic` | `message                     .get("input_transformations")                     .filter` | [1632](../../src/normalize.rs#L1632) | receiver-type-required |
| `anthropic` | `message                     .get` | [1632](../../src/normalize.rs#L1632) | receiver-type-required |
| `anthropic` | `v.is_array` | [1634](../../src/normalize.rs#L1634), [1741](../../src/normalize.rs#L1741) | receiver-type-required |
| `anthropic` | `required_index` | [1638](../../src/normalize.rs#L1638), [1670](../../src/normalize.rs#L1670), [1718](../../src/normalize.rs#L1718) | [provider::normalize::required_index](../../src/normalize.rs#L2519) |
| `anthropic` | `value.get("content_block").ok_or` | [1639](../../src/normalize.rs#L1639) | receiver-type-required |
| `anthropic` | `block.is_object` | [1640](../../src/normalize.rs#L1640) | receiver-type-required |
| `anthropic` | `block.get("type").and_then(Value::as_str).is_none` | [1640](../../src/normalize.rs#L1640) | receiver-type-required |
| `anthropic` | `block.get("type").and_then` | [1640](../../src/normalize.rs#L1640), [1644](../../src/normalize.rs#L1644) | receiver-type-required |
| `anthropic` | `block.get` | [1640](../../src/normalize.rs#L1640), [1644](../../src/normalize.rs#L1644), [1663](../../src/normalize.rs#L1663) | receiver-type-required |
| `anthropic` | `Err` | [1641](../../src/normalize.rs#L1641), [1666](../../src/normalize.rs#L1666), [1699](../../src/normalize.rs#L1699), [1714](../../src/normalize.rs#L1714), [1752](../../src/normalize.rs#L1752) | external-constructor-callback-or-unresolved |
| `anthropic` | `"anthropic content block lacks type".to_owned` | [1641](../../src/normalize.rs#L1641), [1666](../../src/normalize.rs#L1666) | receiver-type-required |
| `anthropic` | `self.anthropic_blocks.insert` | [1643](../../src/normalize.rs#L1643) | receiver-type-required |
| `anthropic` | `block.clone` | [1643](../../src/normalize.rs#L1643) | receiver-type-required |
| `anthropic` | `self.push_text` | [1645](../../src/normalize.rs#L1645), [1676](../../src/normalize.rs#L1676) | [provider::normalize::StreamAccumulator::push_text](../../src/normalize.rs#L1952) |
| `anthropic` | `block                             .get("text")                             .and_then(Value::as_str)                             .unwrap_or("")                             .to_owned` | [1646](../../src/normalize.rs#L1646) | receiver-type-required |
| `anthropic` | `block                             .get("text")                             .and_then(Value::as_str)                             .unwrap_or` | [1646](../../src/normalize.rs#L1646) | receiver-type-required |
| `anthropic` | `block                             .get("text")                             .and_then` | [1646](../../src/normalize.rs#L1646) | receiver-type-required |
| `anthropic` | `block                             .get` | [1646](../../src/normalize.rs#L1646), [1653](../../src/normalize.rs#L1653) | receiver-type-required |
| `anthropic` | `self.push_reasoning` | [1652](../../src/normalize.rs#L1652), [1685](../../src/normalize.rs#L1685) | [provider::normalize::StreamAccumulator::push_reasoning](../../src/normalize.rs#L1957) |
| `anthropic` | `block                             .get("thinking")                             .and_then(Value::as_str)                             .unwrap_or("")                             .to_owned` | [1653](../../src/normalize.rs#L1653) | receiver-type-required |
| `anthropic` | `block                             .get("thinking")                             .and_then(Value::as_str)                             .unwrap_or` | [1653](../../src/normalize.rs#L1653) | receiver-type-required |
| `anthropic` | `block                             .get("thinking")                             .and_then` | [1653](../../src/normalize.rs#L1653) | receiver-type-required |
| `anthropic` | `self.calls.entry(index).or_default` | [1660](../../src/normalize.rs#L1660), [1697](../../src/normalize.rs#L1697) | receiver-type-required |
| `anthropic` | `self.calls.entry` | [1660](../../src/normalize.rs#L1660), [1697](../../src/normalize.rs#L1697) | receiver-type-required |
| `anthropic` | `required_string` | [1661](../../src/normalize.rs#L1661), [1662](../../src/normalize.rs#L1662), [1688](../../src/normalize.rs#L1688) | [provider::normalize::required_string](../../src/normalize.rs#L3281) |
| `anthropic` | `block.get("input").cloned` | [1663](../../src/normalize.rs#L1663) | receiver-type-required |
| `anthropic` | `value.get("delta").ok_or` | [1671](../../src/normalize.rs#L1671), [1730](../../src/normalize.rs#L1730) | receiver-type-required |
| `anthropic` | `delta.get("type").and_then` | [1672](../../src/normalize.rs#L1672) | receiver-type-required |
| `anthropic` | `delta.get` | [1672](../../src/normalize.rs#L1672), [1732](../../src/normalize.rs#L1732), [1735](../../src/normalize.rs#L1735) | receiver-type-required |
| `anthropic` | `delta_string` | [1674](../../src/normalize.rs#L1674), [1679](../../src/normalize.rs#L1679), [1696](../../src/normalize.rs#L1696) | [provider::normalize::delta_string](../../src/normalize.rs#L3273) |
| `anthropic` | `append_string_field` | [1675](../../src/normalize.rs#L1675), [1680](../../src/normalize.rs#L1680), [1689](../../src/normalize.rs#L1689) | [provider::normalize::append_string_field](../../src/normalize.rs#L2260) |
| `anthropic` | `self.anthropic_blocks.get_mut` | [1675](../../src/normalize.rs#L1675), [1681](../../src/normalize.rs#L1681), [1690](../../src/normalize.rs#L1690) | receiver-type-required |
| `anthropic` | `"tool arguments changed after the block stopped".to_owned` | [1699](../../src/normalize.rs#L1699) | receiver-type-required |
| `anthropic` | `call.arguments.push_str` | [1701](../../src/normalize.rs#L1701) | receiver-type-required |
| `anthropic` | `self.frames.push` | [1702](../../src/normalize.rs#L1702) | receiver-type-required |
| `anthropic` | `call.id.clone` | [1703](../../src/normalize.rs#L1703) | receiver-type-required |
| `anthropic` | `(!call.name.is_empty()).then` | [1704](../../src/normalize.rs#L1704) | receiver-type-required |
| `anthropic` | `call.name.is_empty` | [1704](../../src/normalize.rs#L1704) | receiver-type-required |
| `anthropic` | `call.name.clone` | [1704](../../src/normalize.rs#L1704) | receiver-type-required |
| `anthropic` | `merge_delta_fields` | [1708](../../src/normalize.rs#L1708) | [provider::normalize::merge_delta_fields](../../src/normalize.rs#L2308) |
| `anthropic` | `self.anthropic_blocks                             .get_mut(&index)                             .ok_or` | [1709](../../src/normalize.rs#L1709) | receiver-type-required |
| `anthropic` | `self.anthropic_blocks                             .get_mut` | [1709](../../src/normalize.rs#L1709) | receiver-type-required |
| `anthropic` | `"anthropic delta lacks type".to_owned` | [1714](../../src/normalize.rs#L1714) | receiver-type-required |
| `anthropic` | `self.mark_call_ready` | [1719](../../src/normalize.rs#L1719), [1725](../../src/normalize.rs#L1725) | [provider::normalize::StreamAccumulator::mark_call_ready](../../src/normalize.rs#L1019) |
| `anthropic` | `self.completed_items.insert` | [1720](../../src/normalize.rs#L1720) | receiver-type-required |
| `anthropic` | `self.calls.keys().copied().collect::<Vec<_>>` | [1723](../../src/normalize.rs#L1723) | receiver-type-required |
| `anthropic` | `self.calls.keys().copied` | [1723](../../src/normalize.rs#L1723) | receiver-type-required |
| `anthropic` | `self.calls.keys` | [1723](../../src/normalize.rs#L1723) | receiver-type-required |
| `anthropic` | `Some` | [1731](../../src/normalize.rs#L1731), [1736](../../src/normalize.rs#L1736), [1743](../../src/normalize.rs#L1743) | external-constructor-callback-or-unresolved |
| `anthropic` | `finish_from_reason` | [1731](../../src/normalize.rs#L1731) | [provider::normalize::finish_from_reason](../../src/normalize.rs#L2542) |
| `anthropic` | `delta.get("stop_reason").and_then` | [1732](../../src/normalize.rs#L1732) | receiver-type-required |
| `anthropic` | `self.calls.is_empty` | [1733](../../src/normalize.rs#L1733) | receiver-type-required |
| `anthropic` | `delta.get("stop_details").filter` | [1735](../../src/normalize.rs#L1735) | receiver-type-required |
| `anthropic` | `value.is_null` | [1735](../../src/normalize.rs#L1735) | receiver-type-required |
| `anthropic` | `details.clone` | [1736](../../src/normalize.rs#L1736) | receiver-type-required |
| `anthropic` | `delta                     .get("input_transformations")                     .or_else(&#124;&#124; value.get("input_transformations"))                     .filter` | [1738](../../src/normalize.rs#L1738) | receiver-type-required |
| `anthropic` | `delta                     .get("input_transformations")                     .or_else` | [1738](../../src/normalize.rs#L1738) | receiver-type-required |
| `anthropic` | `delta                     .get` | [1738](../../src/normalize.rs#L1738) | receiver-type-required |
| `anthropic` | `changes.clone` | [1743](../../src/normalize.rs#L1743) | receiver-type-required |
| `anthropic` | `merge_usage` | [1746](../../src/normalize.rs#L1746) | [provider::normalize::merge_usage](../../src/normalize.rs#L2523) |
| `anthropic` | `self.record_stream_error` | [1750](../../src/normalize.rs#L1750) | [provider::normalize::StreamAccumulator::record_stream_error](../../src/normalize.rs#L1942) |
| `anthropic` | `"provider event lacks type".to_owned` | [1752](../../src/normalize.rs#L1752) | receiver-type-required |
| `anthropic` | `Ok` | [1754](../../src/normalize.rs#L1754) | external-constructor-callback-or-unresolved |
| `chat` | `self             .response_identity             .take()             .or_else` | [1758](../../src/normalize.rs#L1758) | receiver-type-required |
| `chat` | `self             .response_identity             .take` | [1758](../../src/normalize.rs#L1758) | receiver-type-required |
| `chat` | `value.get("id").and_then(Value::as_str).map` | [1761](../../src/normalize.rs#L1761) | receiver-type-required |
| `chat` | `value.get("id").and_then` | [1761](../../src/normalize.rs#L1761) | receiver-type-required |
| `chat` | `value.get` | [1761](../../src/normalize.rs#L1761), [1762](../../src/normalize.rs#L1762), [1776](../../src/normalize.rs#L1776) | receiver-type-required |
| `chat` | `usage_from_any` | [1762](../../src/normalize.rs#L1762), [1776](../../src/normalize.rs#L1776), [1777](../../src/normalize.rs#L1777) | [provider::normalize::usage_from_any](../../src/normalize.rs#L3103) |
| `chat` | `Some` | [1763](../../src/normalize.rs#L1763), [1774](../../src/normalize.rs#L1774), [1775](../../src/normalize.rs#L1775), [1779](../../src/normalize.rs#L1779), [1857](../../src/normalize.rs#L1857) | external-constructor-callback-or-unresolved |
| `chat` | `value             .get("choices")             .and_then(Value::as_array)             .into_iter()             .flatten` | [1765](../../src/normalize.rs#L1765) | receiver-type-required |
| `chat` | `value             .get("choices")             .and_then(Value::as_array)             .into_iter` | [1765](../../src/normalize.rs#L1765) | receiver-type-required |
| `chat` | `value             .get("choices")             .and_then` | [1765](../../src/normalize.rs#L1765) | receiver-type-required |
| `chat` | `value             .get` | [1765](../../src/normalize.rs#L1765) | receiver-type-required |
| `chat` | `choice.get("index").and_then` | [1775](../../src/normalize.rs#L1775) | receiver-type-required |
| `chat` | `choice.get` | [1775](../../src/normalize.rs#L1775), [1777](../../src/normalize.rs#L1777), [1781](../../src/normalize.rs#L1781), [1855](../../src/normalize.rs#L1855) | receiver-type-required |
| `chat` | `usage_from_any(value.get("usage")).is_none` | [1776](../../src/normalize.rs#L1776) | receiver-type-required |
| `chat` | `delta                     .as_object()                     .ok_or` | [1782](../../src/normalize.rs#L1782) | receiver-type-required |
| `chat` | `delta                     .as_object` | [1782](../../src/normalize.rs#L1782) | receiver-type-required |
| `chat` | `self.finish_reason.is_some` | [1785](../../src/normalize.rs#L1785) | receiver-type-required |
| `chat` | `delta_object.values().any` | [1786](../../src/normalize.rs#L1786) | receiver-type-required |
| `chat` | `delta_object.values` | [1786](../../src/normalize.rs#L1786) | receiver-type-required |
| `chat` | `value.is_null` | [1786](../../src/normalize.rs#L1786) | receiver-type-required |
| `chat` | `Err` | [1788](../../src/normalize.rs#L1788) | external-constructor-callback-or-unresolved |
| `chat` | `"chat content follows finish_reason".to_owned` | [1788](../../src/normalize.rs#L1788) | receiver-type-required |
| `chat` | `self.chat_message.insert` | [1797](../../src/normalize.rs#L1797) | receiver-type-required |
| `chat` | `key.clone` | [1797](../../src/normalize.rs#L1797) | receiver-type-required |
| `chat` | `value.clone` | [1797](../../src/normalize.rs#L1797) | receiver-type-required |
| `chat` | `delta.get("content").and_then` | [1799](../../src/normalize.rs#L1799) | receiver-type-required |
| `chat` | `delta.get` | [1799](../../src/normalize.rs#L1799), [1803](../../src/normalize.rs#L1803), [1808](../../src/normalize.rs#L1808) | receiver-type-required |
| `chat` | `append_map_string` | [1800](../../src/normalize.rs#L1800), [1809](../../src/normalize.rs#L1809) | [provider::normalize::append_map_string](../../src/normalize.rs#L2270) |
| `chat` | `self.push_text` | [1801](../../src/normalize.rs#L1801) | [provider::normalize::StreamAccumulator::push_text](../../src/normalize.rs#L1952) |
| `chat` | `text.to_owned` | [1801](../../src/normalize.rs#L1801) | receiver-type-required |
| `chat` | `delta.get("reasoning_content").is_some` | [1803](../../src/normalize.rs#L1803) | receiver-type-required |
| `chat` | `delta.get(reasoning_field).and_then` | [1808](../../src/normalize.rs#L1808) | receiver-type-required |
| `chat` | `self.push_reasoning` | [1810](../../src/normalize.rs#L1810) | [provider::normalize::StreamAccumulator::push_reasoning](../../src/normalize.rs#L1957) |
| `chat` | `reasoning.to_owned` | [1810](../../src/normalize.rs#L1810) | receiver-type-required |
| `chat` | `delta                     .get("tool_calls")                     .and_then(Value::as_array)                     .into_iter()                     .flatten` | [1812](../../src/normalize.rs#L1812) | receiver-type-required |
| `chat` | `delta                     .get("tool_calls")                     .and_then(Value::as_array)                     .into_iter` | [1812](../../src/normalize.rs#L1812) | receiver-type-required |
| `chat` | `delta                     .get("tool_calls")                     .and_then` | [1812](../../src/normalize.rs#L1812) | receiver-type-required |
| `chat` | `delta                     .get` | [1812](../../src/normalize.rs#L1812) | receiver-type-required |
| `chat` | `item.get("index").and_then(Value::as_u64).unwrap_or` | [1818](../../src/normalize.rs#L1818) | receiver-type-required |
| `chat` | `item.get("index").and_then` | [1818](../../src/normalize.rs#L1818) | receiver-type-required |
| `chat` | `item.get` | [1818](../../src/normalize.rs#L1818), [1826](../../src/normalize.rs#L1826), [1829](../../src/normalize.rs#L1829) | receiver-type-required |
| `chat` | `merge_chat_tool_delta` | [1819](../../src/normalize.rs#L1819) | [provider::normalize::merge_chat_tool_delta](../../src/normalize.rs#L2349) |
| `chat` | `self.chat_tool_calls                             .entry(index)                             .or_insert_with` | [1820](../../src/normalize.rs#L1820) | receiver-type-required |
| `chat` | `self.chat_tool_calls                             .entry` | [1820](../../src/normalize.rs#L1820) | receiver-type-required |
| `chat` | `self.calls.entry(index).or_default` | [1825](../../src/normalize.rs#L1825) | receiver-type-required |
| `chat` | `self.calls.entry` | [1825](../../src/normalize.rs#L1825) | receiver-type-required |
| `chat` | `item.get("id").and_then` | [1826](../../src/normalize.rs#L1826) | receiver-type-required |
| `chat` | `id.to_owned` | [1827](../../src/normalize.rs#L1827) | receiver-type-required |
| `chat` | `call.name.is_empty` | [1830](../../src/normalize.rs#L1830) | receiver-type-required |
| `chat` | `function                                 .get("name")                                 .and_then(Value::as_str)                                 .map` | [1831](../../src/normalize.rs#L1831) | receiver-type-required |
| `chat` | `function                                 .get("name")                                 .and_then` | [1831](../../src/normalize.rs#L1831) | receiver-type-required |
| `chat` | `function                                 .get` | [1831](../../src/normalize.rs#L1831) | receiver-type-required |
| `chat` | `name.clone` | [1839](../../src/normalize.rs#L1839) | receiver-type-required |
| `chat` | `function                             .get("arguments")                             .and_then(Value::as_str)                             .unwrap_or("")                             .to_owned` | [1841](../../src/normalize.rs#L1841) | receiver-type-required |
| `chat` | `function                             .get("arguments")                             .and_then(Value::as_str)                             .unwrap_or` | [1841](../../src/normalize.rs#L1841) | receiver-type-required |
| `chat` | `function                             .get("arguments")                             .and_then` | [1841](../../src/normalize.rs#L1841) | receiver-type-required |
| `chat` | `function                             .get` | [1841](../../src/normalize.rs#L1841) | receiver-type-required |
| `chat` | `call.arguments.push_str` | [1846](../../src/normalize.rs#L1846) | receiver-type-required |
| `chat` | `self.frames.push` | [1847](../../src/normalize.rs#L1847) | receiver-type-required |
| `chat` | `call.id.clone` | [1848](../../src/normalize.rs#L1848) | receiver-type-required |
| `chat` | `choice.get("finish_reason").and_then` | [1855](../../src/normalize.rs#L1855) | receiver-type-required |
| `chat` | `finish_from_reason` | [1857](../../src/normalize.rs#L1857) | [provider::normalize::finish_from_reason](../../src/normalize.rs#L2542) |
| `chat` | `self.calls.is_empty` | [1857](../../src/normalize.rs#L1857) | receiver-type-required |
| `chat` | `self.calls.keys().copied().collect::<Vec<_>>` | [1860](../../src/normalize.rs#L1860) | receiver-type-required |
| `chat` | `self.calls.keys().copied` | [1860](../../src/normalize.rs#L1860) | receiver-type-required |
| `chat` | `self.calls.keys` | [1860](../../src/normalize.rs#L1860) | receiver-type-required |
| `chat` | `self.mark_call_ready` | [1862](../../src/normalize.rs#L1862) | [provider::normalize::StreamAccumulator::mark_call_ready](../../src/normalize.rs#L1019) |
| `chat` | `Ok` | [1866](../../src/normalize.rs#L1866) | external-constructor-callback-or-unresolved |
| `google` | `top_level_error_envelope` | [1870](../../src/normalize.rs#L1870) | [provider::normalize::top_level_error_envelope](../../src/normalize.rs#L236) |
| `google` | `self.record_stream_error` | [1871](../../src/normalize.rs#L1871) | [provider::normalize::StreamAccumulator::record_stream_error](../../src/normalize.rs#L1942) |
| `google` | `Ok` | [1872](../../src/normalize.rs#L1872), [1892](../../src/normalize.rs#L1892), [1939](../../src/normalize.rs#L1939) | external-constructor-callback-or-unresolved |
| `google` | `self.response_identity.take().or_else` | [1874](../../src/normalize.rs#L1874) | receiver-type-required |
| `google` | `self.response_identity.take` | [1874](../../src/normalize.rs#L1874) | receiver-type-required |
| `google` | `value                 .get("responseId")                 .and_then(Value::as_str)                 .map` | [1875](../../src/normalize.rs#L1875) | receiver-type-required |
| `google` | `value                 .get("responseId")                 .and_then` | [1875](../../src/normalize.rs#L1875) | receiver-type-required |
| `google` | `value                 .get` | [1875](../../src/normalize.rs#L1875), [1884](../../src/normalize.rs#L1884) | receiver-type-required |
| `google` | `usage_from_any` | [1880](../../src/normalize.rs#L1880) | [provider::normalize::usage_from_any](../../src/normalize.rs#L3103) |
| `google` | `value.get` | [1880](../../src/normalize.rs#L1880), [1883](../../src/normalize.rs#L1883), [1890](../../src/normalize.rs#L1890) | receiver-type-required |
| `google` | `Some` | [1881](../../src/normalize.rs#L1881), [1889](../../src/normalize.rs#L1889), [1924](../../src/normalize.rs#L1924), [1935](../../src/normalize.rs#L1935) | external-constructor-callback-or-unresolved |
| `google` | `value.get("promptFeedback").is_some` | [1883](../../src/normalize.rs#L1883) | receiver-type-required |
| `google` | `value                 .get("candidates")                 .and_then(Value::as_array)                 .is_none_or` | [1884](../../src/normalize.rs#L1884) | receiver-type-required |
| `google` | `value                 .get("candidates")                 .and_then` | [1884](../../src/normalize.rs#L1884) | receiver-type-required |
| `google` | `value.get("promptFeedback").cloned` | [1890](../../src/normalize.rs#L1890) | receiver-type-required |
| `google` | `value             .get("candidates")             .and_then(Value::as_array)             .into_iter()             .flatten` | [1894](../../src/normalize.rs#L1894) | receiver-type-required |
| `google` | `value             .get("candidates")             .and_then(Value::as_array)             .into_iter` | [1894](../../src/normalize.rs#L1894) | receiver-type-required |
| `google` | `value             .get("candidates")             .and_then` | [1894](../../src/normalize.rs#L1894) | receiver-type-required |
| `google` | `value             .get` | [1894](../../src/normalize.rs#L1894) | receiver-type-required |
| `google` | `candidate                 .pointer("/content/parts")                 .and_then(Value::as_array)                 .into_iter()                 .flatten` | [1900](../../src/normalize.rs#L1900) | receiver-type-required |
| `google` | `candidate                 .pointer("/content/parts")                 .and_then(Value::as_array)                 .into_iter` | [1900](../../src/normalize.rs#L1900) | receiver-type-required |
| `google` | `candidate                 .pointer("/content/parts")                 .and_then` | [1900](../../src/normalize.rs#L1900) | receiver-type-required |
| `google` | `candidate                 .pointer` | [1900](../../src/normalize.rs#L1900) | receiver-type-required |
| `google` | `self.google_parts.push` | [1906](../../src/normalize.rs#L1906) | receiver-type-required |
| `google` | `part.clone` | [1906](../../src/normalize.rs#L1906) | receiver-type-required |
| `google` | `part.get("text").and_then` | [1907](../../src/normalize.rs#L1907) | receiver-type-required |
| `google` | `part.get` | [1907](../../src/normalize.rs#L1907), [1918](../../src/normalize.rs#L1918) | receiver-type-required |
| `google` | `part                         .get("thought")                         .and_then(Value::as_bool)                         .unwrap_or` | [1908](../../src/normalize.rs#L1908) | receiver-type-required |
| `google` | `part                         .get("thought")                         .and_then` | [1908](../../src/normalize.rs#L1908) | receiver-type-required |
| `google` | `part                         .get` | [1908](../../src/normalize.rs#L1908) | receiver-type-required |
| `google` | `self.push_reasoning` | [1913](../../src/normalize.rs#L1913) | [provider::normalize::StreamAccumulator::push_reasoning](../../src/normalize.rs#L1957) |
| `google` | `text.to_owned` | [1913](../../src/normalize.rs#L1913), [1915](../../src/normalize.rs#L1915) | receiver-type-required |
| `google` | `self.push_text` | [1915](../../src/normalize.rs#L1915) | [provider::normalize::StreamAccumulator::push_text](../../src/normalize.rs#L1952) |
| `google` | `self.calls.len` | [1919](../../src/normalize.rs#L1919) | receiver-type-required |
| `google` | `google_function_call_id` | [1920](../../src/normalize.rs#L1920) | [provider::normalize::google_function_call_id](../../src/normalize.rs#L2968) |
| `google` | `self.calls.entry(index).or_default` | [1921](../../src/normalize.rs#L1921) | receiver-type-required |
| `google` | `self.calls.entry` | [1921](../../src/normalize.rs#L1921) | receiver-type-required |
| `google` | `required_string` | [1923](../../src/normalize.rs#L1923) | [provider::normalize::required_string](../../src/normalize.rs#L3281) |
| `google` | `function                             .get("args")                             .cloned()                             .unwrap_or_else` | [1925](../../src/normalize.rs#L1925) | receiver-type-required |
| `google` | `function                             .get("args")                             .cloned` | [1925](../../src/normalize.rs#L1925) | receiver-type-required |
| `google` | `function                             .get` | [1925](../../src/normalize.rs#L1925) | receiver-type-required |
| `google` | `Value::Object` | [1928](../../src/normalize.rs#L1928) | external-constructor-callback-or-unresolved |
| `google` | `Default::default` | [1928](../../src/normalize.rs#L1928) | external-constructor-callback-or-unresolved |
| `google` | `self.mark_call_ready` | [1930](../../src/normalize.rs#L1930) | [provider::normalize::StreamAccumulator::mark_call_ready](../../src/normalize.rs#L1019) |
| `google` | `candidate.get("finishReason").and_then` | [1933](../../src/normalize.rs#L1933) | receiver-type-required |
| `google` | `candidate.get` | [1933](../../src/normalize.rs#L1933) | receiver-type-required |
| `google` | `finish_from_reason` | [1935](../../src/normalize.rs#L1935) | [provider::normalize::finish_from_reason](../../src/normalize.rs#L2542) |
| `google` | `self.calls.is_empty` | [1935](../../src/normalize.rs#L1935) | receiver-type-required |
| `record_stream_error` | `Some` | [1943](../../src/normalize.rs#L1943), [1944](../../src/normalize.rs#L1944) | external-constructor-callback-or-unresolved |
| `record_stream_error` | `value.get("error").unwrap_or(value).clone` | [1943](../../src/normalize.rs#L1943) | receiver-type-required |
| `record_stream_error` | `value.get("error").unwrap_or` | [1943](../../src/normalize.rs#L1943) | receiver-type-required |
| `record_stream_error` | `value.get` | [1943](../../src/normalize.rs#L1943) | receiver-type-required |
| `record_stream_error` | `is_context_overflow` | [1944](../../src/normalize.rs#L1944) | [provider::normalize::is_context_overflow](../../src/normalize.rs#L653) |
| `push_text` | `self.text.push_str` | [1953](../../src/normalize.rs#L1953) | receiver-type-required |
| `push_text` | `self.frames.push` | [1954](../../src/normalize.rs#L1954) | receiver-type-required |
| `push_text` | `ProviderFrame::TextDelta` | [1954](../../src/normalize.rs#L1954) | external-constructor-callback-or-unresolved |
| `push_reasoning` | `self.reasoning.push_str` | [1958](../../src/normalize.rs#L1958) | receiver-type-required |
| `push_reasoning` | `self.frames.push` | [1959](../../src/normalize.rs#L1959) | receiver-type-required |
| `push_reasoning` | `ProviderFrame::ReasoningDelta` | [1959](../../src/normalize.rs#L1959) | external-constructor-callback-or-unresolved |
| `finish` | `Err` | [1969](../../src/normalize.rs#L1969), [1983](../../src/normalize.rs#L1983), [2032](../../src/normalize.rs#L2032) | external-constructor-callback-or-unresolved |
| `finish` | `"provider stream ended without terminal".to_owned` | [1969](../../src/normalize.rs#L1969) | receiver-type-required |
| `finish` | `Vec::new` | [1971](../../src/normalize.rs#L1971), [1980](../../src/normalize.rs#L1980) | external-constructor-callback-or-unresolved |
| `finish` | `self.reasoning.is_empty` | [1972](../../src/normalize.rs#L1972) | receiver-type-required |
| `finish` | `content.push` | [1973](../../src/normalize.rs#L1973), [1978](../../src/normalize.rs#L1978) | receiver-type-required |
| `finish` | `ContentBlock::Reasoning` | [1973](../../src/normalize.rs#L1973) | external-constructor-callback-or-unresolved |
| `finish` | `self.reasoning.trim_end().to_owned` | [1974](../../src/normalize.rs#L1974) | receiver-type-required |
| `finish` | `self.reasoning.trim_end` | [1974](../../src/normalize.rs#L1974) | receiver-type-required |
| `finish` | `self.text.is_empty` | [1977](../../src/normalize.rs#L1977) | receiver-type-required |
| `finish` | `ContentBlock::Text` | [1978](../../src/normalize.rs#L1978) | external-constructor-callback-or-unresolved |
| `finish` | `call.id.is_empty` | [1982](../../src/normalize.rs#L1982) | receiver-type-required |
| `finish` | `call.name.is_empty` | [1982](../../src/normalize.rs#L1982) | receiver-type-required |
| `finish` | `"missing tool call identity".to_owned` | [1983](../../src/normalize.rs#L1983) | receiver-type-required |
| `finish` | `resolve_call_arguments_or_sentinel` | [1985](../../src/normalize.rs#L1985) | [provider::normalize::resolve_call_arguments_or_sentinel](../../src/normalize.rs#L989) |
| `finish` | `self.anthropic_blocks.get_mut` | [1986](../../src/normalize.rs#L1986) | receiver-type-required |
| `finish` | `block                     .as_object_mut()                     .ok_or("anthropic content block must be an object")?                     .insert` | [1987](../../src/normalize.rs#L1987) | receiver-type-required |
| `finish` | `block                     .as_object_mut()                     .ok_or` | [1987](../../src/normalize.rs#L1987) | receiver-type-required |
| `finish` | `block                     .as_object_mut` | [1987](../../src/normalize.rs#L1987) | receiver-type-required |
| `finish` | `"input".to_owned` | [1990](../../src/normalize.rs#L1990) | receiver-type-required |
| `finish` | `arguments.clone` | [1990](../../src/normalize.rs#L1990), [1996](../../src/normalize.rs#L1996) | receiver-type-required |
| `finish` | `self.interaction_steps.get_mut` | [1992](../../src/normalize.rs#L1992) | receiver-type-required |
| `finish` | `step                     .as_object_mut()                     .ok_or` | [1993](../../src/normalize.rs#L1993) | receiver-type-required |
| `finish` | `step                     .as_object_mut` | [1993](../../src/normalize.rs#L1993) | receiver-type-required |
| `finish` | `object.insert` | [1996](../../src/normalize.rs#L1996), [1997](../../src/normalize.rs#L1997), [1998](../../src/normalize.rs#L1998), [2004](../../src/normalize.rs#L2004), [2011](../../src/normalize.rs#L2011), [2012](../../src/normalize.rs#L2012), [2041](../../src/normalize.rs#L2041) | receiver-type-required |
| `finish` | `"arguments".to_owned` | [1996](../../src/normalize.rs#L1996), [2005](../../src/normalize.rs#L2005), [2052](../../src/normalize.rs#L2052) | receiver-type-required |
| `finish` | `"id".to_owned` | [1997](../../src/normalize.rs#L1997), [2041](../../src/normalize.rs#L2041) | receiver-type-required |
| `finish` | `Value::String` | [1997](../../src/normalize.rs#L1997), [1998](../../src/normalize.rs#L1998), [2006](../../src/normalize.rs#L2006), [2011](../../src/normalize.rs#L2011), [2012](../../src/normalize.rs#L2012), [2041](../../src/normalize.rs#L2041), [2044](../../src/normalize.rs#L2044), [2050](../../src/normalize.rs#L2050), [2053](../../src/normalize.rs#L2053), [2066](../../src/normalize.rs#L2066) | external-constructor-callback-or-unresolved |
| `finish` | `call.id.clone` | [1997](../../src/normalize.rs#L1997), [2011](../../src/normalize.rs#L2011) | receiver-type-required |
| `finish` | `"name".to_owned` | [1998](../../src/normalize.rs#L1998), [2012](../../src/normalize.rs#L2012), [2050](../../src/normalize.rs#L2050) | receiver-type-required |
| `finish` | `call.name.clone` | [1998](../../src/normalize.rs#L1998), [2012](../../src/normalize.rs#L2012), [2050](../../src/normalize.rs#L2050) | receiver-type-required |
| `finish` | `self.response_items.get_mut` | [2000](../../src/normalize.rs#L2000) | receiver-type-required |
| `finish` | `item                     .as_object_mut()                     .ok_or` | [2001](../../src/normalize.rs#L2001) | receiver-type-required |
| `finish` | `item                     .as_object_mut` | [2001](../../src/normalize.rs#L2001) | receiver-type-required |
| `finish` | `serde_json_canonicalizer::to_string(&arguments)                             .map_err` | [2007](../../src/normalize.rs#L2007) | receiver-type-required |
| `finish` | `serde_json_canonicalizer::to_string` | [2007](../../src/normalize.rs#L2007), [2054](../../src/normalize.rs#L2054) | external-constructor-callback-or-unresolved |
| `finish` | `error.to_string` | [2008](../../src/normalize.rs#L2008), [2055](../../src/normalize.rs#L2055) | receiver-type-required |
| `finish` | `"call_id".to_owned` | [2011](../../src/normalize.rs#L2011) | receiver-type-required |
| `finish` | `tool_calls.push` | [2014](../../src/normalize.rs#L2014) | receiver-type-required |
| `finish` | `self.finish_reason.unwrap_or` | [2020](../../src/normalize.rs#L2020) | receiver-type-required |
| `finish` | `tool_calls.is_empty` | [2021](../../src/normalize.rs#L2021), [2034](../../src/normalize.rs#L2034), [2120](../../src/normalize.rs#L2120) | receiver-type-required |
| `finish` | `std::collections::BTreeSet::new` | [2027](../../src/normalize.rs#L2027) | external-constructor-callback-or-unresolved |
| `finish` | `tool_calls             .iter()             .any` | [2028](../../src/normalize.rs#L2028) | receiver-type-required |
| `finish` | `tool_calls             .iter` | [2028](../../src/normalize.rs#L2028) | receiver-type-required |
| `finish` | `ids.insert` | [2030](../../src/normalize.rs#L2030) | receiver-type-required |
| `finish` | `call.call_id.clone` | [2030](../../src/normalize.rs#L2030), [2041](../../src/normalize.rs#L2041) | receiver-type-required |
| `finish` | `"duplicate tool call identity".to_owned` | [2032](../../src/normalize.rs#L2032) | receiver-type-required |
| `finish` | `native_calls.values_mut().zip` | [2036](../../src/normalize.rs#L2036) | receiver-type-required |
| `finish` | `native_calls.values_mut` | [2036](../../src/normalize.rs#L2036) | receiver-type-required |
| `finish` | `tool_calls.iter` | [2036](../../src/normalize.rs#L2036) | receiver-type-required |
| `finish` | `native                     .as_object_mut()                     .ok_or` | [2037](../../src/normalize.rs#L2037) | receiver-type-required |
| `finish` | `native                     .as_object_mut` | [2037](../../src/normalize.rs#L2037) | receiver-type-required |
| `finish` | `object.remove` | [2040](../../src/normalize.rs#L2040) | receiver-type-required |
| `finish` | `object                     .entry("type".to_owned())                     .or_insert_with` | [2042](../../src/normalize.rs#L2042) | receiver-type-required |
| `finish` | `object                     .entry` | [2042](../../src/normalize.rs#L2042), [2045](../../src/normalize.rs#L2045) | receiver-type-required |
| `finish` | `"type".to_owned` | [2043](../../src/normalize.rs#L2043) | receiver-type-required |
| `finish` | `"function".to_owned` | [2044](../../src/normalize.rs#L2044), [2046](../../src/normalize.rs#L2046) | receiver-type-required |
| `finish` | `object                     .entry("function".to_owned())                     .or_insert_with(&#124;&#124; serde_json::json!({}))                     .as_object_mut()                     .ok_or` | [2045](../../src/normalize.rs#L2045) | receiver-type-required |
| `finish` | `object                     .entry("function".to_owned())                     .or_insert_with(&#124;&#124; serde_json::json!({}))                     .as_object_mut` | [2045](../../src/normalize.rs#L2045) | receiver-type-required |
| `finish` | `object                     .entry("function".to_owned())                     .or_insert_with` | [2045](../../src/normalize.rs#L2045) | receiver-type-required |
| `finish` | `function.insert` | [2050](../../src/normalize.rs#L2050), [2051](../../src/normalize.rs#L2051) | receiver-type-required |
| `finish` | `serde_json_canonicalizer::to_string(&call.arguments)                             .map_err` | [2054](../../src/normalize.rs#L2054) | receiver-type-required |
| `finish` | `self.chat_message.insert` | [2059](../../src/normalize.rs#L2059) | receiver-type-required |
| `finish` | `"tool_calls".to_owned` | [2060](../../src/normalize.rs#L2060) | receiver-type-required |
| `finish` | `Value::Array` | [2061](../../src/normalize.rs#L2061), [2073](../../src/normalize.rs#L2073), [2076](../../src/normalize.rs#L2076), [2079](../../src/normalize.rs#L2079) | external-constructor-callback-or-unresolved |
| `finish` | `native_calls.into_values().collect` | [2061](../../src/normalize.rs#L2061) | receiver-type-required |
| `finish` | `native_calls.into_values` | [2061](../../src/normalize.rs#L2061) | receiver-type-required |
| `finish` | `self.chat_message.contains_key` | [2064](../../src/normalize.rs#L2064) | receiver-type-required |
| `finish` | `self.chat_message                 .insert` | [2065](../../src/normalize.rs#L2065) | receiver-type-required |
| `finish` | `"role".to_owned` | [2066](../../src/normalize.rs#L2066) | receiver-type-required |
| `finish` | `"assistant".to_owned` | [2066](../../src/normalize.rs#L2066) | receiver-type-required |
| `finish` | `self             .terminal_fragments             .take()             .unwrap_or_else` | [2068](../../src/normalize.rs#L2068) | receiver-type-required |
| `finish` | `self             .terminal_fragments             .take` | [2068](../../src/normalize.rs#L2068) | receiver-type-required |
| `finish` | `self.response_items.is_empty` | [2072](../../src/normalize.rs#L2072) | receiver-type-required |
| `finish` | `self.response_items.into_values().collect` | [2073](../../src/normalize.rs#L2073) | receiver-type-required |
| `finish` | `self.response_items.into_values` | [2073](../../src/normalize.rs#L2073) | receiver-type-required |
| `finish` | `self.anthropic_blocks.is_empty` | [2075](../../src/normalize.rs#L2075) | receiver-type-required |
| `finish` | `self.anthropic_blocks.into_values().collect` | [2076](../../src/normalize.rs#L2076) | receiver-type-required |
| `finish` | `self.anthropic_blocks.into_values` | [2076](../../src/normalize.rs#L2076) | receiver-type-required |
| `finish` | `self.interaction_steps.is_empty` | [2078](../../src/normalize.rs#L2078) | receiver-type-required |
| `finish` | `self.interaction_steps.into_values().collect` | [2079](../../src/normalize.rs#L2079) | receiver-type-required |
| `finish` | `self.interaction_steps.into_values` | [2079](../../src/normalize.rs#L2079) | receiver-type-required |
| `finish` | `self.chat_message.is_empty` | [2081](../../src/normalize.rs#L2081) | receiver-type-required |
| `finish` | `Value::Object` | [2082](../../src/normalize.rs#L2082) | external-constructor-callback-or-unresolved |
| `finish` | `self.google_parts.is_empty` | [2084](../../src/normalize.rs#L2084) | receiver-type-required |
| `finish` | `sealed_from_normalized` | [2088](../../src/normalize.rs#L2088) | [provider::normalize::sealed_from_normalized](../../src/normalize.rs#L2150) |
| `finish` | `complete_responses_fragments` | [2091](../../src/normalize.rs#L2091) | [provider::normalize::complete_responses_fragments](../../src/normalize.rs#L2210) |
| `finish` | `content                 .iter()                 .any` | [2098](../../src/normalize.rs#L2098) | receiver-type-required |
| `finish` | `content                 .iter` | [2098](../../src/normalize.rs#L2098) | receiver-type-required |
| `finish` | `normalize_responses` | [2102](../../src/normalize.rs#L2102) | [provider::normalize::normalize_responses](../../src/normalize.rs#L2675) |
| `finish` | `content.extend` | [2108](../../src/normalize.rs#L2108) | receiver-type-required |
| `finish` | `terminal_output                     .content                     .into_iter()                     .filter` | [2109](../../src/normalize.rs#L2109) | receiver-type-required |
| `finish` | `terminal_output                     .content                     .into_iter` | [2109](../../src/normalize.rs#L2109) | receiver-type-required |
| `finish` | `content             .iter()             .any` | [2115](../../src/normalize.rs#L2115) | receiver-type-required |
| `finish` | `content             .iter` | [2115](../../src/normalize.rs#L2115) | receiver-type-required |
| `finish` | `self.refusal_text.is_empty` | [2119](../../src/normalize.rs#L2119) | receiver-type-required |
| `finish` | `self.stop_details.get_or_insert_with` | [2126](../../src/normalize.rs#L2126) | receiver-type-required |
| `finish` | `Ok` | [2130](../../src/normalize.rs#L2130) | external-constructor-callback-or-unresolved |
| `finish` | `bytes.to_vec` | [2144](../../src/normalize.rs#L2144) | receiver-type-required |
| `sealed_from_normalized` | `content.iter().filter_map` | [2156](../../src/normalize.rs#L2156), [2160](../../src/normalize.rs#L2160) | receiver-type-required |
| `sealed_from_normalized` | `content.iter` | [2156](../../src/normalize.rs#L2156), [2160](../../src/normalize.rs#L2160) | receiver-type-required |
| `sealed_from_normalized` | `Some` | [2157](../../src/normalize.rs#L2157), [2161](../../src/normalize.rs#L2161), [2165](../../src/normalize.rs#L2165) | external-constructor-callback-or-unresolved |
| `sealed_from_normalized` | `text.as_str` | [2157](../../src/normalize.rs#L2157), [2161](../../src/normalize.rs#L2161) | receiver-type-required |
| `sealed_from_normalized` | `Value::Array` | [2165](../../src/normalize.rs#L2165), [2172](../../src/normalize.rs#L2172), [2179](../../src/normalize.rs#L2179), [2200](../../src/normalize.rs#L2200) | external-constructor-callback-or-unresolved |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"reasoning_text"}],"type":"reasoning"}))                 .chain(text_parts.map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"output_text"}],"role":"assistant","type":"message"})))                 .chain(calls.iter().map(&#124;call&#124; serde_json::json!({"arguments":serde_json_canonicalizer::to_string(&call.arguments).expect("validated I-JSON"),"call_id":call.call_id,"name":call.name,"type":"function_call"})))                 .collect` | [2166](../../src/normalize.rs#L2166) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"reasoning_text"}],"type":"reasoning"}))                 .chain(text_parts.map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"output_text"}],"role":"assistant","type":"message"})))                 .chain` | [2166](../../src/normalize.rs#L2166) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"reasoning_text"}],"type":"reasoning"}))                 .chain` | [2166](../../src/normalize.rs#L2166) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map` | [2166](../../src/normalize.rs#L2166), [2173](../../src/normalize.rs#L2173), [2180](../../src/normalize.rs#L2180), [2201](../../src/normalize.rs#L2201) | receiver-type-required |
| `sealed_from_normalized` | `text_parts.map` | [2168](../../src/normalize.rs#L2168), [2175](../../src/normalize.rs#L2175), [2182](../../src/normalize.rs#L2182), [2203](../../src/normalize.rs#L2203) | receiver-type-required |
| `sealed_from_normalized` | `calls.iter().map` | [2169](../../src/normalize.rs#L2169), [2176](../../src/normalize.rs#L2176), [2183](../../src/normalize.rs#L2183), [2204](../../src/normalize.rs#L2204) | receiver-type-required |
| `sealed_from_normalized` | `calls.iter` | [2169](../../src/normalize.rs#L2169), [2176](../../src/normalize.rs#L2176), [2183](../../src/normalize.rs#L2183), [2204](../../src/normalize.rs#L2204) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"summary":[{"text":text,"type":"summary_text"}],"type":"reasoning"}))                 .chain(text_parts.map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"output_text"}],"role":"assistant","type":"message"})))                 .chain(calls.iter().map(&#124;call&#124; serde_json::json!({"arguments":serde_json_canonicalizer::to_string(&call.arguments).expect("validated I-JSON"),"call_id":call.call_id,"name":call.name,"type":"function_call"})))                 .collect` | [2173](../../src/normalize.rs#L2173) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"summary":[{"text":text,"type":"summary_text"}],"type":"reasoning"}))                 .chain(text_parts.map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"output_text"}],"role":"assistant","type":"message"})))                 .chain` | [2173](../../src/normalize.rs#L2173) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"summary":[{"text":text,"type":"summary_text"}],"type":"reasoning"}))                 .chain` | [2173](../../src/normalize.rs#L2173) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"thinking":text,"type":"thinking"}))                 .chain(text_parts.map(&#124;text&#124; serde_json::json!({"text":text,"type":"text"})))                 .chain(calls.iter().map(&#124;call&#124; serde_json::json!({"id":call.call_id,"input":call.arguments,"name":call.name,"type":"tool_use"})))                 .collect` | [2180](../../src/normalize.rs#L2180) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"thinking":text,"type":"thinking"}))                 .chain(text_parts.map(&#124;text&#124; serde_json::json!({"text":text,"type":"text"})))                 .chain` | [2180](../../src/normalize.rs#L2180) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"thinking":text,"type":"thinking"}))                 .chain` | [2180](../../src/normalize.rs#L2180) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"summary":[{"text":text,"type":"text"}],"type":"thought"}))                 .chain(text_parts.map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"text"}],"type":"model_output"})))                 .chain(calls.iter().map(&#124;call&#124; serde_json::json!({"arguments":call.arguments,"id":call.call_id,"name":call.name,"type":"function_call"})))                 .collect` | [2201](../../src/normalize.rs#L2201) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"summary":[{"text":text,"type":"text"}],"type":"thought"}))                 .chain(text_parts.map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"text"}],"type":"model_output"})))                 .chain` | [2201](../../src/normalize.rs#L2201) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"summary":[{"text":text,"type":"text"}],"type":"thought"}))                 .chain` | [2201](../../src/normalize.rs#L2201) | receiver-type-required |
| `complete_responses_fragments` | `fragments         .iter()         .any` | [2219](../../src/normalize.rs#L2219), [2222](../../src/normalize.rs#L2222) | receiver-type-required |
| `complete_responses_fragments` | `fragments         .iter` | [2219](../../src/normalize.rs#L2219), [2222](../../src/normalize.rs#L2222), [2225](../../src/normalize.rs#L2225) | receiver-type-required |
| `complete_responses_fragments` | `item.get("type").and_then` | [2221](../../src/normalize.rs#L2221), [2224](../../src/normalize.rs#L2224), [2242](../../src/normalize.rs#L2242) | receiver-type-required |
| `complete_responses_fragments` | `item.get` | [2221](../../src/normalize.rs#L2221), [2224](../../src/normalize.rs#L2224), [2233](../../src/normalize.rs#L2233), [2242](../../src/normalize.rs#L2242) | receiver-type-required |
| `complete_responses_fragments` | `Some` | [2221](../../src/normalize.rs#L2221), [2224](../../src/normalize.rs#L2224) | external-constructor-callback-or-unresolved |
| `complete_responses_fragments` | `fragments         .iter()         .filter(&#124;item&#124; {             matches!(                 item.get("type").and_then(Value::as_str),                 Some("function_call" &#124; "tool_search_call")             )         })         .filter_map(&#124;item&#124; item.get("call_id").and_then(Value::as_str))         .collect::<std::collections::BTreeSet<_>>` | [2225](../../src/normalize.rs#L2225) | receiver-type-required |
| `complete_responses_fragments` | `fragments         .iter()         .filter(&#124;item&#124; {             matches!(                 item.get("type").and_then(Value::as_str),                 Some("function_call" &#124; "tool_search_call")             )         })         .filter_map` | [2225](../../src/normalize.rs#L2225) | receiver-type-required |
| `complete_responses_fragments` | `fragments         .iter()         .filter` | [2225](../../src/normalize.rs#L2225) | receiver-type-required |
| `complete_responses_fragments` | `item.get("call_id").and_then` | [2233](../../src/normalize.rs#L2233) | receiver-type-required |
| `complete_responses_fragments` | `sealed_from_normalized` | [2236](../../src/normalize.rs#L2236) | [provider::normalize::sealed_from_normalized](../../src/normalize.rs#L2150) |
| `complete_responses_fragments` | `Vec::new` | [2240](../../src/normalize.rs#L2240) | external-constructor-callback-or-unresolved |
| `complete_responses_fragments` | `missing.push` | [2243](../../src/normalize.rs#L2243), [2244](../../src/normalize.rs#L2244), [2251](../../src/normalize.rs#L2251) | receiver-type-required |
| `complete_responses_fragments` | `item                     .get("call_id")                     .and_then(Value::as_str)                     .is_some_and` | [2246](../../src/normalize.rs#L2246) | receiver-type-required |
| `complete_responses_fragments` | `item                     .get("call_id")                     .and_then` | [2246](../../src/normalize.rs#L2246) | receiver-type-required |
| `complete_responses_fragments` | `item                     .get` | [2246](../../src/normalize.rs#L2246) | receiver-type-required |
| `complete_responses_fragments` | `call_ids.contains` | [2249](../../src/normalize.rs#L2249) | receiver-type-required |
| `complete_responses_fragments` | `missing.append` | [2256](../../src/normalize.rs#L2256) | receiver-type-required |
| `complete_responses_fragments` | `Value::Array` | [2257](../../src/normalize.rs#L2257) | external-constructor-callback-or-unresolved |
| `append_string_field` | `Ok` | [2262](../../src/normalize.rs#L2262) | external-constructor-callback-or-unresolved |
| `append_string_field` | `value         .as_object_mut()         .ok_or_else` | [2264](../../src/normalize.rs#L2264) | receiver-type-required |
| `append_string_field` | `value         .as_object_mut` | [2264](../../src/normalize.rs#L2264) | receiver-type-required |
| `append_string_field` | `"provider native fragment must be an object".to_owned` | [2266](../../src/normalize.rs#L2266) | receiver-type-required |
| `append_string_field` | `append_map_string` | [2267](../../src/normalize.rs#L2267) | [provider::normalize::append_map_string](../../src/normalize.rs#L2270) |
| `append_map_string` | `object.get_mut` | [2275](../../src/normalize.rs#L2275) | receiver-type-required |
| `append_map_string` | `value.push_str` | [2276](../../src/normalize.rs#L2276) | receiver-type-required |
| `append_map_string` | `Err` | [2278](../../src/normalize.rs#L2278) | external-constructor-callback-or-unresolved |
| `append_map_string` | `object.insert` | [2283](../../src/normalize.rs#L2283) | receiver-type-required |
| `append_map_string` | `field.to_owned` | [2283](../../src/normalize.rs#L2283) | receiver-type-required |
| `append_map_string` | `Value::String` | [2283](../../src/normalize.rs#L2283) | external-constructor-callback-or-unresolved |
| `append_map_string` | `piece.to_owned` | [2283](../../src/normalize.rs#L2283) | receiver-type-required |
| `append_map_string` | `Ok` | [2286](../../src/normalize.rs#L2286) | external-constructor-callback-or-unresolved |
| `append_interaction_content` | `step         .as_object_mut()         .ok_or_else` | [2290](../../src/normalize.rs#L2290) | receiver-type-required |
| `append_interaction_content` | `step         .as_object_mut` | [2290](../../src/normalize.rs#L2290) | receiver-type-required |
| `append_interaction_content` | `"interaction step must be an object".to_owned` | [2292](../../src/normalize.rs#L2292) | receiver-type-required |
| `append_interaction_content` | `object.get("type").and_then` | [2293](../../src/normalize.rs#L2293) | receiver-type-required |
| `append_interaction_content` | `object.get` | [2293](../../src/normalize.rs#L2293) | receiver-type-required |
| `append_interaction_content` | `Some` | [2293](../../src/normalize.rs#L2293) | external-constructor-callback-or-unresolved |
| `append_interaction_content` | `object         .entry(field.to_owned())         .or_insert_with` | [2298](../../src/normalize.rs#L2298) | receiver-type-required |
| `append_interaction_content` | `object         .entry` | [2298](../../src/normalize.rs#L2298) | receiver-type-required |
| `append_interaction_content` | `field.to_owned` | [2299](../../src/normalize.rs#L2299) | receiver-type-required |
| `append_interaction_content` | `Value::Array` | [2300](../../src/normalize.rs#L2300) | external-constructor-callback-or-unresolved |
| `append_interaction_content` | `Vec::new` | [2300](../../src/normalize.rs#L2300) | external-constructor-callback-or-unresolved |
| `append_interaction_content` | `parts.push` | [2302](../../src/normalize.rs#L2302) | receiver-type-required |
| `append_interaction_content` | `Err` | [2303](../../src/normalize.rs#L2303) | external-constructor-callback-or-unresolved |
| `append_interaction_content` | `Ok` | [2305](../../src/normalize.rs#L2305) | external-constructor-callback-or-unresolved |
| `merge_delta_fields` | `target         .as_object_mut()         .ok_or_else` | [2309](../../src/normalize.rs#L2309) | receiver-type-required |
| `merge_delta_fields` | `target         .as_object_mut` | [2309](../../src/normalize.rs#L2309) | receiver-type-required |
| `merge_delta_fields` | `"provider native fragment must be an object".to_owned` | [2311](../../src/normalize.rs#L2311) | receiver-type-required |
| `merge_delta_fields` | `delta         .as_object()         .ok_or_else` | [2312](../../src/normalize.rs#L2312) | receiver-type-required |
| `merge_delta_fields` | `delta         .as_object` | [2312](../../src/normalize.rs#L2312) | receiver-type-required |
| `merge_delta_fields` | `"provider delta must be an object".to_owned` | [2314](../../src/normalize.rs#L2314) | receiver-type-required |
| `merge_delta_fields` | `target.get_mut` | [2319](../../src/normalize.rs#L2319) | receiver-type-required |
| `merge_delta_fields` | `existing.push_str` | [2320](../../src/normalize.rs#L2320) | receiver-type-required |
| `merge_delta_fields` | `merge_object_delta` | [2322](../../src/normalize.rs#L2322) | [provider::normalize::merge_object_delta](../../src/normalize.rs#L2332) |
| `merge_delta_fields` | `target.insert` | [2325](../../src/normalize.rs#L2325) | receiver-type-required |
| `merge_delta_fields` | `key.clone` | [2325](../../src/normalize.rs#L2325) | receiver-type-required |
| `merge_delta_fields` | `value.clone` | [2325](../../src/normalize.rs#L2325) | receiver-type-required |
| `merge_delta_fields` | `Ok` | [2329](../../src/normalize.rs#L2329) | external-constructor-callback-or-unresolved |
| `merge_object_delta` | `target.get_mut` | [2337](../../src/normalize.rs#L2337) | receiver-type-required |
| `merge_object_delta` | `existing.push_str` | [2338](../../src/normalize.rs#L2338) | receiver-type-required |
| `merge_object_delta` | `merge_object_delta` | [2340](../../src/normalize.rs#L2340) | [provider::normalize::merge_object_delta](../../src/normalize.rs#L2332) |
| `merge_object_delta` | `target.insert` | [2343](../../src/normalize.rs#L2343) | receiver-type-required |
| `merge_object_delta` | `key.clone` | [2343](../../src/normalize.rs#L2343) | receiver-type-required |
| `merge_object_delta` | `value.clone` | [2343](../../src/normalize.rs#L2343) | receiver-type-required |
| `merge_chat_tool_delta` | `target         .as_object_mut()         .ok_or_else` | [2350](../../src/normalize.rs#L2350) | receiver-type-required |
| `merge_chat_tool_delta` | `target         .as_object_mut` | [2350](../../src/normalize.rs#L2350) | receiver-type-required |
| `merge_chat_tool_delta` | `"chat tool call must be an object".to_owned` | [2352](../../src/normalize.rs#L2352) | receiver-type-required |
| `merge_chat_tool_delta` | `item         .as_object()         .ok_or_else` | [2353](../../src/normalize.rs#L2353) | receiver-type-required |
| `merge_chat_tool_delta` | `item         .as_object` | [2353](../../src/normalize.rs#L2353) | receiver-type-required |
| `merge_chat_tool_delta` | `"chat tool call delta must be an object".to_owned` | [2355](../../src/normalize.rs#L2355) | receiver-type-required |
| `merge_chat_tool_delta` | `value                 .as_object()                 .ok_or_else` | [2361](../../src/normalize.rs#L2361) | receiver-type-required |
| `merge_chat_tool_delta` | `value                 .as_object` | [2361](../../src/normalize.rs#L2361) | receiver-type-required |
| `merge_chat_tool_delta` | `"chat tool call function must be an object".to_owned` | [2363](../../src/normalize.rs#L2363), [2368](../../src/normalize.rs#L2368) | receiver-type-required |
| `merge_chat_tool_delta` | `target                 .entry(key.clone())                 .or_insert_with(&#124;&#124; serde_json::json!({}))                 .as_object_mut()                 .ok_or_else` | [2364](../../src/normalize.rs#L2364) | receiver-type-required |
| `merge_chat_tool_delta` | `target                 .entry(key.clone())                 .or_insert_with(&#124;&#124; serde_json::json!({}))                 .as_object_mut` | [2364](../../src/normalize.rs#L2364) | receiver-type-required |
| `merge_chat_tool_delta` | `target                 .entry(key.clone())                 .or_insert_with` | [2364](../../src/normalize.rs#L2364) | receiver-type-required |
| `merge_chat_tool_delta` | `target                 .entry` | [2364](../../src/normalize.rs#L2364) | receiver-type-required |
| `merge_chat_tool_delta` | `key.clone` | [2365](../../src/normalize.rs#L2365), [2380](../../src/normalize.rs#L2380) | receiver-type-required |
| `merge_chat_tool_delta` | `value                         .as_str()                         .ok_or_else` | [2371](../../src/normalize.rs#L2371) | receiver-type-required |
| `merge_chat_tool_delta` | `value                         .as_str` | [2371](../../src/normalize.rs#L2371) | receiver-type-required |
| `merge_chat_tool_delta` | `"chat tool arguments delta must be a string".to_owned` | [2373](../../src/normalize.rs#L2373) | receiver-type-required |
| `merge_chat_tool_delta` | `append_map_string` | [2374](../../src/normalize.rs#L2374) | [provider::normalize::append_map_string](../../src/normalize.rs#L2270) |
| `merge_chat_tool_delta` | `native.insert` | [2376](../../src/normalize.rs#L2376) | receiver-type-required |
| `merge_chat_tool_delta` | `field.clone` | [2376](../../src/normalize.rs#L2376) | receiver-type-required |
| `merge_chat_tool_delta` | `value.clone` | [2376](../../src/normalize.rs#L2376), [2380](../../src/normalize.rs#L2380) | receiver-type-required |
| `merge_chat_tool_delta` | `target.insert` | [2380](../../src/normalize.rs#L2380) | receiver-type-required |
| `merge_chat_tool_delta` | `Ok` | [2383](../../src/normalize.rs#L2383) | external-constructor-callback-or-unresolved |
| `upsert_response_part` | `optional_usize(event, "output_index")?.unwrap_or` | [2391](../../src/normalize.rs#L2391) | receiver-type-required |
| `upsert_response_part` | `optional_usize` | [2391](../../src/normalize.rs#L2391), [2392](../../src/normalize.rs#L2392) | [provider::normalize::optional_usize](../../src/normalize.rs#L2508) |
| `upsert_response_part` | `optional_usize(event, "content_index")?.unwrap_or` | [2392](../../src/normalize.rs#L2392) | receiver-type-required |
| `upsert_response_part` | `items         .entry(output_index)         .or_insert_with` | [2393](../../src/normalize.rs#L2393) | receiver-type-required |
| `upsert_response_part` | `items         .entry` | [2393](../../src/normalize.rs#L2393) | receiver-type-required |
| `upsert_response_part` | `item         .as_object_mut()         .ok_or_else(&#124;&#124; "Responses output item must be an object".to_owned())?         .entry("content".to_owned())         .or_insert_with(&#124;&#124; Value::Array(Vec::new()))         .as_array_mut()         .ok_or_else` | [2396](../../src/normalize.rs#L2396) | receiver-type-required |
| `upsert_response_part` | `item         .as_object_mut()         .ok_or_else(&#124;&#124; "Responses output item must be an object".to_owned())?         .entry("content".to_owned())         .or_insert_with(&#124;&#124; Value::Array(Vec::new()))         .as_array_mut` | [2396](../../src/normalize.rs#L2396) | receiver-type-required |
| `upsert_response_part` | `item         .as_object_mut()         .ok_or_else(&#124;&#124; "Responses output item must be an object".to_owned())?         .entry("content".to_owned())         .or_insert_with` | [2396](../../src/normalize.rs#L2396) | receiver-type-required |
| `upsert_response_part` | `item         .as_object_mut()         .ok_or_else(&#124;&#124; "Responses output item must be an object".to_owned())?         .entry` | [2396](../../src/normalize.rs#L2396) | receiver-type-required |
| `upsert_response_part` | `item         .as_object_mut()         .ok_or_else` | [2396](../../src/normalize.rs#L2396) | receiver-type-required |
| `upsert_response_part` | `item         .as_object_mut` | [2396](../../src/normalize.rs#L2396) | receiver-type-required |
| `upsert_response_part` | `"Responses output item must be an object".to_owned` | [2398](../../src/normalize.rs#L2398) | receiver-type-required |
| `upsert_response_part` | `"content".to_owned` | [2399](../../src/normalize.rs#L2399) | receiver-type-required |
| `upsert_response_part` | `Value::Array` | [2400](../../src/normalize.rs#L2400) | external-constructor-callback-or-unresolved |
| `upsert_response_part` | `Vec::new` | [2400](../../src/normalize.rs#L2400) | external-constructor-callback-or-unresolved |
| `upsert_response_part` | `"Responses message content must be an array".to_owned` | [2402](../../src/normalize.rs#L2402) | receiver-type-required |
| `upsert_response_part` | `content_index.cmp` | [2403](../../src/normalize.rs#L2403) | receiver-type-required |
| `upsert_response_part` | `content.len` | [2403](../../src/normalize.rs#L2403) | receiver-type-required |
| `upsert_response_part` | `content.push` | [2405](../../src/normalize.rs#L2405) | receiver-type-required |
| `upsert_response_part` | `Err` | [2407](../../src/normalize.rs#L2407) | external-constructor-callback-or-unresolved |
| `upsert_response_part` | `"Responses content part index is not contiguous".to_owned` | [2407](../../src/normalize.rs#L2407) | receiver-type-required |
| `upsert_response_part` | `Ok` | [2410](../../src/normalize.rs#L2410) | external-constructor-callback-or-unresolved |
| `append_response_part_text` | `append_response_part_field` | [2419](../../src/normalize.rs#L2419) | [provider::normalize::append_response_part_field](../../src/normalize.rs#L2430) |
| `append_response_part_refusal` | `append_response_part_field` | [2427](../../src/normalize.rs#L2427) | [provider::normalize::append_response_part_field](../../src/normalize.rs#L2430) |
| `append_response_part_refusal` | `Some` | [2427](../../src/normalize.rs#L2427) | external-constructor-callback-or-unresolved |
| `append_response_part_field` | `event.get("output_index").and_then` | [2438](../../src/normalize.rs#L2438) | receiver-type-required |
| `append_response_part_field` | `event.get` | [2438](../../src/normalize.rs#L2438), [2439](../../src/normalize.rs#L2439) | receiver-type-required |
| `append_response_part_field` | `event.get("content_index").and_then` | [2439](../../src/normalize.rs#L2439) | receiver-type-required |
| `append_response_part_field` | `Ok` | [2441](../../src/normalize.rs#L2441), [2444](../../src/normalize.rs#L2444), [2447](../../src/normalize.rs#L2447), [2450](../../src/normalize.rs#L2450) | external-constructor-callback-or-unresolved |
| `append_response_part_field` | `items.get_mut` | [2443](../../src/normalize.rs#L2443) | receiver-type-required |
| `append_response_part_field` | `item.get_mut(field).and_then` | [2446](../../src/normalize.rs#L2446) | receiver-type-required |
| `append_response_part_field` | `item.get_mut` | [2446](../../src/normalize.rs#L2446) | receiver-type-required |
| `append_response_part_field` | `parts.get_mut` | [2449](../../src/normalize.rs#L2449) | receiver-type-required |
| `append_response_part_field` | `part.get(key).is_some` | [2453](../../src/normalize.rs#L2453) | receiver-type-required |
| `append_response_part_field` | `part.get` | [2453](../../src/normalize.rs#L2453), [2454](../../src/normalize.rs#L2454) | receiver-type-required |
| `append_response_part_field` | `part.get("text").is_some` | [2454](../../src/normalize.rs#L2454) | receiver-type-required |
| `append_response_part_field` | `append_string_field` | [2458](../../src/normalize.rs#L2458) | [provider::normalize::append_string_field](../../src/normalize.rs#L2260) |
| `append_response_part_field` | `Some` | [2458](../../src/normalize.rs#L2458) | external-constructor-callback-or-unresolved |
| `is_google_trailing_metadata` | `top_level_error_envelope(AdapterId::GoogleGeneration, value).is_none` | [2462](../../src/normalize.rs#L2462) | receiver-type-required |
| `is_google_trailing_metadata` | `top_level_error_envelope` | [2462](../../src/normalize.rs#L2462) | [provider::normalize::top_level_error_envelope](../../src/normalize.rs#L236) |
| `is_google_trailing_metadata` | `value.get("promptFeedback").is_none` | [2463](../../src/normalize.rs#L2463) | receiver-type-required |
| `is_google_trailing_metadata` | `value.get` | [2463](../../src/normalize.rs#L2463) | receiver-type-required |
| `is_google_trailing_metadata` | `value             .get("candidates")             .and_then(Value::as_array)             .is_none_or` | [2464](../../src/normalize.rs#L2464) | receiver-type-required |
| `is_google_trailing_metadata` | `value             .get("candidates")             .and_then` | [2464](../../src/normalize.rs#L2464) | receiver-type-required |
| `is_google_trailing_metadata` | `value             .get` | [2464](../../src/normalize.rs#L2464) | receiver-type-required |
| `is_google_trailing_metadata` | `candidates.iter().all` | [2468](../../src/normalize.rs#L2468) | receiver-type-required |
| `is_google_trailing_metadata` | `candidates.iter` | [2468](../../src/normalize.rs#L2468) | receiver-type-required |
| `is_google_trailing_metadata` | `candidate.get("finishReason").is_none` | [2469](../../src/normalize.rs#L2469) | receiver-type-required |
| `is_google_trailing_metadata` | `candidate.get` | [2469](../../src/normalize.rs#L2469) | receiver-type-required |
| `is_google_trailing_metadata` | `candidate                             .pointer("/content/parts")                             .and_then(Value::as_array)                             .is_none_or` | [2470](../../src/normalize.rs#L2470) | receiver-type-required |
| `is_google_trailing_metadata` | `candidate                             .pointer("/content/parts")                             .and_then` | [2470](../../src/normalize.rs#L2470) | receiver-type-required |
| `is_google_trailing_metadata` | `candidate                             .pointer` | [2470](../../src/normalize.rs#L2470) | receiver-type-required |
| `message_part_refusal` | `(part.get("type").and_then(Value::as_str) == Some("refusal"))         .then(&#124;&#124; {             part.get("refusal")                 .or_else(&#124;&#124; part.get("text"))                 .and_then(Value::as_str)         })         .flatten()         .filter` | [2479](../../src/normalize.rs#L2479) | receiver-type-required |
| `message_part_refusal` | `(part.get("type").and_then(Value::as_str) == Some("refusal"))         .then(&#124;&#124; {             part.get("refusal")                 .or_else(&#124;&#124; part.get("text"))                 .and_then(Value::as_str)         })         .flatten` | [2479](../../src/normalize.rs#L2479) | receiver-type-required |
| `message_part_refusal` | `(part.get("type").and_then(Value::as_str) == Some("refusal"))         .then` | [2479](../../src/normalize.rs#L2479) | receiver-type-required |
| `message_part_refusal` | `part.get("type").and_then` | [2479](../../src/normalize.rs#L2479) | receiver-type-required |
| `message_part_refusal` | `part.get` | [2479](../../src/normalize.rs#L2479), [2481](../../src/normalize.rs#L2481), [2482](../../src/normalize.rs#L2482) | receiver-type-required |
| `message_part_refusal` | `Some` | [2479](../../src/normalize.rs#L2479) | external-constructor-callback-or-unresolved |
| `message_part_refusal` | `part.get("refusal")                 .or_else(&#124;&#124; part.get("text"))                 .and_then` | [2481](../../src/normalize.rs#L2481) | receiver-type-required |
| `message_part_refusal` | `part.get("refusal")                 .or_else` | [2481](../../src/normalize.rs#L2481) | receiver-type-required |
| `message_part_refusal` | `text.is_empty` | [2486](../../src/normalize.rs#L2486) | receiver-type-required |
| `extract_responses_refusal` | `output         .iter()         .filter(&#124;item&#124; item.get("type").and_then(Value::as_str) == Some("message"))         .filter_map(&#124;item&#124; item.get("content").and_then(Value::as_array))         .flatten()         .filter_map(message_part_refusal)         .collect::<Vec<_>>()         .join` | [2490](../../src/normalize.rs#L2490) | receiver-type-required |
| `extract_responses_refusal` | `output         .iter()         .filter(&#124;item&#124; item.get("type").and_then(Value::as_str) == Some("message"))         .filter_map(&#124;item&#124; item.get("content").and_then(Value::as_array))         .flatten()         .filter_map(message_part_refusal)         .collect::<Vec<_>>` | [2490](../../src/normalize.rs#L2490) | receiver-type-required |
| `extract_responses_refusal` | `output         .iter()         .filter(&#124;item&#124; item.get("type").and_then(Value::as_str) == Some("message"))         .filter_map(&#124;item&#124; item.get("content").and_then(Value::as_array))         .flatten()         .filter_map` | [2490](../../src/normalize.rs#L2490) | receiver-type-required |
| `extract_responses_refusal` | `output         .iter()         .filter(&#124;item&#124; item.get("type").and_then(Value::as_str) == Some("message"))         .filter_map(&#124;item&#124; item.get("content").and_then(Value::as_array))         .flatten` | [2490](../../src/normalize.rs#L2490) | receiver-type-required |
| `extract_responses_refusal` | `output         .iter()         .filter(&#124;item&#124; item.get("type").and_then(Value::as_str) == Some("message"))         .filter_map` | [2490](../../src/normalize.rs#L2490) | receiver-type-required |
| `extract_responses_refusal` | `output         .iter()         .filter` | [2490](../../src/normalize.rs#L2490) | receiver-type-required |
| `extract_responses_refusal` | `output         .iter` | [2490](../../src/normalize.rs#L2490) | receiver-type-required |
| `extract_responses_refusal` | `item.get("type").and_then` | [2492](../../src/normalize.rs#L2492) | receiver-type-required |
| `extract_responses_refusal` | `item.get` | [2492](../../src/normalize.rs#L2492), [2493](../../src/normalize.rs#L2493) | receiver-type-required |
| `extract_responses_refusal` | `Some` | [2492](../../src/normalize.rs#L2492) | external-constructor-callback-or-unresolved |
| `extract_responses_refusal` | `item.get("content").and_then` | [2493](../../src/normalize.rs#L2493) | receiver-type-required |
| `required_usize` | `value         .get(field)         .and_then(Value::as_u64)         .and_then(&#124;value&#124; usize::try_from(value).ok())         .ok_or_else` | [2501](../../src/normalize.rs#L2501) | receiver-type-required |
| `required_usize` | `value         .get(field)         .and_then(Value::as_u64)         .and_then` | [2501](../../src/normalize.rs#L2501) | receiver-type-required |
| `required_usize` | `value         .get(field)         .and_then` | [2501](../../src/normalize.rs#L2501) | receiver-type-required |
| `required_usize` | `value         .get` | [2501](../../src/normalize.rs#L2501) | receiver-type-required |
| `required_usize` | `usize::try_from(value).ok` | [2504](../../src/normalize.rs#L2504) | receiver-type-required |
| `required_usize` | `usize::try_from` | [2504](../../src/normalize.rs#L2504) | external-constructor-callback-or-unresolved |
| `optional_usize` | `value.get` | [2509](../../src/normalize.rs#L2509) | receiver-type-required |
| `optional_usize` | `value             .as_u64()             .and_then(&#124;value&#124; usize::try_from(value).ok())             .map(Some)             .ok_or_else` | [2510](../../src/normalize.rs#L2510) | receiver-type-required |
| `optional_usize` | `value             .as_u64()             .and_then(&#124;value&#124; usize::try_from(value).ok())             .map` | [2510](../../src/normalize.rs#L2510) | receiver-type-required |
| `optional_usize` | `value             .as_u64()             .and_then` | [2510](../../src/normalize.rs#L2510) | receiver-type-required |
| `optional_usize` | `value             .as_u64` | [2510](../../src/normalize.rs#L2510) | receiver-type-required |
| `optional_usize` | `usize::try_from(value).ok` | [2512](../../src/normalize.rs#L2512) | receiver-type-required |
| `optional_usize` | `usize::try_from` | [2512](../../src/normalize.rs#L2512) | external-constructor-callback-or-unresolved |
| `optional_usize` | `Ok` | [2515](../../src/normalize.rs#L2515) | external-constructor-callback-or-unresolved |
| `required_index` | `required_usize` | [2520](../../src/normalize.rs#L2520) | [provider::normalize::required_usize](../../src/normalize.rs#L2500) |
| `merge_usage` | `target.get_or_insert_with` | [2524](../../src/normalize.rs#L2524) | receiver-type-required |
| `merge_usage` | `incoming.input_tokens.is_some` | [2525](../../src/normalize.rs#L2525) | receiver-type-required |
| `merge_usage` | `incoming.output_tokens.is_some` | [2528](../../src/normalize.rs#L2528) | receiver-type-required |
| `merge_usage` | `incoming.cache_write.is_some` | [2531](../../src/normalize.rs#L2531) | receiver-type-required |
| `merge_usage` | `incoming.cache_read.is_some` | [2534](../../src/normalize.rs#L2534) | receiver-type-required |
| `merge_usage` | `incoming.reasoning_tokens.is_some` | [2537](../../src/normalize.rs#L2537) | receiver-type-required |
| `finish_from_reason` | `reason.unwrap_or("completed").to_ascii_lowercase().as_str` | [2543](../../src/normalize.rs#L2543) | receiver-type-required |
| `finish_from_reason` | `reason.unwrap_or("completed").to_ascii_lowercase` | [2543](../../src/normalize.rs#L2543) | receiver-type-required |
| `finish_from_reason` | `reason.unwrap_or` | [2543](../../src/normalize.rs#L2543) | receiver-type-required |
| `finish_from_reason` | `Ok` | [2544](../../src/normalize.rs#L2544), [2549](../../src/normalize.rs#L2549), [2550](../../src/normalize.rs#L2550), [2551](../../src/normalize.rs#L2551), [2555](../../src/normalize.rs#L2555), [2566](../../src/normalize.rs#L2566), [2577](../../src/normalize.rs#L2577) | external-constructor-callback-or-unresolved |
| `finish_from_reason` | `Err` | [2578](../../src/normalize.rs#L2578) | external-constructor-callback-or-unresolved |
| `normalize_legacy_result` | `value.get("error").and_then` | [2583](../../src/normalize.rs#L2583) | receiver-type-required |
| `normalize_legacy_result` | `value.get` | [2583](../../src/normalize.rs#L2583), [2589](../../src/normalize.rs#L2589), [2604](../../src/normalize.rs#L2604), [2609](../../src/normalize.rs#L2609), [2641](../../src/normalize.rs#L2641) | receiver-type-required |
| `normalize_legacy_result` | `Ok` | [2584](../../src/normalize.rs#L2584), [2624](../../src/normalize.rs#L2624), [2636](../../src/normalize.rs#L2636) | external-constructor-callback-or-unresolved |
| `normalize_legacy_result` | `Vec::new` | [2585](../../src/normalize.rs#L2585), [2586](../../src/normalize.rs#L2586), [2603](../../src/normalize.rs#L2603) | external-constructor-callback-or-unresolved |
| `normalize_legacy_result` | `value.clone` | [2587](../../src/normalize.rs#L2587), [2639](../../src/normalize.rs#L2639) | receiver-type-required |
| `normalize_legacy_result` | `string_at` | [2588](../../src/normalize.rs#L2588), [2640](../../src/normalize.rs#L2640) | [provider::normalize::string_at](../../src/normalize.rs#L3290) |
| `normalize_legacy_result` | `usage_from_legacy` | [2589](../../src/normalize.rs#L2589), [2641](../../src/normalize.rs#L2641) | [provider::normalize::usage_from_legacy](../../src/normalize.rs#L3092) |
| `normalize_legacy_result` | `error.contains` | [2590](../../src/normalize.rs#L2590) | receiver-type-required |
| `normalize_legacy_result` | `Some` | [2596](../../src/normalize.rs#L2596) | external-constructor-callback-or-unresolved |
| `normalize_legacy_result` | `Value::String` | [2596](../../src/normalize.rs#L2596) | external-constructor-callback-or-unresolved |
| `normalize_legacy_result` | `error.to_owned` | [2596](../../src/normalize.rs#L2596) | receiver-type-required |
| `normalize_legacy_result` | `bytes.to_vec` | [2600](../../src/normalize.rs#L2600), [2648](../../src/normalize.rs#L2648) | receiver-type-required |
| `normalize_legacy_result` | `value.get("reasoningData").and_then` | [2604](../../src/normalize.rs#L2604) | receiver-type-required |
| `normalize_legacy_result` | `reasoning.is_empty` | [2605](../../src/normalize.rs#L2605) | receiver-type-required |
| `normalize_legacy_result` | `content.push` | [2607](../../src/normalize.rs#L2607), [2612](../../src/normalize.rs#L2612) | receiver-type-required |
| `normalize_legacy_result` | `ContentBlock::Reasoning` | [2607](../../src/normalize.rs#L2607) | external-constructor-callback-or-unresolved |
| `normalize_legacy_result` | `reasoning.to_owned` | [2607](../../src/normalize.rs#L2607) | receiver-type-required |
| `normalize_legacy_result` | `value.get("text").and_then` | [2609](../../src/normalize.rs#L2609) | receiver-type-required |
| `normalize_legacy_result` | `text.is_empty` | [2610](../../src/normalize.rs#L2610) | receiver-type-required |
| `normalize_legacy_result` | `ContentBlock::Text` | [2612](../../src/normalize.rs#L2612) | external-constructor-callback-or-unresolved |
| `normalize_legacy_result` | `text.to_owned` | [2612](../../src/normalize.rs#L2612) | receiver-type-required |
| `normalize_legacy_result` | `value         .get("functionCalls")         .and_then(Value::as_array)         .into_iter()         .flatten()         .map(&#124;call&#124; {             let arguments = call                 .get("arguments")                 .and_then(Value::as_str)                 .ok_or_else(&#124;&#124; "tool arguments missing".to_owned())?;             Ok(ToolCall {                 call_id: required_string(call, "id")?,                 name: required_string(call, "name")?,                 arguments: parse_foreign_value(arguments.as_bytes(), "tool arguments")?,             })         })         .collect::<Result<Vec<_>, String>>` | [2614](../../src/normalize.rs#L2614) | receiver-type-required |
| `normalize_legacy_result` | `value         .get("functionCalls")         .and_then(Value::as_array)         .into_iter()         .flatten()         .map` | [2614](../../src/normalize.rs#L2614) | receiver-type-required |
| `normalize_legacy_result` | `value         .get("functionCalls")         .and_then(Value::as_array)         .into_iter()         .flatten` | [2614](../../src/normalize.rs#L2614) | receiver-type-required |
| `normalize_legacy_result` | `value         .get("functionCalls")         .and_then(Value::as_array)         .into_iter` | [2614](../../src/normalize.rs#L2614) | receiver-type-required |
| `normalize_legacy_result` | `value         .get("functionCalls")         .and_then` | [2614](../../src/normalize.rs#L2614) | receiver-type-required |
| `normalize_legacy_result` | `value         .get` | [2614](../../src/normalize.rs#L2614) | receiver-type-required |
| `normalize_legacy_result` | `call                 .get("arguments")                 .and_then(Value::as_str)                 .ok_or_else` | [2620](../../src/normalize.rs#L2620) | receiver-type-required |
| `normalize_legacy_result` | `call                 .get("arguments")                 .and_then` | [2620](../../src/normalize.rs#L2620) | receiver-type-required |
| `normalize_legacy_result` | `call                 .get` | [2620](../../src/normalize.rs#L2620) | receiver-type-required |
| `normalize_legacy_result` | `"tool arguments missing".to_owned` | [2623](../../src/normalize.rs#L2623) | receiver-type-required |
| `normalize_legacy_result` | `required_string` | [2625](../../src/normalize.rs#L2625), [2626](../../src/normalize.rs#L2626) | [provider::normalize::required_string](../../src/normalize.rs#L3281) |
| `normalize_legacy_result` | `parse_foreign_value` | [2627](../../src/normalize.rs#L2627) | [provider::normalize::parse_foreign_value](../../src/normalize.rs#L3254) |
| `normalize_legacy_result` | `arguments.as_bytes` | [2627](../../src/normalize.rs#L2627) | receiver-type-required |
| `normalize_legacy_result` | `tool_calls.is_empty` | [2631](../../src/normalize.rs#L2631) | receiver-type-required |
| `native_search_call` | `Err` | [2654](../../src/normalize.rs#L2654), [2657](../../src/normalize.rs#L2657), [2661](../../src/normalize.rs#L2661) | external-constructor-callback-or-unresolved |
| `native_search_call` | `"native search call must be a completed client execution".into` | [2654](../../src/normalize.rs#L2654) | receiver-type-required |
| `native_search_call` | `item.get("name").is_some_and` | [2656](../../src/normalize.rs#L2656) | receiver-type-required |
| `native_search_call` | `item.get` | [2656](../../src/normalize.rs#L2656) | receiver-type-required |
| `native_search_call` | `"native search call has an unexpected name".into` | [2657](../../src/normalize.rs#L2657) | receiver-type-required |
| `native_search_call` | `required_string` | [2659](../../src/normalize.rs#L2659) | [provider::normalize::required_string](../../src/normalize.rs#L3281) |
| `native_search_call` | `call_id.is_empty` | [2660](../../src/normalize.rs#L2660) | receiver-type-required |
| `native_search_call` | `"native search call lacks call identity".into` | [2661](../../src/normalize.rs#L2661) | receiver-type-required |
| `native_search_call` | `item         .get("arguments")         .filter(&#124;v&#124; v.is_object())         .ok_or("native search arguments must be an object")?         .clone` | [2663](../../src/normalize.rs#L2663) | receiver-type-required |
| `native_search_call` | `item         .get("arguments")         .filter(&#124;v&#124; v.is_object())         .ok_or` | [2663](../../src/normalize.rs#L2663) | receiver-type-required |
| `native_search_call` | `item         .get("arguments")         .filter` | [2663](../../src/normalize.rs#L2663) | receiver-type-required |
| `native_search_call` | `item         .get` | [2663](../../src/normalize.rs#L2663) | receiver-type-required |
| `native_search_call` | `v.is_object` | [2665](../../src/normalize.rs#L2665) | receiver-type-required |
| `native_search_call` | `Ok` | [2668](../../src/normalize.rs#L2668) | external-constructor-callback-or-unresolved |
| `native_search_call` | `"tool_search".into` | [2670](../../src/normalize.rs#L2670) | receiver-type-required |
| `normalize_responses` | `Vec::new` | [2676](../../src/normalize.rs#L2676), [2677](../../src/normalize.rs#L2677), [2678](../../src/normalize.rs#L2678), [2736](../../src/normalize.rs#L2736) | external-constructor-callback-or-unresolved |
| `normalize_responses` | `value         .get("output")         .and_then(Value::as_array)         .into_iter()         .flatten` | [2679](../../src/normalize.rs#L2679) | receiver-type-required |
| `normalize_responses` | `value         .get("output")         .and_then(Value::as_array)         .into_iter` | [2679](../../src/normalize.rs#L2679) | receiver-type-required |
| `normalize_responses` | `value         .get("output")         .and_then` | [2679](../../src/normalize.rs#L2679) | receiver-type-required |
| `normalize_responses` | `value         .get` | [2679](../../src/normalize.rs#L2679), [2753](../../src/normalize.rs#L2753) | receiver-type-required |
| `normalize_responses` | `item.get("type").and_then` | [2685](../../src/normalize.rs#L2685) | receiver-type-required |
| `normalize_responses` | `item.get` | [2685](../../src/normalize.rs#L2685), [2704](../../src/normalize.rs#L2704), [2722](../../src/normalize.rs#L2722) | receiver-type-required |
| `normalize_responses` | `item                     .get("content")                     .and_then(Value::as_array)                     .ok_or_else` | [2687](../../src/normalize.rs#L2687) | receiver-type-required |
| `normalize_responses` | `item                     .get("content")                     .and_then` | [2687](../../src/normalize.rs#L2687) | receiver-type-required |
| `normalize_responses` | `item                     .get` | [2687](../../src/normalize.rs#L2687) | receiver-type-required |
| `normalize_responses` | `"Responses message lacks content array".to_owned` | [2690](../../src/normalize.rs#L2690) | receiver-type-required |
| `normalize_responses` | `part.is_object` | [2692](../../src/normalize.rs#L2692), [2708](../../src/normalize.rs#L2708) | receiver-type-required |
| `normalize_responses` | `part.get("type").and_then(Value::as_str).is_none` | [2692](../../src/normalize.rs#L2692), [2708](../../src/normalize.rs#L2708) | receiver-type-required |
| `normalize_responses` | `part.get("type").and_then` | [2692](../../src/normalize.rs#L2692), [2697](../../src/normalize.rs#L2697), [2708](../../src/normalize.rs#L2708) | receiver-type-required |
| `normalize_responses` | `part.get` | [2692](../../src/normalize.rs#L2692), [2697](../../src/normalize.rs#L2697), [2698](../../src/normalize.rs#L2698), [2708](../../src/normalize.rs#L2708), [2711](../../src/normalize.rs#L2711) | receiver-type-required |
| `normalize_responses` | `Err` | [2693](../../src/normalize.rs#L2693), [2709](../../src/normalize.rs#L2709), [2725](../../src/normalize.rs#L2725) | external-constructor-callback-or-unresolved |
| `normalize_responses` | `"Responses message part lacks type".to_owned` | [2693](../../src/normalize.rs#L2693) | receiver-type-required |
| `normalize_responses` | `message_part_refusal` | [2695](../../src/normalize.rs#L2695) | [provider::normalize::message_part_refusal](../../src/normalize.rs#L2478) |
| `normalize_responses` | `refusal_parts.push` | [2696](../../src/normalize.rs#L2696) | receiver-type-required |
| `normalize_responses` | `refusal.to_owned` | [2696](../../src/normalize.rs#L2696) | receiver-type-required |
| `normalize_responses` | `Some` | [2697](../../src/normalize.rs#L2697), [2740](../../src/normalize.rs#L2740), [2744](../../src/normalize.rs#L2744), [2746](../../src/normalize.rs#L2746), [2748](../../src/normalize.rs#L2748), [2750](../../src/normalize.rs#L2750) | external-constructor-callback-or-unresolved |
| `normalize_responses` | `part.get("text").and_then` | [2698](../../src/normalize.rs#L2698), [2711](../../src/normalize.rs#L2711) | receiver-type-required |
| `normalize_responses` | `content.push` | [2700](../../src/normalize.rs#L2700), [2705](../../src/normalize.rs#L2705), [2712](../../src/normalize.rs#L2712) | receiver-type-required |
| `normalize_responses` | `ContentBlock::Text` | [2700](../../src/normalize.rs#L2700) | external-constructor-callback-or-unresolved |
| `normalize_responses` | `text.to_owned` | [2700](../../src/normalize.rs#L2700), [2712](../../src/normalize.rs#L2712) | receiver-type-required |
| `normalize_responses` | `item.get("summary").or_else` | [2704](../../src/normalize.rs#L2704) | receiver-type-required |
| `normalize_responses` | `ContentBlock::Reasoning` | [2705](../../src/normalize.rs#L2705), [2712](../../src/normalize.rs#L2712) | external-constructor-callback-or-unresolved |
| `normalize_responses` | `text.clone` | [2705](../../src/normalize.rs#L2705) | receiver-type-required |
| `normalize_responses` | `"Responses reasoning part lacks type".to_owned` | [2709](../../src/normalize.rs#L2709) | receiver-type-required |
| `normalize_responses` | `tool_calls.push` | [2718](../../src/normalize.rs#L2718), [2719](../../src/normalize.rs#L2719) | receiver-type-required |
| `normalize_responses` | `native_search_call` | [2718](../../src/normalize.rs#L2718) | [provider::normalize::native_search_call](../../src/normalize.rs#L2652) |
| `normalize_responses` | `required_string` | [2720](../../src/normalize.rs#L2720), [2721](../../src/normalize.rs#L2721) | [provider::normalize::required_string](../../src/normalize.rs#L3281) |
| `normalize_responses` | `parse_arguments` | [2722](../../src/normalize.rs#L2722) | [provider::normalize::parse_arguments](../../src/normalize.rs#L3235) |
| `normalize_responses` | `"Responses output item lacks type".to_owned` | [2725](../../src/normalize.rs#L2725) | receiver-type-required |
| `normalize_responses` | `value.get("status").and_then` | [2728](../../src/normalize.rs#L2728) | receiver-type-required |
| `normalize_responses` | `value.get` | [2728](../../src/normalize.rs#L2728), [2737](../../src/normalize.rs#L2737), [2738](../../src/normalize.rs#L2738) | receiver-type-required |
| `normalize_responses` | `terminal` | [2729](../../src/normalize.rs#L2729) | [provider::normalize::terminal](../../src/normalize.rs#L3057) |
| `normalize_responses` | `value             .get("output")             .cloned()             .unwrap_or` | [2733](../../src/normalize.rs#L2733) | receiver-type-required |
| `normalize_responses` | `value             .get("output")             .cloned` | [2733](../../src/normalize.rs#L2733) | receiver-type-required |
| `normalize_responses` | `value             .get` | [2733](../../src/normalize.rs#L2733) | receiver-type-required |
| `normalize_responses` | `Value::Array` | [2736](../../src/normalize.rs#L2736) | external-constructor-callback-or-unresolved |
| `normalize_responses` | `value.get("id").and_then` | [2737](../../src/normalize.rs#L2737) | receiver-type-required |
| `normalize_responses` | `responses_incomplete_finish_reason` | [2745](../../src/normalize.rs#L2745) | [provider::normalize::responses_incomplete_finish_reason](../../src/normalize.rs#L760) |
| `normalize_responses` | `responses_failed_error` | [2749](../../src/normalize.rs#L2749) | [provider::normalize::responses_failed_error](../../src/normalize.rs#L781) |
| `normalize_responses` | `value         .get("input_transformations")         .filter(&#124;v&#124; v.is_array())         .cloned` | [2753](../../src/normalize.rs#L2753) | receiver-type-required |
| `normalize_responses` | `value         .get("input_transformations")         .filter` | [2753](../../src/normalize.rs#L2753) | receiver-type-required |
| `normalize_responses` | `v.is_array` | [2755](../../src/normalize.rs#L2755) | receiver-type-required |
| `normalize_responses` | `term         .content         .iter()         .any` | [2757](../../src/normalize.rs#L2757) | receiver-type-required |
| `normalize_responses` | `term         .content         .iter` | [2757](../../src/normalize.rs#L2757) | receiver-type-required |
| `normalize_responses` | `refusal_parts.is_empty` | [2761](../../src/normalize.rs#L2761) | receiver-type-required |
| `normalize_responses` | `term.tool_calls.is_empty` | [2761](../../src/normalize.rs#L2761) | receiver-type-required |
| `normalize_responses` | `term.stop_details.get_or_insert_with` | [2765](../../src/normalize.rs#L2765) | receiver-type-required |
| `normalize_responses` | `Ok` | [2769](../../src/normalize.rs#L2769) | external-constructor-callback-or-unresolved |
| `normalize_interactions` | `value.get("object").and_then` | [2773](../../src/normalize.rs#L2773) | receiver-type-required |
| `normalize_interactions` | `value.get` | [2773](../../src/normalize.rs#L2773), [2776](../../src/normalize.rs#L2776), [2777](../../src/normalize.rs#L2777), [2854](../../src/normalize.rs#L2854), [2855](../../src/normalize.rs#L2855) | receiver-type-required |
| `normalize_interactions` | `Some` | [2773](../../src/normalize.rs#L2773), [2856](../../src/normalize.rs#L2856) | external-constructor-callback-or-unresolved |
| `normalize_interactions` | `Err` | [2774](../../src/normalize.rs#L2774), [2786](../../src/normalize.rs#L2786), [2803](../../src/normalize.rs#L2803), [2831](../../src/normalize.rs#L2831), [2841](../../src/normalize.rs#L2841) | external-constructor-callback-or-unresolved |
| `normalize_interactions` | `"interactions response lacks object=interaction".to_owned` | [2774](../../src/normalize.rs#L2774) | receiver-type-required |
| `normalize_interactions` | `value.get("status").and_then` | [2776](../../src/normalize.rs#L2776) | receiver-type-required |
| `normalize_interactions` | `value.get("steps").and_then` | [2777](../../src/normalize.rs#L2777) | receiver-type-required |
| `normalize_interactions` | `steps.as_slice` | [2778](../../src/normalize.rs#L2778) | receiver-type-required |
| `normalize_interactions` | `"interactions response lacks steps".to_owned` | [2786](../../src/normalize.rs#L2786) | receiver-type-required |
| `normalize_interactions` | `Vec::new` | [2788](../../src/normalize.rs#L2788), [2789](../../src/normalize.rs#L2789), [2853](../../src/normalize.rs#L2853) | external-constructor-callback-or-unresolved |
| `normalize_interactions` | `step.get("type").and_then` | [2791](../../src/normalize.rs#L2791) | receiver-type-required |
| `normalize_interactions` | `step.get` | [2791](../../src/normalize.rs#L2791), [2794](../../src/normalize.rs#L2794), [2838](../../src/normalize.rs#L2838) | receiver-type-required |
| `normalize_interactions` | `text.is_empty` | [2795](../../src/normalize.rs#L2795), [2806](../../src/normalize.rs#L2806) | receiver-type-required |
| `normalize_interactions` | `content.push` | [2796](../../src/normalize.rs#L2796), [2808](../../src/normalize.rs#L2808), [2825](../../src/normalize.rs#L2825), [2828](../../src/normalize.rs#L2828) | receiver-type-required |
| `normalize_interactions` | `ContentBlock::Reasoning` | [2796](../../src/normalize.rs#L2796), [2808](../../src/normalize.rs#L2808), [2828](../../src/normalize.rs#L2828) | external-constructor-callback-or-unresolved |
| `normalize_interactions` | `text.clone` | [2796](../../src/normalize.rs#L2796) | receiver-type-required |
| `normalize_interactions` | `part.is_object` | [2800](../../src/normalize.rs#L2800) | receiver-type-required |
| `normalize_interactions` | `part.get("type").and_then(Value::as_str).is_none` | [2801](../../src/normalize.rs#L2801) | receiver-type-required |
| `normalize_interactions` | `part.get("type").and_then` | [2801](../../src/normalize.rs#L2801), [2823](../../src/normalize.rs#L2823) | receiver-type-required |
| `normalize_interactions` | `part.get` | [2801](../../src/normalize.rs#L2801), [2805](../../src/normalize.rs#L2805), [2823](../../src/normalize.rs#L2823) | receiver-type-required |
| `normalize_interactions` | `"interactions thought part lacks type".to_owned` | [2803](../../src/normalize.rs#L2803) | receiver-type-required |
| `normalize_interactions` | `part.get("text").and_then` | [2805](../../src/normalize.rs#L2805) | receiver-type-required |
| `normalize_interactions` | `text.to_owned` | [2808](../../src/normalize.rs#L2808) | receiver-type-required |
| `normalize_interactions` | `step                     .get("content")                     .and_then(Value::as_array)                     .into_iter()                     .flatten` | [2817](../../src/normalize.rs#L2817) | receiver-type-required |
| `normalize_interactions` | `step                     .get("content")                     .and_then(Value::as_array)                     .into_iter` | [2817](../../src/normalize.rs#L2817) | receiver-type-required |
| `normalize_interactions` | `step                     .get("content")                     .and_then` | [2817](../../src/normalize.rs#L2817) | receiver-type-required |
| `normalize_interactions` | `step                     .get` | [2817](../../src/normalize.rs#L2817) | receiver-type-required |
| `normalize_interactions` | `ContentBlock::Text` | [2825](../../src/normalize.rs#L2825) | external-constructor-callback-or-unresolved |
| `normalize_interactions` | `required_string` | [2825](../../src/normalize.rs#L2825), [2828](../../src/normalize.rs#L2828), [2836](../../src/normalize.rs#L2836), [2837](../../src/normalize.rs#L2837) | [provider::normalize::required_string](../../src/normalize.rs#L3281) |
| `normalize_interactions` | `"interactions content lacks type".to_owned` | [2831](../../src/normalize.rs#L2831) | receiver-type-required |
| `normalize_interactions` | `calls.push` | [2835](../../src/normalize.rs#L2835) | receiver-type-required |
| `normalize_interactions` | `parse_arguments` | [2838](../../src/normalize.rs#L2838) | [provider::normalize::parse_arguments](../../src/normalize.rs#L3235) |
| `normalize_interactions` | `"interactions step lacks type".to_owned` | [2841](../../src/normalize.rs#L2841) | receiver-type-required |
| `normalize_interactions` | `interactions_status_outcome` | [2845](../../src/normalize.rs#L2845) | [provider::normalize::interactions_status_outcome](../../src/normalize.rs#L697) |
| `normalize_interactions` | `calls.is_empty` | [2845](../../src/normalize.rs#L2845) | receiver-type-required |
| `normalize_interactions` | `terminal` | [2846](../../src/normalize.rs#L2846) | [provider::normalize::terminal](../../src/normalize.rs#L3057) |
| `normalize_interactions` | `value             .get("steps")             .cloned()             .unwrap_or` | [2850](../../src/normalize.rs#L2850) | receiver-type-required |
| `normalize_interactions` | `value             .get("steps")             .cloned` | [2850](../../src/normalize.rs#L2850) | receiver-type-required |
| `normalize_interactions` | `value             .get` | [2850](../../src/normalize.rs#L2850) | receiver-type-required |
| `normalize_interactions` | `Value::Array` | [2853](../../src/normalize.rs#L2853) | external-constructor-callback-or-unresolved |
| `normalize_interactions` | `value.get("id").and_then` | [2854](../../src/normalize.rs#L2854) | receiver-type-required |
| `normalize_interactions` | `Ok` | [2861](../../src/normalize.rs#L2861) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `Vec::new` | [2865](../../src/normalize.rs#L2865), [2866](../../src/normalize.rs#L2866), [2904](../../src/normalize.rs#L2904) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `value         .get("content")         .and_then(Value::as_array)         .ok_or_else` | [2867](../../src/normalize.rs#L2867) | receiver-type-required |
| `normalize_anthropic` | `value         .get("content")         .and_then` | [2867](../../src/normalize.rs#L2867) | receiver-type-required |
| `normalize_anthropic` | `value         .get` | [2867](../../src/normalize.rs#L2867), [2909](../../src/normalize.rs#L2909), [2913](../../src/normalize.rs#L2913) | receiver-type-required |
| `normalize_anthropic` | `"Anthropic response lacks content array".to_owned` | [2870](../../src/normalize.rs#L2870) | receiver-type-required |
| `normalize_anthropic` | `part.get("type").and_then` | [2872](../../src/normalize.rs#L2872) | receiver-type-required |
| `normalize_anthropic` | `part.get` | [2872](../../src/normalize.rs#L2872), [2875](../../src/normalize.rs#L2875), [2886](../../src/normalize.rs#L2886) | receiver-type-required |
| `normalize_anthropic` | `content.push` | [2873](../../src/normalize.rs#L2873), [2878](../../src/normalize.rs#L2878) | receiver-type-required |
| `normalize_anthropic` | `ContentBlock::Text` | [2873](../../src/normalize.rs#L2873) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `required_string` | [2873](../../src/normalize.rs#L2873), [2882](../../src/normalize.rs#L2882), [2883](../../src/normalize.rs#L2883) | [provider::normalize::required_string](../../src/normalize.rs#L3281) |
| `normalize_anthropic` | `part.get("thinking").and_then` | [2875](../../src/normalize.rs#L2875) | receiver-type-required |
| `normalize_anthropic` | `thinking.is_empty` | [2876](../../src/normalize.rs#L2876) | receiver-type-required |
| `normalize_anthropic` | `ContentBlock::Reasoning` | [2878](../../src/normalize.rs#L2878) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `thinking.to_owned` | [2878](../../src/normalize.rs#L2878) | receiver-type-required |
| `normalize_anthropic` | `calls.push` | [2881](../../src/normalize.rs#L2881) | receiver-type-required |
| `normalize_anthropic` | `parse_foreign_value` | [2884](../../src/normalize.rs#L2884) | [provider::normalize::parse_foreign_value](../../src/normalize.rs#L3254) |
| `normalize_anthropic` | `serde_json::to_vec(                         part.get("input")                             .unwrap_or(&Value::Object(Default::default())),                     )                     .map_err` | [2885](../../src/normalize.rs#L2885) | receiver-type-required |
| `normalize_anthropic` | `serde_json::to_vec` | [2885](../../src/normalize.rs#L2885) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `part.get("input")                             .unwrap_or` | [2886](../../src/normalize.rs#L2886) | receiver-type-required |
| `normalize_anthropic` | `Value::Object` | [2887](../../src/normalize.rs#L2887) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `Default::default` | [2887](../../src/normalize.rs#L2887) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `error.to_string` | [2889](../../src/normalize.rs#L2889) | receiver-type-required |
| `normalize_anthropic` | `Err` | [2894](../../src/normalize.rs#L2894) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `"Anthropic content block lacks type".to_owned` | [2894](../../src/normalize.rs#L2894) | receiver-type-required |
| `normalize_anthropic` | `terminal` | [2897](../../src/normalize.rs#L2897) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `value             .get("content")             .cloned()             .unwrap_or` | [2901](../../src/normalize.rs#L2901) | receiver-type-required |
| `normalize_anthropic` | `value             .get("content")             .cloned` | [2901](../../src/normalize.rs#L2901) | receiver-type-required |
| `normalize_anthropic` | `value             .get` | [2901](../../src/normalize.rs#L2901) | receiver-type-required |
| `normalize_anthropic` | `Value::Array` | [2904](../../src/normalize.rs#L2904) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `value.get("id").and_then` | [2905](../../src/normalize.rs#L2905) | receiver-type-required |
| `normalize_anthropic` | `value.get` | [2905](../../src/normalize.rs#L2905), [2906](../../src/normalize.rs#L2906), [2907](../../src/normalize.rs#L2907) | receiver-type-required |
| `normalize_anthropic` | `value.get("stop_reason").and_then` | [2907](../../src/normalize.rs#L2907) | receiver-type-required |
| `normalize_anthropic` | `value         .get("stop_details")         .filter(&#124;value&#124; !value.is_null())         .cloned` | [2909](../../src/normalize.rs#L2909) | receiver-type-required |
| `normalize_anthropic` | `value         .get("stop_details")         .filter` | [2909](../../src/normalize.rs#L2909) | receiver-type-required |
| `normalize_anthropic` | `value.is_null` | [2911](../../src/normalize.rs#L2911) | receiver-type-required |
| `normalize_anthropic` | `value         .get("input_transformations")         .filter(&#124;v&#124; v.is_array())         .cloned` | [2913](../../src/normalize.rs#L2913) | receiver-type-required |
| `normalize_anthropic` | `value         .get("input_transformations")         .filter` | [2913](../../src/normalize.rs#L2913) | receiver-type-required |
| `normalize_anthropic` | `v.is_array` | [2915](../../src/normalize.rs#L2915) | receiver-type-required |
| `normalize_anthropic` | `Ok` | [2917](../../src/normalize.rs#L2917) | external-constructor-callback-or-unresolved |
| `normalize_chat` | `value         .get("choices")         .and_then(Value::as_array)         .and_then(&#124;values&#124; values.first())         .ok_or_else` | [2921](../../src/normalize.rs#L2921) | receiver-type-required |
| `normalize_chat` | `value         .get("choices")         .and_then(Value::as_array)         .and_then` | [2921](../../src/normalize.rs#L2921) | receiver-type-required |
| `normalize_chat` | `value         .get("choices")         .and_then` | [2921](../../src/normalize.rs#L2921) | receiver-type-required |
| `normalize_chat` | `value         .get` | [2921](../../src/normalize.rs#L2921) | receiver-type-required |
| `normalize_chat` | `values.first` | [2924](../../src/normalize.rs#L2924) | receiver-type-required |
| `normalize_chat` | `"chat response has no choice".to_owned` | [2925](../../src/normalize.rs#L2925) | receiver-type-required |
| `normalize_chat` | `choice         .get("message")         .ok_or_else` | [2926](../../src/normalize.rs#L2926) | receiver-type-required |
| `normalize_chat` | `choice         .get` | [2926](../../src/normalize.rs#L2926) | receiver-type-required |
| `normalize_chat` | `"chat choice has no message".to_owned` | [2928](../../src/normalize.rs#L2928) | receiver-type-required |
| `normalize_chat` | `message.is_object` | [2929](../../src/normalize.rs#L2929) | receiver-type-required |
| `normalize_chat` | `Err` | [2930](../../src/normalize.rs#L2930) | external-constructor-callback-or-unresolved |
| `normalize_chat` | `"chat choice message must be an object".to_owned` | [2930](../../src/normalize.rs#L2930) | receiver-type-required |
| `normalize_chat` | `Vec::new` | [2932](../../src/normalize.rs#L2932) | external-constructor-callback-or-unresolved |
| `normalize_chat` | `message.get("reasoning_content").and_then` | [2933](../../src/normalize.rs#L2933) | receiver-type-required |
| `normalize_chat` | `message.get` | [2933](../../src/normalize.rs#L2933), [2936](../../src/normalize.rs#L2936) | receiver-type-required |
| `normalize_chat` | `content.push` | [2934](../../src/normalize.rs#L2934), [2939](../../src/normalize.rs#L2939) | receiver-type-required |
| `normalize_chat` | `ContentBlock::Reasoning` | [2934](../../src/normalize.rs#L2934) | external-constructor-callback-or-unresolved |
| `normalize_chat` | `reasoning.to_owned` | [2934](../../src/normalize.rs#L2934) | receiver-type-required |
| `normalize_chat` | `message.get("content").and_then` | [2936](../../src/normalize.rs#L2936) | receiver-type-required |
| `normalize_chat` | `text.is_empty` | [2937](../../src/normalize.rs#L2937) | receiver-type-required |
| `normalize_chat` | `ContentBlock::Text` | [2939](../../src/normalize.rs#L2939) | external-constructor-callback-or-unresolved |
| `normalize_chat` | `text.to_owned` | [2939](../../src/normalize.rs#L2939) | receiver-type-required |
| `normalize_chat` | `message         .get("tool_calls")         .and_then(Value::as_array)         .into_iter()         .flatten()         .map(&#124;call&#124; {             let function = call                 .get("function")                 .ok_or_else(&#124;&#124; "chat tool call has no function".to_owned())?;             Ok(ToolCall {                 call_id: required_string(call, "id")?,                 name: required_string(function, "name")?,                 arguments: parse_arguments(function.get("arguments"))?,             })         })         .collect::<Result<Vec<_>, String>>` | [2941](../../src/normalize.rs#L2941) | receiver-type-required |
| `normalize_chat` | `message         .get("tool_calls")         .and_then(Value::as_array)         .into_iter()         .flatten()         .map` | [2941](../../src/normalize.rs#L2941) | receiver-type-required |
| `normalize_chat` | `message         .get("tool_calls")         .and_then(Value::as_array)         .into_iter()         .flatten` | [2941](../../src/normalize.rs#L2941) | receiver-type-required |
| `normalize_chat` | `message         .get("tool_calls")         .and_then(Value::as_array)         .into_iter` | [2941](../../src/normalize.rs#L2941) | receiver-type-required |
| `normalize_chat` | `message         .get("tool_calls")         .and_then` | [2941](../../src/normalize.rs#L2941) | receiver-type-required |
| `normalize_chat` | `message         .get` | [2941](../../src/normalize.rs#L2941) | receiver-type-required |
| `normalize_chat` | `call                 .get("function")                 .ok_or_else` | [2947](../../src/normalize.rs#L2947) | receiver-type-required |
| `normalize_chat` | `call                 .get` | [2947](../../src/normalize.rs#L2947) | receiver-type-required |
| `normalize_chat` | `"chat tool call has no function".to_owned` | [2949](../../src/normalize.rs#L2949) | receiver-type-required |
| `normalize_chat` | `Ok` | [2950](../../src/normalize.rs#L2950) | external-constructor-callback-or-unresolved |
| `normalize_chat` | `required_string` | [2951](../../src/normalize.rs#L2951), [2952](../../src/normalize.rs#L2952) | [provider::normalize::required_string](../../src/normalize.rs#L3281) |
| `normalize_chat` | `parse_arguments` | [2953](../../src/normalize.rs#L2953) | [provider::normalize::parse_arguments](../../src/normalize.rs#L3235) |
| `normalize_chat` | `function.get` | [2953](../../src/normalize.rs#L2953) | receiver-type-required |
| `normalize_chat` | `terminal` | [2957](../../src/normalize.rs#L2957) | [provider::normalize::terminal](../../src/normalize.rs#L3057) |
| `normalize_chat` | `message.clone` | [2961](../../src/normalize.rs#L2961) | receiver-type-required |
| `normalize_chat` | `value.get("id").and_then` | [2962](../../src/normalize.rs#L2962) | receiver-type-required |
| `normalize_chat` | `value.get` | [2962](../../src/normalize.rs#L2962), [2963](../../src/normalize.rs#L2963) | receiver-type-required |
| `normalize_chat` | `choice.get("finish_reason").and_then` | [2964](../../src/normalize.rs#L2964) | receiver-type-required |
| `normalize_chat` | `choice.get` | [2964](../../src/normalize.rs#L2964) | receiver-type-required |
| `google_function_call_id` | `function.get("id").is_some` | [2973](../../src/normalize.rs#L2973) | receiver-type-required |
| `google_function_call_id` | `function.get` | [2973](../../src/normalize.rs#L2973) | receiver-type-required |
| `google_function_call_id` | `Some` | [2973](../../src/normalize.rs#L2973) | external-constructor-callback-or-unresolved |
| `google_function_call_id` | `required_string` | [2974](../../src/normalize.rs#L2974) | [provider::normalize::required_string](../../src/normalize.rs#L3281) |
| `google_function_call_id` | `Ok` | [2976](../../src/normalize.rs#L2976) | external-constructor-callback-or-unresolved |
| `normalize_google` | `value.get("promptFeedback").is_some` | [2985](../../src/normalize.rs#L2985) | receiver-type-required |
| `normalize_google` | `value.get` | [2985](../../src/normalize.rs#L2985), [2996](../../src/normalize.rs#L2996), [2997](../../src/normalize.rs#L2997), [3000](../../src/normalize.rs#L3000), [3051](../../src/normalize.rs#L3051), [3052](../../src/normalize.rs#L3052) | receiver-type-required |
| `normalize_google` | `value             .get("candidates")             .and_then(Value::as_array)             .is_none_or` | [2986](../../src/normalize.rs#L2986) | receiver-type-required |
| `normalize_google` | `value             .get("candidates")             .and_then` | [2986](../../src/normalize.rs#L2986) | receiver-type-required |
| `normalize_google` | `value             .get` | [2986](../../src/normalize.rs#L2986) | receiver-type-required |
| `normalize_google` | `terminal` | [2991](../../src/normalize.rs#L2991), [3043](../../src/normalize.rs#L3043) | [provider::normalize::terminal](../../src/normalize.rs#L3057) |
| `normalize_google` | `Vec::new` | [2993](../../src/normalize.rs#L2993), [2994](../../src/normalize.rs#L2994), [2995](../../src/normalize.rs#L2995), [3008](../../src/normalize.rs#L3008), [3009](../../src/normalize.rs#L3009) | external-constructor-callback-or-unresolved |
| `normalize_google` | `Value::Array` | [2995](../../src/normalize.rs#L2995) | external-constructor-callback-or-unresolved |
| `normalize_google` | `value.get("responseId").and_then` | [2996](../../src/normalize.rs#L2996), [3051](../../src/normalize.rs#L3051) | receiver-type-required |
| `normalize_google` | `Some` | [2998](../../src/normalize.rs#L2998) | external-constructor-callback-or-unresolved |
| `normalize_google` | `value.get("promptFeedback").cloned` | [3000](../../src/normalize.rs#L3000) | receiver-type-required |
| `normalize_google` | `Ok` | [3001](../../src/normalize.rs#L3001) | external-constructor-callback-or-unresolved |
| `normalize_google` | `value         .get("candidates")         .and_then(Value::as_array)         .and_then(&#124;values&#124; values.first())         .ok_or_else` | [3003](../../src/normalize.rs#L3003) | receiver-type-required |
| `normalize_google` | `value         .get("candidates")         .and_then(Value::as_array)         .and_then` | [3003](../../src/normalize.rs#L3003) | receiver-type-required |
| `normalize_google` | `value         .get("candidates")         .and_then` | [3003](../../src/normalize.rs#L3003) | receiver-type-required |
| `normalize_google` | `value         .get` | [3003](../../src/normalize.rs#L3003) | receiver-type-required |
| `normalize_google` | `values.first` | [3006](../../src/normalize.rs#L3006) | receiver-type-required |
| `normalize_google` | `"google response has no candidate".to_owned` | [3007](../../src/normalize.rs#L3007) | receiver-type-required |
| `normalize_google` | `candidate         .pointer("/content/parts")         .and_then(Value::as_array)         .into_iter()         .flatten` | [3010](../../src/normalize.rs#L3010) | receiver-type-required |
| `normalize_google` | `candidate         .pointer("/content/parts")         .and_then(Value::as_array)         .into_iter` | [3010](../../src/normalize.rs#L3010) | receiver-type-required |
| `normalize_google` | `candidate         .pointer("/content/parts")         .and_then` | [3010](../../src/normalize.rs#L3010) | receiver-type-required |
| `normalize_google` | `candidate         .pointer` | [3010](../../src/normalize.rs#L3010) | receiver-type-required |
| `normalize_google` | `part.get("text").and_then` | [3016](../../src/normalize.rs#L3016) | receiver-type-required |
| `normalize_google` | `part.get` | [3016](../../src/normalize.rs#L3016), [3027](../../src/normalize.rs#L3027) | receiver-type-required |
| `normalize_google` | `part                 .get("thought")                 .and_then(Value::as_bool)                 .unwrap_or` | [3017](../../src/normalize.rs#L3017) | receiver-type-required |
| `normalize_google` | `part                 .get("thought")                 .and_then` | [3017](../../src/normalize.rs#L3017) | receiver-type-required |
| `normalize_google` | `part                 .get` | [3017](../../src/normalize.rs#L3017) | receiver-type-required |
| `normalize_google` | `content.push` | [3022](../../src/normalize.rs#L3022), [3024](../../src/normalize.rs#L3024) | receiver-type-required |
| `normalize_google` | `ContentBlock::Reasoning` | [3022](../../src/normalize.rs#L3022) | external-constructor-callback-or-unresolved |
| `normalize_google` | `text.to_owned` | [3022](../../src/normalize.rs#L3022), [3024](../../src/normalize.rs#L3024) | receiver-type-required |
| `normalize_google` | `ContentBlock::Text` | [3024](../../src/normalize.rs#L3024) | external-constructor-callback-or-unresolved |
| `normalize_google` | `google_function_call_id` | [3028](../../src/normalize.rs#L3028) | [provider::normalize::google_function_call_id](../../src/normalize.rs#L2968) |
| `normalize_google` | `calls.len` | [3028](../../src/normalize.rs#L3028) | receiver-type-required |
| `normalize_google` | `calls.push` | [3029](../../src/normalize.rs#L3029) | receiver-type-required |
| `normalize_google` | `required_string` | [3031](../../src/normalize.rs#L3031) | [provider::normalize::required_string](../../src/normalize.rs#L3281) |
| `normalize_google` | `parse_foreign_value` | [3032](../../src/normalize.rs#L3032) | [provider::normalize::parse_foreign_value](../../src/normalize.rs#L3254) |
| `normalize_google` | `serde_json::to_vec(                         call.get("args")                             .unwrap_or(&Value::Object(Default::default())),                     )                     .map_err` | [3033](../../src/normalize.rs#L3033) | receiver-type-required |
| `normalize_google` | `serde_json::to_vec` | [3033](../../src/normalize.rs#L3033) | external-constructor-callback-or-unresolved |
| `normalize_google` | `call.get("args")                             .unwrap_or` | [3034](../../src/normalize.rs#L3034) | receiver-type-required |
| `normalize_google` | `call.get` | [3034](../../src/normalize.rs#L3034) | receiver-type-required |
| `normalize_google` | `Value::Object` | [3035](../../src/normalize.rs#L3035), [3050](../../src/normalize.rs#L3050) | external-constructor-callback-or-unresolved |
| `normalize_google` | `Default::default` | [3035](../../src/normalize.rs#L3035), [3050](../../src/normalize.rs#L3050) | external-constructor-callback-or-unresolved |
| `normalize_google` | `error.to_string` | [3037](../../src/normalize.rs#L3037) | receiver-type-required |
| `normalize_google` | `candidate             .get("content")             .cloned()             .unwrap_or` | [3047](../../src/normalize.rs#L3047) | receiver-type-required |
| `normalize_google` | `candidate             .get("content")             .cloned` | [3047](../../src/normalize.rs#L3047) | receiver-type-required |
| `normalize_google` | `candidate             .get` | [3047](../../src/normalize.rs#L3047) | receiver-type-required |
| `normalize_google` | `candidate.get("finishReason").and_then` | [3053](../../src/normalize.rs#L3053) | receiver-type-required |
| `normalize_google` | `candidate.get` | [3053](../../src/normalize.rs#L3053) | receiver-type-required |
| `terminal` | `std::collections::BTreeSet::new` | [3066](../../src/normalize.rs#L3066) | external-constructor-callback-or-unresolved |
| `terminal` | `tool_calls.iter().any` | [3067](../../src/normalize.rs#L3067) | receiver-type-required |
| `terminal` | `tool_calls.iter` | [3067](../../src/normalize.rs#L3067) | receiver-type-required |
| `terminal` | `call.call_id.is_empty` | [3068](../../src/normalize.rs#L3068) | receiver-type-required |
| `terminal` | `call.name.is_empty` | [3068](../../src/normalize.rs#L3068) | receiver-type-required |
| `terminal` | `ids.insert` | [3068](../../src/normalize.rs#L3068) | receiver-type-required |
| `terminal` | `call.call_id.clone` | [3068](../../src/normalize.rs#L3068) | receiver-type-required |
| `terminal` | `Err` | [3070](../../src/normalize.rs#L3070) | external-constructor-callback-or-unresolved |
| `terminal` | `"missing or duplicate tool call identity".to_owned` | [3070](../../src/normalize.rs#L3070) | receiver-type-required |
| `terminal` | `validate_foreign_value` | [3073](../../src/normalize.rs#L3073) | [provider::normalize::validate_foreign_value](../../src/normalize.rs#L3260) |
| `terminal` | `finish_from_reason` | [3075](../../src/normalize.rs#L3075) | [provider::normalize::finish_from_reason](../../src/normalize.rs#L2542) |
| `terminal` | `tool_calls.is_empty` | [3075](../../src/normalize.rs#L3075) | receiver-type-required |
| `terminal` | `Ok` | [3076](../../src/normalize.rs#L3076) | external-constructor-callback-or-unresolved |
| `terminal` | `id.map` | [3080](../../src/normalize.rs#L3080) | receiver-type-required |
| `terminal` | `usage_from_any` | [3081](../../src/normalize.rs#L3081) | [provider::normalize::usage_from_any](../../src/normalize.rs#L3103) |
| `terminal` | `bytes.to_vec` | [3088](../../src/normalize.rs#L3088) | receiver-type-required |
| `usage_from_legacy` | `value.filter(&#124;value&#124; !value.is_null()).map` | [3093](../../src/normalize.rs#L3093) | receiver-type-required |
| `usage_from_legacy` | `value.filter` | [3093](../../src/normalize.rs#L3093) | receiver-type-required |
| `usage_from_legacy` | `value.is_null` | [3093](../../src/normalize.rs#L3093) | receiver-type-required |
| `usage_from_legacy` | `numeric_string` | [3094](../../src/normalize.rs#L3094), [3095](../../src/normalize.rs#L3095), [3096](../../src/normalize.rs#L3096), [3098](../../src/normalize.rs#L3098), [3099](../../src/normalize.rs#L3099) | [provider::normalize::numeric_string](../../src/normalize.rs#L3227) |
| `usage_from_legacy` | `value.get` | [3094](../../src/normalize.rs#L3094), [3095](../../src/normalize.rs#L3095), [3096](../../src/normalize.rs#L3096), [3098](../../src/normalize.rs#L3098), [3099](../../src/normalize.rs#L3099) | receiver-type-required |
| `usage_from_any` | `value.filter(&#124;value&#124; !value.is_null()).map` | [3104](../../src/normalize.rs#L3104) | receiver-type-required |
| `usage_from_any` | `value.filter` | [3104](../../src/normalize.rs#L3104) | receiver-type-required |
| `usage_from_any` | `value.is_null` | [3104](../../src/normalize.rs#L3104) | receiver-type-required |
| `usage_from_any` | `first_numeric` | [3105](../../src/normalize.rs#L3105), [3115](../../src/normalize.rs#L3115), [3125](../../src/normalize.rs#L3125), [3140](../../src/normalize.rs#L3140) | [provider::normalize::first_numeric](../../src/normalize.rs#L3156) |
| `usage_from_any` | `first_numeric(             value,             &[                 "prompt_cache_hit_tokens",                 "cached_tokens",                 "cache_read_input_tokens",                 "cachedContentTokenCount",                 "total_cached_tokens",             ],         )         .or_else(&#124;&#124; numeric_string(value.pointer("/input_tokens_details/cached_tokens")))         .or_else` | [3125](../../src/normalize.rs#L3125) | receiver-type-required |
| `usage_from_any` | `first_numeric(             value,             &[                 "prompt_cache_hit_tokens",                 "cached_tokens",                 "cache_read_input_tokens",                 "cachedContentTokenCount",                 "total_cached_tokens",             ],         )         .or_else` | [3125](../../src/normalize.rs#L3125) | receiver-type-required |
| `usage_from_any` | `numeric_string` | [3135](../../src/normalize.rs#L3135), [3136](../../src/normalize.rs#L3136), [3137](../../src/normalize.rs#L3137), [3138](../../src/normalize.rs#L3138), [3139](../../src/normalize.rs#L3139), [3150](../../src/normalize.rs#L3150), [3151](../../src/normalize.rs#L3151), [3152](../../src/normalize.rs#L3152) | [provider::normalize::numeric_string](../../src/normalize.rs#L3227) |
| `usage_from_any` | `value.pointer` | [3135](../../src/normalize.rs#L3135), [3136](../../src/normalize.rs#L3136), [3139](../../src/normalize.rs#L3139), [3150](../../src/normalize.rs#L3150), [3151](../../src/normalize.rs#L3151), [3152](../../src/normalize.rs#L3152) | receiver-type-required |
| `usage_from_any` | `value.get` | [3137](../../src/normalize.rs#L3137), [3138](../../src/normalize.rs#L3138) | receiver-type-required |
| `usage_from_any` | `numeric_string(value.get("cache_creation_input_tokens"))             .or_else` | [3138](../../src/normalize.rs#L3138) | receiver-type-required |
| `usage_from_any` | `first_numeric(             value,             &[                 "reasoningTokens",                 "thoughtsTokenCount",                 "totalThoughtTokens",                 "reasoning_tokens",                 "total_thought_tokens",             ],         )         .or_else(&#124;&#124; numeric_string(value.pointer("/output_tokens_details/reasoning_tokens")))         .or_else(&#124;&#124; numeric_string(value.pointer("/output_tokens_details/thinking_tokens")))         .or_else` | [3140](../../src/normalize.rs#L3140) | receiver-type-required |
| `usage_from_any` | `first_numeric(             value,             &[                 "reasoningTokens",                 "thoughtsTokenCount",                 "totalThoughtTokens",                 "reasoning_tokens",                 "total_thought_tokens",             ],         )         .or_else(&#124;&#124; numeric_string(value.pointer("/output_tokens_details/reasoning_tokens")))         .or_else` | [3140](../../src/normalize.rs#L3140) | receiver-type-required |
| `usage_from_any` | `first_numeric(             value,             &[                 "reasoningTokens",                 "thoughtsTokenCount",                 "totalThoughtTokens",                 "reasoning_tokens",                 "total_thought_tokens",             ],         )         .or_else` | [3140](../../src/normalize.rs#L3140) | receiver-type-required |
| `first_numeric` | `keys.iter().find_map` | [3157](../../src/normalize.rs#L3157) | receiver-type-required |
| `first_numeric` | `keys.iter` | [3157](../../src/normalize.rs#L3157) | receiver-type-required |
| `first_numeric` | `numeric_string` | [3157](../../src/normalize.rs#L3157) | [provider::normalize::numeric_string](../../src/normalize.rs#L3227) |
| `first_numeric` | `value.get` | [3157](../../src/normalize.rs#L3157) | receiver-type-required |
| `streaming_usage_follows_content_and_keeps_zero_and_partial_reports` | `ProviderStreamDecoder::new` | [3167](../../src/normalize.rs#L3167) | external-constructor-callback-or-unresolved |
| `streaming_usage_follows_content_and_keeps_zero_and_partial_reports` | `Some` | [3169](../../src/normalize.rs#L3169), [3170](../../src/normalize.rs#L3170) | external-constructor-callback-or-unresolved |
| `streaming_usage_follows_content_and_keeps_zero_and_partial_reports` | `decoder.push(bytes.as_bytes()).unwrap` | [3177](../../src/normalize.rs#L3177) | receiver-type-required |
| `streaming_usage_follows_content_and_keeps_zero_and_partial_reports` | `decoder.push` | [3177](../../src/normalize.rs#L3177) | receiver-type-required |
| `streaming_usage_follows_content_and_keeps_zero_and_partial_reports` | `bytes.as_bytes` | [3177](../../src/normalize.rs#L3177) | receiver-type-required |
| `streaming_usage_follows_content_and_keeps_zero_and_partial_reports` | `frames.last().unwrap` | [3178](../../src/normalize.rs#L3178) | receiver-type-required |
| `streaming_usage_follows_content_and_keeps_zero_and_partial_reports` | `frames.last` | [3178](../../src/normalize.rs#L3178) | receiver-type-required |
| `streaming_usage_follows_content_and_keeps_zero_and_partial_reports` | `text.is_empty` | [3182](../../src/normalize.rs#L3182) | receiver-type-required |
| `reported_reasoning_survives_partial_usage_without_inventing_missing_values` | `usage_from_any` | [3196](../../src/normalize.rs#L3196), [3203](../../src/normalize.rs#L3203) | external-constructor-callback-or-unresolved |
| `reported_reasoning_survives_partial_usage_without_inventing_missing_values` | `Some` | [3196](../../src/normalize.rs#L3196), [3203](../../src/normalize.rs#L3203) | external-constructor-callback-or-unresolved |
| `reported_reasoning_survives_partial_usage_without_inventing_missing_values` | `merge_usage` | [3201](../../src/normalize.rs#L3201) | external-constructor-callback-or-unresolved |
| `reported_reasoning_survives_partial_usage_without_inventing_missing_values` | `usage_from_any(Some(&json!({"output_tokens":12}))).unwrap` | [3203](../../src/normalize.rs#L3203) | receiver-type-required |
| `numeric_string` | `Some` | [3229](../../src/normalize.rs#L3229), [3230](../../src/normalize.rs#L3230) | external-constructor-callback-or-unresolved |
| `numeric_string` | `value.clone` | [3229](../../src/normalize.rs#L3229) | receiver-type-required |
| `numeric_string` | `value.to_string` | [3230](../../src/normalize.rs#L3230) | receiver-type-required |
| `parse_arguments` | `Ok` | [3239](../../src/normalize.rs#L3239) | external-constructor-callback-or-unresolved |
| `parse_arguments` | `parse_foreign_value(value.as_bytes(), "tool arguments")             .unwrap_or_else` | [3239](../../src/normalize.rs#L3239) | receiver-type-required |
| `parse_arguments` | `parse_foreign_value` | [3239](../../src/normalize.rs#L3239), [3241](../../src/normalize.rs#L3241) | [provider::normalize::parse_foreign_value](../../src/normalize.rs#L3254) |
| `parse_arguments` | `value.as_bytes` | [3239](../../src/normalize.rs#L3239) | receiver-type-required |
| `parse_arguments` | `invalid_arguments_sentinel` | [3240](../../src/normalize.rs#L3240) | [provider::normalize::invalid_arguments_sentinel](../../src/normalize.rs#L965) |
| `parse_arguments` | `serde_json::to_vec(value).map_err` | [3242](../../src/normalize.rs#L3242) | receiver-type-required |
| `parse_arguments` | `serde_json::to_vec` | [3242](../../src/normalize.rs#L3242) | external-constructor-callback-or-unresolved |
| `parse_arguments` | `error.to_string` | [3242](../../src/normalize.rs#L3242) | receiver-type-required |
| `parse_arguments` | `Err` | [3245](../../src/normalize.rs#L3245) | external-constructor-callback-or-unresolved |
| `parse_arguments` | `"tool arguments missing".to_owned` | [3245](../../src/normalize.rs#L3245) | receiver-type-required |
| `parse_ijson` | `IJsonValue::parse(bytes).map_err` | [3250](../../src/normalize.rs#L3250) | receiver-type-required |
| `parse_ijson` | `IJsonValue::parse` | [3250](../../src/normalize.rs#L3250) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `parse_ijson` | `error.to_string` | [3250](../../src/normalize.rs#L3250), [3251](../../src/normalize.rs#L3251) | receiver-type-required |
| `parse_ijson` | `serde_json::to_value(value).map_err` | [3251](../../src/normalize.rs#L3251) | receiver-type-required |
| `parse_ijson` | `serde_json::to_value` | [3251](../../src/normalize.rs#L3251) | external-constructor-callback-or-unresolved |
| `parse_foreign_value` | `parse_ijson` | [3255](../../src/normalize.rs#L3255) | [provider::normalize::parse_ijson](../../src/normalize.rs#L3249) |
| `parse_foreign_value` | `validate_foreign_value` | [3256](../../src/normalize.rs#L3256) | [provider::normalize::validate_foreign_value](../../src/normalize.rs#L3260) |
| `parse_foreign_value` | `Ok` | [3257](../../src/normalize.rs#L3257) | external-constructor-callback-or-unresolved |
| `validate_foreign_value` | `value         .as_object()         .is_some_and` | [3261](../../src/normalize.rs#L3261) | receiver-type-required |
| `validate_foreign_value` | `value         .as_object` | [3261](../../src/normalize.rs#L3261) | receiver-type-required |
| `validate_foreign_value` | `object.len` | [3263](../../src/normalize.rs#L3263) | receiver-type-required |
| `validate_foreign_value` | `object.contains_key` | [3263](../../src/normalize.rs#L3263) | receiver-type-required |
| `validate_foreign_value` | `Err` | [3265](../../src/normalize.rs#L3265) | external-constructor-callback-or-unresolved |
| `validate_foreign_value` | `Ok` | [3269](../../src/normalize.rs#L3269) | external-constructor-callback-or-unresolved |
| `delta_string` | `value         .get(key)         .and_then(Value::as_str)         .map(str::to_owned)         .ok_or_else` | [3274](../../src/normalize.rs#L3274) | receiver-type-required |
| `delta_string` | `value         .get(key)         .and_then(Value::as_str)         .map` | [3274](../../src/normalize.rs#L3274) | receiver-type-required |
| `delta_string` | `value         .get(key)         .and_then` | [3274](../../src/normalize.rs#L3274) | receiver-type-required |
| `delta_string` | `value         .get` | [3274](../../src/normalize.rs#L3274) | receiver-type-required |
| `required_string` | `value         .get(key)         .and_then(Value::as_str)         .filter(&#124;value&#124; !value.is_empty())         .map(str::to_owned)         .ok_or_else` | [3282](../../src/normalize.rs#L3282) | receiver-type-required |
| `required_string` | `value         .get(key)         .and_then(Value::as_str)         .filter(&#124;value&#124; !value.is_empty())         .map` | [3282](../../src/normalize.rs#L3282) | receiver-type-required |
| `required_string` | `value         .get(key)         .and_then(Value::as_str)         .filter` | [3282](../../src/normalize.rs#L3282) | receiver-type-required |
| `required_string` | `value         .get(key)         .and_then` | [3282](../../src/normalize.rs#L3282) | receiver-type-required |
| `required_string` | `value         .get` | [3282](../../src/normalize.rs#L3282) | receiver-type-required |
| `required_string` | `value.is_empty` | [3285](../../src/normalize.rs#L3285) | receiver-type-required |
| `string_at` | `path.iter()         .try_fold(value, &#124;value, key&#124; value.get(*key))         .and_then(Value::as_str)         .map` | [3291](../../src/normalize.rs#L3291) | receiver-type-required |
| `string_at` | `path.iter()         .try_fold(value, &#124;value, key&#124; value.get(*key))         .and_then` | [3291](../../src/normalize.rs#L3291) | receiver-type-required |
| `string_at` | `path.iter()         .try_fold` | [3291](../../src/normalize.rs#L3291) | receiver-type-required |
| `string_at` | `path.iter` | [3291](../../src/normalize.rs#L3291) | receiver-type-required |
| `string_at` | `value.get` | [3292](../../src/normalize.rs#L3292) | receiver-type-required |
| `top_level_cache_hits_are_retained_and_take_precedence` | `usage_from_any(Some(&serde_json::json!({                 "prompt_tokens":256,"completion_tokens":8,                 "prompt_cache_hit_tokens":hit,"prompt_cache_miss_tokens":256-hit,                 "prompt_tokens_details":{"cached_tokens":64}             })))             .unwrap` | [3304](../../src/normalize.rs#L3304) | receiver-type-required |
| `top_level_cache_hits_are_retained_and_take_precedence` | `usage_from_any` | [3304](../../src/normalize.rs#L3304) | external-constructor-callback-or-unresolved |
| `top_level_cache_hits_are_retained_and_take_precedence` | `Some` | [3304](../../src/normalize.rs#L3304) | external-constructor-callback-or-unresolved |
| `nested_cache_fallback_does_not_invent_missing_hits` | `usage_from_any(Some(&serde_json::json!({             "input_tokens":256,"input_tokens_details":{"cached_tokens":64}         })))         .unwrap` | [3318](../../src/normalize.rs#L3318) | receiver-type-required |
| `nested_cache_fallback_does_not_invent_missing_hits` | `usage_from_any` | [3318](../../src/normalize.rs#L3318), [3327](../../src/normalize.rs#L3327) | external-constructor-callback-or-unresolved |
| `nested_cache_fallback_does_not_invent_missing_hits` | `Some` | [3318](../../src/normalize.rs#L3318), [3327](../../src/normalize.rs#L3327) | external-constructor-callback-or-unresolved |
| `nested_cache_fallback_does_not_invent_missing_hits` | `usage_from_any(Some(&serde_json::json!({"input_tokens":256}))).unwrap` | [3327](../../src/normalize.rs#L3327) | receiver-type-required |
