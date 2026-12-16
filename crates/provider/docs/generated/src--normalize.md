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
| [provider::normalize::normalize_response](../../src/normalize.rs#L184) | function_item | `pub` |  |
| [provider::normalize::normalize_dialect_response](../../src/normalize.rs#L218) | function_item | `pub` |  |
| [provider::normalize::validate_responses_output_container](../../src/normalize.rs#L286) | function_item | `private` |  |
| [provider::normalize::validate_exact_anthropic_payload](../../src/normalize.rs#L293) | function_item | `private` |  |
| [provider::normalize::repair_response_argument_strings](../../src/normalize.rs#L306) | function_item | `private` |  |
| [provider::normalize::repair_tool_arguments](../../src/normalize.rs#L343) | function_item | `pub` |  |
| [provider::normalize::repair_bare_object_values](../../src/normalize.rs#L366) | function_item | `private` |  |
| [provider::normalize::repair_bare_object_values::skip_whitespace](../../src/normalize.rs#L371) | function_item | `private` |  |
| [provider::normalize::repair_bare_object_values::copy_quoted](../../src/normalize.rs#L378) | function_item | `private` |  |
| [provider::normalize::repair_bare_object_values::starts_next_field](../../src/normalize.rs#L400) | function_item | `private` |  |
| [provider::normalize::repair_bare_object_values::only_whitespace_after](../../src/normalize.rs#L425) | function_item | `private` |  |
| [provider::normalize::repair_bare_object_values::scan_balanced](../../src/normalize.rs#L431) | function_item | `private` |  |
| [provider::normalize::repair_bare_object_values::consume_value](../../src/normalize.rs#L466) | function_item | `private` |  |
| [provider::normalize::repair_terminal_tool_arguments](../../src/normalize.rs#L567) | function_item | `private` |  |
| [provider::normalize::is_context_overflow](../../src/normalize.rs#L588) | function_item | `private` |  |
| [provider::normalize::interactions_status_outcome](../../src/normalize.rs#L629) | function_item | `private` |  |
| [provider::normalize::responses_incomplete_finish_reason](../../src/normalize.rs#L668) | function_item | `private` |  |
| [provider::normalize::responses_failed_error](../../src/normalize.rs#L689) | function_item | `private` |  |
| [provider::normalize::normalize_sse_stream](../../src/normalize.rs#L703) | function_item | `pub` |  |
| [provider::normalize::normalize_dialect_sse_stream](../../src/normalize.rs#L714) | function_item | `pub` |  |
| [provider::normalize::ProviderStreamDecoder](../../src/normalize.rs#L725) | struct_item | `pub` |  |
| [provider::normalize::ProviderStreamDecoder::new](../../src/normalize.rs#L736) | function_item | `pub` |  |
| [provider::normalize::ProviderStreamDecoder::for_dialect](../../src/normalize.rs#L748) | function_item | `pub` |  |
| [provider::normalize::ProviderStreamDecoder::completed_events](../../src/normalize.rs#L760) | function_item | `pub` |  |
| [provider::normalize::ProviderStreamDecoder::completed_fragments](../../src/normalize.rs#L771) | function_item | `pub` |  |
| [provider::normalize::ProviderStreamDecoder::push](../../src/normalize.rs#L776) | function_item | `pub` |  |
| [provider::normalize::ProviderStreamDecoder::finish](../../src/normalize.rs#L783) | function_item | `pub` |  |
| [provider::normalize::ProviderStreamDecoder::consume](../../src/normalize.rs#L795) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator](../../src/normalize.rs#L811) | struct_item | `private` |  |
| [provider::normalize::PartialCall](../../src/normalize.rs#L837) | struct_item | `private` |  |
| [provider::normalize::validate_completed_response_call](../../src/normalize.rs#L845) | function_item | `private` |  |
| [provider::normalize::INVALID_ARGUMENTS_KEY](../../src/normalize.rs#L871) | const_item | `pub` |  |
| [provider::normalize::invalid_arguments_sentinel](../../src/normalize.rs#L873) | function_item | `pub` |  |
| [provider::normalize::invalid_arguments_detail](../../src/normalize.rs#L884) | function_item | `pub` |  |
| [provider::normalize::resolve_call_arguments_or_sentinel](../../src/normalize.rs#L897) | function_item | `private` |  |
| [provider::normalize::resolve_call_arguments](../../src/normalize.rs#L904) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::mark_call_ready](../../src/normalize.rs#L927) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::completed_fragments](../../src/normalize.rs#L953) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::consume](../../src/normalize.rs#L1000) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::responses](../../src/normalize.rs#L1060) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::interactions](../../src/normalize.rs#L1295) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::record_native_search_call](../../src/normalize.rs#L1492) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::anthropic](../../src/normalize.rs#L1517) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::chat](../../src/normalize.rs#L1650) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::google](../../src/normalize.rs#L1762) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::record_stream_error](../../src/normalize.rs#L1826) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::push_text](../../src/normalize.rs#L1836) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::push_reasoning](../../src/normalize.rs#L1841) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::finish](../../src/normalize.rs#L1846) | function_item | `private` |  |
| [provider::normalize::sealed_from_normalized](../../src/normalize.rs#L2031) | function_item | `private` |  |
| [provider::normalize::complete_responses_fragments](../../src/normalize.rs#L2091) | function_item | `private` |  |
| [provider::normalize::append_string_field](../../src/normalize.rs#L2141) | function_item | `private` |  |
| [provider::normalize::append_map_string](../../src/normalize.rs#L2151) | function_item | `private` |  |
| [provider::normalize::append_interaction_content](../../src/normalize.rs#L2170) | function_item | `private` |  |
| [provider::normalize::merge_delta_fields](../../src/normalize.rs#L2189) | function_item | `private` |  |
| [provider::normalize::merge_object_delta](../../src/normalize.rs#L2213) | function_item | `private` |  |
| [provider::normalize::merge_chat_tool_delta](../../src/normalize.rs#L2230) | function_item | `private` |  |
| [provider::normalize::upsert_response_part](../../src/normalize.rs#L2267) | function_item | `private` |  |
| [provider::normalize::append_response_part_text](../../src/normalize.rs#L2294) | function_item | `private` |  |
| [provider::normalize::append_response_part_refusal](../../src/normalize.rs#L2303) | function_item | `private` |  |
| [provider::normalize::append_response_part_field](../../src/normalize.rs#L2311) | function_item | `private` |  |
| [provider::normalize::is_google_trailing_metadata](../../src/normalize.rs#L2342) | function_item | `private` |  |
| [provider::normalize::message_part_refusal](../../src/normalize.rs#L2358) | function_item | `private` |  |
| [provider::normalize::extract_responses_refusal](../../src/normalize.rs#L2369) | function_item | `private` |  |
| [provider::normalize::required_usize](../../src/normalize.rs#L2380) | function_item | `private` |  |
| [provider::normalize::optional_usize](../../src/normalize.rs#L2388) | function_item | `private` |  |
| [provider::normalize::required_index](../../src/normalize.rs#L2399) | function_item | `private` |  |
| [provider::normalize::merge_usage](../../src/normalize.rs#L2403) | function_item | `private` |  |
| [provider::normalize::finish_from_reason](../../src/normalize.rs#L2422) | function_item | `private` |  |
| [provider::normalize::normalize_legacy_result](../../src/normalize.rs#L2459) | function_item | `private` |  |
| [provider::normalize::native_search_call](../../src/normalize.rs#L2529) | function_item | `private` |  |
| [provider::normalize::normalize_responses](../../src/normalize.rs#L2552) | function_item | `private` |  |
| [provider::normalize::normalize_interactions](../../src/normalize.rs#L2649) | function_item | `private` |  |
| [provider::normalize::normalize_anthropic](../../src/normalize.rs#L2735) | function_item | `private` |  |
| [provider::normalize::normalize_chat](../../src/normalize.rs#L2791) | function_item | `private` |  |
| [provider::normalize::google_function_call_id](../../src/normalize.rs#L2839) | function_item | `private` |  |
| [provider::normalize::normalize_google](../../src/normalize.rs#L2851) | function_item | `private` |  |
| [provider::normalize::terminal](../../src/normalize.rs#L2928) | function_item | `private` |  |
| [provider::normalize::usage_from_legacy](../../src/normalize.rs#L2963) | function_item | `private` |  |
| [provider::normalize::usage_from_any](../../src/normalize.rs#L2974) | function_item | `private` |  |
| [provider::normalize::first_numeric](../../src/normalize.rs#L3027) | function_item | `private` |  |
| [provider::normalize::reasoning_usage_tests::streaming_usage_follows_content_and_keeps_zero_and_partial_reports](../../src/normalize.rs#L3037) | function_item | `private` | test; #[cfg(test)] |
| [provider::normalize::reasoning_usage_tests::reported_reasoning_survives_partial_usage_without_inventing_missing_values](../../src/normalize.rs#L3060) | function_item | `private` | test; #[cfg(test)] |
| [provider::normalize::numeric_string](../../src/normalize.rs#L3098) | function_item | `private` |  |
| [provider::normalize::parse_arguments](../../src/normalize.rs#L3106) | function_item | `private` |  |
| [provider::normalize::parse_ijson](../../src/normalize.rs#L3120) | function_item | `private` |  |
| [provider::normalize::parse_foreign_value](../../src/normalize.rs#L3125) | function_item | `private` |  |
| [provider::normalize::validate_foreign_value](../../src/normalize.rs#L3131) | function_item | `private` |  |
| [provider::normalize::delta_string](../../src/normalize.rs#L3144) | function_item | `private` |  |
| [provider::normalize::required_string](../../src/normalize.rs#L3152) | function_item | `private` |  |
| [provider::normalize::string_at](../../src/normalize.rs#L3161) | function_item | `private` |  |
| [provider::normalize::deepseek_cache_usage_tests::top_level_cache_hits_are_retained_and_take_precedence](../../src/normalize.rs#L3173) | function_item | `private` | test; #[cfg(test)] |
| [provider::normalize::deepseek_cache_usage_tests::nested_cache_fallback_does_not_invent_missing_hits](../../src/normalize.rs#L3188) | function_item | `private` | test; #[cfg(test)] |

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

<details><summary>Functions 1–20: 32 direct edges</summary>

```mermaid
flowchart TD
  n0["provider::normalize::normalize_response"]
  n1["provider::normalize::normalize_dialect_response"]
  n2["provider::normalize::finish_from_reason"]
  n3["provider::normalize::normalize_legacy_result"]
  n4["provider::normalize::normalize_responses"]
  n5["provider::normalize::normalize_interactions"]
  n6["provider::normalize::normalize_anthropic"]
  n7["provider::normalize::normalize_chat"]
  n8["provider::normalize::normalize_google"]
  n9["provider::normalize::validate_responses_output_container"]
  n10["provider::normalize::validate_exact_anthropic_payload"]
  n11["provider::normalize::usage_from_any"]
  n12["provider::normalize::repair_response_argument_strings"]
  n13["provider::normalize::parse_ijson"]
  n14["provider::normalize::parse_foreign_value"]
  n15["provider::normalize::validate_foreign_value"]
  n16["provider::normalize::repair_tool_arguments"]
  n17["provider::normalize::repair_bare_object_values"]
  n18["provider::normalize::repair_bare_object_values::skip_whitespace"]
  n19["provider::normalize::repair_bare_object_values::copy_quoted"]
  n20["provider::normalize::repair_bare_object_values::starts_next_field"]
  n21["provider::normalize::repair_bare_object_values::only_whitespace_after"]
  n22["provider::normalize::repair_bare_object_values::scan_balanced"]
  n23["provider::normalize::repair_bare_object_values::consume_value"]
  n24["provider::normalize::repair_terminal_tool_arguments"]
  n25["provider::normalize::is_context_overflow"]
  n26["provider::normalize::interactions_status_outcome"]
  n27["provider::normalize::responses_incomplete_finish_reason"]
  n28["provider::normalize::responses_failed_error"]
  n29["provider::normalize::normalize_sse_stream"]
  n30["provider::normalize::ProviderStreamDecoder::new"]
  n31["provider::normalize::ProviderTerminal::is_final_answer"]
  n0 --> n3
  n0 --> n4
  n0 --> n5
  n0 --> n6
  n0 --> n7
  n0 --> n8
  n0 --> n11
  n0 --> n13
  n0 --> n25
  n1 --> n0
  n1 --> n4
  n1 --> n7
  n1 --> n8
  n1 --> n9
  n1 --> n10
  n1 --> n12
  n1 --> n13
  n1 --> n24
  n1 --> n27
  n1 --> n28
  n12 --> n16
  n16 --> n14
  n16 --> n15
  n16 --> n17
  n23 --> n19
  n23 --> n20
  n23 --> n21
  n23 --> n22
  n24 --> n16
  n26 --> n2
  n28 --> n25
  n29 --> n30
```

</details>

<details><summary>Functions 21–40: 63 direct edges</summary>

```mermaid
flowchart TD
  n0["provider::normalize::StreamAccumulator::consume"]
  n1["provider::normalize::StreamAccumulator::responses"]
  n2["provider::normalize::StreamAccumulator::interactions"]
  n3["provider::normalize::StreamAccumulator::record_native_search_call"]
  n4["provider::normalize::StreamAccumulator::anthropic"]
  n5["provider::normalize::StreamAccumulator::chat"]
  n6["provider::normalize::StreamAccumulator::google"]
  n7["provider::normalize::StreamAccumulator::record_stream_error"]
  n8["provider::normalize::StreamAccumulator::push_text"]
  n9["provider::normalize::StreamAccumulator::push_reasoning"]
  n10["provider::normalize::append_string_field"]
  n11["provider::normalize::append_interaction_content"]
  n12["provider::normalize::merge_delta_fields"]
  n13["provider::normalize::upsert_response_part"]
  n14["provider::normalize::append_response_part_text"]
  n15["provider::normalize::append_response_part_refusal"]
  n16["provider::normalize::is_google_trailing_metadata"]
  n17["provider::normalize::extract_responses_refusal"]
  n18["provider::normalize::optional_usize"]
  n19["provider::normalize::required_index"]
  n20["provider::normalize::merge_usage"]
  n21["provider::normalize::finish_from_reason"]
  n22["provider::normalize::native_search_call"]
  n23["provider::normalize::usage_from_any"]
  n24["provider::normalize::parse_ijson"]
  n25["provider::normalize::validate_foreign_value"]
  n26["provider::normalize::delta_string"]
  n27["provider::normalize::required_string"]
  n28["provider::normalize::repair_tool_arguments"]
  n29["provider::normalize::interactions_status_outcome"]
  n30["provider::normalize::responses_incomplete_finish_reason"]
  n31["provider::normalize::responses_failed_error"]
  n32["provider::normalize::normalize_dialect_sse_stream"]
  n33["provider::normalize::ProviderStreamDecoder::new"]
  n34["provider::normalize::ProviderStreamDecoder::for_dialect"]
  n35["provider::normalize::ProviderStreamDecoder::completed_events"]
  n36["provider::normalize::ProviderStreamDecoder::completed_fragments"]
  n37["provider::normalize::ProviderStreamDecoder::push"]
  n38["provider::normalize::ProviderStreamDecoder::finish"]
  n39["provider::normalize::ProviderStreamDecoder::consume"]
  n40["provider::normalize::validate_completed_response_call"]
  n41["provider::normalize::invalid_arguments_sentinel"]
  n42["provider::normalize::invalid_arguments_detail"]
  n43["provider::normalize::resolve_call_arguments_or_sentinel"]
  n44["provider::normalize::resolve_call_arguments"]
  n45["provider::normalize::StreamAccumulator::mark_call_ready"]
  n46["provider::normalize::StreamAccumulator::completed_fragments"]
  n47["provider::sse::SseDecoder::new"]
  n0 --> n1
  n0 --> n2
  n0 --> n4
  n0 --> n5
  n0 --> n6
  n0 --> n16
  n0 --> n23
  n1 --> n3
  n1 --> n7
  n1 --> n8
  n1 --> n9
  n1 --> n13
  n1 --> n14
  n1 --> n15
  n1 --> n17
  n1 --> n18
  n1 --> n21
  n1 --> n23
  n1 --> n26
  n1 --> n27
  n1 --> n30
  n1 --> n31
  n1 --> n40
  n1 --> n45
  n2 --> n7
  n2 --> n8
  n2 --> n9
  n2 --> n11
  n2 --> n12
  n2 --> n19
  n2 --> n23
  n2 --> n26
  n2 --> n27
  n2 --> n29
  n2 --> n45
  n3 --> n22
  n4 --> n7
  n4 --> n8
  n4 --> n9
  n4 --> n10
  n4 --> n12
  n4 --> n19
  n4 --> n20
  n4 --> n21
  n4 --> n23
  n4 --> n26
  n4 --> n27
  n4 --> n45
  n32 --> n34
  n33 --> n47
  n34 --> n47
  n37 --> n39
  n38 --> n39
  n39 --> n24
  n40 --> n24
  n40 --> n27
  n43 --> n41
  n43 --> n44
  n44 --> n24
  n44 --> n25
  n44 --> n28
  n45 --> n43
  n46 --> n43
```

</details>

<details><summary>Functions 41–60: 28 direct edges</summary>

```mermaid
flowchart TD
  n0["provider::normalize::StreamAccumulator::chat"]
  n1["provider::normalize::StreamAccumulator::google"]
  n2["provider::normalize::StreamAccumulator::record_stream_error"]
  n3["provider::normalize::StreamAccumulator::push_text"]
  n4["provider::normalize::StreamAccumulator::push_reasoning"]
  n5["provider::normalize::StreamAccumulator::finish"]
  n6["provider::normalize::sealed_from_normalized"]
  n7["provider::normalize::complete_responses_fragments"]
  n8["provider::normalize::append_string_field"]
  n9["provider::normalize::append_map_string"]
  n10["provider::normalize::append_interaction_content"]
  n11["provider::normalize::merge_delta_fields"]
  n12["provider::normalize::merge_object_delta"]
  n13["provider::normalize::merge_chat_tool_delta"]
  n14["provider::normalize::upsert_response_part"]
  n15["provider::normalize::append_response_part_text"]
  n16["provider::normalize::append_response_part_refusal"]
  n17["provider::normalize::append_response_part_field"]
  n18["provider::normalize::is_google_trailing_metadata"]
  n19["provider::normalize::message_part_refusal"]
  n20["provider::normalize::optional_usize"]
  n21["provider::normalize::finish_from_reason"]
  n22["provider::normalize::normalize_responses"]
  n23["provider::normalize::google_function_call_id"]
  n24["provider::normalize::usage_from_any"]
  n25["provider::normalize::required_string"]
  n26["provider::normalize::is_context_overflow"]
  n27["provider::normalize::resolve_call_arguments_or_sentinel"]
  n28["provider::normalize::StreamAccumulator::mark_call_ready"]
  n0 --> n3
  n0 --> n4
  n0 --> n9
  n0 --> n13
  n0 --> n21
  n0 --> n24
  n0 --> n28
  n1 --> n3
  n1 --> n4
  n1 --> n21
  n1 --> n23
  n1 --> n24
  n1 --> n25
  n1 --> n28
  n2 --> n26
  n5 --> n6
  n5 --> n7
  n5 --> n22
  n5 --> n27
  n7 --> n6
  n8 --> n9
  n11 --> n12
  n12 --> n12
  n13 --> n9
  n14 --> n20
  n15 --> n17
  n16 --> n17
  n17 --> n8
```

</details>

<details><summary>Functions 61–80: 36 direct edges</summary>

```mermaid
flowchart TD
  n0["provider::normalize::message_part_refusal"]
  n1["provider::normalize::extract_responses_refusal"]
  n2["provider::normalize::required_usize"]
  n3["provider::normalize::optional_usize"]
  n4["provider::normalize::required_index"]
  n5["provider::normalize::merge_usage"]
  n6["provider::normalize::finish_from_reason"]
  n7["provider::normalize::normalize_legacy_result"]
  n8["provider::normalize::native_search_call"]
  n9["provider::normalize::normalize_responses"]
  n10["provider::normalize::normalize_interactions"]
  n11["provider::normalize::normalize_anthropic"]
  n12["provider::normalize::normalize_chat"]
  n13["provider::normalize::google_function_call_id"]
  n14["provider::normalize::normalize_google"]
  n15["provider::normalize::terminal"]
  n16["provider::normalize::usage_from_legacy"]
  n17["provider::normalize::usage_from_any"]
  n18["provider::normalize::first_numeric"]
  n19["provider::normalize::numeric_string"]
  n20["provider::normalize::parse_arguments"]
  n21["provider::normalize::parse_foreign_value"]
  n22["provider::normalize::validate_foreign_value"]
  n23["provider::normalize::required_string"]
  n24["provider::normalize::string_at"]
  n25["provider::normalize::interactions_status_outcome"]
  n26["provider::normalize::responses_incomplete_finish_reason"]
  n27["provider::normalize::responses_failed_error"]
  n28["provider::normalize::invalid_arguments_sentinel"]
  n4 --> n2
  n7 --> n16
  n7 --> n21
  n7 --> n23
  n7 --> n24
  n8 --> n23
  n9 --> n0
  n9 --> n8
  n9 --> n15
  n9 --> n20
  n9 --> n23
  n9 --> n26
  n9 --> n27
  n10 --> n15
  n10 --> n20
  n10 --> n23
  n10 --> n25
  n11 --> n21
  n11 --> n23
  n12 --> n15
  n12 --> n20
  n12 --> n23
  n13 --> n23
  n14 --> n13
  n14 --> n15
  n14 --> n21
  n14 --> n23
  n15 --> n6
  n15 --> n17
  n15 --> n22
  n16 --> n19
  n17 --> n18
  n17 --> n19
  n18 --> n19
  n20 --> n21
  n20 --> n28
```

</details>

<details><summary>Functions 81–86: 3 direct edges</summary>

```mermaid
flowchart TD
  n0["provider::normalize::parse_ijson"]
  n1["provider::normalize::parse_foreign_value"]
  n2["provider::normalize::validate_foreign_value"]
  n3["provider::normalize::delta_string"]
  n4["provider::normalize::required_string"]
  n5["provider::normalize::string_at"]
  n6["schema::ijson::IJsonValue::parse"]
  n0 --> n6
  n1 --> n0
  n1 --> n2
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
| `normalize_response` | `parse_ijson` | [185](../../src/normalize.rs#L185) | [provider::normalize::parse_ijson](../../src/normalize.rs#L3120) |
| `normalize_response` | `value.get("error").is_some_and` | [186](../../src/normalize.rs#L186) | receiver-type-required |
| `normalize_response` | `value.get` | [186](../../src/normalize.rs#L186), [192](../../src/normalize.rs#L192), [199](../../src/normalize.rs#L199), [206](../../src/normalize.rs#L206) | receiver-type-required |
| `normalize_response` | `error.is_null` | [186](../../src/normalize.rs#L186) | receiver-type-required |
| `normalize_response` | `Ok` | [187](../../src/normalize.rs#L187) | external-constructor-callback-or-unresolved |
| `normalize_response` | `Vec::new` | [188](../../src/normalize.rs#L188), [189](../../src/normalize.rs#L189), [190](../../src/normalize.rs#L190) | external-constructor-callback-or-unresolved |
| `normalize_response` | `Value::Array` | [190](../../src/normalize.rs#L190) | external-constructor-callback-or-unresolved |
| `normalize_response` | `usage_from_any` | [192](../../src/normalize.rs#L192) | [provider::normalize::usage_from_any](../../src/normalize.rs#L2974) |
| `normalize_response` | `is_context_overflow` | [193](../../src/normalize.rs#L193) | [provider::normalize::is_context_overflow](../../src/normalize.rs#L588) |
| `normalize_response` | `value.get("error").cloned` | [199](../../src/normalize.rs#L199) | receiver-type-required |
| `normalize_response` | `bytes.to_vec` | [203](../../src/normalize.rs#L203) | receiver-type-required |
| `normalize_response` | `value.get("functionCalls").is_some` | [206](../../src/normalize.rs#L206) | receiver-type-required |
| `normalize_response` | `value.get("isFinalAnswer").is_some` | [206](../../src/normalize.rs#L206) | receiver-type-required |
| `normalize_response` | `normalize_legacy_result` | [207](../../src/normalize.rs#L207) | [provider::normalize::normalize_legacy_result](../../src/normalize.rs#L2459) |
| `normalize_response` | `normalize_responses` | [210](../../src/normalize.rs#L210) | [provider::normalize::normalize_responses](../../src/normalize.rs#L2552) |
| `normalize_response` | `normalize_interactions` | [211](../../src/normalize.rs#L211) | [provider::normalize::normalize_interactions](../../src/normalize.rs#L2649) |
| `normalize_response` | `normalize_anthropic` | [212](../../src/normalize.rs#L212) | [provider::normalize::normalize_anthropic](../../src/normalize.rs#L2735) |
| `normalize_response` | `normalize_chat` | [213](../../src/normalize.rs#L213) | [provider::normalize::normalize_chat](../../src/normalize.rs#L2791) |
| `normalize_response` | `normalize_google` | [214](../../src/normalize.rs#L214) | [provider::normalize::normalize_google](../../src/normalize.rs#L2851) |
| `normalize_dialect_response` | `parse_ijson` | [226](../../src/normalize.rs#L226), [263](../../src/normalize.rs#L263), [277](../../src/normalize.rs#L277) | [provider::normalize::parse_ijson](../../src/normalize.rs#L3120) |
| `normalize_dialect_response` | `value.get("error").is_some_and` | [229](../../src/normalize.rs#L229), [264](../../src/normalize.rs#L264) | receiver-type-required |
| `normalize_dialect_response` | `value.get` | [229](../../src/normalize.rs#L229), [245](../../src/normalize.rs#L245), [264](../../src/normalize.rs#L264), [265](../../src/normalize.rs#L265), [266](../../src/normalize.rs#L266) | receiver-type-required |
| `normalize_dialect_response` | `error.is_null` | [229](../../src/normalize.rs#L229), [264](../../src/normalize.rs#L264) | receiver-type-required |
| `normalize_dialect_response` | `normalize_response` | [230](../../src/normalize.rs#L230), [268](../../src/normalize.rs#L268), [280](../../src/normalize.rs#L280) | [provider::normalize::normalize_response](../../src/normalize.rs#L184) |
| `normalize_dialect_response` | `dialect.family` | [230](../../src/normalize.rs#L230), [268](../../src/normalize.rs#L268), [280](../../src/normalize.rs#L280) | receiver-type-required |
| `normalize_dialect_response` | `value             .get("output")             .and_then(Value::as_array)             .is_some_and` | [232](../../src/normalize.rs#L232) | receiver-type-required |
| `normalize_dialect_response` | `value             .get("output")             .and_then` | [232](../../src/normalize.rs#L232) | receiver-type-required |
| `normalize_dialect_response` | `value             .get` | [232](../../src/normalize.rs#L232) | receiver-type-required |
| `normalize_dialect_response` | `items.iter().any` | [235](../../src/normalize.rs#L235) | receiver-type-required |
| `normalize_dialect_response` | `items.iter` | [235](../../src/normalize.rs#L235) | receiver-type-required |
| `normalize_dialect_response` | `Err` | [237](../../src/normalize.rs#L237), [257](../../src/normalize.rs#L257), [258](../../src/normalize.rs#L258) | external-constructor-callback-or-unresolved |
| `normalize_dialect_response` | `"native client tool search requires OpenAI Responses".into` | [237](../../src/normalize.rs#L237) | receiver-type-required |
| `normalize_dialect_response` | `repair_response_argument_strings` | [239](../../src/normalize.rs#L239) | [provider::normalize::repair_response_argument_strings](../../src/normalize.rs#L306) |
| `normalize_dialect_response` | `normalize_chat` | [241](../../src/normalize.rs#L241) | [provider::normalize::normalize_chat](../../src/normalize.rs#L2791) |
| `normalize_dialect_response` | `validate_responses_output_container` | [243](../../src/normalize.rs#L243) | [provider::normalize::validate_responses_output_container](../../src/normalize.rs#L286) |
| `normalize_dialect_response` | `normalize_responses` | [244](../../src/normalize.rs#L244) | [provider::normalize::normalize_responses](../../src/normalize.rs#L2552) |
| `normalize_dialect_response` | `value.get("status").and_then` | [245](../../src/normalize.rs#L245) | receiver-type-required |
| `normalize_dialect_response` | `responses_incomplete_finish_reason` | [248](../../src/normalize.rs#L248) | [provider::normalize::responses_incomplete_finish_reason](../../src/normalize.rs#L668) |
| `normalize_dialect_response` | `Some` | [249](../../src/normalize.rs#L249), [254](../../src/normalize.rs#L254), [270](../../src/normalize.rs#L270) | external-constructor-callback-or-unresolved |
| `normalize_dialect_response` | `responses_failed_error` | [253](../../src/normalize.rs#L253) | [provider::normalize::responses_failed_error](../../src/normalize.rs#L689) |
| `normalize_dialect_response` | `"DeepSeek Responses terminal lacks status".to_owned` | [258](../../src/normalize.rs#L258) | receiver-type-required |
| `normalize_dialect_response` | `value.get("functionCalls").is_some` | [265](../../src/normalize.rs#L265) | receiver-type-required |
| `normalize_dialect_response` | `value.get("isFinalAnswer").is_some` | [266](../../src/normalize.rs#L266) | receiver-type-required |
| `normalize_dialect_response` | `normalize_google` | [270](../../src/normalize.rs#L270) | [provider::normalize::normalize_google](../../src/normalize.rs#L2851) |
| `normalize_dialect_response` | `validate_exact_anthropic_payload` | [278](../../src/normalize.rs#L278) | [provider::normalize::validate_exact_anthropic_payload](../../src/normalize.rs#L293) |
| `normalize_dialect_response` | `repair_terminal_tool_arguments` | [282](../../src/normalize.rs#L282) | [provider::normalize::repair_terminal_tool_arguments](../../src/normalize.rs#L567) |
| `normalize_dialect_response` | `Ok` | [283](../../src/normalize.rs#L283) | external-constructor-callback-or-unresolved |
| `validate_responses_output_container` | `value.get("output").is_some_and` | [287](../../src/normalize.rs#L287) | receiver-type-required |
| `validate_responses_output_container` | `value.get` | [287](../../src/normalize.rs#L287) | receiver-type-required |
| `validate_responses_output_container` | `output.is_array` | [287](../../src/normalize.rs#L287) | receiver-type-required |
| `validate_responses_output_container` | `Err` | [288](../../src/normalize.rs#L288) | external-constructor-callback-or-unresolved |
| `validate_responses_output_container` | `"Responses output must be an array".to_owned` | [288](../../src/normalize.rs#L288) | receiver-type-required |
| `validate_responses_output_container` | `Ok` | [290](../../src/normalize.rs#L290) | external-constructor-callback-or-unresolved |
| `validate_exact_anthropic_payload` | `value         .get("content")         .and_then(Value::as_array)         .ok_or` | [294](../../src/normalize.rs#L294) | receiver-type-required |
| `validate_exact_anthropic_payload` | `value         .get("content")         .and_then` | [294](../../src/normalize.rs#L294) | receiver-type-required |
| `validate_exact_anthropic_payload` | `value         .get` | [294](../../src/normalize.rs#L294) | receiver-type-required |
| `validate_exact_anthropic_payload` | `part.is_object` | [299](../../src/normalize.rs#L299) | receiver-type-required |
| `validate_exact_anthropic_payload` | `part.get("type").and_then(Value::as_str).is_none` | [299](../../src/normalize.rs#L299) | receiver-type-required |
| `validate_exact_anthropic_payload` | `part.get("type").and_then` | [299](../../src/normalize.rs#L299) | receiver-type-required |
| `validate_exact_anthropic_payload` | `part.get` | [299](../../src/normalize.rs#L299) | receiver-type-required |
| `validate_exact_anthropic_payload` | `Err` | [300](../../src/normalize.rs#L300) | external-constructor-callback-or-unresolved |
| `validate_exact_anthropic_payload` | `"Anthropic content block lacks type".to_owned` | [300](../../src/normalize.rs#L300) | receiver-type-required |
| `validate_exact_anthropic_payload` | `Ok` | [303](../../src/normalize.rs#L303) | external-constructor-callback-or-unresolved |
| `repair_response_argument_strings` | `value             .get_mut("output")             .and_then(Value::as_array_mut)             .into_iter()             .flatten()             .filter_map(&#124;item&#124; item.get_mut("arguments"))             .collect::<Vec<_>>` | [308](../../src/normalize.rs#L308) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut("output")             .and_then(Value::as_array_mut)             .into_iter()             .flatten()             .filter_map` | [308](../../src/normalize.rs#L308) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut("output")             .and_then(Value::as_array_mut)             .into_iter()             .flatten` | [308](../../src/normalize.rs#L308) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut("output")             .and_then(Value::as_array_mut)             .into_iter` | [308](../../src/normalize.rs#L308) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut("output")             .and_then` | [308](../../src/normalize.rs#L308) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut` | [308](../../src/normalize.rs#L308), [316](../../src/normalize.rs#L316) | receiver-type-required |
| `repair_response_argument_strings` | `item.get_mut` | [313](../../src/normalize.rs#L313) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut("choices")             .and_then(Value::as_array_mut)             .into_iter()             .flatten()             .filter_map(&#124;choice&#124; choice.pointer_mut("/message/tool_calls"))             .filter_map(Value::as_array_mut)             .flatten()             .filter_map(&#124;call&#124; call.pointer_mut("/function/arguments"))             .collect::<Vec<_>>` | [316](../../src/normalize.rs#L316) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut("choices")             .and_then(Value::as_array_mut)             .into_iter()             .flatten()             .filter_map(&#124;choice&#124; choice.pointer_mut("/message/tool_calls"))             .filter_map(Value::as_array_mut)             .flatten()             .filter_map` | [316](../../src/normalize.rs#L316) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut("choices")             .and_then(Value::as_array_mut)             .into_iter()             .flatten()             .filter_map(&#124;choice&#124; choice.pointer_mut("/message/tool_calls"))             .filter_map(Value::as_array_mut)             .flatten` | [316](../../src/normalize.rs#L316) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut("choices")             .and_then(Value::as_array_mut)             .into_iter()             .flatten()             .filter_map(&#124;choice&#124; choice.pointer_mut("/message/tool_calls"))             .filter_map` | [316](../../src/normalize.rs#L316) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut("choices")             .and_then(Value::as_array_mut)             .into_iter()             .flatten()             .filter_map` | [316](../../src/normalize.rs#L316) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut("choices")             .and_then(Value::as_array_mut)             .into_iter()             .flatten` | [316](../../src/normalize.rs#L316) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut("choices")             .and_then(Value::as_array_mut)             .into_iter` | [316](../../src/normalize.rs#L316) | receiver-type-required |
| `repair_response_argument_strings` | `value             .get_mut("choices")             .and_then` | [316](../../src/normalize.rs#L316) | receiver-type-required |
| `repair_response_argument_strings` | `choice.pointer_mut` | [321](../../src/normalize.rs#L321) | receiver-type-required |
| `repair_response_argument_strings` | `call.pointer_mut` | [324](../../src/normalize.rs#L324) | receiver-type-required |
| `repair_response_argument_strings` | `argument             .as_str()             .ok_or_else` | [328](../../src/normalize.rs#L328) | receiver-type-required |
| `repair_response_argument_strings` | `argument             .as_str` | [328](../../src/normalize.rs#L328) | receiver-type-required |
| `repair_response_argument_strings` | `"DeepSeek tool arguments must be a string".to_owned` | [330](../../src/normalize.rs#L330) | receiver-type-required |
| `repair_response_argument_strings` | `repair_tool_arguments` | [333](../../src/normalize.rs#L333) | [provider::normalize::repair_tool_arguments](../../src/normalize.rs#L343) |
| `repair_response_argument_strings` | `raw.as_bytes` | [333](../../src/normalize.rs#L333) | receiver-type-required |
| `repair_response_argument_strings` | `Value::String` | [336](../../src/normalize.rs#L336) | external-constructor-callback-or-unresolved |
| `repair_response_argument_strings` | `serde_json_canonicalizer::to_string(&repaired).map_err` | [337](../../src/normalize.rs#L337) | receiver-type-required |
| `repair_response_argument_strings` | `serde_json_canonicalizer::to_string` | [337](../../src/normalize.rs#L337) | external-constructor-callback-or-unresolved |
| `repair_response_argument_strings` | `error.to_string` | [337](../../src/normalize.rs#L337) | receiver-type-required |
| `repair_response_argument_strings` | `Ok` | [340](../../src/normalize.rs#L340) | external-constructor-callback-or-unresolved |
| `repair_tool_arguments` | `bytes.len` | [344](../../src/normalize.rs#L344) | receiver-type-required |
| `repair_tool_arguments` | `Err` | [345](../../src/normalize.rs#L345), [360](../../src/normalize.rs#L360) | external-constructor-callback-or-unresolved |
| `repair_tool_arguments` | `"provider tool arguments exceed the 65536-byte repair bound".to_owned` | [345](../../src/normalize.rs#L345) | receiver-type-required |
| `repair_tool_arguments` | `parse_foreign_value` | [351](../../src/normalize.rs#L351), [355](../../src/normalize.rs#L355), [358](../../src/normalize.rs#L358) | [provider::normalize::parse_foreign_value](../../src/normalize.rs#L3125) |
| `repair_tool_arguments` | `String::from_utf8(bytes.to_vec())         .map_err` | [353](../../src/normalize.rs#L353) | receiver-type-required |
| `repair_tool_arguments` | `String::from_utf8` | [353](../../src/normalize.rs#L353) | external-constructor-callback-or-unresolved |
| `repair_tool_arguments` | `bytes.to_vec` | [353](../../src/normalize.rs#L353) | receiver-type-required |
| `repair_tool_arguments` | `"provider tool arguments are not UTF-8".to_owned` | [354](../../src/normalize.rs#L354) | receiver-type-required |
| `repair_tool_arguments` | `parse_foreign_value(repaired.as_bytes(), "tool arguments").is_err` | [355](../../src/normalize.rs#L355) | receiver-type-required |
| `repair_tool_arguments` | `repaired.as_bytes` | [355](../../src/normalize.rs#L355), [358](../../src/normalize.rs#L358) | receiver-type-required |
| `repair_tool_arguments` | `repair_bare_object_values` | [356](../../src/normalize.rs#L356) | [provider::normalize::repair_bare_object_values](../../src/normalize.rs#L366) |
| `repair_tool_arguments` | `value.is_object` | [359](../../src/normalize.rs#L359) | receiver-type-required |
| `repair_tool_arguments` | `"provider tool arguments must be an object".to_owned` | [360](../../src/normalize.rs#L360) | receiver-type-required |
| `repair_tool_arguments` | `validate_foreign_value` | [362](../../src/normalize.rs#L362) | [provider::normalize::validate_foreign_value](../../src/normalize.rs#L3131) |
| `repair_tool_arguments` | `Ok` | [363](../../src/normalize.rs#L363) | external-constructor-callback-or-unresolved |
| `repair_bare_object_values` | `input.chars().collect::<Vec<_>>` | [367](../../src/normalize.rs#L367) | receiver-type-required |
| `repair_bare_object_values` | `input.chars` | [367](../../src/normalize.rs#L367) | receiver-type-required |
| `repair_bare_object_values` | `String::with_capacity` | [369](../../src/normalize.rs#L369) | external-constructor-callback-or-unresolved |
| `repair_bare_object_values` | `input.len` | [369](../../src/normalize.rs#L369) | receiver-type-required |
| `repair_bare_object_values` | `skip_whitespace` | [526](../../src/normalize.rs#L526), [532](../../src/normalize.rs#L532), [538](../../src/normalize.rs#L538), [542](../../src/normalize.rs#L542), [548](../../src/normalize.rs#L548), [552](../../src/normalize.rs#L552) | external-constructor-callback-or-unresolved |
| `repair_bare_object_values` | `chars.get` | [527](../../src/normalize.rs#L527), [533](../../src/normalize.rs#L533), [543](../../src/normalize.rs#L543), [553](../../src/normalize.rs#L553) | receiver-type-required |
| `repair_bare_object_values` | `Some` | [527](../../src/normalize.rs#L527), [533](../../src/normalize.rs#L533), [543](../../src/normalize.rs#L543) | external-constructor-callback-or-unresolved |
| `repair_bare_object_values` | `input.to_owned` | [528](../../src/normalize.rs#L528), [540](../../src/normalize.rs#L540), [544](../../src/normalize.rs#L544), [550](../../src/normalize.rs#L550), [562](../../src/normalize.rs#L562) | receiver-type-required |
| `repair_bare_object_values` | `output.push` | [530](../../src/normalize.rs#L530), [546](../../src/normalize.rs#L546), [555](../../src/normalize.rs#L555) | receiver-type-required |
| `repair_bare_object_values` | `output.extend` | [534](../../src/normalize.rs#L534), [559](../../src/normalize.rs#L559) | receiver-type-required |
| `repair_bare_object_values` | `chars[index..].iter` | [534](../../src/normalize.rs#L534), [559](../../src/normalize.rs#L559) | receiver-type-required |
| `repair_bare_object_values` | `copy_quoted` | [539](../../src/normalize.rs#L539) | external-constructor-callback-or-unresolved |
| `repair_bare_object_values` | `consume_value` | [549](../../src/normalize.rs#L549) | external-constructor-callback-or-unresolved |
| `skip_whitespace` | `chars.get(*index).is_some_and` | [372](../../src/normalize.rs#L372) | receiver-type-required |
| `skip_whitespace` | `chars.get` | [372](../../src/normalize.rs#L372) | receiver-type-required |
| `skip_whitespace` | `value.is_whitespace` | [372](../../src/normalize.rs#L372) | receiver-type-required |
| `skip_whitespace` | `output.push` | [373](../../src/normalize.rs#L373) | receiver-type-required |
| `copy_quoted` | `chars.get` | [379](../../src/normalize.rs#L379), [384](../../src/normalize.rs#L384), [388](../../src/normalize.rs#L388) | receiver-type-required |
| `copy_quoted` | `Some` | [379](../../src/normalize.rs#L379) | external-constructor-callback-or-unresolved |
| `copy_quoted` | `output.push` | [382](../../src/normalize.rs#L382), [385](../../src/normalize.rs#L385), [391](../../src/normalize.rs#L391) | receiver-type-required |
| `copy_quoted` | `chars.get(*index).copied` | [384](../../src/normalize.rs#L384), [388](../../src/normalize.rs#L388) | receiver-type-required |
| `starts_next_field` | `chars.get(index).is_some_and` | [401](../../src/normalize.rs#L401), [419](../../src/normalize.rs#L419) | receiver-type-required |
| `starts_next_field` | `chars.get` | [401](../../src/normalize.rs#L401), [404](../../src/normalize.rs#L404), [408](../../src/normalize.rs#L408), [419](../../src/normalize.rs#L419), [422](../../src/normalize.rs#L422) | receiver-type-required |
| `starts_next_field` | `value.is_whitespace` | [401](../../src/normalize.rs#L401), [419](../../src/normalize.rs#L419) | receiver-type-required |
| `starts_next_field` | `Some` | [404](../../src/normalize.rs#L404), [422](../../src/normalize.rs#L422) | external-constructor-callback-or-unresolved |
| `starts_next_field` | `chars.get(index).copied` | [408](../../src/normalize.rs#L408) | receiver-type-required |
| `only_whitespace_after` | `chars[index.saturating_add(1)..]             .iter()             .all` | [426](../../src/normalize.rs#L426) | receiver-type-required |
| `only_whitespace_after` | `chars[index.saturating_add(1)..]             .iter` | [426](../../src/normalize.rs#L426) | receiver-type-required |
| `only_whitespace_after` | `index.saturating_add` | [426](../../src/normalize.rs#L426) | receiver-type-required |
| `only_whitespace_after` | `value.is_whitespace` | [428](../../src/normalize.rs#L428) | receiver-type-required |
| `scan_balanced` | `chars.get(*index).copied` | [437](../../src/normalize.rs#L437), [440](../../src/normalize.rs#L440) | receiver-type-required |
| `scan_balanced` | `chars.get` | [437](../../src/normalize.rs#L437), [440](../../src/normalize.rs#L440) | receiver-type-required |
| `scan_balanced` | `depth.checked_sub` | [455](../../src/normalize.rs#L455) | receiver-type-required |
| `scan_balanced` | `Some` | [458](../../src/normalize.rs#L458) | external-constructor-callback-or-unresolved |
| `scan_balanced` | `chars[start..*index].iter().collect` | [458](../../src/normalize.rs#L458) | receiver-type-required |
| `scan_balanced` | `chars[start..*index].iter` | [458](../../src/normalize.rs#L458) | receiver-type-required |
| `consume_value` | `chars.get` | [467](../../src/normalize.rs#L467), [496](../../src/normalize.rs#L496) | receiver-type-required |
| `consume_value` | `copy_quoted` | [468](../../src/normalize.rs#L468) | [provider::normalize::repair_bare_object_values::copy_quoted](../../src/normalize.rs#L378) |
| `consume_value` | `scan_balanced` | [470](../../src/normalize.rs#L470) | [provider::normalize::repair_bare_object_values::scan_balanced](../../src/normalize.rs#L431) |
| `consume_value` | `serde_json::from_str::<Value>(&fragment).is_ok` | [473](../../src/normalize.rs#L473) | receiver-type-required |
| `consume_value` | `serde_json::from_str::<Value>` | [473](../../src/normalize.rs#L473) | external-constructor-callback-or-unresolved |
| `consume_value` | `output.push_str` | [474](../../src/normalize.rs#L474), [483](../../src/normalize.rs#L483), [487](../../src/normalize.rs#L487), [519](../../src/normalize.rs#L519), [521](../../src/normalize.rs#L521) | receiver-type-required |
| `consume_value` | `fragment[1..fragment.len() - 1].trim` | [477](../../src/normalize.rs#L477) | receiver-type-required |
| `consume_value` | `fragment.len` | [477](../../src/normalize.rs#L477) | receiver-type-required |
| `consume_value` | `fragment.starts_with` | [478](../../src/normalize.rs#L478) | receiver-type-required |
| `consume_value` | `inner.is_empty` | [479](../../src/normalize.rs#L479) | receiver-type-required |
| `consume_value` | `inner.contains` | [480](../../src/normalize.rs#L480) | receiver-type-required |
| `consume_value` | `output.push` | [482](../../src/normalize.rs#L482), [484](../../src/normalize.rs#L484) | receiver-type-required |
| `consume_value` | `serde_json::to_string(inner).expect` | [483](../../src/normalize.rs#L483) | receiver-type-required |
| `consume_value` | `serde_json::to_string` | [483](../../src/normalize.rs#L483), [521](../../src/normalize.rs#L521) | external-constructor-callback-or-unresolved |
| `consume_value` | `chars.get(*index).copied` | [496](../../src/normalize.rs#L496) | receiver-type-required |
| `consume_value` | `starts_next_field` | [497](../../src/normalize.rs#L497) | [provider::normalize::repair_bare_object_values::starts_next_field](../../src/normalize.rs#L400) |
| `consume_value` | `Some` | [498](../../src/normalize.rs#L498), [502](../../src/normalize.rs#L502) | external-constructor-callback-or-unresolved |
| `consume_value` | `only_whitespace_after` | [501](../../src/normalize.rs#L501) | [provider::normalize::repair_bare_object_values::only_whitespace_after](../../src/normalize.rs#L425) |
| `consume_value` | `chars[start..end]             .iter()             .collect::<String>()             .trim()             .to_owned` | [510](../../src/normalize.rs#L510) | receiver-type-required |
| `consume_value` | `chars[start..end]             .iter()             .collect::<String>()             .trim` | [510](../../src/normalize.rs#L510) | receiver-type-required |
| `consume_value` | `chars[start..end]             .iter()             .collect::<String>` | [510](../../src/normalize.rs#L510) | receiver-type-required |
| `consume_value` | `chars[start..end]             .iter` | [510](../../src/normalize.rs#L510) | receiver-type-required |
| `consume_value` | `bare.is_empty` | [515](../../src/normalize.rs#L515) | receiver-type-required |
| `consume_value` | `bare.parse::<f64>().is_ok` | [518](../../src/normalize.rs#L518) | receiver-type-required |
| `consume_value` | `bare.parse::<f64>` | [518](../../src/normalize.rs#L518) | receiver-type-required |
| `consume_value` | `serde_json::to_string(&bare).expect` | [521](../../src/normalize.rs#L521) | receiver-type-required |
| `repair_terminal_tool_arguments` | `Ok` | [575](../../src/normalize.rs#L575), [585](../../src/normalize.rs#L585) | external-constructor-callback-or-unresolved |
| `repair_terminal_tool_arguments` | `call.arguments.get(INVALID_ARGUMENTS_KEY).is_some` | [578](../../src/normalize.rs#L578) | receiver-type-required |
| `repair_terminal_tool_arguments` | `call.arguments.get` | [578](../../src/normalize.rs#L578) | receiver-type-required |
| `repair_terminal_tool_arguments` | `serde_json_canonicalizer::to_vec(&call.arguments).map_err` | [582](../../src/normalize.rs#L582) | receiver-type-required |
| `repair_terminal_tool_arguments` | `serde_json_canonicalizer::to_vec` | [582](../../src/normalize.rs#L582) | external-constructor-callback-or-unresolved |
| `repair_terminal_tool_arguments` | `error.to_string` | [582](../../src/normalize.rs#L582) | receiver-type-required |
| `repair_terminal_tool_arguments` | `repair_tool_arguments` | [583](../../src/normalize.rs#L583) | [provider::normalize::repair_tool_arguments](../../src/normalize.rs#L343) |
| `is_context_overflow` | `value.get("error").unwrap_or` | [589](../../src/normalize.rs#L589) | receiver-type-required |
| `is_context_overflow` | `value.get` | [589](../../src/normalize.rs#L589) | receiver-type-required |
| `is_context_overflow` | `["code", "type", "status"]         .into_iter()         .filter_map(&#124;field&#124; error.get(field).and_then(Value::as_str))         .any` | [590](../../src/normalize.rs#L590) | receiver-type-required |
| `is_context_overflow` | `["code", "type", "status"]         .into_iter()         .filter_map` | [590](../../src/normalize.rs#L590) | receiver-type-required |
| `is_context_overflow` | `["code", "type", "status"]         .into_iter` | [590](../../src/normalize.rs#L590) | receiver-type-required |
| `is_context_overflow` | `error.get(field).and_then` | [592](../../src/normalize.rs#L592) | receiver-type-required |
| `is_context_overflow` | `error.get` | [592](../../src/normalize.rs#L592), [614](../../src/normalize.rs#L614), [615](../../src/normalize.rs#L615) | receiver-type-required |
| `is_context_overflow` | `error         .get("status")         .and_then(Value::as_str)         .is_some_and` | [606](../../src/normalize.rs#L606) | receiver-type-required |
| `is_context_overflow` | `error         .get("status")         .and_then` | [606](../../src/normalize.rs#L606) | receiver-type-required |
| `is_context_overflow` | `error         .get` | [606](../../src/normalize.rs#L606) | receiver-type-required |
| `is_context_overflow` | `status.eq_ignore_ascii_case` | [609](../../src/normalize.rs#L609) | receiver-type-required |
| `is_context_overflow` | `error             .get("code")             .and_then(Value::as_str)             .is_some_and` | [610](../../src/normalize.rs#L610) | receiver-type-required |
| `is_context_overflow` | `error             .get("code")             .and_then` | [610](../../src/normalize.rs#L610) | receiver-type-required |
| `is_context_overflow` | `error             .get` | [610](../../src/normalize.rs#L610), [617](../../src/normalize.rs#L617) | receiver-type-required |
| `is_context_overflow` | `code.eq_ignore_ascii_case` | [613](../../src/normalize.rs#L613) | receiver-type-required |
| `is_context_overflow` | `error.get("code").and_then` | [614](../../src/normalize.rs#L614) | receiver-type-required |
| `is_context_overflow` | `Some` | [614](../../src/normalize.rs#L614) | external-constructor-callback-or-unresolved |
| `is_context_overflow` | `error.get("status").is_none` | [615](../../src/normalize.rs#L615) | receiver-type-required |
| `is_context_overflow` | `error             .get("message")             .and_then(Value::as_str)             .is_some_and` | [617](../../src/normalize.rs#L617) | receiver-type-required |
| `is_context_overflow` | `error             .get("message")             .and_then` | [617](../../src/normalize.rs#L617) | receiver-type-required |
| `is_context_overflow` | `message.to_ascii_lowercase` | [621](../../src/normalize.rs#L621) | receiver-type-required |
| `is_context_overflow` | `lower.contains` | [622](../../src/normalize.rs#L622), [623](../../src/normalize.rs#L623), [624](../../src/normalize.rs#L624), [625](../../src/normalize.rs#L625) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get("error")                 .or_else(&#124;&#124; outer.and_then(&#124;value&#124; value.get("error")))                 .filter(&#124;error&#124; !error.is_null())                 .cloned` | [637](../../src/normalize.rs#L637) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get("error")                 .or_else(&#124;&#124; outer.and_then(&#124;value&#124; value.get("error")))                 .filter` | [637](../../src/normalize.rs#L637) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get("error")                 .or_else` | [637](../../src/normalize.rs#L637) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get` | [637](../../src/normalize.rs#L637), [650](../../src/normalize.rs#L650) | receiver-type-required |
| `interactions_status_outcome` | `outer.and_then` | [639](../../src/normalize.rs#L639) | receiver-type-required |
| `interactions_status_outcome` | `value.get` | [639](../../src/normalize.rs#L639) | receiver-type-required |
| `interactions_status_outcome` | `error.is_null` | [640](../../src/normalize.rs#L640) | receiver-type-required |
| `interactions_status_outcome` | `error.as_ref().is_some_and` | [642](../../src/normalize.rs#L642) | receiver-type-required |
| `interactions_status_outcome` | `error.as_ref` | [642](../../src/normalize.rs#L642) | receiver-type-required |
| `interactions_status_outcome` | `Ok` | [647](../../src/normalize.rs#L647), [661](../../src/normalize.rs#L661), [663](../../src/normalize.rs#L663), [664](../../src/normalize.rs#L664) | external-constructor-callback-or-unresolved |
| `interactions_status_outcome` | `container                 .get("incomplete_details")                 .and_then(&#124;details&#124; details.get("reason"))                 .or_else(&#124;&#124; container.get("incomplete_reason"))                 .or_else(&#124;&#124; container.get("reason"))                 .and_then(Value::as_str)                 .map` | [650](../../src/normalize.rs#L650) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get("incomplete_details")                 .and_then(&#124;details&#124; details.get("reason"))                 .or_else(&#124;&#124; container.get("incomplete_reason"))                 .or_else(&#124;&#124; container.get("reason"))                 .and_then` | [650](../../src/normalize.rs#L650) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get("incomplete_details")                 .and_then(&#124;details&#124; details.get("reason"))                 .or_else(&#124;&#124; container.get("incomplete_reason"))                 .or_else` | [650](../../src/normalize.rs#L650) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get("incomplete_details")                 .and_then(&#124;details&#124; details.get("reason"))                 .or_else` | [650](../../src/normalize.rs#L650) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get("incomplete_details")                 .and_then` | [650](../../src/normalize.rs#L650) | receiver-type-required |
| `interactions_status_outcome` | `details.get` | [652](../../src/normalize.rs#L652) | receiver-type-required |
| `interactions_status_outcome` | `container.get` | [653](../../src/normalize.rs#L653), [654](../../src/normalize.rs#L654) | receiver-type-required |
| `interactions_status_outcome` | `reason                 .as_deref()                 .and_then(&#124;value&#124; finish_from_reason(Some(value), has_calls).ok())                 .unwrap_or` | [657](../../src/normalize.rs#L657) | receiver-type-required |
| `interactions_status_outcome` | `reason                 .as_deref()                 .and_then` | [657](../../src/normalize.rs#L657) | receiver-type-required |
| `interactions_status_outcome` | `reason                 .as_deref` | [657](../../src/normalize.rs#L657) | receiver-type-required |
| `interactions_status_outcome` | `finish_from_reason(Some(value), has_calls).ok` | [659](../../src/normalize.rs#L659) | receiver-type-required |
| `interactions_status_outcome` | `finish_from_reason` | [659](../../src/normalize.rs#L659), [664](../../src/normalize.rs#L664) | [provider::normalize::finish_from_reason](../../src/normalize.rs#L2422) |
| `interactions_status_outcome` | `Some` | [659](../../src/normalize.rs#L659) | external-constructor-callback-or-unresolved |
| `responses_incomplete_finish_reason` | `response         .get("incomplete_details")         .and_then(&#124;details&#124; details.get("reason"))         .and_then(Value::as_str)         .ok_or` | [669](../../src/normalize.rs#L669) | receiver-type-required |
| `responses_incomplete_finish_reason` | `response         .get("incomplete_details")         .and_then(&#124;details&#124; details.get("reason"))         .and_then` | [669](../../src/normalize.rs#L669) | receiver-type-required |
| `responses_incomplete_finish_reason` | `response         .get("incomplete_details")         .and_then` | [669](../../src/normalize.rs#L669) | receiver-type-required |
| `responses_incomplete_finish_reason` | `response         .get` | [669](../../src/normalize.rs#L669) | receiver-type-required |
| `responses_incomplete_finish_reason` | `details.get` | [671](../../src/normalize.rs#L671) | receiver-type-required |
| `responses_incomplete_finish_reason` | `Err` | [683](../../src/normalize.rs#L683) | external-constructor-callback-or-unresolved |
| `responses_incomplete_finish_reason` | `Ok` | [686](../../src/normalize.rs#L686) | external-constructor-callback-or-unresolved |
| `responses_incomplete_finish_reason` | `reason.to_owned` | [686](../../src/normalize.rs#L686) | receiver-type-required |
| `responses_failed_error` | `response         .get("error")         .filter(&#124;error&#124; error.is_object())         .cloned()         .ok_or` | [690](../../src/normalize.rs#L690) | receiver-type-required |
| `responses_failed_error` | `response         .get("error")         .filter(&#124;error&#124; error.is_object())         .cloned` | [690](../../src/normalize.rs#L690) | receiver-type-required |
| `responses_failed_error` | `response         .get("error")         .filter` | [690](../../src/normalize.rs#L690) | receiver-type-required |
| `responses_failed_error` | `response         .get` | [690](../../src/normalize.rs#L690) | receiver-type-required |
| `responses_failed_error` | `error.is_object` | [692](../../src/normalize.rs#L692) | receiver-type-required |
| `responses_failed_error` | `is_context_overflow` | [695](../../src/normalize.rs#L695) | [provider::normalize::is_context_overflow](../../src/normalize.rs#L588) |
| `responses_failed_error` | `Ok` | [700](../../src/normalize.rs#L700) | external-constructor-callback-or-unresolved |
| `normalize_sse_stream` | `ProviderStreamDecoder::new` | [707](../../src/normalize.rs#L707) | [provider::normalize::ProviderStreamDecoder::new](../../src/normalize.rs#L736) |
| `normalize_sse_stream` | `decoder.push` | [708](../../src/normalize.rs#L708) | receiver-type-required |
| `normalize_sse_stream` | `decoder.finish` | [709](../../src/normalize.rs#L709) | receiver-type-required |
| `normalize_sse_stream` | `frames.extend` | [710](../../src/normalize.rs#L710) | receiver-type-required |
| `normalize_sse_stream` | `Ok` | [711](../../src/normalize.rs#L711) | external-constructor-callback-or-unresolved |
| `normalize_dialect_sse_stream` | `ProviderStreamDecoder::for_dialect` | [718](../../src/normalize.rs#L718) | [provider::normalize::ProviderStreamDecoder::for_dialect](../../src/normalize.rs#L748) |
| `normalize_dialect_sse_stream` | `decoder.push` | [719](../../src/normalize.rs#L719) | receiver-type-required |
| `normalize_dialect_sse_stream` | `decoder.finish` | [720](../../src/normalize.rs#L720) | receiver-type-required |
| `normalize_dialect_sse_stream` | `frames.extend` | [721](../../src/normalize.rs#L721) | receiver-type-required |
| `normalize_dialect_sse_stream` | `Ok` | [722](../../src/normalize.rs#L722) | external-constructor-callback-or-unresolved |
| `new` | `SseDecoder::new` | [740](../../src/normalize.rs#L740) | [provider::sse::SseDecoder::new](../../src/sse.rs#L31) |
| `new` | `StreamAccumulator::default` | [741](../../src/normalize.rs#L741) | external-constructor-callback-or-unresolved |
| `new` | `Vec::new` | [742](../../src/normalize.rs#L742) | external-constructor-callback-or-unresolved |
| `for_dialect` | `dialect.family` | [750](../../src/normalize.rs#L750) | receiver-type-required |
| `for_dialect` | `Some` | [751](../../src/normalize.rs#L751) | external-constructor-callback-or-unresolved |
| `for_dialect` | `SseDecoder::new` | [752](../../src/normalize.rs#L752) | [provider::sse::SseDecoder::new](../../src/sse.rs#L31) |
| `for_dialect` | `StreamAccumulator::default` | [753](../../src/normalize.rs#L753) | external-constructor-callback-or-unresolved |
| `for_dialect` | `Vec::new` | [754](../../src/normalize.rs#L754) | external-constructor-callback-or-unresolved |
| `completed_fragments` | `self.accumulator             .completed_fragments` | [772](../../src/normalize.rs#L772) | receiver-type-required |
| `push` | `self.raw.extend_from_slice` | [777](../../src/normalize.rs#L777) | receiver-type-required |
| `push` | `self.sse.push(bytes).map_err` | [778](../../src/normalize.rs#L778) | receiver-type-required |
| `push` | `self.sse.push` | [778](../../src/normalize.rs#L778) | receiver-type-required |
| `push` | `error.to_string` | [778](../../src/normalize.rs#L778) | receiver-type-required |
| `push` | `self.consume` | [779](../../src/normalize.rs#L779) | [provider::normalize::ProviderStreamDecoder::consume](../../src/normalize.rs#L795) |
| `push` | `Ok` | [780](../../src/normalize.rs#L780) | external-constructor-callback-or-unresolved |
| `push` | `std::mem::take` | [780](../../src/normalize.rs#L780) | external-constructor-callback-or-unresolved |
| `finish` | `std::mem::take(&mut self.sse)             .finish_events()             .map_err` | [784](../../src/normalize.rs#L784) | receiver-type-required |
| `finish` | `std::mem::take(&mut self.sse)             .finish_events` | [784](../../src/normalize.rs#L784) | receiver-type-required |
| `finish` | `std::mem::take` | [784](../../src/normalize.rs#L784), [788](../../src/normalize.rs#L788) | external-constructor-callback-or-unresolved |
| `finish` | `error.to_string` | [786](../../src/normalize.rs#L786) | receiver-type-required |
| `finish` | `self.consume` | [787](../../src/normalize.rs#L787) | [provider::normalize::ProviderStreamDecoder::consume](../../src/normalize.rs#L795) |
| `finish` | `self             .accumulator             .finish` | [789](../../src/normalize.rs#L789) | receiver-type-required |
| `finish` | `Ok` | [792](../../src/normalize.rs#L792) | external-constructor-callback-or-unresolved |
| `consume` | `self.completed_events.saturating_add` | [797](../../src/normalize.rs#L797) | receiver-type-required |
| `consume` | `parse_ijson` | [802](../../src/normalize.rs#L802) | [provider::normalize::parse_ijson](../../src/normalize.rs#L3120) |
| `consume` | `event.data.as_bytes` | [802](../../src/normalize.rs#L802) | receiver-type-required |
| `consume` | `self.accumulator                 .consume` | [803](../../src/normalize.rs#L803) | receiver-type-required |
| `consume` | `Ok` | [806](../../src/normalize.rs#L806) | external-constructor-callback-or-unresolved |
| `validate_completed_response_call` | `Err` | [847](../../src/normalize.rs#L847), [861](../../src/normalize.rs#L861) | external-constructor-callback-or-unresolved |
| `validate_completed_response_call` | `"completed tool identity differs from response manifest".to_owned` | [847](../../src/normalize.rs#L847) | receiver-type-required |
| `validate_completed_response_call` | `required_string` | [849](../../src/normalize.rs#L849) | [provider::normalize::required_string](../../src/normalize.rs#L3152) |
| `validate_completed_response_call` | `parse_ijson` | [851](../../src/normalize.rs#L851), [852](../../src/normalize.rs#L852) | [provider::normalize::parse_ijson](../../src/normalize.rs#L3120) |
| `validate_completed_response_call` | `arguments.as_bytes` | [851](../../src/normalize.rs#L851) | receiver-type-required |
| `validate_completed_response_call` | `call.arguments.as_bytes` | [852](../../src/normalize.rs#L852) | receiver-type-required |
| `validate_completed_response_call` | `"completed tool arguments differ from response manifest".to_owned` | [861](../../src/normalize.rs#L861) | receiver-type-required |
| `validate_completed_response_call` | `Ok` | [863](../../src/normalize.rs#L863) | external-constructor-callback-or-unresolved |
| `invalid_arguments_sentinel` | `raw.len().min` | [874](../../src/normalize.rs#L874) | receiver-type-required |
| `invalid_arguments_sentinel` | `raw.len` | [874](../../src/normalize.rs#L874) | receiver-type-required |
| `invalid_arguments_sentinel` | `raw.is_char_boundary` | [875](../../src/normalize.rs#L875) | receiver-type-required |
| `invalid_arguments_detail` | `arguments         .get(INVALID_ARGUMENTS_KEY)?         .get` | [885](../../src/normalize.rs#L885) | receiver-type-required |
| `invalid_arguments_detail` | `arguments         .get` | [885](../../src/normalize.rs#L885) | receiver-type-required |
| `invalid_arguments_detail` | `Some` | [888](../../src/normalize.rs#L888) | external-constructor-callback-or-unresolved |
| `resolve_call_arguments_or_sentinel` | `resolve_call_arguments(call, dialect)         .unwrap_or_else` | [898](../../src/normalize.rs#L898) | receiver-type-required |
| `resolve_call_arguments_or_sentinel` | `resolve_call_arguments` | [898](../../src/normalize.rs#L898) | [provider::normalize::resolve_call_arguments](../../src/normalize.rs#L904) |
| `resolve_call_arguments_or_sentinel` | `invalid_arguments_sentinel` | [899](../../src/normalize.rs#L899) | [provider::normalize::invalid_arguments_sentinel](../../src/normalize.rs#L873) |
| `resolve_call_arguments` | `call.value_arguments.as_ref` | [905](../../src/normalize.rs#L905) | receiver-type-required |
| `resolve_call_arguments` | `call.arguments.is_empty` | [906](../../src/normalize.rs#L906) | receiver-type-required |
| `resolve_call_arguments` | `value.clone` | [907](../../src/normalize.rs#L907) | receiver-type-required |
| `resolve_call_arguments` | `repair_tool_arguments` | [909](../../src/normalize.rs#L909), [914](../../src/normalize.rs#L914) | [provider::normalize::repair_tool_arguments](../../src/normalize.rs#L343) |
| `resolve_call_arguments` | `call.arguments.as_bytes` | [909](../../src/normalize.rs#L909), [911](../../src/normalize.rs#L911), [914](../../src/normalize.rs#L914), [916](../../src/normalize.rs#L916) | receiver-type-required |
| `resolve_call_arguments` | `parse_ijson` | [911](../../src/normalize.rs#L911), [916](../../src/normalize.rs#L916) | [provider::normalize::parse_ijson](../../src/normalize.rs#L3120) |
| `resolve_call_arguments` | `validate_foreign_value` | [918](../../src/normalize.rs#L918) | [provider::normalize::validate_foreign_value](../../src/normalize.rs#L3131) |
| `resolve_call_arguments` | `Ok` | [919](../../src/normalize.rs#L919) | external-constructor-callback-or-unresolved |
| `mark_call_ready` | `self.calls.get_mut` | [928](../../src/normalize.rs#L928) | receiver-type-required |
| `mark_call_ready` | `Ok` | [929](../../src/normalize.rs#L929), [932](../../src/normalize.rs#L932), [945](../../src/normalize.rs#L945) | external-constructor-callback-or-unresolved |
| `mark_call_ready` | `call.id.is_empty` | [934](../../src/normalize.rs#L934) | receiver-type-required |
| `mark_call_ready` | `call.name.is_empty` | [934](../../src/normalize.rs#L934) | receiver-type-required |
| `mark_call_ready` | `Err` | [935](../../src/normalize.rs#L935) | external-constructor-callback-or-unresolved |
| `mark_call_ready` | `"completed tool arguments lack identity".to_owned` | [935](../../src/normalize.rs#L935) | receiver-type-required |
| `mark_call_ready` | `resolve_call_arguments_or_sentinel` | [937](../../src/normalize.rs#L937) | [provider::normalize::resolve_call_arguments_or_sentinel](../../src/normalize.rs#L897) |
| `mark_call_ready` | `call.id.clone` | [940](../../src/normalize.rs#L940) | receiver-type-required |
| `mark_call_ready` | `call.name.clone` | [941](../../src/normalize.rs#L941) | receiver-type-required |
| `mark_call_ready` | `self.frames.push` | [944](../../src/normalize.rs#L944) | receiver-type-required |
| `mark_call_ready` | `ProviderFrame::ToolCallReady` | [944](../../src/normalize.rs#L944) | external-constructor-callback-or-unresolved |
| `completed_fragments` | `(self.calls.values().any(&#124;call&#124; call.arguments_done)                 && !self.google_parts.is_empty())             .then` | [955](../../src/normalize.rs#L955) | receiver-type-required |
| `completed_fragments` | `self.calls.values().any` | [955](../../src/normalize.rs#L955) | receiver-type-required |
| `completed_fragments` | `self.calls.values` | [955](../../src/normalize.rs#L955) | receiver-type-required |
| `completed_fragments` | `self.google_parts.is_empty` | [956](../../src/normalize.rs#L956) | receiver-type-required |
| `completed_fragments` | `Vec::new` | [972](../../src/normalize.rs#L972) | external-constructor-callback-or-unresolved |
| `completed_fragments` | `self.calls.get(index).filter` | [974](../../src/normalize.rs#L974) | receiver-type-required |
| `completed_fragments` | `self.calls.get` | [974](../../src/normalize.rs#L974) | receiver-type-required |
| `completed_fragments` | `self.completed_items.contains` | [975](../../src/normalize.rs#L975) | receiver-type-required |
| `completed_fragments` | `call.is_none` | [975](../../src/normalize.rs#L975) | receiver-type-required |
| `completed_fragments` | `item.clone` | [978](../../src/normalize.rs#L978) | receiver-type-required |
| `completed_fragments` | `resolve_call_arguments_or_sentinel` | [980](../../src/normalize.rs#L980) | [provider::normalize::resolve_call_arguments_or_sentinel](../../src/normalize.rs#L897) |
| `completed_fragments` | `item.as_object_mut` | [981](../../src/normalize.rs#L981) | receiver-type-required |
| `completed_fragments` | `object.insert` | [983](../../src/normalize.rs#L983), [987](../../src/normalize.rs#L987), [988](../../src/normalize.rs#L988), [990](../../src/normalize.rs#L990), [992](../../src/normalize.rs#L992) | receiver-type-required |
| `completed_fragments` | `"arguments".to_owned` | [984](../../src/normalize.rs#L984), [990](../../src/normalize.rs#L990) | receiver-type-required |
| `completed_fragments` | `Value::String` | [985](../../src/normalize.rs#L985), [987](../../src/normalize.rs#L987), [988](../../src/normalize.rs#L988) | external-constructor-callback-or-unresolved |
| `completed_fragments` | `serde_json_canonicalizer::to_string(&arguments).ok` | [985](../../src/normalize.rs#L985) | receiver-type-required |
| `completed_fragments` | `serde_json_canonicalizer::to_string` | [985](../../src/normalize.rs#L985) | external-constructor-callback-or-unresolved |
| `completed_fragments` | `"call_id".to_owned` | [987](../../src/normalize.rs#L987) | receiver-type-required |
| `completed_fragments` | `call.id.clone` | [987](../../src/normalize.rs#L987) | receiver-type-required |
| `completed_fragments` | `"name".to_owned` | [988](../../src/normalize.rs#L988) | receiver-type-required |
| `completed_fragments` | `call.name.clone` | [988](../../src/normalize.rs#L988) | receiver-type-required |
| `completed_fragments` | `"input".to_owned` | [992](../../src/normalize.rs#L992) | receiver-type-required |
| `completed_fragments` | `fragments.push` | [995](../../src/normalize.rs#L995) | receiver-type-required |
| `completed_fragments` | `(!fragments.is_empty()).then_some` | [997](../../src/normalize.rs#L997) | receiver-type-required |
| `completed_fragments` | `fragments.is_empty` | [997](../../src/normalize.rs#L997) | receiver-type-required |
| `completed_fragments` | `Value::Array` | [997](../../src/normalize.rs#L997) | external-constructor-callback-or-unresolved |
| `consume` | `is_google_trailing_metadata` | [1007](../../src/normalize.rs#L1007) | [provider::normalize::is_google_trailing_metadata](../../src/normalize.rs#L2342) |
| `consume` | `Err` | [1009](../../src/normalize.rs#L1009) | external-constructor-callback-or-unresolved |
| `consume` | `"provider data follows terminal".to_owned` | [1009](../../src/normalize.rs#L1009) | receiver-type-required |
| `consume` | `self.responses` | [1012](../../src/normalize.rs#L1012) | [provider::normalize::StreamAccumulator::responses](../../src/normalize.rs#L1060) |
| `consume` | `self.interactions` | [1013](../../src/normalize.rs#L1013) | [provider::normalize::StreamAccumulator::interactions](../../src/normalize.rs#L1295) |
| `consume` | `self.anthropic` | [1014](../../src/normalize.rs#L1014) | [provider::normalize::StreamAccumulator::anthropic](../../src/normalize.rs#L1517) |
| `consume` | `self.chat` | [1015](../../src/normalize.rs#L1015) | [provider::normalize::StreamAccumulator::chat](../../src/normalize.rs#L1650) |
| `consume` | `self.google` | [1016](../../src/normalize.rs#L1016) | [provider::normalize::StreamAccumulator::google](../../src/normalize.rs#L1762) |
| `consume` | `value.get("type").and_then` | [1020](../../src/normalize.rs#L1020) | receiver-type-required |
| `consume` | `value.get` | [1020](../../src/normalize.rs#L1020), [1033](../../src/normalize.rs#L1033), [1044](../../src/normalize.rs#L1044), [1047](../../src/normalize.rs#L1047), [1049](../../src/normalize.rs#L1049), [1050](../../src/normalize.rs#L1050), [1051](../../src/normalize.rs#L1051) | receiver-type-required |
| `consume` | `value.get("response").and_then` | [1033](../../src/normalize.rs#L1033) | receiver-type-required |
| `consume` | `v.get` | [1033](../../src/normalize.rs#L1033), [1044](../../src/normalize.rs#L1044), [1047](../../src/normalize.rs#L1047) | receiver-type-required |
| `consume` | `value.get("interaction").and_then` | [1044](../../src/normalize.rs#L1044) | receiver-type-required |
| `consume` | `Some` | [1046](../../src/normalize.rs#L1046), [1049](../../src/normalize.rs#L1049) | external-constructor-callback-or-unresolved |
| `consume` | `value.get("message").and_then` | [1047](../../src/normalize.rs#L1047) | receiver-type-required |
| `consume` | `usage_from_any` | [1054](../../src/normalize.rs#L1054) | [provider::normalize::usage_from_any](../../src/normalize.rs#L2974) |
| `consume` | `self.frames.push` | [1055](../../src/normalize.rs#L1055) | receiver-type-required |
| `consume` | `ProviderFrame::UsageDelta` | [1055](../../src/normalize.rs#L1055) | external-constructor-callback-or-unresolved |
| `consume` | `Ok` | [1057](../../src/normalize.rs#L1057) | external-constructor-callback-or-unresolved |
| `responses` | `value.get("type").and_then` | [1061](../../src/normalize.rs#L1061) | receiver-type-required |
| `responses` | `value.get` | [1061](../../src/normalize.rs#L1061), [1084](../../src/normalize.rs#L1084), [1098](../../src/normalize.rs#L1098), [1104](../../src/normalize.rs#L1104), [1119](../../src/normalize.rs#L1119), [1234](../../src/normalize.rs#L1234), [1263](../../src/normalize.rs#L1263), [1270](../../src/normalize.rs#L1270) | receiver-type-required |
| `responses` | `delta_string` | [1063](../../src/normalize.rs#L1063), [1068](../../src/normalize.rs#L1068), [1073](../../src/normalize.rs#L1073), [1078](../../src/normalize.rs#L1078), [1110](../../src/normalize.rs#L1110) | [provider::normalize::delta_string](../../src/normalize.rs#L3144) |
| `responses` | `append_response_part_text` | [1064](../../src/normalize.rs#L1064), [1069](../../src/normalize.rs#L1069), [1074](../../src/normalize.rs#L1074) | [provider::normalize::append_response_part_text](../../src/normalize.rs#L2294) |
| `responses` | `self.push_text` | [1065](../../src/normalize.rs#L1065) | [provider::normalize::StreamAccumulator::push_text](../../src/normalize.rs#L1836) |
| `responses` | `self.push_reasoning` | [1070](../../src/normalize.rs#L1070), [1075](../../src/normalize.rs#L1075) | [provider::normalize::StreamAccumulator::push_reasoning](../../src/normalize.rs#L1841) |
| `responses` | `append_response_part_refusal` | [1079](../../src/normalize.rs#L1079) | [provider::normalize::append_response_part_refusal](../../src/normalize.rs#L2303) |
| `responses` | `self.refusal_text.push_str` | [1080](../../src/normalize.rs#L1080), [1086](../../src/normalize.rs#L1086) | receiver-type-required |
| `responses` | `self.refusal_text.is_empty` | [1083](../../src/normalize.rs#L1083), [1178](../../src/normalize.rs#L1178) | receiver-type-required |
| `responses` | `value.get("refusal").and_then` | [1084](../../src/normalize.rs#L1084) | receiver-type-required |
| `responses` | `value                     .get("output_index")                     .and_then(Value::as_u64)                     .unwrap_or` | [1090](../../src/normalize.rs#L1090), [1227](../../src/normalize.rs#L1227) | receiver-type-required |
| `responses` | `value                     .get("output_index")                     .and_then` | [1090](../../src/normalize.rs#L1090), [1227](../../src/normalize.rs#L1227) | receiver-type-required |
| `responses` | `value                     .get` | [1090](../../src/normalize.rs#L1090), [1151](../../src/normalize.rs#L1151), [1195](../../src/normalize.rs#L1195), [1227](../../src/normalize.rs#L1227) | receiver-type-required |
| `responses` | `self.calls.entry(index).or_default` | [1094](../../src/normalize.rs#L1094), [1126](../../src/normalize.rs#L1126), [1135](../../src/normalize.rs#L1135), [1231](../../src/normalize.rs#L1231) | receiver-type-required |
| `responses` | `self.calls.entry` | [1094](../../src/normalize.rs#L1094), [1126](../../src/normalize.rs#L1126), [1135](../../src/normalize.rs#L1135), [1231](../../src/normalize.rs#L1231) | receiver-type-required |
| `responses` | `Err` | [1096](../../src/normalize.rs#L1096), [1100](../../src/normalize.rs#L1100), [1106](../../src/normalize.rs#L1106), [1121](../../src/normalize.rs#L1121), [1133](../../src/normalize.rs#L1133), [1138](../../src/normalize.rs#L1138), [1149](../../src/normalize.rs#L1149), [1156](../../src/normalize.rs#L1156), [1208](../../src/normalize.rs#L1208), [1236](../../src/normalize.rs#L1236), [1242](../../src/normalize.rs#L1242), [1265](../../src/normalize.rs#L1265), [1272](../../src/normalize.rs#L1272), [1290](../../src/normalize.rs#L1290) | external-constructor-callback-or-unresolved |
| `responses` | `"tool arguments delta follows arguments.done".to_owned` | [1096](../../src/normalize.rs#L1096) | receiver-type-required |
| `responses` | `value.get("call_id").and_then` | [1098](../../src/normalize.rs#L1098) | receiver-type-required |
| `responses` | `call.id.is_empty` | [1099](../../src/normalize.rs#L1099), [1137](../../src/normalize.rs#L1137) | receiver-type-required |
| `responses` | `"tool identity changed during arguments stream".to_owned` | [1100](../../src/normalize.rs#L1100) | receiver-type-required |
| `responses` | `id.to_owned` | [1102](../../src/normalize.rs#L1102) | receiver-type-required |
| `responses` | `value.get("name").and_then` | [1104](../../src/normalize.rs#L1104), [1234](../../src/normalize.rs#L1234) | receiver-type-required |
| `responses` | `call.name.is_empty` | [1105](../../src/normalize.rs#L1105), [1114](../../src/normalize.rs#L1114), [1235](../../src/normalize.rs#L1235), [1249](../../src/normalize.rs#L1249) | receiver-type-required |
| `responses` | `"tool name changed during arguments stream".to_owned` | [1106](../../src/normalize.rs#L1106), [1236](../../src/normalize.rs#L1236) | receiver-type-required |
| `responses` | `name.to_owned` | [1108](../../src/normalize.rs#L1108), [1238](../../src/normalize.rs#L1238) | receiver-type-required |
| `responses` | `call.arguments.push_str` | [1111](../../src/normalize.rs#L1111) | receiver-type-required |
| `responses` | `self.frames.push` | [1112](../../src/normalize.rs#L1112), [1247](../../src/normalize.rs#L1247) | receiver-type-required |
| `responses` | `call.id.clone` | [1113](../../src/normalize.rs#L1113), [1248](../../src/normalize.rs#L1248) | receiver-type-required |
| `responses` | `(!call.name.is_empty()).then` | [1114](../../src/normalize.rs#L1114), [1249](../../src/normalize.rs#L1249) | receiver-type-required |
| `responses` | `call.name.clone` | [1114](../../src/normalize.rs#L1114), [1249](../../src/normalize.rs#L1249) | receiver-type-required |
| `responses` | `value.get("item").ok_or` | [1119](../../src/normalize.rs#L1119), [1270](../../src/normalize.rs#L1270) | receiver-type-required |
| `responses` | `item.is_object` | [1120](../../src/normalize.rs#L1120), [1271](../../src/normalize.rs#L1271) | receiver-type-required |
| `responses` | `item.get("type").and_then(Value::as_str).is_none` | [1120](../../src/normalize.rs#L1120), [1271](../../src/normalize.rs#L1271) | receiver-type-required |
| `responses` | `item.get("type").and_then` | [1120](../../src/normalize.rs#L1120), [1125](../../src/normalize.rs#L1125), [1271](../../src/normalize.rs#L1271) | receiver-type-required |
| `responses` | `item.get` | [1120](../../src/normalize.rs#L1120), [1125](../../src/normalize.rs#L1125), [1271](../../src/normalize.rs#L1271) | receiver-type-required |
| `responses` | `"output_item.added has an invalid item".to_owned` | [1121](../../src/normalize.rs#L1121) | receiver-type-required |
| `responses` | `optional_usize(value, "output_index")?.unwrap_or` | [1123](../../src/normalize.rs#L1123), [1274](../../src/normalize.rs#L1274) | receiver-type-required |
| `responses` | `optional_usize` | [1123](../../src/normalize.rs#L1123), [1274](../../src/normalize.rs#L1274) | [provider::normalize::optional_usize](../../src/normalize.rs#L2388) |
| `responses` | `self.response_items.insert` | [1124](../../src/normalize.rs#L1124), [1278](../../src/normalize.rs#L1278) | receiver-type-required |
| `responses` | `item.clone` | [1124](../../src/normalize.rs#L1124), [1278](../../src/normalize.rs#L1278) | receiver-type-required |
| `responses` | `Some` | [1125](../../src/normalize.rs#L1125), [1182](../../src/normalize.rs#L1182), [1193](../../src/normalize.rs#L1193), [1207](../../src/normalize.rs#L1207), [1211](../../src/normalize.rs#L1211), [1214](../../src/normalize.rs#L1214), [1219](../../src/normalize.rs#L1219) | external-constructor-callback-or-unresolved |
| `responses` | `required_string` | [1127](../../src/normalize.rs#L1127), [1128](../../src/normalize.rs#L1128), [1136](../../src/normalize.rs#L1136), [1240](../../src/normalize.rs#L1240) | [provider::normalize::required_string](../../src/normalize.rs#L3152) |
| `responses` | `dialect.is_some_and` | [1130](../../src/normalize.rs#L1130) | receiver-type-required |
| `responses` | `"native client tool search requires OpenAI Responses".into` | [1133](../../src/normalize.rs#L1133) | receiver-type-required |
| `responses` | `id.is_empty` | [1137](../../src/normalize.rs#L1137) | receiver-type-required |
| `responses` | `"native search call changed identity".into` | [1138](../../src/normalize.rs#L1138) | receiver-type-required |
| `responses` | `"tool_search".into` | [1141](../../src/normalize.rs#L1141) | receiver-type-required |
| `responses` | `"duplicate provider terminal".to_owned` | [1149](../../src/normalize.rs#L1149) | receiver-type-required |
| `responses` | `value                     .get("response")                     .ok_or` | [1151](../../src/normalize.rs#L1151) | receiver-type-required |
| `responses` | `response.get` | [1154](../../src/normalize.rs#L1154), [1188](../../src/normalize.rs#L1188), [1199](../../src/normalize.rs#L1199) | receiver-type-required |
| `responses` | `output.is_array` | [1155](../../src/normalize.rs#L1155) | receiver-type-required |
| `responses` | `"Responses terminal output must be an array".to_owned` | [1156](../../src/normalize.rs#L1156) | receiver-type-required |
| `responses` | `output                                 .as_array()                                 .expect("validated output")                                 .get(*index)                                 .ok_or` | [1160](../../src/normalize.rs#L1160) | receiver-type-required |
| `responses` | `output                                 .as_array()                                 .expect("validated output")                                 .get` | [1160](../../src/normalize.rs#L1160) | receiver-type-required |
| `responses` | `output                                 .as_array()                                 .expect` | [1160](../../src/normalize.rs#L1160) | receiver-type-required |
| `responses` | `output                                 .as_array` | [1160](../../src/normalize.rs#L1160) | receiver-type-required |
| `responses` | `validate_completed_response_call` | [1165](../../src/normalize.rs#L1165), [1276](../../src/normalize.rs#L1276) | [provider::normalize::validate_completed_response_call](../../src/normalize.rs#L845) |
| `responses` | `output                         .as_array()                         .expect("validated output")                         .iter()                         .enumerate` | [1168](../../src/normalize.rs#L1168) | receiver-type-required |
| `responses` | `output                         .as_array()                         .expect("validated output")                         .iter` | [1168](../../src/normalize.rs#L1168) | receiver-type-required |
| `responses` | `output                         .as_array()                         .expect` | [1168](../../src/normalize.rs#L1168) | receiver-type-required |
| `responses` | `output                         .as_array` | [1168](../../src/normalize.rs#L1168) | receiver-type-required |
| `responses` | `self.record_native_search_call` | [1175](../../src/normalize.rs#L1175), [1281](../../src/normalize.rs#L1281) | [provider::normalize::StreamAccumulator::record_native_search_call](../../src/normalize.rs#L1492) |
| `responses` | `extract_responses_refusal` | [1180](../../src/normalize.rs#L1180) | [provider::normalize::extract_responses_refusal](../../src/normalize.rs#L2369) |
| `responses` | `output.as_array().expect` | [1180](../../src/normalize.rs#L1180) | receiver-type-required |
| `responses` | `output.as_array` | [1180](../../src/normalize.rs#L1180) | receiver-type-required |
| `responses` | `output.clone` | [1182](../../src/normalize.rs#L1182) | receiver-type-required |
| `responses` | `response                     .get("id")                     .and_then(Value::as_str)                     .map` | [1184](../../src/normalize.rs#L1184) | receiver-type-required |
| `responses` | `response                     .get("id")                     .and_then` | [1184](../../src/normalize.rs#L1184) | receiver-type-required |
| `responses` | `response                     .get` | [1184](../../src/normalize.rs#L1184), [1189](../../src/normalize.rs#L1189) | receiver-type-required |
| `responses` | `usage_from_any` | [1188](../../src/normalize.rs#L1188) | [provider::normalize::usage_from_any](../../src/normalize.rs#L2974) |
| `responses` | `response                     .get("input_transformations")                     .filter` | [1189](../../src/normalize.rs#L1189) | receiver-type-required |
| `responses` | `v.is_array` | [1191](../../src/normalize.rs#L1191) | receiver-type-required |
| `responses` | `changes.clone` | [1193](../../src/normalize.rs#L1193) | receiver-type-required |
| `responses` | `value                     .get("type")                     .and_then(Value::as_str)                     .unwrap_or_default` | [1195](../../src/normalize.rs#L1195) | receiver-type-required |
| `responses` | `value                     .get("type")                     .and_then` | [1195](../../src/normalize.rs#L1195) | receiver-type-required |
| `responses` | `response.get("status").and_then` | [1199](../../src/normalize.rs#L1199) | receiver-type-required |
| `responses` | `responses_incomplete_finish_reason` | [1213](../../src/normalize.rs#L1213) | [provider::normalize::responses_incomplete_finish_reason](../../src/normalize.rs#L668) |
| `responses` | `responses_failed_error` | [1218](../../src/normalize.rs#L1218) | [provider::normalize::responses_failed_error](../../src/normalize.rs#L689) |
| `responses` | `finish_from_reason` | [1222](../../src/normalize.rs#L1222) | [provider::normalize::finish_from_reason](../../src/normalize.rs#L2422) |
| `responses` | `self.calls.is_empty` | [1222](../../src/normalize.rs#L1222) | receiver-type-required |
| `responses` | `call.arguments.is_empty` | [1241](../../src/normalize.rs#L1241), [1246](../../src/normalize.rs#L1246) | receiver-type-required |
| `responses` | `"arguments.done differs from streamed tool arguments".to_owned` | [1242](../../src/normalize.rs#L1242) | receiver-type-required |
| `responses` | `arguments.is_empty` | [1246](../../src/normalize.rs#L1246) | receiver-type-required |
| `responses` | `arguments.clone` | [1250](../../src/normalize.rs#L1250) | receiver-type-required |
| `responses` | `self.mark_call_ready` | [1257](../../src/normalize.rs#L1257) | [provider::normalize::StreamAccumulator::mark_call_ready](../../src/normalize.rs#L927) |
| `responses` | `value.get("part").ok_or` | [1263](../../src/normalize.rs#L1263) | receiver-type-required |
| `responses` | `part.is_object` | [1264](../../src/normalize.rs#L1264) | receiver-type-required |
| `responses` | `part.get("type").and_then(Value::as_str).is_none` | [1264](../../src/normalize.rs#L1264) | receiver-type-required |
| `responses` | `part.get("type").and_then` | [1264](../../src/normalize.rs#L1264) | receiver-type-required |
| `responses` | `part.get` | [1264](../../src/normalize.rs#L1264) | receiver-type-required |
| `responses` | `"content_part event has an invalid part".to_owned` | [1265](../../src/normalize.rs#L1265) | receiver-type-required |
| `responses` | `upsert_response_part` | [1267](../../src/normalize.rs#L1267) | [provider::normalize::upsert_response_part](../../src/normalize.rs#L2267) |
| `responses` | `part.clone` | [1267](../../src/normalize.rs#L1267) | receiver-type-required |
| `responses` | `"output_item.done has an invalid item".to_owned` | [1272](../../src/normalize.rs#L1272) | receiver-type-required |
| `responses` | `self.calls.get(&index).filter` | [1275](../../src/normalize.rs#L1275) | receiver-type-required |
| `responses` | `self.calls.get` | [1275](../../src/normalize.rs#L1275) | receiver-type-required |
| `responses` | `self.completed_items.insert` | [1279](../../src/normalize.rs#L1279) | receiver-type-required |
| `responses` | `self.record_stream_error` | [1285](../../src/normalize.rs#L1285) | [provider::normalize::StreamAccumulator::record_stream_error](../../src/normalize.rs#L1826) |
| `responses` | `"provider event lacks type".to_owned` | [1290](../../src/normalize.rs#L1290) | receiver-type-required |
| `responses` | `Ok` | [1292](../../src/normalize.rs#L1292) | external-constructor-callback-or-unresolved |
| `interactions` | `value             .get("event_type")             .or_else(&#124;&#124; value.get("type"))             .and_then` | [1296](../../src/normalize.rs#L1296) | receiver-type-required |
| `interactions` | `value             .get("event_type")             .or_else` | [1296](../../src/normalize.rs#L1296) | receiver-type-required |
| `interactions` | `value             .get` | [1296](../../src/normalize.rs#L1296) | receiver-type-required |
| `interactions` | `value.get` | [1298](../../src/normalize.rs#L1298), [1322](../../src/normalize.rs#L1322), [1351](../../src/normalize.rs#L1351) | receiver-type-required |
| `interactions` | `value                     .get("interaction")                     .ok_or` | [1302](../../src/normalize.rs#L1302), [1459](../../src/normalize.rs#L1459) | receiver-type-required |
| `interactions` | `value                     .get` | [1302](../../src/normalize.rs#L1302), [1320](../../src/normalize.rs#L1320), [1459](../../src/normalize.rs#L1459) | receiver-type-required |
| `interactions` | `Some` | [1305](../../src/normalize.rs#L1305), [1375](../../src/normalize.rs#L1375), [1429](../../src/normalize.rs#L1429), [1471](../../src/normalize.rs#L1471), [1476](../../src/normalize.rs#L1476), [1480](../../src/normalize.rs#L1480) | external-constructor-callback-or-unresolved |
| `interactions` | `required_string` | [1305](../../src/normalize.rs#L1305), [1315](../../src/normalize.rs#L1315), [1344](../../src/normalize.rs#L1344), [1345](../../src/normalize.rs#L1345), [1376](../../src/normalize.rs#L1376), [1397](../../src/normalize.rs#L1397), [1434](../../src/normalize.rs#L1434) | [provider::normalize::required_string](../../src/normalize.rs#L3152) |
| `interactions` | `self.frames.push` | [1306](../../src/normalize.rs#L1306), [1316](../../src/normalize.rs#L1316), [1423](../../src/normalize.rs#L1423) | receiver-type-required |
| `interactions` | `ProviderFrame::Status` | [1306](../../src/normalize.rs#L1306), [1316](../../src/normalize.rs#L1316) | external-constructor-callback-or-unresolved |
| `interactions` | `interaction                         .get("status")                         .and_then(Value::as_str)                         .unwrap_or("in_progress")                         .to_owned` | [1307](../../src/normalize.rs#L1307) | receiver-type-required |
| `interactions` | `interaction                         .get("status")                         .and_then(Value::as_str)                         .unwrap_or` | [1307](../../src/normalize.rs#L1307) | receiver-type-required |
| `interactions` | `interaction                         .get("status")                         .and_then` | [1307](../../src/normalize.rs#L1307) | receiver-type-required |
| `interactions` | `interaction                         .get` | [1307](../../src/normalize.rs#L1307) | receiver-type-required |
| `interactions` | `required_index` | [1319](../../src/normalize.rs#L1319), [1350](../../src/normalize.rs#L1350), [1451](../../src/normalize.rs#L1451) | [provider::normalize::required_index](../../src/normalize.rs#L2399) |
| `interactions` | `value                     .get("step")                     .or_else(&#124;&#124; value.get("content"))                     .ok_or` | [1320](../../src/normalize.rs#L1320) | receiver-type-required |
| `interactions` | `value                     .get("step")                     .or_else` | [1320](../../src/normalize.rs#L1320) | receiver-type-required |
| `interactions` | `step.get("type").and_then` | [1324](../../src/normalize.rs#L1324) | receiver-type-required |
| `interactions` | `step.get` | [1324](../../src/normalize.rs#L1324), [1329](../../src/normalize.rs#L1329), [1346](../../src/normalize.rs#L1346) | receiver-type-required |
| `interactions` | `Err` | [1325](../../src/normalize.rs#L1325), [1447](../../src/normalize.rs#L1447), [1457](../../src/normalize.rs#L1457), [1469](../../src/normalize.rs#L1469), [1487](../../src/normalize.rs#L1487) | external-constructor-callback-or-unresolved |
| `interactions` | `"step.start has an invalid step".to_owned` | [1325](../../src/normalize.rs#L1325) | receiver-type-required |
| `interactions` | `step.get("text").and_then` | [1329](../../src/normalize.rs#L1329) | receiver-type-required |
| `interactions` | `text.is_empty` | [1330](../../src/normalize.rs#L1330) | receiver-type-required |
| `interactions` | `append_interaction_content` | [1332](../../src/normalize.rs#L1332), [1355](../../src/normalize.rs#L1355), [1365](../../src/normalize.rs#L1365), [1377](../../src/normalize.rs#L1377), [1387](../../src/normalize.rs#L1387) | [provider::normalize::append_interaction_content](../../src/normalize.rs#L2170) |
| `interactions` | `self.push_text` | [1336](../../src/normalize.rs#L1336), [1361](../../src/normalize.rs#L1361) | [provider::normalize::StreamAccumulator::push_text](../../src/normalize.rs#L1836) |
| `interactions` | `text.to_owned` | [1336](../../src/normalize.rs#L1336) | receiver-type-required |
| `interactions` | `self.interaction_steps.insert` | [1338](../../src/normalize.rs#L1338), [1340](../../src/normalize.rs#L1340) | receiver-type-required |
| `interactions` | `step.clone` | [1340](../../src/normalize.rs#L1340) | receiver-type-required |
| `interactions` | `self.calls.entry(index).or_default` | [1343](../../src/normalize.rs#L1343), [1407](../../src/normalize.rs#L1407) | receiver-type-required |
| `interactions` | `self.calls.entry` | [1343](../../src/normalize.rs#L1343), [1407](../../src/normalize.rs#L1407) | receiver-type-required |
| `interactions` | `step.get("arguments").cloned` | [1346](../../src/normalize.rs#L1346) | receiver-type-required |
| `interactions` | `value.get("delta").ok_or` | [1351](../../src/normalize.rs#L1351) | receiver-type-required |
| `interactions` | `delta.get("type").and_then` | [1352](../../src/normalize.rs#L1352) | receiver-type-required |
| `interactions` | `delta.get` | [1352](../../src/normalize.rs#L1352), [1374](../../src/normalize.rs#L1374), [1408](../../src/normalize.rs#L1408), [1412](../../src/normalize.rs#L1412), [1419](../../src/normalize.rs#L1419) | receiver-type-required |
| `interactions` | `delta_string` | [1354](../../src/normalize.rs#L1354), [1364](../../src/normalize.rs#L1364), [1386](../../src/normalize.rs#L1386) | [provider::normalize::delta_string](../../src/normalize.rs#L3144) |
| `interactions` | `self.interaction_steps.entry(index).or_insert_with` | [1356](../../src/normalize.rs#L1356), [1366](../../src/normalize.rs#L1366), [1378](../../src/normalize.rs#L1378), [1388](../../src/normalize.rs#L1388) | receiver-type-required |
| `interactions` | `self.interaction_steps.entry` | [1356](../../src/normalize.rs#L1356), [1366](../../src/normalize.rs#L1366), [1378](../../src/normalize.rs#L1378), [1388](../../src/normalize.rs#L1388) | receiver-type-required |
| `interactions` | `self.push_reasoning` | [1371](../../src/normalize.rs#L1371), [1383](../../src/normalize.rs#L1383), [1393](../../src/normalize.rs#L1393) | [provider::normalize::StreamAccumulator::push_reasoning](../../src/normalize.rs#L1841) |
| `interactions` | `content.get("type").and_then` | [1375](../../src/normalize.rs#L1375) | receiver-type-required |
| `interactions` | `content.get` | [1375](../../src/normalize.rs#L1375) | receiver-type-required |
| `interactions` | `content.clone` | [1381](../../src/normalize.rs#L1381) | receiver-type-required |
| `interactions` | `self                             .interaction_steps                             .entry(index)                             .or_insert_with` | [1398](../../src/normalize.rs#L1398) | receiver-type-required |
| `interactions` | `self                             .interaction_steps                             .entry` | [1398](../../src/normalize.rs#L1398) | receiver-type-required |
| `interactions` | `step.as_object_mut()                             .ok_or("interaction step must be an object")?                             .insert` | [1402](../../src/normalize.rs#L1402) | receiver-type-required |
| `interactions` | `step.as_object_mut()                             .ok_or` | [1402](../../src/normalize.rs#L1402) | receiver-type-required |
| `interactions` | `step.as_object_mut` | [1402](../../src/normalize.rs#L1402) | receiver-type-required |
| `interactions` | `"signature".to_owned` | [1404](../../src/normalize.rs#L1404) | receiver-type-required |
| `interactions` | `Value::String` | [1404](../../src/normalize.rs#L1404) | external-constructor-callback-or-unresolved |
| `interactions` | `delta.get("id").and_then` | [1408](../../src/normalize.rs#L1408) | receiver-type-required |
| `interactions` | `id.to_owned` | [1409](../../src/normalize.rs#L1409) | receiver-type-required |
| `interactions` | `call.name.is_empty` | [1411](../../src/normalize.rs#L1411) | receiver-type-required |
| `interactions` | `delta.get("name").and_then(Value::as_str).map` | [1412](../../src/normalize.rs#L1412) | receiver-type-required |
| `interactions` | `delta.get("name").and_then` | [1412](../../src/normalize.rs#L1412) | receiver-type-required |
| `interactions` | `name.clone` | [1417](../../src/normalize.rs#L1417) | receiver-type-required |
| `interactions` | `call.arguments.push_str` | [1422](../../src/normalize.rs#L1422) | receiver-type-required |
| `interactions` | `call.id.clone` | [1424](../../src/normalize.rs#L1424) | receiver-type-required |
| `interactions` | `piece.clone` | [1426](../../src/normalize.rs#L1426) | receiver-type-required |
| `interactions` | `value.clone` | [1429](../../src/normalize.rs#L1429) | receiver-type-required |
| `interactions` | `self.calls                             .entry(index)                             .or_default()                             .arguments                             .push_str` | [1435](../../src/normalize.rs#L1435) | receiver-type-required |
| `interactions` | `self.calls                             .entry(index)                             .or_default` | [1435](../../src/normalize.rs#L1435) | receiver-type-required |
| `interactions` | `self.calls                             .entry` | [1435](../../src/normalize.rs#L1435) | receiver-type-required |
| `interactions` | `merge_delta_fields` | [1441](../../src/normalize.rs#L1441) | [provider::normalize::merge_delta_fields](../../src/normalize.rs#L2189) |
| `interactions` | `self.interaction_steps                             .entry(index)                             .or_insert_with` | [1442](../../src/normalize.rs#L1442) | receiver-type-required |
| `interactions` | `self.interaction_steps                             .entry` | [1442](../../src/normalize.rs#L1442) | receiver-type-required |
| `interactions` | `"interactions delta lacks type".to_owned` | [1447](../../src/normalize.rs#L1447) | receiver-type-required |
| `interactions` | `self.mark_call_ready` | [1452](../../src/normalize.rs#L1452) | [provider::normalize::StreamAccumulator::mark_call_ready](../../src/normalize.rs#L927) |
| `interactions` | `self.completed_items.insert` | [1453](../../src/normalize.rs#L1453) | receiver-type-required |
| `interactions` | `"duplicate provider terminal".to_owned` | [1457](../../src/normalize.rs#L1457) | receiver-type-required |
| `interactions` | `interaction                     .get("id")                     .and_then(Value::as_str)                     .map(str::to_owned)                     .or` | [1462](../../src/normalize.rs#L1462) | receiver-type-required |
| `interactions` | `interaction                     .get("id")                     .and_then(Value::as_str)                     .map` | [1462](../../src/normalize.rs#L1462) | receiver-type-required |
| `interactions` | `interaction                     .get("id")                     .and_then` | [1462](../../src/normalize.rs#L1462) | receiver-type-required |
| `interactions` | `interaction                     .get` | [1462](../../src/normalize.rs#L1462) | receiver-type-required |
| `interactions` | `self.response_identity.take` | [1466](../../src/normalize.rs#L1466) | receiver-type-required |
| `interactions` | `interaction.get` | [1467](../../src/normalize.rs#L1467), [1473](../../src/normalize.rs#L1473), [1477](../../src/normalize.rs#L1477) | receiver-type-required |
| `interactions` | `steps.is_array` | [1468](../../src/normalize.rs#L1468) | receiver-type-required |
| `interactions` | `"completed interaction steps must be an array".to_owned` | [1469](../../src/normalize.rs#L1469) | receiver-type-required |
| `interactions` | `steps.clone` | [1471](../../src/normalize.rs#L1471) | receiver-type-required |
| `interactions` | `usage_from_any` | [1473](../../src/normalize.rs#L1473) | [provider::normalize::usage_from_any](../../src/normalize.rs#L2974) |
| `interactions` | `interactions_status_outcome` | [1474](../../src/normalize.rs#L1474) | [provider::normalize::interactions_status_outcome](../../src/normalize.rs#L629) |
| `interactions` | `interaction.get("status").and_then` | [1477](../../src/normalize.rs#L1477) | receiver-type-required |
| `interactions` | `self.calls.is_empty` | [1478](../../src/normalize.rs#L1478) | receiver-type-required |
| `interactions` | `self.record_stream_error` | [1485](../../src/normalize.rs#L1485) | [provider::normalize::StreamAccumulator::record_stream_error](../../src/normalize.rs#L1826) |
| `interactions` | `"provider event lacks event_type/type".to_owned` | [1487](../../src/normalize.rs#L1487) | receiver-type-required |
| `interactions` | `Ok` | [1489](../../src/normalize.rs#L1489) | external-constructor-callback-or-unresolved |
| `record_native_search_call` | `dialect.is_some_and` | [1498](../../src/normalize.rs#L1498) | receiver-type-required |
| `record_native_search_call` | `Err` | [1499](../../src/normalize.rs#L1499), [1509](../../src/normalize.rs#L1509) | external-constructor-callback-or-unresolved |
| `record_native_search_call` | `"native client tool search requires OpenAI Responses".into` | [1499](../../src/normalize.rs#L1499) | receiver-type-required |
| `record_native_search_call` | `native_search_call` | [1501](../../src/normalize.rs#L1501) | [provider::normalize::native_search_call](../../src/normalize.rs#L2529) |
| `record_native_search_call` | `serde_json_canonicalizer::to_string(&native.arguments).map_err` | [1503](../../src/normalize.rs#L1503) | receiver-type-required |
| `record_native_search_call` | `serde_json_canonicalizer::to_string` | [1503](../../src/normalize.rs#L1503) | external-constructor-callback-or-unresolved |
| `record_native_search_call` | `e.to_string` | [1503](../../src/normalize.rs#L1503) | receiver-type-required |
| `record_native_search_call` | `self.calls.entry(index).or_default` | [1504](../../src/normalize.rs#L1504) | receiver-type-required |
| `record_native_search_call` | `self.calls.entry` | [1504](../../src/normalize.rs#L1504) | receiver-type-required |
| `record_native_search_call` | `call.id.is_empty` | [1505](../../src/normalize.rs#L1505) | receiver-type-required |
| `record_native_search_call` | `call.name.is_empty` | [1506](../../src/normalize.rs#L1506) | receiver-type-required |
| `record_native_search_call` | `call.arguments.is_empty` | [1507](../../src/normalize.rs#L1507) | receiver-type-required |
| `record_native_search_call` | `"native search call changed identity or arguments".into` | [1509](../../src/normalize.rs#L1509) | receiver-type-required |
| `record_native_search_call` | `Ok` | [1514](../../src/normalize.rs#L1514) | external-constructor-callback-or-unresolved |
| `anthropic` | `value.get("type").and_then` | [1519](../../src/normalize.rs#L1519) | receiver-type-required |
| `anthropic` | `value.get` | [1519](../../src/normalize.rs#L1519), [1521](../../src/normalize.rs#L1521), [1532](../../src/normalize.rs#L1532), [1564](../../src/normalize.rs#L1564), [1623](../../src/normalize.rs#L1623), [1633](../../src/normalize.rs#L1633), [1638](../../src/normalize.rs#L1638) | receiver-type-required |
| `anthropic` | `value.get("message").ok_or` | [1521](../../src/normalize.rs#L1521) | receiver-type-required |
| `anthropic` | `message.get("id").and_then(Value::as_str).map` | [1523](../../src/normalize.rs#L1523) | receiver-type-required |
| `anthropic` | `message.get("id").and_then` | [1523](../../src/normalize.rs#L1523) | receiver-type-required |
| `anthropic` | `message.get` | [1523](../../src/normalize.rs#L1523), [1524](../../src/normalize.rs#L1524) | receiver-type-required |
| `anthropic` | `usage_from_any` | [1524](../../src/normalize.rs#L1524), [1638](../../src/normalize.rs#L1638) | [provider::normalize::usage_from_any](../../src/normalize.rs#L2974) |
| `anthropic` | `message                     .get("input_transformations")                     .filter(&#124;v&#124; v.is_array())                     .cloned` | [1525](../../src/normalize.rs#L1525) | receiver-type-required |
| `anthropic` | `message                     .get("input_transformations")                     .filter` | [1525](../../src/normalize.rs#L1525) | receiver-type-required |
| `anthropic` | `message                     .get` | [1525](../../src/normalize.rs#L1525) | receiver-type-required |
| `anthropic` | `v.is_array` | [1527](../../src/normalize.rs#L1527), [1634](../../src/normalize.rs#L1634) | receiver-type-required |
| `anthropic` | `required_index` | [1531](../../src/normalize.rs#L1531), [1563](../../src/normalize.rs#L1563), [1611](../../src/normalize.rs#L1611) | [provider::normalize::required_index](../../src/normalize.rs#L2399) |
| `anthropic` | `value.get("content_block").ok_or` | [1532](../../src/normalize.rs#L1532) | receiver-type-required |
| `anthropic` | `block.is_object` | [1533](../../src/normalize.rs#L1533) | receiver-type-required |
| `anthropic` | `block.get("type").and_then(Value::as_str).is_none` | [1533](../../src/normalize.rs#L1533) | receiver-type-required |
| `anthropic` | `block.get("type").and_then` | [1533](../../src/normalize.rs#L1533), [1537](../../src/normalize.rs#L1537) | receiver-type-required |
| `anthropic` | `block.get` | [1533](../../src/normalize.rs#L1533), [1537](../../src/normalize.rs#L1537), [1556](../../src/normalize.rs#L1556) | receiver-type-required |
| `anthropic` | `Err` | [1534](../../src/normalize.rs#L1534), [1559](../../src/normalize.rs#L1559), [1592](../../src/normalize.rs#L1592), [1607](../../src/normalize.rs#L1607), [1645](../../src/normalize.rs#L1645) | external-constructor-callback-or-unresolved |
| `anthropic` | `"anthropic content block lacks type".to_owned` | [1534](../../src/normalize.rs#L1534), [1559](../../src/normalize.rs#L1559) | receiver-type-required |
| `anthropic` | `self.anthropic_blocks.insert` | [1536](../../src/normalize.rs#L1536) | receiver-type-required |
| `anthropic` | `block.clone` | [1536](../../src/normalize.rs#L1536) | receiver-type-required |
| `anthropic` | `self.push_text` | [1538](../../src/normalize.rs#L1538), [1569](../../src/normalize.rs#L1569) | [provider::normalize::StreamAccumulator::push_text](../../src/normalize.rs#L1836) |
| `anthropic` | `block                             .get("text")                             .and_then(Value::as_str)                             .unwrap_or("")                             .to_owned` | [1539](../../src/normalize.rs#L1539) | receiver-type-required |
| `anthropic` | `block                             .get("text")                             .and_then(Value::as_str)                             .unwrap_or` | [1539](../../src/normalize.rs#L1539) | receiver-type-required |
| `anthropic` | `block                             .get("text")                             .and_then` | [1539](../../src/normalize.rs#L1539) | receiver-type-required |
| `anthropic` | `block                             .get` | [1539](../../src/normalize.rs#L1539), [1546](../../src/normalize.rs#L1546) | receiver-type-required |
| `anthropic` | `self.push_reasoning` | [1545](../../src/normalize.rs#L1545), [1578](../../src/normalize.rs#L1578) | [provider::normalize::StreamAccumulator::push_reasoning](../../src/normalize.rs#L1841) |
| `anthropic` | `block                             .get("thinking")                             .and_then(Value::as_str)                             .unwrap_or("")                             .to_owned` | [1546](../../src/normalize.rs#L1546) | receiver-type-required |
| `anthropic` | `block                             .get("thinking")                             .and_then(Value::as_str)                             .unwrap_or` | [1546](../../src/normalize.rs#L1546) | receiver-type-required |
| `anthropic` | `block                             .get("thinking")                             .and_then` | [1546](../../src/normalize.rs#L1546) | receiver-type-required |
| `anthropic` | `self.calls.entry(index).or_default` | [1553](../../src/normalize.rs#L1553), [1590](../../src/normalize.rs#L1590) | receiver-type-required |
| `anthropic` | `self.calls.entry` | [1553](../../src/normalize.rs#L1553), [1590](../../src/normalize.rs#L1590) | receiver-type-required |
| `anthropic` | `required_string` | [1554](../../src/normalize.rs#L1554), [1555](../../src/normalize.rs#L1555), [1581](../../src/normalize.rs#L1581) | [provider::normalize::required_string](../../src/normalize.rs#L3152) |
| `anthropic` | `block.get("input").cloned` | [1556](../../src/normalize.rs#L1556) | receiver-type-required |
| `anthropic` | `value.get("delta").ok_or` | [1564](../../src/normalize.rs#L1564), [1623](../../src/normalize.rs#L1623) | receiver-type-required |
| `anthropic` | `delta.get("type").and_then` | [1565](../../src/normalize.rs#L1565) | receiver-type-required |
| `anthropic` | `delta.get` | [1565](../../src/normalize.rs#L1565), [1625](../../src/normalize.rs#L1625), [1628](../../src/normalize.rs#L1628) | receiver-type-required |
| `anthropic` | `delta_string` | [1567](../../src/normalize.rs#L1567), [1572](../../src/normalize.rs#L1572), [1589](../../src/normalize.rs#L1589) | [provider::normalize::delta_string](../../src/normalize.rs#L3144) |
| `anthropic` | `append_string_field` | [1568](../../src/normalize.rs#L1568), [1573](../../src/normalize.rs#L1573), [1582](../../src/normalize.rs#L1582) | [provider::normalize::append_string_field](../../src/normalize.rs#L2141) |
| `anthropic` | `self.anthropic_blocks.get_mut` | [1568](../../src/normalize.rs#L1568), [1574](../../src/normalize.rs#L1574), [1583](../../src/normalize.rs#L1583) | receiver-type-required |
| `anthropic` | `"tool arguments changed after the block stopped".to_owned` | [1592](../../src/normalize.rs#L1592) | receiver-type-required |
| `anthropic` | `call.arguments.push_str` | [1594](../../src/normalize.rs#L1594) | receiver-type-required |
| `anthropic` | `self.frames.push` | [1595](../../src/normalize.rs#L1595) | receiver-type-required |
| `anthropic` | `call.id.clone` | [1596](../../src/normalize.rs#L1596) | receiver-type-required |
| `anthropic` | `(!call.name.is_empty()).then` | [1597](../../src/normalize.rs#L1597) | receiver-type-required |
| `anthropic` | `call.name.is_empty` | [1597](../../src/normalize.rs#L1597) | receiver-type-required |
| `anthropic` | `call.name.clone` | [1597](../../src/normalize.rs#L1597) | receiver-type-required |
| `anthropic` | `merge_delta_fields` | [1601](../../src/normalize.rs#L1601) | [provider::normalize::merge_delta_fields](../../src/normalize.rs#L2189) |
| `anthropic` | `self.anthropic_blocks                             .get_mut(&index)                             .ok_or` | [1602](../../src/normalize.rs#L1602) | receiver-type-required |
| `anthropic` | `self.anthropic_blocks                             .get_mut` | [1602](../../src/normalize.rs#L1602) | receiver-type-required |
| `anthropic` | `"anthropic delta lacks type".to_owned` | [1607](../../src/normalize.rs#L1607) | receiver-type-required |
| `anthropic` | `self.mark_call_ready` | [1612](../../src/normalize.rs#L1612), [1618](../../src/normalize.rs#L1618) | [provider::normalize::StreamAccumulator::mark_call_ready](../../src/normalize.rs#L927) |
| `anthropic` | `self.completed_items.insert` | [1613](../../src/normalize.rs#L1613) | receiver-type-required |
| `anthropic` | `self.calls.keys().copied().collect::<Vec<_>>` | [1616](../../src/normalize.rs#L1616) | receiver-type-required |
| `anthropic` | `self.calls.keys().copied` | [1616](../../src/normalize.rs#L1616) | receiver-type-required |
| `anthropic` | `self.calls.keys` | [1616](../../src/normalize.rs#L1616) | receiver-type-required |
| `anthropic` | `Some` | [1624](../../src/normalize.rs#L1624), [1629](../../src/normalize.rs#L1629), [1636](../../src/normalize.rs#L1636) | external-constructor-callback-or-unresolved |
| `anthropic` | `finish_from_reason` | [1624](../../src/normalize.rs#L1624) | [provider::normalize::finish_from_reason](../../src/normalize.rs#L2422) |
| `anthropic` | `delta.get("stop_reason").and_then` | [1625](../../src/normalize.rs#L1625) | receiver-type-required |
| `anthropic` | `self.calls.is_empty` | [1626](../../src/normalize.rs#L1626) | receiver-type-required |
| `anthropic` | `delta.get("stop_details").filter` | [1628](../../src/normalize.rs#L1628) | receiver-type-required |
| `anthropic` | `value.is_null` | [1628](../../src/normalize.rs#L1628) | receiver-type-required |
| `anthropic` | `details.clone` | [1629](../../src/normalize.rs#L1629) | receiver-type-required |
| `anthropic` | `delta                     .get("input_transformations")                     .or_else(&#124;&#124; value.get("input_transformations"))                     .filter` | [1631](../../src/normalize.rs#L1631) | receiver-type-required |
| `anthropic` | `delta                     .get("input_transformations")                     .or_else` | [1631](../../src/normalize.rs#L1631) | receiver-type-required |
| `anthropic` | `delta                     .get` | [1631](../../src/normalize.rs#L1631) | receiver-type-required |
| `anthropic` | `changes.clone` | [1636](../../src/normalize.rs#L1636) | receiver-type-required |
| `anthropic` | `merge_usage` | [1639](../../src/normalize.rs#L1639) | [provider::normalize::merge_usage](../../src/normalize.rs#L2403) |
| `anthropic` | `self.record_stream_error` | [1643](../../src/normalize.rs#L1643) | [provider::normalize::StreamAccumulator::record_stream_error](../../src/normalize.rs#L1826) |
| `anthropic` | `"provider event lacks type".to_owned` | [1645](../../src/normalize.rs#L1645) | receiver-type-required |
| `anthropic` | `Ok` | [1647](../../src/normalize.rs#L1647) | external-constructor-callback-or-unresolved |
| `chat` | `self             .response_identity             .take()             .or_else` | [1651](../../src/normalize.rs#L1651) | receiver-type-required |
| `chat` | `self             .response_identity             .take` | [1651](../../src/normalize.rs#L1651) | receiver-type-required |
| `chat` | `value.get("id").and_then(Value::as_str).map` | [1654](../../src/normalize.rs#L1654) | receiver-type-required |
| `chat` | `value.get("id").and_then` | [1654](../../src/normalize.rs#L1654) | receiver-type-required |
| `chat` | `value.get` | [1654](../../src/normalize.rs#L1654), [1655](../../src/normalize.rs#L1655), [1669](../../src/normalize.rs#L1669) | receiver-type-required |
| `chat` | `usage_from_any` | [1655](../../src/normalize.rs#L1655), [1669](../../src/normalize.rs#L1669), [1670](../../src/normalize.rs#L1670) | [provider::normalize::usage_from_any](../../src/normalize.rs#L2974) |
| `chat` | `Some` | [1656](../../src/normalize.rs#L1656), [1667](../../src/normalize.rs#L1667), [1668](../../src/normalize.rs#L1668), [1672](../../src/normalize.rs#L1672), [1750](../../src/normalize.rs#L1750) | external-constructor-callback-or-unresolved |
| `chat` | `value             .get("choices")             .and_then(Value::as_array)             .into_iter()             .flatten` | [1658](../../src/normalize.rs#L1658) | receiver-type-required |
| `chat` | `value             .get("choices")             .and_then(Value::as_array)             .into_iter` | [1658](../../src/normalize.rs#L1658) | receiver-type-required |
| `chat` | `value             .get("choices")             .and_then` | [1658](../../src/normalize.rs#L1658) | receiver-type-required |
| `chat` | `value             .get` | [1658](../../src/normalize.rs#L1658) | receiver-type-required |
| `chat` | `choice.get("index").and_then` | [1668](../../src/normalize.rs#L1668) | receiver-type-required |
| `chat` | `choice.get` | [1668](../../src/normalize.rs#L1668), [1670](../../src/normalize.rs#L1670), [1674](../../src/normalize.rs#L1674), [1748](../../src/normalize.rs#L1748) | receiver-type-required |
| `chat` | `usage_from_any(value.get("usage")).is_none` | [1669](../../src/normalize.rs#L1669) | receiver-type-required |
| `chat` | `delta                     .as_object()                     .ok_or` | [1675](../../src/normalize.rs#L1675) | receiver-type-required |
| `chat` | `delta                     .as_object` | [1675](../../src/normalize.rs#L1675) | receiver-type-required |
| `chat` | `self.finish_reason.is_some` | [1678](../../src/normalize.rs#L1678) | receiver-type-required |
| `chat` | `delta_object.values().any` | [1679](../../src/normalize.rs#L1679) | receiver-type-required |
| `chat` | `delta_object.values` | [1679](../../src/normalize.rs#L1679) | receiver-type-required |
| `chat` | `value.is_null` | [1679](../../src/normalize.rs#L1679) | receiver-type-required |
| `chat` | `Err` | [1681](../../src/normalize.rs#L1681) | external-constructor-callback-or-unresolved |
| `chat` | `"chat content follows finish_reason".to_owned` | [1681](../../src/normalize.rs#L1681) | receiver-type-required |
| `chat` | `self.chat_message.insert` | [1690](../../src/normalize.rs#L1690) | receiver-type-required |
| `chat` | `key.clone` | [1690](../../src/normalize.rs#L1690) | receiver-type-required |
| `chat` | `value.clone` | [1690](../../src/normalize.rs#L1690) | receiver-type-required |
| `chat` | `delta.get("content").and_then` | [1692](../../src/normalize.rs#L1692) | receiver-type-required |
| `chat` | `delta.get` | [1692](../../src/normalize.rs#L1692), [1696](../../src/normalize.rs#L1696), [1701](../../src/normalize.rs#L1701) | receiver-type-required |
| `chat` | `append_map_string` | [1693](../../src/normalize.rs#L1693), [1702](../../src/normalize.rs#L1702) | [provider::normalize::append_map_string](../../src/normalize.rs#L2151) |
| `chat` | `self.push_text` | [1694](../../src/normalize.rs#L1694) | [provider::normalize::StreamAccumulator::push_text](../../src/normalize.rs#L1836) |
| `chat` | `text.to_owned` | [1694](../../src/normalize.rs#L1694) | receiver-type-required |
| `chat` | `delta.get("reasoning_content").is_some` | [1696](../../src/normalize.rs#L1696) | receiver-type-required |
| `chat` | `delta.get(reasoning_field).and_then` | [1701](../../src/normalize.rs#L1701) | receiver-type-required |
| `chat` | `self.push_reasoning` | [1703](../../src/normalize.rs#L1703) | [provider::normalize::StreamAccumulator::push_reasoning](../../src/normalize.rs#L1841) |
| `chat` | `reasoning.to_owned` | [1703](../../src/normalize.rs#L1703) | receiver-type-required |
| `chat` | `delta                     .get("tool_calls")                     .and_then(Value::as_array)                     .into_iter()                     .flatten` | [1705](../../src/normalize.rs#L1705) | receiver-type-required |
| `chat` | `delta                     .get("tool_calls")                     .and_then(Value::as_array)                     .into_iter` | [1705](../../src/normalize.rs#L1705) | receiver-type-required |
| `chat` | `delta                     .get("tool_calls")                     .and_then` | [1705](../../src/normalize.rs#L1705) | receiver-type-required |
| `chat` | `delta                     .get` | [1705](../../src/normalize.rs#L1705) | receiver-type-required |
| `chat` | `item.get("index").and_then(Value::as_u64).unwrap_or` | [1711](../../src/normalize.rs#L1711) | receiver-type-required |
| `chat` | `item.get("index").and_then` | [1711](../../src/normalize.rs#L1711) | receiver-type-required |
| `chat` | `item.get` | [1711](../../src/normalize.rs#L1711), [1719](../../src/normalize.rs#L1719), [1722](../../src/normalize.rs#L1722) | receiver-type-required |
| `chat` | `merge_chat_tool_delta` | [1712](../../src/normalize.rs#L1712) | [provider::normalize::merge_chat_tool_delta](../../src/normalize.rs#L2230) |
| `chat` | `self.chat_tool_calls                             .entry(index)                             .or_insert_with` | [1713](../../src/normalize.rs#L1713) | receiver-type-required |
| `chat` | `self.chat_tool_calls                             .entry` | [1713](../../src/normalize.rs#L1713) | receiver-type-required |
| `chat` | `self.calls.entry(index).or_default` | [1718](../../src/normalize.rs#L1718) | receiver-type-required |
| `chat` | `self.calls.entry` | [1718](../../src/normalize.rs#L1718) | receiver-type-required |
| `chat` | `item.get("id").and_then` | [1719](../../src/normalize.rs#L1719) | receiver-type-required |
| `chat` | `id.to_owned` | [1720](../../src/normalize.rs#L1720) | receiver-type-required |
| `chat` | `call.name.is_empty` | [1723](../../src/normalize.rs#L1723) | receiver-type-required |
| `chat` | `function                                 .get("name")                                 .and_then(Value::as_str)                                 .map` | [1724](../../src/normalize.rs#L1724) | receiver-type-required |
| `chat` | `function                                 .get("name")                                 .and_then` | [1724](../../src/normalize.rs#L1724) | receiver-type-required |
| `chat` | `function                                 .get` | [1724](../../src/normalize.rs#L1724) | receiver-type-required |
| `chat` | `name.clone` | [1732](../../src/normalize.rs#L1732) | receiver-type-required |
| `chat` | `function                             .get("arguments")                             .and_then(Value::as_str)                             .unwrap_or("")                             .to_owned` | [1734](../../src/normalize.rs#L1734) | receiver-type-required |
| `chat` | `function                             .get("arguments")                             .and_then(Value::as_str)                             .unwrap_or` | [1734](../../src/normalize.rs#L1734) | receiver-type-required |
| `chat` | `function                             .get("arguments")                             .and_then` | [1734](../../src/normalize.rs#L1734) | receiver-type-required |
| `chat` | `function                             .get` | [1734](../../src/normalize.rs#L1734) | receiver-type-required |
| `chat` | `call.arguments.push_str` | [1739](../../src/normalize.rs#L1739) | receiver-type-required |
| `chat` | `self.frames.push` | [1740](../../src/normalize.rs#L1740) | receiver-type-required |
| `chat` | `call.id.clone` | [1741](../../src/normalize.rs#L1741) | receiver-type-required |
| `chat` | `choice.get("finish_reason").and_then` | [1748](../../src/normalize.rs#L1748) | receiver-type-required |
| `chat` | `finish_from_reason` | [1750](../../src/normalize.rs#L1750) | [provider::normalize::finish_from_reason](../../src/normalize.rs#L2422) |
| `chat` | `self.calls.is_empty` | [1750](../../src/normalize.rs#L1750) | receiver-type-required |
| `chat` | `self.calls.keys().copied().collect::<Vec<_>>` | [1753](../../src/normalize.rs#L1753) | receiver-type-required |
| `chat` | `self.calls.keys().copied` | [1753](../../src/normalize.rs#L1753) | receiver-type-required |
| `chat` | `self.calls.keys` | [1753](../../src/normalize.rs#L1753) | receiver-type-required |
| `chat` | `self.mark_call_ready` | [1755](../../src/normalize.rs#L1755) | [provider::normalize::StreamAccumulator::mark_call_ready](../../src/normalize.rs#L927) |
| `chat` | `Ok` | [1759](../../src/normalize.rs#L1759) | external-constructor-callback-or-unresolved |
| `google` | `self.response_identity.take().or_else` | [1763](../../src/normalize.rs#L1763) | receiver-type-required |
| `google` | `self.response_identity.take` | [1763](../../src/normalize.rs#L1763) | receiver-type-required |
| `google` | `value                 .get("responseId")                 .and_then(Value::as_str)                 .map` | [1764](../../src/normalize.rs#L1764) | receiver-type-required |
| `google` | `value                 .get("responseId")                 .and_then` | [1764](../../src/normalize.rs#L1764) | receiver-type-required |
| `google` | `value                 .get` | [1764](../../src/normalize.rs#L1764), [1773](../../src/normalize.rs#L1773) | receiver-type-required |
| `google` | `usage_from_any` | [1769](../../src/normalize.rs#L1769) | [provider::normalize::usage_from_any](../../src/normalize.rs#L2974) |
| `google` | `value.get` | [1769](../../src/normalize.rs#L1769), [1772](../../src/normalize.rs#L1772), [1779](../../src/normalize.rs#L1779) | receiver-type-required |
| `google` | `Some` | [1770](../../src/normalize.rs#L1770), [1778](../../src/normalize.rs#L1778), [1819](../../src/normalize.rs#L1819) | external-constructor-callback-or-unresolved |
| `google` | `value.get("promptFeedback").is_some` | [1772](../../src/normalize.rs#L1772) | receiver-type-required |
| `google` | `value                 .get("candidates")                 .and_then(Value::as_array)                 .is_none_or` | [1773](../../src/normalize.rs#L1773) | receiver-type-required |
| `google` | `value                 .get("candidates")                 .and_then` | [1773](../../src/normalize.rs#L1773) | receiver-type-required |
| `google` | `value.get("promptFeedback").cloned` | [1779](../../src/normalize.rs#L1779) | receiver-type-required |
| `google` | `Ok` | [1781](../../src/normalize.rs#L1781), [1823](../../src/normalize.rs#L1823) | external-constructor-callback-or-unresolved |
| `google` | `value             .get("candidates")             .and_then(Value::as_array)             .into_iter()             .flatten` | [1783](../../src/normalize.rs#L1783) | receiver-type-required |
| `google` | `value             .get("candidates")             .and_then(Value::as_array)             .into_iter` | [1783](../../src/normalize.rs#L1783) | receiver-type-required |
| `google` | `value             .get("candidates")             .and_then` | [1783](../../src/normalize.rs#L1783) | receiver-type-required |
| `google` | `value             .get` | [1783](../../src/normalize.rs#L1783) | receiver-type-required |
| `google` | `candidate                 .pointer("/content/parts")                 .and_then(Value::as_array)                 .into_iter()                 .flatten` | [1789](../../src/normalize.rs#L1789) | receiver-type-required |
| `google` | `candidate                 .pointer("/content/parts")                 .and_then(Value::as_array)                 .into_iter` | [1789](../../src/normalize.rs#L1789) | receiver-type-required |
| `google` | `candidate                 .pointer("/content/parts")                 .and_then` | [1789](../../src/normalize.rs#L1789) | receiver-type-required |
| `google` | `candidate                 .pointer` | [1789](../../src/normalize.rs#L1789) | receiver-type-required |
| `google` | `self.google_parts.push` | [1795](../../src/normalize.rs#L1795) | receiver-type-required |
| `google` | `part.clone` | [1795](../../src/normalize.rs#L1795) | receiver-type-required |
| `google` | `part.get("text").and_then` | [1796](../../src/normalize.rs#L1796) | receiver-type-required |
| `google` | `part.get` | [1796](../../src/normalize.rs#L1796), [1807](../../src/normalize.rs#L1807) | receiver-type-required |
| `google` | `part                         .get("thought")                         .and_then(Value::as_bool)                         .unwrap_or` | [1797](../../src/normalize.rs#L1797) | receiver-type-required |
| `google` | `part                         .get("thought")                         .and_then` | [1797](../../src/normalize.rs#L1797) | receiver-type-required |
| `google` | `part                         .get` | [1797](../../src/normalize.rs#L1797) | receiver-type-required |
| `google` | `self.push_reasoning` | [1802](../../src/normalize.rs#L1802) | [provider::normalize::StreamAccumulator::push_reasoning](../../src/normalize.rs#L1841) |
| `google` | `text.to_owned` | [1802](../../src/normalize.rs#L1802), [1804](../../src/normalize.rs#L1804) | receiver-type-required |
| `google` | `self.push_text` | [1804](../../src/normalize.rs#L1804) | [provider::normalize::StreamAccumulator::push_text](../../src/normalize.rs#L1836) |
| `google` | `self.calls.len` | [1808](../../src/normalize.rs#L1808) | receiver-type-required |
| `google` | `google_function_call_id` | [1809](../../src/normalize.rs#L1809) | [provider::normalize::google_function_call_id](../../src/normalize.rs#L2839) |
| `google` | `self.calls.entry(index).or_default` | [1810](../../src/normalize.rs#L1810) | receiver-type-required |
| `google` | `self.calls.entry` | [1810](../../src/normalize.rs#L1810) | receiver-type-required |
| `google` | `required_string` | [1812](../../src/normalize.rs#L1812) | [provider::normalize::required_string](../../src/normalize.rs#L3152) |
| `google` | `function.get("args").cloned` | [1813](../../src/normalize.rs#L1813) | receiver-type-required |
| `google` | `function.get` | [1813](../../src/normalize.rs#L1813) | receiver-type-required |
| `google` | `self.mark_call_ready` | [1814](../../src/normalize.rs#L1814) | [provider::normalize::StreamAccumulator::mark_call_ready](../../src/normalize.rs#L927) |
| `google` | `candidate.get("finishReason").and_then` | [1817](../../src/normalize.rs#L1817) | receiver-type-required |
| `google` | `candidate.get` | [1817](../../src/normalize.rs#L1817) | receiver-type-required |
| `google` | `finish_from_reason` | [1819](../../src/normalize.rs#L1819) | [provider::normalize::finish_from_reason](../../src/normalize.rs#L2422) |
| `google` | `self.calls.is_empty` | [1819](../../src/normalize.rs#L1819) | receiver-type-required |
| `record_stream_error` | `Some` | [1827](../../src/normalize.rs#L1827), [1828](../../src/normalize.rs#L1828) | external-constructor-callback-or-unresolved |
| `record_stream_error` | `value.get("error").unwrap_or(value).clone` | [1827](../../src/normalize.rs#L1827) | receiver-type-required |
| `record_stream_error` | `value.get("error").unwrap_or` | [1827](../../src/normalize.rs#L1827) | receiver-type-required |
| `record_stream_error` | `value.get` | [1827](../../src/normalize.rs#L1827) | receiver-type-required |
| `record_stream_error` | `is_context_overflow` | [1828](../../src/normalize.rs#L1828) | [provider::normalize::is_context_overflow](../../src/normalize.rs#L588) |
| `push_text` | `self.text.push_str` | [1837](../../src/normalize.rs#L1837) | receiver-type-required |
| `push_text` | `self.frames.push` | [1838](../../src/normalize.rs#L1838) | receiver-type-required |
| `push_text` | `ProviderFrame::TextDelta` | [1838](../../src/normalize.rs#L1838) | external-constructor-callback-or-unresolved |
| `push_reasoning` | `self.reasoning.push_str` | [1842](../../src/normalize.rs#L1842) | receiver-type-required |
| `push_reasoning` | `self.frames.push` | [1843](../../src/normalize.rs#L1843) | receiver-type-required |
| `push_reasoning` | `ProviderFrame::ReasoningDelta` | [1843](../../src/normalize.rs#L1843) | external-constructor-callback-or-unresolved |
| `finish` | `Err` | [1853](../../src/normalize.rs#L1853), [1867](../../src/normalize.rs#L1867), [1913](../../src/normalize.rs#L1913) | external-constructor-callback-or-unresolved |
| `finish` | `"provider stream ended without terminal".to_owned` | [1853](../../src/normalize.rs#L1853) | receiver-type-required |
| `finish` | `Vec::new` | [1855](../../src/normalize.rs#L1855), [1864](../../src/normalize.rs#L1864) | external-constructor-callback-or-unresolved |
| `finish` | `self.reasoning.is_empty` | [1856](../../src/normalize.rs#L1856) | receiver-type-required |
| `finish` | `content.push` | [1857](../../src/normalize.rs#L1857), [1862](../../src/normalize.rs#L1862) | receiver-type-required |
| `finish` | `ContentBlock::Reasoning` | [1857](../../src/normalize.rs#L1857) | external-constructor-callback-or-unresolved |
| `finish` | `self.reasoning.trim_end().to_owned` | [1858](../../src/normalize.rs#L1858) | receiver-type-required |
| `finish` | `self.reasoning.trim_end` | [1858](../../src/normalize.rs#L1858) | receiver-type-required |
| `finish` | `self.text.is_empty` | [1861](../../src/normalize.rs#L1861) | receiver-type-required |
| `finish` | `ContentBlock::Text` | [1862](../../src/normalize.rs#L1862) | external-constructor-callback-or-unresolved |
| `finish` | `call.id.is_empty` | [1866](../../src/normalize.rs#L1866) | receiver-type-required |
| `finish` | `call.name.is_empty` | [1866](../../src/normalize.rs#L1866) | receiver-type-required |
| `finish` | `"missing tool call identity".to_owned` | [1867](../../src/normalize.rs#L1867) | receiver-type-required |
| `finish` | `resolve_call_arguments_or_sentinel` | [1869](../../src/normalize.rs#L1869) | [provider::normalize::resolve_call_arguments_or_sentinel](../../src/normalize.rs#L897) |
| `finish` | `self.anthropic_blocks.get_mut` | [1870](../../src/normalize.rs#L1870) | receiver-type-required |
| `finish` | `block                     .as_object_mut()                     .ok_or("anthropic content block must be an object")?                     .insert` | [1871](../../src/normalize.rs#L1871) | receiver-type-required |
| `finish` | `block                     .as_object_mut()                     .ok_or` | [1871](../../src/normalize.rs#L1871) | receiver-type-required |
| `finish` | `block                     .as_object_mut` | [1871](../../src/normalize.rs#L1871) | receiver-type-required |
| `finish` | `"input".to_owned` | [1874](../../src/normalize.rs#L1874) | receiver-type-required |
| `finish` | `arguments.clone` | [1874](../../src/normalize.rs#L1874), [1879](../../src/normalize.rs#L1879) | receiver-type-required |
| `finish` | `self.interaction_steps.get_mut` | [1876](../../src/normalize.rs#L1876) | receiver-type-required |
| `finish` | `step.as_object_mut()                     .ok_or("interaction step must be an object")?                     .insert` | [1877](../../src/normalize.rs#L1877) | receiver-type-required |
| `finish` | `step.as_object_mut()                     .ok_or` | [1877](../../src/normalize.rs#L1877) | receiver-type-required |
| `finish` | `step.as_object_mut` | [1877](../../src/normalize.rs#L1877) | receiver-type-required |
| `finish` | `"arguments".to_owned` | [1879](../../src/normalize.rs#L1879), [1886](../../src/normalize.rs#L1886), [1933](../../src/normalize.rs#L1933) | receiver-type-required |
| `finish` | `self.response_items.get_mut` | [1881](../../src/normalize.rs#L1881) | receiver-type-required |
| `finish` | `item                     .as_object_mut()                     .ok_or` | [1882](../../src/normalize.rs#L1882) | receiver-type-required |
| `finish` | `item                     .as_object_mut` | [1882](../../src/normalize.rs#L1882) | receiver-type-required |
| `finish` | `object.insert` | [1885](../../src/normalize.rs#L1885), [1892](../../src/normalize.rs#L1892), [1893](../../src/normalize.rs#L1893), [1922](../../src/normalize.rs#L1922) | receiver-type-required |
| `finish` | `Value::String` | [1887](../../src/normalize.rs#L1887), [1892](../../src/normalize.rs#L1892), [1893](../../src/normalize.rs#L1893), [1922](../../src/normalize.rs#L1922), [1925](../../src/normalize.rs#L1925), [1931](../../src/normalize.rs#L1931), [1934](../../src/normalize.rs#L1934), [1947](../../src/normalize.rs#L1947) | external-constructor-callback-or-unresolved |
| `finish` | `serde_json_canonicalizer::to_string(&arguments)                             .map_err` | [1888](../../src/normalize.rs#L1888) | receiver-type-required |
| `finish` | `serde_json_canonicalizer::to_string` | [1888](../../src/normalize.rs#L1888), [1935](../../src/normalize.rs#L1935) | external-constructor-callback-or-unresolved |
| `finish` | `error.to_string` | [1889](../../src/normalize.rs#L1889), [1936](../../src/normalize.rs#L1936) | receiver-type-required |
| `finish` | `"call_id".to_owned` | [1892](../../src/normalize.rs#L1892) | receiver-type-required |
| `finish` | `call.id.clone` | [1892](../../src/normalize.rs#L1892) | receiver-type-required |
| `finish` | `"name".to_owned` | [1893](../../src/normalize.rs#L1893), [1931](../../src/normalize.rs#L1931) | receiver-type-required |
| `finish` | `call.name.clone` | [1893](../../src/normalize.rs#L1893), [1931](../../src/normalize.rs#L1931) | receiver-type-required |
| `finish` | `tool_calls.push` | [1895](../../src/normalize.rs#L1895) | receiver-type-required |
| `finish` | `self.finish_reason.unwrap_or` | [1901](../../src/normalize.rs#L1901) | receiver-type-required |
| `finish` | `tool_calls.is_empty` | [1902](../../src/normalize.rs#L1902), [1915](../../src/normalize.rs#L1915), [2001](../../src/normalize.rs#L2001) | receiver-type-required |
| `finish` | `std::collections::BTreeSet::new` | [1908](../../src/normalize.rs#L1908) | external-constructor-callback-or-unresolved |
| `finish` | `tool_calls             .iter()             .any` | [1909](../../src/normalize.rs#L1909) | receiver-type-required |
| `finish` | `tool_calls             .iter` | [1909](../../src/normalize.rs#L1909) | receiver-type-required |
| `finish` | `ids.insert` | [1911](../../src/normalize.rs#L1911) | receiver-type-required |
| `finish` | `call.call_id.clone` | [1911](../../src/normalize.rs#L1911), [1922](../../src/normalize.rs#L1922) | receiver-type-required |
| `finish` | `"duplicate tool call identity".to_owned` | [1913](../../src/normalize.rs#L1913) | receiver-type-required |
| `finish` | `native_calls.values_mut().zip` | [1917](../../src/normalize.rs#L1917) | receiver-type-required |
| `finish` | `native_calls.values_mut` | [1917](../../src/normalize.rs#L1917) | receiver-type-required |
| `finish` | `tool_calls.iter` | [1917](../../src/normalize.rs#L1917) | receiver-type-required |
| `finish` | `native                     .as_object_mut()                     .ok_or` | [1918](../../src/normalize.rs#L1918) | receiver-type-required |
| `finish` | `native                     .as_object_mut` | [1918](../../src/normalize.rs#L1918) | receiver-type-required |
| `finish` | `object.remove` | [1921](../../src/normalize.rs#L1921) | receiver-type-required |
| `finish` | `"id".to_owned` | [1922](../../src/normalize.rs#L1922) | receiver-type-required |
| `finish` | `object                     .entry("type".to_owned())                     .or_insert_with` | [1923](../../src/normalize.rs#L1923) | receiver-type-required |
| `finish` | `object                     .entry` | [1923](../../src/normalize.rs#L1923), [1926](../../src/normalize.rs#L1926) | receiver-type-required |
| `finish` | `"type".to_owned` | [1924](../../src/normalize.rs#L1924) | receiver-type-required |
| `finish` | `"function".to_owned` | [1925](../../src/normalize.rs#L1925), [1927](../../src/normalize.rs#L1927) | receiver-type-required |
| `finish` | `object                     .entry("function".to_owned())                     .or_insert_with(&#124;&#124; serde_json::json!({}))                     .as_object_mut()                     .ok_or` | [1926](../../src/normalize.rs#L1926) | receiver-type-required |
| `finish` | `object                     .entry("function".to_owned())                     .or_insert_with(&#124;&#124; serde_json::json!({}))                     .as_object_mut` | [1926](../../src/normalize.rs#L1926) | receiver-type-required |
| `finish` | `object                     .entry("function".to_owned())                     .or_insert_with` | [1926](../../src/normalize.rs#L1926) | receiver-type-required |
| `finish` | `function.insert` | [1931](../../src/normalize.rs#L1931), [1932](../../src/normalize.rs#L1932) | receiver-type-required |
| `finish` | `serde_json_canonicalizer::to_string(&call.arguments)                             .map_err` | [1935](../../src/normalize.rs#L1935) | receiver-type-required |
| `finish` | `self.chat_message.insert` | [1940](../../src/normalize.rs#L1940) | receiver-type-required |
| `finish` | `"tool_calls".to_owned` | [1941](../../src/normalize.rs#L1941) | receiver-type-required |
| `finish` | `Value::Array` | [1942](../../src/normalize.rs#L1942), [1954](../../src/normalize.rs#L1954), [1957](../../src/normalize.rs#L1957), [1960](../../src/normalize.rs#L1960) | external-constructor-callback-or-unresolved |
| `finish` | `native_calls.into_values().collect` | [1942](../../src/normalize.rs#L1942) | receiver-type-required |
| `finish` | `native_calls.into_values` | [1942](../../src/normalize.rs#L1942) | receiver-type-required |
| `finish` | `self.chat_message.contains_key` | [1945](../../src/normalize.rs#L1945) | receiver-type-required |
| `finish` | `self.chat_message                 .insert` | [1946](../../src/normalize.rs#L1946) | receiver-type-required |
| `finish` | `"role".to_owned` | [1947](../../src/normalize.rs#L1947) | receiver-type-required |
| `finish` | `"assistant".to_owned` | [1947](../../src/normalize.rs#L1947) | receiver-type-required |
| `finish` | `self             .terminal_fragments             .take()             .unwrap_or_else` | [1949](../../src/normalize.rs#L1949) | receiver-type-required |
| `finish` | `self             .terminal_fragments             .take` | [1949](../../src/normalize.rs#L1949) | receiver-type-required |
| `finish` | `self.response_items.is_empty` | [1953](../../src/normalize.rs#L1953) | receiver-type-required |
| `finish` | `self.response_items.into_values().collect` | [1954](../../src/normalize.rs#L1954) | receiver-type-required |
| `finish` | `self.response_items.into_values` | [1954](../../src/normalize.rs#L1954) | receiver-type-required |
| `finish` | `self.anthropic_blocks.is_empty` | [1956](../../src/normalize.rs#L1956) | receiver-type-required |
| `finish` | `self.anthropic_blocks.into_values().collect` | [1957](../../src/normalize.rs#L1957) | receiver-type-required |
| `finish` | `self.anthropic_blocks.into_values` | [1957](../../src/normalize.rs#L1957) | receiver-type-required |
| `finish` | `self.interaction_steps.is_empty` | [1959](../../src/normalize.rs#L1959) | receiver-type-required |
| `finish` | `self.interaction_steps.into_values().collect` | [1960](../../src/normalize.rs#L1960) | receiver-type-required |
| `finish` | `self.interaction_steps.into_values` | [1960](../../src/normalize.rs#L1960) | receiver-type-required |
| `finish` | `self.chat_message.is_empty` | [1962](../../src/normalize.rs#L1962) | receiver-type-required |
| `finish` | `Value::Object` | [1963](../../src/normalize.rs#L1963) | external-constructor-callback-or-unresolved |
| `finish` | `self.google_parts.is_empty` | [1965](../../src/normalize.rs#L1965) | receiver-type-required |
| `finish` | `sealed_from_normalized` | [1969](../../src/normalize.rs#L1969) | [provider::normalize::sealed_from_normalized](../../src/normalize.rs#L2031) |
| `finish` | `complete_responses_fragments` | [1972](../../src/normalize.rs#L1972) | [provider::normalize::complete_responses_fragments](../../src/normalize.rs#L2091) |
| `finish` | `content                 .iter()                 .any` | [1979](../../src/normalize.rs#L1979) | receiver-type-required |
| `finish` | `content                 .iter` | [1979](../../src/normalize.rs#L1979) | receiver-type-required |
| `finish` | `normalize_responses` | [1983](../../src/normalize.rs#L1983) | [provider::normalize::normalize_responses](../../src/normalize.rs#L2552) |
| `finish` | `content.extend` | [1989](../../src/normalize.rs#L1989) | receiver-type-required |
| `finish` | `terminal_output                     .content                     .into_iter()                     .filter` | [1990](../../src/normalize.rs#L1990) | receiver-type-required |
| `finish` | `terminal_output                     .content                     .into_iter` | [1990](../../src/normalize.rs#L1990) | receiver-type-required |
| `finish` | `content             .iter()             .any` | [1996](../../src/normalize.rs#L1996) | receiver-type-required |
| `finish` | `content             .iter` | [1996](../../src/normalize.rs#L1996) | receiver-type-required |
| `finish` | `self.refusal_text.is_empty` | [2000](../../src/normalize.rs#L2000) | receiver-type-required |
| `finish` | `self.stop_details.get_or_insert_with` | [2007](../../src/normalize.rs#L2007) | receiver-type-required |
| `finish` | `Ok` | [2011](../../src/normalize.rs#L2011) | external-constructor-callback-or-unresolved |
| `finish` | `bytes.to_vec` | [2025](../../src/normalize.rs#L2025) | receiver-type-required |
| `sealed_from_normalized` | `content.iter().filter_map` | [2037](../../src/normalize.rs#L2037), [2041](../../src/normalize.rs#L2041) | receiver-type-required |
| `sealed_from_normalized` | `content.iter` | [2037](../../src/normalize.rs#L2037), [2041](../../src/normalize.rs#L2041) | receiver-type-required |
| `sealed_from_normalized` | `Some` | [2038](../../src/normalize.rs#L2038), [2042](../../src/normalize.rs#L2042), [2046](../../src/normalize.rs#L2046) | external-constructor-callback-or-unresolved |
| `sealed_from_normalized` | `text.as_str` | [2038](../../src/normalize.rs#L2038), [2042](../../src/normalize.rs#L2042) | receiver-type-required |
| `sealed_from_normalized` | `Value::Array` | [2046](../../src/normalize.rs#L2046), [2053](../../src/normalize.rs#L2053), [2060](../../src/normalize.rs#L2060), [2081](../../src/normalize.rs#L2081) | external-constructor-callback-or-unresolved |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"reasoning_text"}],"type":"reasoning"}))                 .chain(text_parts.map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"output_text"}],"role":"assistant","type":"message"})))                 .chain(calls.iter().map(&#124;call&#124; serde_json::json!({"arguments":serde_json_canonicalizer::to_string(&call.arguments).expect("validated I-JSON"),"call_id":call.call_id,"name":call.name,"type":"function_call"})))                 .collect` | [2047](../../src/normalize.rs#L2047) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"reasoning_text"}],"type":"reasoning"}))                 .chain(text_parts.map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"output_text"}],"role":"assistant","type":"message"})))                 .chain` | [2047](../../src/normalize.rs#L2047) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"reasoning_text"}],"type":"reasoning"}))                 .chain` | [2047](../../src/normalize.rs#L2047) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map` | [2047](../../src/normalize.rs#L2047), [2054](../../src/normalize.rs#L2054), [2061](../../src/normalize.rs#L2061), [2082](../../src/normalize.rs#L2082) | receiver-type-required |
| `sealed_from_normalized` | `text_parts.map` | [2049](../../src/normalize.rs#L2049), [2056](../../src/normalize.rs#L2056), [2063](../../src/normalize.rs#L2063), [2084](../../src/normalize.rs#L2084) | receiver-type-required |
| `sealed_from_normalized` | `calls.iter().map` | [2050](../../src/normalize.rs#L2050), [2057](../../src/normalize.rs#L2057), [2064](../../src/normalize.rs#L2064), [2085](../../src/normalize.rs#L2085) | receiver-type-required |
| `sealed_from_normalized` | `calls.iter` | [2050](../../src/normalize.rs#L2050), [2057](../../src/normalize.rs#L2057), [2064](../../src/normalize.rs#L2064), [2085](../../src/normalize.rs#L2085) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"summary":[{"text":text,"type":"summary_text"}],"type":"reasoning"}))                 .chain(text_parts.map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"output_text"}],"role":"assistant","type":"message"})))                 .chain(calls.iter().map(&#124;call&#124; serde_json::json!({"arguments":serde_json_canonicalizer::to_string(&call.arguments).expect("validated I-JSON"),"call_id":call.call_id,"name":call.name,"type":"function_call"})))                 .collect` | [2054](../../src/normalize.rs#L2054) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"summary":[{"text":text,"type":"summary_text"}],"type":"reasoning"}))                 .chain(text_parts.map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"output_text"}],"role":"assistant","type":"message"})))                 .chain` | [2054](../../src/normalize.rs#L2054) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"summary":[{"text":text,"type":"summary_text"}],"type":"reasoning"}))                 .chain` | [2054](../../src/normalize.rs#L2054) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"thinking":text,"type":"thinking"}))                 .chain(text_parts.map(&#124;text&#124; serde_json::json!({"text":text,"type":"text"})))                 .chain(calls.iter().map(&#124;call&#124; serde_json::json!({"id":call.call_id,"input":call.arguments,"name":call.name,"type":"tool_use"})))                 .collect` | [2061](../../src/normalize.rs#L2061) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"thinking":text,"type":"thinking"}))                 .chain(text_parts.map(&#124;text&#124; serde_json::json!({"text":text,"type":"text"})))                 .chain` | [2061](../../src/normalize.rs#L2061) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"thinking":text,"type":"thinking"}))                 .chain` | [2061](../../src/normalize.rs#L2061) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"summary":[{"text":text,"type":"text"}],"type":"thought"}))                 .chain(text_parts.map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"text"}],"type":"model_output"})))                 .chain(calls.iter().map(&#124;call&#124; serde_json::json!({"arguments":call.arguments,"id":call.call_id,"name":call.name,"type":"function_call"})))                 .collect` | [2082](../../src/normalize.rs#L2082) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"summary":[{"text":text,"type":"text"}],"type":"thought"}))                 .chain(text_parts.map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"text"}],"type":"model_output"})))                 .chain` | [2082](../../src/normalize.rs#L2082) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"summary":[{"text":text,"type":"text"}],"type":"thought"}))                 .chain` | [2082](../../src/normalize.rs#L2082) | receiver-type-required |
| `complete_responses_fragments` | `fragments         .iter()         .any` | [2100](../../src/normalize.rs#L2100), [2103](../../src/normalize.rs#L2103) | receiver-type-required |
| `complete_responses_fragments` | `fragments         .iter` | [2100](../../src/normalize.rs#L2100), [2103](../../src/normalize.rs#L2103), [2106](../../src/normalize.rs#L2106) | receiver-type-required |
| `complete_responses_fragments` | `item.get("type").and_then` | [2102](../../src/normalize.rs#L2102), [2105](../../src/normalize.rs#L2105), [2123](../../src/normalize.rs#L2123) | receiver-type-required |
| `complete_responses_fragments` | `item.get` | [2102](../../src/normalize.rs#L2102), [2105](../../src/normalize.rs#L2105), [2114](../../src/normalize.rs#L2114), [2123](../../src/normalize.rs#L2123) | receiver-type-required |
| `complete_responses_fragments` | `Some` | [2102](../../src/normalize.rs#L2102), [2105](../../src/normalize.rs#L2105) | external-constructor-callback-or-unresolved |
| `complete_responses_fragments` | `fragments         .iter()         .filter(&#124;item&#124; {             matches!(                 item.get("type").and_then(Value::as_str),                 Some("function_call" &#124; "tool_search_call")             )         })         .filter_map(&#124;item&#124; item.get("call_id").and_then(Value::as_str))         .collect::<std::collections::BTreeSet<_>>` | [2106](../../src/normalize.rs#L2106) | receiver-type-required |
| `complete_responses_fragments` | `fragments         .iter()         .filter(&#124;item&#124; {             matches!(                 item.get("type").and_then(Value::as_str),                 Some("function_call" &#124; "tool_search_call")             )         })         .filter_map` | [2106](../../src/normalize.rs#L2106) | receiver-type-required |
| `complete_responses_fragments` | `fragments         .iter()         .filter` | [2106](../../src/normalize.rs#L2106) | receiver-type-required |
| `complete_responses_fragments` | `item.get("call_id").and_then` | [2114](../../src/normalize.rs#L2114) | receiver-type-required |
| `complete_responses_fragments` | `sealed_from_normalized` | [2117](../../src/normalize.rs#L2117) | [provider::normalize::sealed_from_normalized](../../src/normalize.rs#L2031) |
| `complete_responses_fragments` | `Vec::new` | [2121](../../src/normalize.rs#L2121) | external-constructor-callback-or-unresolved |
| `complete_responses_fragments` | `missing.push` | [2124](../../src/normalize.rs#L2124), [2125](../../src/normalize.rs#L2125), [2132](../../src/normalize.rs#L2132) | receiver-type-required |
| `complete_responses_fragments` | `item                     .get("call_id")                     .and_then(Value::as_str)                     .is_some_and` | [2127](../../src/normalize.rs#L2127) | receiver-type-required |
| `complete_responses_fragments` | `item                     .get("call_id")                     .and_then` | [2127](../../src/normalize.rs#L2127) | receiver-type-required |
| `complete_responses_fragments` | `item                     .get` | [2127](../../src/normalize.rs#L2127) | receiver-type-required |
| `complete_responses_fragments` | `call_ids.contains` | [2130](../../src/normalize.rs#L2130) | receiver-type-required |
| `complete_responses_fragments` | `missing.append` | [2137](../../src/normalize.rs#L2137) | receiver-type-required |
| `complete_responses_fragments` | `Value::Array` | [2138](../../src/normalize.rs#L2138) | external-constructor-callback-or-unresolved |
| `append_string_field` | `Ok` | [2143](../../src/normalize.rs#L2143) | external-constructor-callback-or-unresolved |
| `append_string_field` | `value         .as_object_mut()         .ok_or_else` | [2145](../../src/normalize.rs#L2145) | receiver-type-required |
| `append_string_field` | `value         .as_object_mut` | [2145](../../src/normalize.rs#L2145) | receiver-type-required |
| `append_string_field` | `"provider native fragment must be an object".to_owned` | [2147](../../src/normalize.rs#L2147) | receiver-type-required |
| `append_string_field` | `append_map_string` | [2148](../../src/normalize.rs#L2148) | [provider::normalize::append_map_string](../../src/normalize.rs#L2151) |
| `append_map_string` | `object.get_mut` | [2156](../../src/normalize.rs#L2156) | receiver-type-required |
| `append_map_string` | `value.push_str` | [2157](../../src/normalize.rs#L2157) | receiver-type-required |
| `append_map_string` | `Err` | [2159](../../src/normalize.rs#L2159) | external-constructor-callback-or-unresolved |
| `append_map_string` | `object.insert` | [2164](../../src/normalize.rs#L2164) | receiver-type-required |
| `append_map_string` | `field.to_owned` | [2164](../../src/normalize.rs#L2164) | receiver-type-required |
| `append_map_string` | `Value::String` | [2164](../../src/normalize.rs#L2164) | external-constructor-callback-or-unresolved |
| `append_map_string` | `piece.to_owned` | [2164](../../src/normalize.rs#L2164) | receiver-type-required |
| `append_map_string` | `Ok` | [2167](../../src/normalize.rs#L2167) | external-constructor-callback-or-unresolved |
| `append_interaction_content` | `step         .as_object_mut()         .ok_or_else` | [2171](../../src/normalize.rs#L2171) | receiver-type-required |
| `append_interaction_content` | `step         .as_object_mut` | [2171](../../src/normalize.rs#L2171) | receiver-type-required |
| `append_interaction_content` | `"interaction step must be an object".to_owned` | [2173](../../src/normalize.rs#L2173) | receiver-type-required |
| `append_interaction_content` | `object.get("type").and_then` | [2174](../../src/normalize.rs#L2174) | receiver-type-required |
| `append_interaction_content` | `object.get` | [2174](../../src/normalize.rs#L2174) | receiver-type-required |
| `append_interaction_content` | `Some` | [2174](../../src/normalize.rs#L2174) | external-constructor-callback-or-unresolved |
| `append_interaction_content` | `object         .entry(field.to_owned())         .or_insert_with` | [2179](../../src/normalize.rs#L2179) | receiver-type-required |
| `append_interaction_content` | `object         .entry` | [2179](../../src/normalize.rs#L2179) | receiver-type-required |
| `append_interaction_content` | `field.to_owned` | [2180](../../src/normalize.rs#L2180) | receiver-type-required |
| `append_interaction_content` | `Value::Array` | [2181](../../src/normalize.rs#L2181) | external-constructor-callback-or-unresolved |
| `append_interaction_content` | `Vec::new` | [2181](../../src/normalize.rs#L2181) | external-constructor-callback-or-unresolved |
| `append_interaction_content` | `parts.push` | [2183](../../src/normalize.rs#L2183) | receiver-type-required |
| `append_interaction_content` | `Err` | [2184](../../src/normalize.rs#L2184) | external-constructor-callback-or-unresolved |
| `append_interaction_content` | `Ok` | [2186](../../src/normalize.rs#L2186) | external-constructor-callback-or-unresolved |
| `merge_delta_fields` | `target         .as_object_mut()         .ok_or_else` | [2190](../../src/normalize.rs#L2190) | receiver-type-required |
| `merge_delta_fields` | `target         .as_object_mut` | [2190](../../src/normalize.rs#L2190) | receiver-type-required |
| `merge_delta_fields` | `"provider native fragment must be an object".to_owned` | [2192](../../src/normalize.rs#L2192) | receiver-type-required |
| `merge_delta_fields` | `delta         .as_object()         .ok_or_else` | [2193](../../src/normalize.rs#L2193) | receiver-type-required |
| `merge_delta_fields` | `delta         .as_object` | [2193](../../src/normalize.rs#L2193) | receiver-type-required |
| `merge_delta_fields` | `"provider delta must be an object".to_owned` | [2195](../../src/normalize.rs#L2195) | receiver-type-required |
| `merge_delta_fields` | `target.get_mut` | [2200](../../src/normalize.rs#L2200) | receiver-type-required |
| `merge_delta_fields` | `existing.push_str` | [2201](../../src/normalize.rs#L2201) | receiver-type-required |
| `merge_delta_fields` | `merge_object_delta` | [2203](../../src/normalize.rs#L2203) | [provider::normalize::merge_object_delta](../../src/normalize.rs#L2213) |
| `merge_delta_fields` | `target.insert` | [2206](../../src/normalize.rs#L2206) | receiver-type-required |
| `merge_delta_fields` | `key.clone` | [2206](../../src/normalize.rs#L2206) | receiver-type-required |
| `merge_delta_fields` | `value.clone` | [2206](../../src/normalize.rs#L2206) | receiver-type-required |
| `merge_delta_fields` | `Ok` | [2210](../../src/normalize.rs#L2210) | external-constructor-callback-or-unresolved |
| `merge_object_delta` | `target.get_mut` | [2218](../../src/normalize.rs#L2218) | receiver-type-required |
| `merge_object_delta` | `existing.push_str` | [2219](../../src/normalize.rs#L2219) | receiver-type-required |
| `merge_object_delta` | `merge_object_delta` | [2221](../../src/normalize.rs#L2221) | [provider::normalize::merge_object_delta](../../src/normalize.rs#L2213) |
| `merge_object_delta` | `target.insert` | [2224](../../src/normalize.rs#L2224) | receiver-type-required |
| `merge_object_delta` | `key.clone` | [2224](../../src/normalize.rs#L2224) | receiver-type-required |
| `merge_object_delta` | `value.clone` | [2224](../../src/normalize.rs#L2224) | receiver-type-required |
| `merge_chat_tool_delta` | `target         .as_object_mut()         .ok_or_else` | [2231](../../src/normalize.rs#L2231) | receiver-type-required |
| `merge_chat_tool_delta` | `target         .as_object_mut` | [2231](../../src/normalize.rs#L2231) | receiver-type-required |
| `merge_chat_tool_delta` | `"chat tool call must be an object".to_owned` | [2233](../../src/normalize.rs#L2233) | receiver-type-required |
| `merge_chat_tool_delta` | `item         .as_object()         .ok_or_else` | [2234](../../src/normalize.rs#L2234) | receiver-type-required |
| `merge_chat_tool_delta` | `item         .as_object` | [2234](../../src/normalize.rs#L2234) | receiver-type-required |
| `merge_chat_tool_delta` | `"chat tool call delta must be an object".to_owned` | [2236](../../src/normalize.rs#L2236) | receiver-type-required |
| `merge_chat_tool_delta` | `value                 .as_object()                 .ok_or_else` | [2242](../../src/normalize.rs#L2242) | receiver-type-required |
| `merge_chat_tool_delta` | `value                 .as_object` | [2242](../../src/normalize.rs#L2242) | receiver-type-required |
| `merge_chat_tool_delta` | `"chat tool call function must be an object".to_owned` | [2244](../../src/normalize.rs#L2244), [2249](../../src/normalize.rs#L2249) | receiver-type-required |
| `merge_chat_tool_delta` | `target                 .entry(key.clone())                 .or_insert_with(&#124;&#124; serde_json::json!({}))                 .as_object_mut()                 .ok_or_else` | [2245](../../src/normalize.rs#L2245) | receiver-type-required |
| `merge_chat_tool_delta` | `target                 .entry(key.clone())                 .or_insert_with(&#124;&#124; serde_json::json!({}))                 .as_object_mut` | [2245](../../src/normalize.rs#L2245) | receiver-type-required |
| `merge_chat_tool_delta` | `target                 .entry(key.clone())                 .or_insert_with` | [2245](../../src/normalize.rs#L2245) | receiver-type-required |
| `merge_chat_tool_delta` | `target                 .entry` | [2245](../../src/normalize.rs#L2245) | receiver-type-required |
| `merge_chat_tool_delta` | `key.clone` | [2246](../../src/normalize.rs#L2246), [2261](../../src/normalize.rs#L2261) | receiver-type-required |
| `merge_chat_tool_delta` | `value                         .as_str()                         .ok_or_else` | [2252](../../src/normalize.rs#L2252) | receiver-type-required |
| `merge_chat_tool_delta` | `value                         .as_str` | [2252](../../src/normalize.rs#L2252) | receiver-type-required |
| `merge_chat_tool_delta` | `"chat tool arguments delta must be a string".to_owned` | [2254](../../src/normalize.rs#L2254) | receiver-type-required |
| `merge_chat_tool_delta` | `append_map_string` | [2255](../../src/normalize.rs#L2255) | [provider::normalize::append_map_string](../../src/normalize.rs#L2151) |
| `merge_chat_tool_delta` | `native.insert` | [2257](../../src/normalize.rs#L2257) | receiver-type-required |
| `merge_chat_tool_delta` | `field.clone` | [2257](../../src/normalize.rs#L2257) | receiver-type-required |
| `merge_chat_tool_delta` | `value.clone` | [2257](../../src/normalize.rs#L2257), [2261](../../src/normalize.rs#L2261) | receiver-type-required |
| `merge_chat_tool_delta` | `target.insert` | [2261](../../src/normalize.rs#L2261) | receiver-type-required |
| `merge_chat_tool_delta` | `Ok` | [2264](../../src/normalize.rs#L2264) | external-constructor-callback-or-unresolved |
| `upsert_response_part` | `optional_usize(event, "output_index")?.unwrap_or` | [2272](../../src/normalize.rs#L2272) | receiver-type-required |
| `upsert_response_part` | `optional_usize` | [2272](../../src/normalize.rs#L2272), [2273](../../src/normalize.rs#L2273) | [provider::normalize::optional_usize](../../src/normalize.rs#L2388) |
| `upsert_response_part` | `optional_usize(event, "content_index")?.unwrap_or` | [2273](../../src/normalize.rs#L2273) | receiver-type-required |
| `upsert_response_part` | `items         .entry(output_index)         .or_insert_with` | [2274](../../src/normalize.rs#L2274) | receiver-type-required |
| `upsert_response_part` | `items         .entry` | [2274](../../src/normalize.rs#L2274) | receiver-type-required |
| `upsert_response_part` | `item         .as_object_mut()         .ok_or_else(&#124;&#124; "Responses output item must be an object".to_owned())?         .entry("content".to_owned())         .or_insert_with(&#124;&#124; Value::Array(Vec::new()))         .as_array_mut()         .ok_or_else` | [2277](../../src/normalize.rs#L2277) | receiver-type-required |
| `upsert_response_part` | `item         .as_object_mut()         .ok_or_else(&#124;&#124; "Responses output item must be an object".to_owned())?         .entry("content".to_owned())         .or_insert_with(&#124;&#124; Value::Array(Vec::new()))         .as_array_mut` | [2277](../../src/normalize.rs#L2277) | receiver-type-required |
| `upsert_response_part` | `item         .as_object_mut()         .ok_or_else(&#124;&#124; "Responses output item must be an object".to_owned())?         .entry("content".to_owned())         .or_insert_with` | [2277](../../src/normalize.rs#L2277) | receiver-type-required |
| `upsert_response_part` | `item         .as_object_mut()         .ok_or_else(&#124;&#124; "Responses output item must be an object".to_owned())?         .entry` | [2277](../../src/normalize.rs#L2277) | receiver-type-required |
| `upsert_response_part` | `item         .as_object_mut()         .ok_or_else` | [2277](../../src/normalize.rs#L2277) | receiver-type-required |
| `upsert_response_part` | `item         .as_object_mut` | [2277](../../src/normalize.rs#L2277) | receiver-type-required |
| `upsert_response_part` | `"Responses output item must be an object".to_owned` | [2279](../../src/normalize.rs#L2279) | receiver-type-required |
| `upsert_response_part` | `"content".to_owned` | [2280](../../src/normalize.rs#L2280) | receiver-type-required |
| `upsert_response_part` | `Value::Array` | [2281](../../src/normalize.rs#L2281) | external-constructor-callback-or-unresolved |
| `upsert_response_part` | `Vec::new` | [2281](../../src/normalize.rs#L2281) | external-constructor-callback-or-unresolved |
| `upsert_response_part` | `"Responses message content must be an array".to_owned` | [2283](../../src/normalize.rs#L2283) | receiver-type-required |
| `upsert_response_part` | `content_index.cmp` | [2284](../../src/normalize.rs#L2284) | receiver-type-required |
| `upsert_response_part` | `content.len` | [2284](../../src/normalize.rs#L2284) | receiver-type-required |
| `upsert_response_part` | `content.push` | [2286](../../src/normalize.rs#L2286) | receiver-type-required |
| `upsert_response_part` | `Err` | [2288](../../src/normalize.rs#L2288) | external-constructor-callback-or-unresolved |
| `upsert_response_part` | `"Responses content part index is not contiguous".to_owned` | [2288](../../src/normalize.rs#L2288) | receiver-type-required |
| `upsert_response_part` | `Ok` | [2291](../../src/normalize.rs#L2291) | external-constructor-callback-or-unresolved |
| `append_response_part_text` | `append_response_part_field` | [2300](../../src/normalize.rs#L2300) | [provider::normalize::append_response_part_field](../../src/normalize.rs#L2311) |
| `append_response_part_refusal` | `append_response_part_field` | [2308](../../src/normalize.rs#L2308) | [provider::normalize::append_response_part_field](../../src/normalize.rs#L2311) |
| `append_response_part_refusal` | `Some` | [2308](../../src/normalize.rs#L2308) | external-constructor-callback-or-unresolved |
| `append_response_part_field` | `event.get("output_index").and_then` | [2319](../../src/normalize.rs#L2319) | receiver-type-required |
| `append_response_part_field` | `event.get` | [2319](../../src/normalize.rs#L2319), [2320](../../src/normalize.rs#L2320) | receiver-type-required |
| `append_response_part_field` | `event.get("content_index").and_then` | [2320](../../src/normalize.rs#L2320) | receiver-type-required |
| `append_response_part_field` | `Ok` | [2322](../../src/normalize.rs#L2322), [2325](../../src/normalize.rs#L2325), [2328](../../src/normalize.rs#L2328), [2331](../../src/normalize.rs#L2331) | external-constructor-callback-or-unresolved |
| `append_response_part_field` | `items.get_mut` | [2324](../../src/normalize.rs#L2324) | receiver-type-required |
| `append_response_part_field` | `item.get_mut(field).and_then` | [2327](../../src/normalize.rs#L2327) | receiver-type-required |
| `append_response_part_field` | `item.get_mut` | [2327](../../src/normalize.rs#L2327) | receiver-type-required |
| `append_response_part_field` | `parts.get_mut` | [2330](../../src/normalize.rs#L2330) | receiver-type-required |
| `append_response_part_field` | `part.get(key).is_some` | [2334](../../src/normalize.rs#L2334) | receiver-type-required |
| `append_response_part_field` | `part.get` | [2334](../../src/normalize.rs#L2334), [2335](../../src/normalize.rs#L2335) | receiver-type-required |
| `append_response_part_field` | `part.get("text").is_some` | [2335](../../src/normalize.rs#L2335) | receiver-type-required |
| `append_response_part_field` | `append_string_field` | [2339](../../src/normalize.rs#L2339) | [provider::normalize::append_string_field](../../src/normalize.rs#L2141) |
| `append_response_part_field` | `Some` | [2339](../../src/normalize.rs#L2339) | external-constructor-callback-or-unresolved |
| `is_google_trailing_metadata` | `value.get("promptFeedback").is_none` | [2343](../../src/normalize.rs#L2343) | receiver-type-required |
| `is_google_trailing_metadata` | `value.get` | [2343](../../src/normalize.rs#L2343) | receiver-type-required |
| `is_google_trailing_metadata` | `value             .get("candidates")             .and_then(Value::as_array)             .is_none_or` | [2344](../../src/normalize.rs#L2344) | receiver-type-required |
| `is_google_trailing_metadata` | `value             .get("candidates")             .and_then` | [2344](../../src/normalize.rs#L2344) | receiver-type-required |
| `is_google_trailing_metadata` | `value             .get` | [2344](../../src/normalize.rs#L2344) | receiver-type-required |
| `is_google_trailing_metadata` | `candidates.iter().all` | [2348](../../src/normalize.rs#L2348) | receiver-type-required |
| `is_google_trailing_metadata` | `candidates.iter` | [2348](../../src/normalize.rs#L2348) | receiver-type-required |
| `is_google_trailing_metadata` | `candidate.get("finishReason").is_none` | [2349](../../src/normalize.rs#L2349) | receiver-type-required |
| `is_google_trailing_metadata` | `candidate.get` | [2349](../../src/normalize.rs#L2349) | receiver-type-required |
| `is_google_trailing_metadata` | `candidate                             .pointer("/content/parts")                             .and_then(Value::as_array)                             .is_none_or` | [2350](../../src/normalize.rs#L2350) | receiver-type-required |
| `is_google_trailing_metadata` | `candidate                             .pointer("/content/parts")                             .and_then` | [2350](../../src/normalize.rs#L2350) | receiver-type-required |
| `is_google_trailing_metadata` | `candidate                             .pointer` | [2350](../../src/normalize.rs#L2350) | receiver-type-required |
| `message_part_refusal` | `(part.get("type").and_then(Value::as_str) == Some("refusal"))         .then(&#124;&#124; {             part.get("refusal")                 .or_else(&#124;&#124; part.get("text"))                 .and_then(Value::as_str)         })         .flatten()         .filter` | [2359](../../src/normalize.rs#L2359) | receiver-type-required |
| `message_part_refusal` | `(part.get("type").and_then(Value::as_str) == Some("refusal"))         .then(&#124;&#124; {             part.get("refusal")                 .or_else(&#124;&#124; part.get("text"))                 .and_then(Value::as_str)         })         .flatten` | [2359](../../src/normalize.rs#L2359) | receiver-type-required |
| `message_part_refusal` | `(part.get("type").and_then(Value::as_str) == Some("refusal"))         .then` | [2359](../../src/normalize.rs#L2359) | receiver-type-required |
| `message_part_refusal` | `part.get("type").and_then` | [2359](../../src/normalize.rs#L2359) | receiver-type-required |
| `message_part_refusal` | `part.get` | [2359](../../src/normalize.rs#L2359), [2361](../../src/normalize.rs#L2361), [2362](../../src/normalize.rs#L2362) | receiver-type-required |
| `message_part_refusal` | `Some` | [2359](../../src/normalize.rs#L2359) | external-constructor-callback-or-unresolved |
| `message_part_refusal` | `part.get("refusal")                 .or_else(&#124;&#124; part.get("text"))                 .and_then` | [2361](../../src/normalize.rs#L2361) | receiver-type-required |
| `message_part_refusal` | `part.get("refusal")                 .or_else` | [2361](../../src/normalize.rs#L2361) | receiver-type-required |
| `message_part_refusal` | `text.is_empty` | [2366](../../src/normalize.rs#L2366) | receiver-type-required |
| `extract_responses_refusal` | `output         .iter()         .filter(&#124;item&#124; item.get("type").and_then(Value::as_str) == Some("message"))         .filter_map(&#124;item&#124; item.get("content").and_then(Value::as_array))         .flatten()         .filter_map(message_part_refusal)         .collect::<Vec<_>>()         .join` | [2370](../../src/normalize.rs#L2370) | receiver-type-required |
| `extract_responses_refusal` | `output         .iter()         .filter(&#124;item&#124; item.get("type").and_then(Value::as_str) == Some("message"))         .filter_map(&#124;item&#124; item.get("content").and_then(Value::as_array))         .flatten()         .filter_map(message_part_refusal)         .collect::<Vec<_>>` | [2370](../../src/normalize.rs#L2370) | receiver-type-required |
| `extract_responses_refusal` | `output         .iter()         .filter(&#124;item&#124; item.get("type").and_then(Value::as_str) == Some("message"))         .filter_map(&#124;item&#124; item.get("content").and_then(Value::as_array))         .flatten()         .filter_map` | [2370](../../src/normalize.rs#L2370) | receiver-type-required |
| `extract_responses_refusal` | `output         .iter()         .filter(&#124;item&#124; item.get("type").and_then(Value::as_str) == Some("message"))         .filter_map(&#124;item&#124; item.get("content").and_then(Value::as_array))         .flatten` | [2370](../../src/normalize.rs#L2370) | receiver-type-required |
| `extract_responses_refusal` | `output         .iter()         .filter(&#124;item&#124; item.get("type").and_then(Value::as_str) == Some("message"))         .filter_map` | [2370](../../src/normalize.rs#L2370) | receiver-type-required |
| `extract_responses_refusal` | `output         .iter()         .filter` | [2370](../../src/normalize.rs#L2370) | receiver-type-required |
| `extract_responses_refusal` | `output         .iter` | [2370](../../src/normalize.rs#L2370) | receiver-type-required |
| `extract_responses_refusal` | `item.get("type").and_then` | [2372](../../src/normalize.rs#L2372) | receiver-type-required |
| `extract_responses_refusal` | `item.get` | [2372](../../src/normalize.rs#L2372), [2373](../../src/normalize.rs#L2373) | receiver-type-required |
| `extract_responses_refusal` | `Some` | [2372](../../src/normalize.rs#L2372) | external-constructor-callback-or-unresolved |
| `extract_responses_refusal` | `item.get("content").and_then` | [2373](../../src/normalize.rs#L2373) | receiver-type-required |
| `required_usize` | `value         .get(field)         .and_then(Value::as_u64)         .and_then(&#124;value&#124; usize::try_from(value).ok())         .ok_or_else` | [2381](../../src/normalize.rs#L2381) | receiver-type-required |
| `required_usize` | `value         .get(field)         .and_then(Value::as_u64)         .and_then` | [2381](../../src/normalize.rs#L2381) | receiver-type-required |
| `required_usize` | `value         .get(field)         .and_then` | [2381](../../src/normalize.rs#L2381) | receiver-type-required |
| `required_usize` | `value         .get` | [2381](../../src/normalize.rs#L2381) | receiver-type-required |
| `required_usize` | `usize::try_from(value).ok` | [2384](../../src/normalize.rs#L2384) | receiver-type-required |
| `required_usize` | `usize::try_from` | [2384](../../src/normalize.rs#L2384) | external-constructor-callback-or-unresolved |
| `optional_usize` | `value.get` | [2389](../../src/normalize.rs#L2389) | receiver-type-required |
| `optional_usize` | `value             .as_u64()             .and_then(&#124;value&#124; usize::try_from(value).ok())             .map(Some)             .ok_or_else` | [2390](../../src/normalize.rs#L2390) | receiver-type-required |
| `optional_usize` | `value             .as_u64()             .and_then(&#124;value&#124; usize::try_from(value).ok())             .map` | [2390](../../src/normalize.rs#L2390) | receiver-type-required |
| `optional_usize` | `value             .as_u64()             .and_then` | [2390](../../src/normalize.rs#L2390) | receiver-type-required |
| `optional_usize` | `value             .as_u64` | [2390](../../src/normalize.rs#L2390) | receiver-type-required |
| `optional_usize` | `usize::try_from(value).ok` | [2392](../../src/normalize.rs#L2392) | receiver-type-required |
| `optional_usize` | `usize::try_from` | [2392](../../src/normalize.rs#L2392) | external-constructor-callback-or-unresolved |
| `optional_usize` | `Ok` | [2395](../../src/normalize.rs#L2395) | external-constructor-callback-or-unresolved |
| `required_index` | `required_usize` | [2400](../../src/normalize.rs#L2400) | [provider::normalize::required_usize](../../src/normalize.rs#L2380) |
| `merge_usage` | `target.get_or_insert_with` | [2404](../../src/normalize.rs#L2404) | receiver-type-required |
| `merge_usage` | `incoming.input_tokens.is_some` | [2405](../../src/normalize.rs#L2405) | receiver-type-required |
| `merge_usage` | `incoming.output_tokens.is_some` | [2408](../../src/normalize.rs#L2408) | receiver-type-required |
| `merge_usage` | `incoming.cache_write.is_some` | [2411](../../src/normalize.rs#L2411) | receiver-type-required |
| `merge_usage` | `incoming.cache_read.is_some` | [2414](../../src/normalize.rs#L2414) | receiver-type-required |
| `merge_usage` | `incoming.reasoning_tokens.is_some` | [2417](../../src/normalize.rs#L2417) | receiver-type-required |
| `finish_from_reason` | `reason.unwrap_or("completed").to_ascii_lowercase().as_str` | [2423](../../src/normalize.rs#L2423) | receiver-type-required |
| `finish_from_reason` | `reason.unwrap_or("completed").to_ascii_lowercase` | [2423](../../src/normalize.rs#L2423) | receiver-type-required |
| `finish_from_reason` | `reason.unwrap_or` | [2423](../../src/normalize.rs#L2423) | receiver-type-required |
| `finish_from_reason` | `Ok` | [2424](../../src/normalize.rs#L2424), [2429](../../src/normalize.rs#L2429), [2430](../../src/normalize.rs#L2430), [2431](../../src/normalize.rs#L2431), [2435](../../src/normalize.rs#L2435), [2446](../../src/normalize.rs#L2446), [2454](../../src/normalize.rs#L2454) | external-constructor-callback-or-unresolved |
| `finish_from_reason` | `Err` | [2455](../../src/normalize.rs#L2455) | external-constructor-callback-or-unresolved |
| `normalize_legacy_result` | `value.get("error").and_then` | [2460](../../src/normalize.rs#L2460) | receiver-type-required |
| `normalize_legacy_result` | `value.get` | [2460](../../src/normalize.rs#L2460), [2466](../../src/normalize.rs#L2466), [2481](../../src/normalize.rs#L2481), [2486](../../src/normalize.rs#L2486), [2518](../../src/normalize.rs#L2518) | receiver-type-required |
| `normalize_legacy_result` | `Ok` | [2461](../../src/normalize.rs#L2461), [2501](../../src/normalize.rs#L2501), [2513](../../src/normalize.rs#L2513) | external-constructor-callback-or-unresolved |
| `normalize_legacy_result` | `Vec::new` | [2462](../../src/normalize.rs#L2462), [2463](../../src/normalize.rs#L2463), [2480](../../src/normalize.rs#L2480) | external-constructor-callback-or-unresolved |
| `normalize_legacy_result` | `value.clone` | [2464](../../src/normalize.rs#L2464), [2516](../../src/normalize.rs#L2516) | receiver-type-required |
| `normalize_legacy_result` | `string_at` | [2465](../../src/normalize.rs#L2465), [2517](../../src/normalize.rs#L2517) | [provider::normalize::string_at](../../src/normalize.rs#L3161) |
| `normalize_legacy_result` | `usage_from_legacy` | [2466](../../src/normalize.rs#L2466), [2518](../../src/normalize.rs#L2518) | [provider::normalize::usage_from_legacy](../../src/normalize.rs#L2963) |
| `normalize_legacy_result` | `error.contains` | [2467](../../src/normalize.rs#L2467) | receiver-type-required |
| `normalize_legacy_result` | `Some` | [2473](../../src/normalize.rs#L2473) | external-constructor-callback-or-unresolved |
| `normalize_legacy_result` | `Value::String` | [2473](../../src/normalize.rs#L2473) | external-constructor-callback-or-unresolved |
| `normalize_legacy_result` | `error.to_owned` | [2473](../../src/normalize.rs#L2473) | receiver-type-required |
| `normalize_legacy_result` | `bytes.to_vec` | [2477](../../src/normalize.rs#L2477), [2525](../../src/normalize.rs#L2525) | receiver-type-required |
| `normalize_legacy_result` | `value.get("reasoningData").and_then` | [2481](../../src/normalize.rs#L2481) | receiver-type-required |
| `normalize_legacy_result` | `reasoning.is_empty` | [2482](../../src/normalize.rs#L2482) | receiver-type-required |
| `normalize_legacy_result` | `content.push` | [2484](../../src/normalize.rs#L2484), [2489](../../src/normalize.rs#L2489) | receiver-type-required |
| `normalize_legacy_result` | `ContentBlock::Reasoning` | [2484](../../src/normalize.rs#L2484) | external-constructor-callback-or-unresolved |
| `normalize_legacy_result` | `reasoning.to_owned` | [2484](../../src/normalize.rs#L2484) | receiver-type-required |
| `normalize_legacy_result` | `value.get("text").and_then` | [2486](../../src/normalize.rs#L2486) | receiver-type-required |
| `normalize_legacy_result` | `text.is_empty` | [2487](../../src/normalize.rs#L2487) | receiver-type-required |
| `normalize_legacy_result` | `ContentBlock::Text` | [2489](../../src/normalize.rs#L2489) | external-constructor-callback-or-unresolved |
| `normalize_legacy_result` | `text.to_owned` | [2489](../../src/normalize.rs#L2489) | receiver-type-required |
| `normalize_legacy_result` | `value         .get("functionCalls")         .and_then(Value::as_array)         .into_iter()         .flatten()         .map(&#124;call&#124; {             let arguments = call                 .get("arguments")                 .and_then(Value::as_str)                 .ok_or_else(&#124;&#124; "tool arguments missing".to_owned())?;             Ok(ToolCall {                 call_id: required_string(call, "id")?,                 name: required_string(call, "name")?,                 arguments: parse_foreign_value(arguments.as_bytes(), "tool arguments")?,             })         })         .collect::<Result<Vec<_>, String>>` | [2491](../../src/normalize.rs#L2491) | receiver-type-required |
| `normalize_legacy_result` | `value         .get("functionCalls")         .and_then(Value::as_array)         .into_iter()         .flatten()         .map` | [2491](../../src/normalize.rs#L2491) | receiver-type-required |
| `normalize_legacy_result` | `value         .get("functionCalls")         .and_then(Value::as_array)         .into_iter()         .flatten` | [2491](../../src/normalize.rs#L2491) | receiver-type-required |
| `normalize_legacy_result` | `value         .get("functionCalls")         .and_then(Value::as_array)         .into_iter` | [2491](../../src/normalize.rs#L2491) | receiver-type-required |
| `normalize_legacy_result` | `value         .get("functionCalls")         .and_then` | [2491](../../src/normalize.rs#L2491) | receiver-type-required |
| `normalize_legacy_result` | `value         .get` | [2491](../../src/normalize.rs#L2491) | receiver-type-required |
| `normalize_legacy_result` | `call                 .get("arguments")                 .and_then(Value::as_str)                 .ok_or_else` | [2497](../../src/normalize.rs#L2497) | receiver-type-required |
| `normalize_legacy_result` | `call                 .get("arguments")                 .and_then` | [2497](../../src/normalize.rs#L2497) | receiver-type-required |
| `normalize_legacy_result` | `call                 .get` | [2497](../../src/normalize.rs#L2497) | receiver-type-required |
| `normalize_legacy_result` | `"tool arguments missing".to_owned` | [2500](../../src/normalize.rs#L2500) | receiver-type-required |
| `normalize_legacy_result` | `required_string` | [2502](../../src/normalize.rs#L2502), [2503](../../src/normalize.rs#L2503) | [provider::normalize::required_string](../../src/normalize.rs#L3152) |
| `normalize_legacy_result` | `parse_foreign_value` | [2504](../../src/normalize.rs#L2504) | [provider::normalize::parse_foreign_value](../../src/normalize.rs#L3125) |
| `normalize_legacy_result` | `arguments.as_bytes` | [2504](../../src/normalize.rs#L2504) | receiver-type-required |
| `normalize_legacy_result` | `tool_calls.is_empty` | [2508](../../src/normalize.rs#L2508) | receiver-type-required |
| `native_search_call` | `Err` | [2531](../../src/normalize.rs#L2531), [2534](../../src/normalize.rs#L2534), [2538](../../src/normalize.rs#L2538) | external-constructor-callback-or-unresolved |
| `native_search_call` | `"native search call must be a completed client execution".into` | [2531](../../src/normalize.rs#L2531) | receiver-type-required |
| `native_search_call` | `item.get("name").is_some_and` | [2533](../../src/normalize.rs#L2533) | receiver-type-required |
| `native_search_call` | `item.get` | [2533](../../src/normalize.rs#L2533) | receiver-type-required |
| `native_search_call` | `"native search call has an unexpected name".into` | [2534](../../src/normalize.rs#L2534) | receiver-type-required |
| `native_search_call` | `required_string` | [2536](../../src/normalize.rs#L2536) | [provider::normalize::required_string](../../src/normalize.rs#L3152) |
| `native_search_call` | `call_id.is_empty` | [2537](../../src/normalize.rs#L2537) | receiver-type-required |
| `native_search_call` | `"native search call lacks call identity".into` | [2538](../../src/normalize.rs#L2538) | receiver-type-required |
| `native_search_call` | `item         .get("arguments")         .filter(&#124;v&#124; v.is_object())         .ok_or("native search arguments must be an object")?         .clone` | [2540](../../src/normalize.rs#L2540) | receiver-type-required |
| `native_search_call` | `item         .get("arguments")         .filter(&#124;v&#124; v.is_object())         .ok_or` | [2540](../../src/normalize.rs#L2540) | receiver-type-required |
| `native_search_call` | `item         .get("arguments")         .filter` | [2540](../../src/normalize.rs#L2540) | receiver-type-required |
| `native_search_call` | `item         .get` | [2540](../../src/normalize.rs#L2540) | receiver-type-required |
| `native_search_call` | `v.is_object` | [2542](../../src/normalize.rs#L2542) | receiver-type-required |
| `native_search_call` | `Ok` | [2545](../../src/normalize.rs#L2545) | external-constructor-callback-or-unresolved |
| `native_search_call` | `"tool_search".into` | [2547](../../src/normalize.rs#L2547) | receiver-type-required |
| `normalize_responses` | `Vec::new` | [2553](../../src/normalize.rs#L2553), [2554](../../src/normalize.rs#L2554), [2555](../../src/normalize.rs#L2555), [2613](../../src/normalize.rs#L2613) | external-constructor-callback-or-unresolved |
| `normalize_responses` | `value         .get("output")         .and_then(Value::as_array)         .into_iter()         .flatten` | [2556](../../src/normalize.rs#L2556) | receiver-type-required |
| `normalize_responses` | `value         .get("output")         .and_then(Value::as_array)         .into_iter` | [2556](../../src/normalize.rs#L2556) | receiver-type-required |
| `normalize_responses` | `value         .get("output")         .and_then` | [2556](../../src/normalize.rs#L2556) | receiver-type-required |
| `normalize_responses` | `value         .get` | [2556](../../src/normalize.rs#L2556), [2630](../../src/normalize.rs#L2630) | receiver-type-required |
| `normalize_responses` | `item.get("type").and_then` | [2562](../../src/normalize.rs#L2562) | receiver-type-required |
| `normalize_responses` | `item.get` | [2562](../../src/normalize.rs#L2562), [2581](../../src/normalize.rs#L2581), [2599](../../src/normalize.rs#L2599) | receiver-type-required |
| `normalize_responses` | `item                     .get("content")                     .and_then(Value::as_array)                     .ok_or_else` | [2564](../../src/normalize.rs#L2564) | receiver-type-required |
| `normalize_responses` | `item                     .get("content")                     .and_then` | [2564](../../src/normalize.rs#L2564) | receiver-type-required |
| `normalize_responses` | `item                     .get` | [2564](../../src/normalize.rs#L2564) | receiver-type-required |
| `normalize_responses` | `"Responses message lacks content array".to_owned` | [2567](../../src/normalize.rs#L2567) | receiver-type-required |
| `normalize_responses` | `part.is_object` | [2569](../../src/normalize.rs#L2569), [2585](../../src/normalize.rs#L2585) | receiver-type-required |
| `normalize_responses` | `part.get("type").and_then(Value::as_str).is_none` | [2569](../../src/normalize.rs#L2569), [2585](../../src/normalize.rs#L2585) | receiver-type-required |
| `normalize_responses` | `part.get("type").and_then` | [2569](../../src/normalize.rs#L2569), [2574](../../src/normalize.rs#L2574), [2585](../../src/normalize.rs#L2585) | receiver-type-required |
| `normalize_responses` | `part.get` | [2569](../../src/normalize.rs#L2569), [2574](../../src/normalize.rs#L2574), [2575](../../src/normalize.rs#L2575), [2585](../../src/normalize.rs#L2585), [2588](../../src/normalize.rs#L2588) | receiver-type-required |
| `normalize_responses` | `Err` | [2570](../../src/normalize.rs#L2570), [2586](../../src/normalize.rs#L2586), [2602](../../src/normalize.rs#L2602) | external-constructor-callback-or-unresolved |
| `normalize_responses` | `"Responses message part lacks type".to_owned` | [2570](../../src/normalize.rs#L2570) | receiver-type-required |
| `normalize_responses` | `message_part_refusal` | [2572](../../src/normalize.rs#L2572) | [provider::normalize::message_part_refusal](../../src/normalize.rs#L2358) |
| `normalize_responses` | `refusal_parts.push` | [2573](../../src/normalize.rs#L2573) | receiver-type-required |
| `normalize_responses` | `refusal.to_owned` | [2573](../../src/normalize.rs#L2573) | receiver-type-required |
| `normalize_responses` | `Some` | [2574](../../src/normalize.rs#L2574), [2617](../../src/normalize.rs#L2617), [2621](../../src/normalize.rs#L2621), [2623](../../src/normalize.rs#L2623), [2625](../../src/normalize.rs#L2625), [2627](../../src/normalize.rs#L2627) | external-constructor-callback-or-unresolved |
| `normalize_responses` | `part.get("text").and_then` | [2575](../../src/normalize.rs#L2575), [2588](../../src/normalize.rs#L2588) | receiver-type-required |
| `normalize_responses` | `content.push` | [2577](../../src/normalize.rs#L2577), [2582](../../src/normalize.rs#L2582), [2589](../../src/normalize.rs#L2589) | receiver-type-required |
| `normalize_responses` | `ContentBlock::Text` | [2577](../../src/normalize.rs#L2577) | external-constructor-callback-or-unresolved |
| `normalize_responses` | `text.to_owned` | [2577](../../src/normalize.rs#L2577), [2589](../../src/normalize.rs#L2589) | receiver-type-required |
| `normalize_responses` | `item.get("summary").or_else` | [2581](../../src/normalize.rs#L2581) | receiver-type-required |
| `normalize_responses` | `ContentBlock::Reasoning` | [2582](../../src/normalize.rs#L2582), [2589](../../src/normalize.rs#L2589) | external-constructor-callback-or-unresolved |
| `normalize_responses` | `text.clone` | [2582](../../src/normalize.rs#L2582) | receiver-type-required |
| `normalize_responses` | `"Responses reasoning part lacks type".to_owned` | [2586](../../src/normalize.rs#L2586) | receiver-type-required |
| `normalize_responses` | `tool_calls.push` | [2595](../../src/normalize.rs#L2595), [2596](../../src/normalize.rs#L2596) | receiver-type-required |
| `normalize_responses` | `native_search_call` | [2595](../../src/normalize.rs#L2595) | [provider::normalize::native_search_call](../../src/normalize.rs#L2529) |
| `normalize_responses` | `required_string` | [2597](../../src/normalize.rs#L2597), [2598](../../src/normalize.rs#L2598) | [provider::normalize::required_string](../../src/normalize.rs#L3152) |
| `normalize_responses` | `parse_arguments` | [2599](../../src/normalize.rs#L2599) | [provider::normalize::parse_arguments](../../src/normalize.rs#L3106) |
| `normalize_responses` | `"Responses output item lacks type".to_owned` | [2602](../../src/normalize.rs#L2602) | receiver-type-required |
| `normalize_responses` | `value.get("status").and_then` | [2605](../../src/normalize.rs#L2605) | receiver-type-required |
| `normalize_responses` | `value.get` | [2605](../../src/normalize.rs#L2605), [2614](../../src/normalize.rs#L2614), [2615](../../src/normalize.rs#L2615) | receiver-type-required |
| `normalize_responses` | `terminal` | [2606](../../src/normalize.rs#L2606) | [provider::normalize::terminal](../../src/normalize.rs#L2928) |
| `normalize_responses` | `value             .get("output")             .cloned()             .unwrap_or` | [2610](../../src/normalize.rs#L2610) | receiver-type-required |
| `normalize_responses` | `value             .get("output")             .cloned` | [2610](../../src/normalize.rs#L2610) | receiver-type-required |
| `normalize_responses` | `value             .get` | [2610](../../src/normalize.rs#L2610) | receiver-type-required |
| `normalize_responses` | `Value::Array` | [2613](../../src/normalize.rs#L2613) | external-constructor-callback-or-unresolved |
| `normalize_responses` | `value.get("id").and_then` | [2614](../../src/normalize.rs#L2614) | receiver-type-required |
| `normalize_responses` | `responses_incomplete_finish_reason` | [2622](../../src/normalize.rs#L2622) | [provider::normalize::responses_incomplete_finish_reason](../../src/normalize.rs#L668) |
| `normalize_responses` | `responses_failed_error` | [2626](../../src/normalize.rs#L2626) | [provider::normalize::responses_failed_error](../../src/normalize.rs#L689) |
| `normalize_responses` | `value         .get("input_transformations")         .filter(&#124;v&#124; v.is_array())         .cloned` | [2630](../../src/normalize.rs#L2630) | receiver-type-required |
| `normalize_responses` | `value         .get("input_transformations")         .filter` | [2630](../../src/normalize.rs#L2630) | receiver-type-required |
| `normalize_responses` | `v.is_array` | [2632](../../src/normalize.rs#L2632) | receiver-type-required |
| `normalize_responses` | `term         .content         .iter()         .any` | [2634](../../src/normalize.rs#L2634) | receiver-type-required |
| `normalize_responses` | `term         .content         .iter` | [2634](../../src/normalize.rs#L2634) | receiver-type-required |
| `normalize_responses` | `refusal_parts.is_empty` | [2638](../../src/normalize.rs#L2638) | receiver-type-required |
| `normalize_responses` | `term.tool_calls.is_empty` | [2638](../../src/normalize.rs#L2638) | receiver-type-required |
| `normalize_responses` | `term.stop_details.get_or_insert_with` | [2642](../../src/normalize.rs#L2642) | receiver-type-required |
| `normalize_responses` | `Ok` | [2646](../../src/normalize.rs#L2646) | external-constructor-callback-or-unresolved |
| `normalize_interactions` | `value.get("object").and_then` | [2650](../../src/normalize.rs#L2650) | receiver-type-required |
| `normalize_interactions` | `value.get` | [2650](../../src/normalize.rs#L2650), [2653](../../src/normalize.rs#L2653), [2654](../../src/normalize.rs#L2654), [2725](../../src/normalize.rs#L2725), [2726](../../src/normalize.rs#L2726) | receiver-type-required |
| `normalize_interactions` | `Some` | [2650](../../src/normalize.rs#L2650), [2727](../../src/normalize.rs#L2727) | external-constructor-callback-or-unresolved |
| `normalize_interactions` | `Err` | [2651](../../src/normalize.rs#L2651), [2657](../../src/normalize.rs#L2657), [2674](../../src/normalize.rs#L2674), [2702](../../src/normalize.rs#L2702), [2712](../../src/normalize.rs#L2712) | external-constructor-callback-or-unresolved |
| `normalize_interactions` | `"interactions response lacks object=interaction".to_owned` | [2651](../../src/normalize.rs#L2651) | receiver-type-required |
| `normalize_interactions` | `value.get("status").and_then` | [2653](../../src/normalize.rs#L2653) | receiver-type-required |
| `normalize_interactions` | `value.get("steps").and_then` | [2654](../../src/normalize.rs#L2654) | receiver-type-required |
| `normalize_interactions` | `steps.as_slice` | [2655](../../src/normalize.rs#L2655) | receiver-type-required |
| `normalize_interactions` | `"interactions response lacks steps".to_owned` | [2657](../../src/normalize.rs#L2657) | receiver-type-required |
| `normalize_interactions` | `Vec::new` | [2659](../../src/normalize.rs#L2659), [2660](../../src/normalize.rs#L2660), [2724](../../src/normalize.rs#L2724) | external-constructor-callback-or-unresolved |
| `normalize_interactions` | `step.get("type").and_then` | [2662](../../src/normalize.rs#L2662) | receiver-type-required |
| `normalize_interactions` | `step.get` | [2662](../../src/normalize.rs#L2662), [2665](../../src/normalize.rs#L2665), [2709](../../src/normalize.rs#L2709) | receiver-type-required |
| `normalize_interactions` | `text.is_empty` | [2666](../../src/normalize.rs#L2666), [2677](../../src/normalize.rs#L2677) | receiver-type-required |
| `normalize_interactions` | `content.push` | [2667](../../src/normalize.rs#L2667), [2679](../../src/normalize.rs#L2679), [2696](../../src/normalize.rs#L2696), [2699](../../src/normalize.rs#L2699) | receiver-type-required |
| `normalize_interactions` | `ContentBlock::Reasoning` | [2667](../../src/normalize.rs#L2667), [2679](../../src/normalize.rs#L2679), [2699](../../src/normalize.rs#L2699) | external-constructor-callback-or-unresolved |
| `normalize_interactions` | `text.clone` | [2667](../../src/normalize.rs#L2667) | receiver-type-required |
| `normalize_interactions` | `part.is_object` | [2671](../../src/normalize.rs#L2671) | receiver-type-required |
| `normalize_interactions` | `part.get("type").and_then(Value::as_str).is_none` | [2672](../../src/normalize.rs#L2672) | receiver-type-required |
| `normalize_interactions` | `part.get("type").and_then` | [2672](../../src/normalize.rs#L2672), [2694](../../src/normalize.rs#L2694) | receiver-type-required |
| `normalize_interactions` | `part.get` | [2672](../../src/normalize.rs#L2672), [2676](../../src/normalize.rs#L2676), [2694](../../src/normalize.rs#L2694) | receiver-type-required |
| `normalize_interactions` | `"interactions thought part lacks type".to_owned` | [2674](../../src/normalize.rs#L2674) | receiver-type-required |
| `normalize_interactions` | `part.get("text").and_then` | [2676](../../src/normalize.rs#L2676) | receiver-type-required |
| `normalize_interactions` | `text.to_owned` | [2679](../../src/normalize.rs#L2679) | receiver-type-required |
| `normalize_interactions` | `step                     .get("content")                     .and_then(Value::as_array)                     .into_iter()                     .flatten` | [2688](../../src/normalize.rs#L2688) | receiver-type-required |
| `normalize_interactions` | `step                     .get("content")                     .and_then(Value::as_array)                     .into_iter` | [2688](../../src/normalize.rs#L2688) | receiver-type-required |
| `normalize_interactions` | `step                     .get("content")                     .and_then` | [2688](../../src/normalize.rs#L2688) | receiver-type-required |
| `normalize_interactions` | `step                     .get` | [2688](../../src/normalize.rs#L2688) | receiver-type-required |
| `normalize_interactions` | `ContentBlock::Text` | [2696](../../src/normalize.rs#L2696) | external-constructor-callback-or-unresolved |
| `normalize_interactions` | `required_string` | [2696](../../src/normalize.rs#L2696), [2699](../../src/normalize.rs#L2699), [2707](../../src/normalize.rs#L2707), [2708](../../src/normalize.rs#L2708) | [provider::normalize::required_string](../../src/normalize.rs#L3152) |
| `normalize_interactions` | `"interactions content lacks type".to_owned` | [2702](../../src/normalize.rs#L2702) | receiver-type-required |
| `normalize_interactions` | `calls.push` | [2706](../../src/normalize.rs#L2706) | receiver-type-required |
| `normalize_interactions` | `parse_arguments` | [2709](../../src/normalize.rs#L2709) | [provider::normalize::parse_arguments](../../src/normalize.rs#L3106) |
| `normalize_interactions` | `"interactions step lacks type".to_owned` | [2712](../../src/normalize.rs#L2712) | receiver-type-required |
| `normalize_interactions` | `interactions_status_outcome` | [2716](../../src/normalize.rs#L2716) | [provider::normalize::interactions_status_outcome](../../src/normalize.rs#L629) |
| `normalize_interactions` | `calls.is_empty` | [2716](../../src/normalize.rs#L2716) | receiver-type-required |
| `normalize_interactions` | `terminal` | [2717](../../src/normalize.rs#L2717) | [provider::normalize::terminal](../../src/normalize.rs#L2928) |
| `normalize_interactions` | `value             .get("steps")             .cloned()             .unwrap_or` | [2721](../../src/normalize.rs#L2721) | receiver-type-required |
| `normalize_interactions` | `value             .get("steps")             .cloned` | [2721](../../src/normalize.rs#L2721) | receiver-type-required |
| `normalize_interactions` | `value             .get` | [2721](../../src/normalize.rs#L2721) | receiver-type-required |
| `normalize_interactions` | `Value::Array` | [2724](../../src/normalize.rs#L2724) | external-constructor-callback-or-unresolved |
| `normalize_interactions` | `value.get("id").and_then` | [2725](../../src/normalize.rs#L2725) | receiver-type-required |
| `normalize_interactions` | `Ok` | [2732](../../src/normalize.rs#L2732) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `Vec::new` | [2736](../../src/normalize.rs#L2736), [2737](../../src/normalize.rs#L2737), [2775](../../src/normalize.rs#L2775) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `value         .get("content")         .and_then(Value::as_array)         .ok_or_else` | [2738](../../src/normalize.rs#L2738) | receiver-type-required |
| `normalize_anthropic` | `value         .get("content")         .and_then` | [2738](../../src/normalize.rs#L2738) | receiver-type-required |
| `normalize_anthropic` | `value         .get` | [2738](../../src/normalize.rs#L2738), [2780](../../src/normalize.rs#L2780), [2784](../../src/normalize.rs#L2784) | receiver-type-required |
| `normalize_anthropic` | `"Anthropic response lacks content array".to_owned` | [2741](../../src/normalize.rs#L2741) | receiver-type-required |
| `normalize_anthropic` | `part.get("type").and_then` | [2743](../../src/normalize.rs#L2743) | receiver-type-required |
| `normalize_anthropic` | `part.get` | [2743](../../src/normalize.rs#L2743), [2746](../../src/normalize.rs#L2746), [2757](../../src/normalize.rs#L2757) | receiver-type-required |
| `normalize_anthropic` | `content.push` | [2744](../../src/normalize.rs#L2744), [2749](../../src/normalize.rs#L2749) | receiver-type-required |
| `normalize_anthropic` | `ContentBlock::Text` | [2744](../../src/normalize.rs#L2744) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `required_string` | [2744](../../src/normalize.rs#L2744), [2753](../../src/normalize.rs#L2753), [2754](../../src/normalize.rs#L2754) | [provider::normalize::required_string](../../src/normalize.rs#L3152) |
| `normalize_anthropic` | `part.get("thinking").and_then` | [2746](../../src/normalize.rs#L2746) | receiver-type-required |
| `normalize_anthropic` | `thinking.is_empty` | [2747](../../src/normalize.rs#L2747) | receiver-type-required |
| `normalize_anthropic` | `ContentBlock::Reasoning` | [2749](../../src/normalize.rs#L2749) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `thinking.to_owned` | [2749](../../src/normalize.rs#L2749) | receiver-type-required |
| `normalize_anthropic` | `calls.push` | [2752](../../src/normalize.rs#L2752) | receiver-type-required |
| `normalize_anthropic` | `parse_foreign_value` | [2755](../../src/normalize.rs#L2755) | [provider::normalize::parse_foreign_value](../../src/normalize.rs#L3125) |
| `normalize_anthropic` | `serde_json::to_vec(                         part.get("input")                             .unwrap_or(&Value::Object(Default::default())),                     )                     .map_err` | [2756](../../src/normalize.rs#L2756) | receiver-type-required |
| `normalize_anthropic` | `serde_json::to_vec` | [2756](../../src/normalize.rs#L2756) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `part.get("input")                             .unwrap_or` | [2757](../../src/normalize.rs#L2757) | receiver-type-required |
| `normalize_anthropic` | `Value::Object` | [2758](../../src/normalize.rs#L2758) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `Default::default` | [2758](../../src/normalize.rs#L2758) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `error.to_string` | [2760](../../src/normalize.rs#L2760) | receiver-type-required |
| `normalize_anthropic` | `Err` | [2765](../../src/normalize.rs#L2765) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `"Anthropic content block lacks type".to_owned` | [2765](../../src/normalize.rs#L2765) | receiver-type-required |
| `normalize_anthropic` | `terminal` | [2768](../../src/normalize.rs#L2768) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `value             .get("content")             .cloned()             .unwrap_or` | [2772](../../src/normalize.rs#L2772) | receiver-type-required |
| `normalize_anthropic` | `value             .get("content")             .cloned` | [2772](../../src/normalize.rs#L2772) | receiver-type-required |
| `normalize_anthropic` | `value             .get` | [2772](../../src/normalize.rs#L2772) | receiver-type-required |
| `normalize_anthropic` | `Value::Array` | [2775](../../src/normalize.rs#L2775) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `value.get("id").and_then` | [2776](../../src/normalize.rs#L2776) | receiver-type-required |
| `normalize_anthropic` | `value.get` | [2776](../../src/normalize.rs#L2776), [2777](../../src/normalize.rs#L2777), [2778](../../src/normalize.rs#L2778) | receiver-type-required |
| `normalize_anthropic` | `value.get("stop_reason").and_then` | [2778](../../src/normalize.rs#L2778) | receiver-type-required |
| `normalize_anthropic` | `value         .get("stop_details")         .filter(&#124;value&#124; !value.is_null())         .cloned` | [2780](../../src/normalize.rs#L2780) | receiver-type-required |
| `normalize_anthropic` | `value         .get("stop_details")         .filter` | [2780](../../src/normalize.rs#L2780) | receiver-type-required |
| `normalize_anthropic` | `value.is_null` | [2782](../../src/normalize.rs#L2782) | receiver-type-required |
| `normalize_anthropic` | `value         .get("input_transformations")         .filter(&#124;v&#124; v.is_array())         .cloned` | [2784](../../src/normalize.rs#L2784) | receiver-type-required |
| `normalize_anthropic` | `value         .get("input_transformations")         .filter` | [2784](../../src/normalize.rs#L2784) | receiver-type-required |
| `normalize_anthropic` | `v.is_array` | [2786](../../src/normalize.rs#L2786) | receiver-type-required |
| `normalize_anthropic` | `Ok` | [2788](../../src/normalize.rs#L2788) | external-constructor-callback-or-unresolved |
| `normalize_chat` | `value         .get("choices")         .and_then(Value::as_array)         .and_then(&#124;values&#124; values.first())         .ok_or_else` | [2792](../../src/normalize.rs#L2792) | receiver-type-required |
| `normalize_chat` | `value         .get("choices")         .and_then(Value::as_array)         .and_then` | [2792](../../src/normalize.rs#L2792) | receiver-type-required |
| `normalize_chat` | `value         .get("choices")         .and_then` | [2792](../../src/normalize.rs#L2792) | receiver-type-required |
| `normalize_chat` | `value         .get` | [2792](../../src/normalize.rs#L2792) | receiver-type-required |
| `normalize_chat` | `values.first` | [2795](../../src/normalize.rs#L2795) | receiver-type-required |
| `normalize_chat` | `"chat response has no choice".to_owned` | [2796](../../src/normalize.rs#L2796) | receiver-type-required |
| `normalize_chat` | `choice         .get("message")         .ok_or_else` | [2797](../../src/normalize.rs#L2797) | receiver-type-required |
| `normalize_chat` | `choice         .get` | [2797](../../src/normalize.rs#L2797) | receiver-type-required |
| `normalize_chat` | `"chat choice has no message".to_owned` | [2799](../../src/normalize.rs#L2799) | receiver-type-required |
| `normalize_chat` | `message.is_object` | [2800](../../src/normalize.rs#L2800) | receiver-type-required |
| `normalize_chat` | `Err` | [2801](../../src/normalize.rs#L2801) | external-constructor-callback-or-unresolved |
| `normalize_chat` | `"chat choice message must be an object".to_owned` | [2801](../../src/normalize.rs#L2801) | receiver-type-required |
| `normalize_chat` | `Vec::new` | [2803](../../src/normalize.rs#L2803) | external-constructor-callback-or-unresolved |
| `normalize_chat` | `message.get("reasoning_content").and_then` | [2804](../../src/normalize.rs#L2804) | receiver-type-required |
| `normalize_chat` | `message.get` | [2804](../../src/normalize.rs#L2804), [2807](../../src/normalize.rs#L2807) | receiver-type-required |
| `normalize_chat` | `content.push` | [2805](../../src/normalize.rs#L2805), [2810](../../src/normalize.rs#L2810) | receiver-type-required |
| `normalize_chat` | `ContentBlock::Reasoning` | [2805](../../src/normalize.rs#L2805) | external-constructor-callback-or-unresolved |
| `normalize_chat` | `reasoning.to_owned` | [2805](../../src/normalize.rs#L2805) | receiver-type-required |
| `normalize_chat` | `message.get("content").and_then` | [2807](../../src/normalize.rs#L2807) | receiver-type-required |
| `normalize_chat` | `text.is_empty` | [2808](../../src/normalize.rs#L2808) | receiver-type-required |
| `normalize_chat` | `ContentBlock::Text` | [2810](../../src/normalize.rs#L2810) | external-constructor-callback-or-unresolved |
| `normalize_chat` | `text.to_owned` | [2810](../../src/normalize.rs#L2810) | receiver-type-required |
| `normalize_chat` | `message         .get("tool_calls")         .and_then(Value::as_array)         .into_iter()         .flatten()         .map(&#124;call&#124; {             let function = call                 .get("function")                 .ok_or_else(&#124;&#124; "chat tool call has no function".to_owned())?;             Ok(ToolCall {                 call_id: required_string(call, "id")?,                 name: required_string(function, "name")?,                 arguments: parse_arguments(function.get("arguments"))?,             })         })         .collect::<Result<Vec<_>, String>>` | [2812](../../src/normalize.rs#L2812) | receiver-type-required |
| `normalize_chat` | `message         .get("tool_calls")         .and_then(Value::as_array)         .into_iter()         .flatten()         .map` | [2812](../../src/normalize.rs#L2812) | receiver-type-required |
| `normalize_chat` | `message         .get("tool_calls")         .and_then(Value::as_array)         .into_iter()         .flatten` | [2812](../../src/normalize.rs#L2812) | receiver-type-required |
| `normalize_chat` | `message         .get("tool_calls")         .and_then(Value::as_array)         .into_iter` | [2812](../../src/normalize.rs#L2812) | receiver-type-required |
| `normalize_chat` | `message         .get("tool_calls")         .and_then` | [2812](../../src/normalize.rs#L2812) | receiver-type-required |
| `normalize_chat` | `message         .get` | [2812](../../src/normalize.rs#L2812) | receiver-type-required |
| `normalize_chat` | `call                 .get("function")                 .ok_or_else` | [2818](../../src/normalize.rs#L2818) | receiver-type-required |
| `normalize_chat` | `call                 .get` | [2818](../../src/normalize.rs#L2818) | receiver-type-required |
| `normalize_chat` | `"chat tool call has no function".to_owned` | [2820](../../src/normalize.rs#L2820) | receiver-type-required |
| `normalize_chat` | `Ok` | [2821](../../src/normalize.rs#L2821) | external-constructor-callback-or-unresolved |
| `normalize_chat` | `required_string` | [2822](../../src/normalize.rs#L2822), [2823](../../src/normalize.rs#L2823) | [provider::normalize::required_string](../../src/normalize.rs#L3152) |
| `normalize_chat` | `parse_arguments` | [2824](../../src/normalize.rs#L2824) | [provider::normalize::parse_arguments](../../src/normalize.rs#L3106) |
| `normalize_chat` | `function.get` | [2824](../../src/normalize.rs#L2824) | receiver-type-required |
| `normalize_chat` | `terminal` | [2828](../../src/normalize.rs#L2828) | [provider::normalize::terminal](../../src/normalize.rs#L2928) |
| `normalize_chat` | `message.clone` | [2832](../../src/normalize.rs#L2832) | receiver-type-required |
| `normalize_chat` | `value.get("id").and_then` | [2833](../../src/normalize.rs#L2833) | receiver-type-required |
| `normalize_chat` | `value.get` | [2833](../../src/normalize.rs#L2833), [2834](../../src/normalize.rs#L2834) | receiver-type-required |
| `normalize_chat` | `choice.get("finish_reason").and_then` | [2835](../../src/normalize.rs#L2835) | receiver-type-required |
| `normalize_chat` | `choice.get` | [2835](../../src/normalize.rs#L2835) | receiver-type-required |
| `google_function_call_id` | `function.get("id").is_some` | [2844](../../src/normalize.rs#L2844) | receiver-type-required |
| `google_function_call_id` | `function.get` | [2844](../../src/normalize.rs#L2844) | receiver-type-required |
| `google_function_call_id` | `Some` | [2844](../../src/normalize.rs#L2844) | external-constructor-callback-or-unresolved |
| `google_function_call_id` | `required_string` | [2845](../../src/normalize.rs#L2845) | [provider::normalize::required_string](../../src/normalize.rs#L3152) |
| `google_function_call_id` | `Ok` | [2847](../../src/normalize.rs#L2847) | external-constructor-callback-or-unresolved |
| `normalize_google` | `value.get("promptFeedback").is_some` | [2856](../../src/normalize.rs#L2856) | receiver-type-required |
| `normalize_google` | `value.get` | [2856](../../src/normalize.rs#L2856), [2867](../../src/normalize.rs#L2867), [2868](../../src/normalize.rs#L2868), [2871](../../src/normalize.rs#L2871), [2922](../../src/normalize.rs#L2922), [2923](../../src/normalize.rs#L2923) | receiver-type-required |
| `normalize_google` | `value             .get("candidates")             .and_then(Value::as_array)             .is_none_or` | [2857](../../src/normalize.rs#L2857) | receiver-type-required |
| `normalize_google` | `value             .get("candidates")             .and_then` | [2857](../../src/normalize.rs#L2857) | receiver-type-required |
| `normalize_google` | `value             .get` | [2857](../../src/normalize.rs#L2857) | receiver-type-required |
| `normalize_google` | `terminal` | [2862](../../src/normalize.rs#L2862), [2914](../../src/normalize.rs#L2914) | [provider::normalize::terminal](../../src/normalize.rs#L2928) |
| `normalize_google` | `Vec::new` | [2864](../../src/normalize.rs#L2864), [2865](../../src/normalize.rs#L2865), [2866](../../src/normalize.rs#L2866), [2879](../../src/normalize.rs#L2879), [2880](../../src/normalize.rs#L2880) | external-constructor-callback-or-unresolved |
| `normalize_google` | `Value::Array` | [2866](../../src/normalize.rs#L2866) | external-constructor-callback-or-unresolved |
| `normalize_google` | `value.get("responseId").and_then` | [2867](../../src/normalize.rs#L2867), [2922](../../src/normalize.rs#L2922) | receiver-type-required |
| `normalize_google` | `Some` | [2869](../../src/normalize.rs#L2869) | external-constructor-callback-or-unresolved |
| `normalize_google` | `value.get("promptFeedback").cloned` | [2871](../../src/normalize.rs#L2871) | receiver-type-required |
| `normalize_google` | `Ok` | [2872](../../src/normalize.rs#L2872) | external-constructor-callback-or-unresolved |
| `normalize_google` | `value         .get("candidates")         .and_then(Value::as_array)         .and_then(&#124;values&#124; values.first())         .ok_or_else` | [2874](../../src/normalize.rs#L2874) | receiver-type-required |
| `normalize_google` | `value         .get("candidates")         .and_then(Value::as_array)         .and_then` | [2874](../../src/normalize.rs#L2874) | receiver-type-required |
| `normalize_google` | `value         .get("candidates")         .and_then` | [2874](../../src/normalize.rs#L2874) | receiver-type-required |
| `normalize_google` | `value         .get` | [2874](../../src/normalize.rs#L2874) | receiver-type-required |
| `normalize_google` | `values.first` | [2877](../../src/normalize.rs#L2877) | receiver-type-required |
| `normalize_google` | `"google response has no candidate".to_owned` | [2878](../../src/normalize.rs#L2878) | receiver-type-required |
| `normalize_google` | `candidate         .pointer("/content/parts")         .and_then(Value::as_array)         .into_iter()         .flatten` | [2881](../../src/normalize.rs#L2881) | receiver-type-required |
| `normalize_google` | `candidate         .pointer("/content/parts")         .and_then(Value::as_array)         .into_iter` | [2881](../../src/normalize.rs#L2881) | receiver-type-required |
| `normalize_google` | `candidate         .pointer("/content/parts")         .and_then` | [2881](../../src/normalize.rs#L2881) | receiver-type-required |
| `normalize_google` | `candidate         .pointer` | [2881](../../src/normalize.rs#L2881) | receiver-type-required |
| `normalize_google` | `part.get("text").and_then` | [2887](../../src/normalize.rs#L2887) | receiver-type-required |
| `normalize_google` | `part.get` | [2887](../../src/normalize.rs#L2887), [2898](../../src/normalize.rs#L2898) | receiver-type-required |
| `normalize_google` | `part                 .get("thought")                 .and_then(Value::as_bool)                 .unwrap_or` | [2888](../../src/normalize.rs#L2888) | receiver-type-required |
| `normalize_google` | `part                 .get("thought")                 .and_then` | [2888](../../src/normalize.rs#L2888) | receiver-type-required |
| `normalize_google` | `part                 .get` | [2888](../../src/normalize.rs#L2888) | receiver-type-required |
| `normalize_google` | `content.push` | [2893](../../src/normalize.rs#L2893), [2895](../../src/normalize.rs#L2895) | receiver-type-required |
| `normalize_google` | `ContentBlock::Reasoning` | [2893](../../src/normalize.rs#L2893) | external-constructor-callback-or-unresolved |
| `normalize_google` | `text.to_owned` | [2893](../../src/normalize.rs#L2893), [2895](../../src/normalize.rs#L2895) | receiver-type-required |
| `normalize_google` | `ContentBlock::Text` | [2895](../../src/normalize.rs#L2895) | external-constructor-callback-or-unresolved |
| `normalize_google` | `google_function_call_id` | [2899](../../src/normalize.rs#L2899) | [provider::normalize::google_function_call_id](../../src/normalize.rs#L2839) |
| `normalize_google` | `calls.len` | [2899](../../src/normalize.rs#L2899) | receiver-type-required |
| `normalize_google` | `calls.push` | [2900](../../src/normalize.rs#L2900) | receiver-type-required |
| `normalize_google` | `required_string` | [2902](../../src/normalize.rs#L2902) | [provider::normalize::required_string](../../src/normalize.rs#L3152) |
| `normalize_google` | `parse_foreign_value` | [2903](../../src/normalize.rs#L2903) | [provider::normalize::parse_foreign_value](../../src/normalize.rs#L3125) |
| `normalize_google` | `serde_json::to_vec(                         call.get("args")                             .unwrap_or(&Value::Object(Default::default())),                     )                     .map_err` | [2904](../../src/normalize.rs#L2904) | receiver-type-required |
| `normalize_google` | `serde_json::to_vec` | [2904](../../src/normalize.rs#L2904) | external-constructor-callback-or-unresolved |
| `normalize_google` | `call.get("args")                             .unwrap_or` | [2905](../../src/normalize.rs#L2905) | receiver-type-required |
| `normalize_google` | `call.get` | [2905](../../src/normalize.rs#L2905) | receiver-type-required |
| `normalize_google` | `Value::Object` | [2906](../../src/normalize.rs#L2906), [2921](../../src/normalize.rs#L2921) | external-constructor-callback-or-unresolved |
| `normalize_google` | `Default::default` | [2906](../../src/normalize.rs#L2906), [2921](../../src/normalize.rs#L2921) | external-constructor-callback-or-unresolved |
| `normalize_google` | `error.to_string` | [2908](../../src/normalize.rs#L2908) | receiver-type-required |
| `normalize_google` | `candidate             .get("content")             .cloned()             .unwrap_or` | [2918](../../src/normalize.rs#L2918) | receiver-type-required |
| `normalize_google` | `candidate             .get("content")             .cloned` | [2918](../../src/normalize.rs#L2918) | receiver-type-required |
| `normalize_google` | `candidate             .get` | [2918](../../src/normalize.rs#L2918) | receiver-type-required |
| `normalize_google` | `candidate.get("finishReason").and_then` | [2924](../../src/normalize.rs#L2924) | receiver-type-required |
| `normalize_google` | `candidate.get` | [2924](../../src/normalize.rs#L2924) | receiver-type-required |
| `terminal` | `std::collections::BTreeSet::new` | [2937](../../src/normalize.rs#L2937) | external-constructor-callback-or-unresolved |
| `terminal` | `tool_calls.iter().any` | [2938](../../src/normalize.rs#L2938) | receiver-type-required |
| `terminal` | `tool_calls.iter` | [2938](../../src/normalize.rs#L2938) | receiver-type-required |
| `terminal` | `call.call_id.is_empty` | [2939](../../src/normalize.rs#L2939) | receiver-type-required |
| `terminal` | `call.name.is_empty` | [2939](../../src/normalize.rs#L2939) | receiver-type-required |
| `terminal` | `ids.insert` | [2939](../../src/normalize.rs#L2939) | receiver-type-required |
| `terminal` | `call.call_id.clone` | [2939](../../src/normalize.rs#L2939) | receiver-type-required |
| `terminal` | `Err` | [2941](../../src/normalize.rs#L2941) | external-constructor-callback-or-unresolved |
| `terminal` | `"missing or duplicate tool call identity".to_owned` | [2941](../../src/normalize.rs#L2941) | receiver-type-required |
| `terminal` | `validate_foreign_value` | [2944](../../src/normalize.rs#L2944) | [provider::normalize::validate_foreign_value](../../src/normalize.rs#L3131) |
| `terminal` | `finish_from_reason` | [2946](../../src/normalize.rs#L2946) | [provider::normalize::finish_from_reason](../../src/normalize.rs#L2422) |
| `terminal` | `tool_calls.is_empty` | [2946](../../src/normalize.rs#L2946) | receiver-type-required |
| `terminal` | `Ok` | [2947](../../src/normalize.rs#L2947) | external-constructor-callback-or-unresolved |
| `terminal` | `id.map` | [2951](../../src/normalize.rs#L2951) | receiver-type-required |
| `terminal` | `usage_from_any` | [2952](../../src/normalize.rs#L2952) | [provider::normalize::usage_from_any](../../src/normalize.rs#L2974) |
| `terminal` | `bytes.to_vec` | [2959](../../src/normalize.rs#L2959) | receiver-type-required |
| `usage_from_legacy` | `value.filter(&#124;value&#124; !value.is_null()).map` | [2964](../../src/normalize.rs#L2964) | receiver-type-required |
| `usage_from_legacy` | `value.filter` | [2964](../../src/normalize.rs#L2964) | receiver-type-required |
| `usage_from_legacy` | `value.is_null` | [2964](../../src/normalize.rs#L2964) | receiver-type-required |
| `usage_from_legacy` | `numeric_string` | [2965](../../src/normalize.rs#L2965), [2966](../../src/normalize.rs#L2966), [2967](../../src/normalize.rs#L2967), [2969](../../src/normalize.rs#L2969), [2970](../../src/normalize.rs#L2970) | [provider::normalize::numeric_string](../../src/normalize.rs#L3098) |
| `usage_from_legacy` | `value.get` | [2965](../../src/normalize.rs#L2965), [2966](../../src/normalize.rs#L2966), [2967](../../src/normalize.rs#L2967), [2969](../../src/normalize.rs#L2969), [2970](../../src/normalize.rs#L2970) | receiver-type-required |
| `usage_from_any` | `value.filter(&#124;value&#124; !value.is_null()).map` | [2975](../../src/normalize.rs#L2975) | receiver-type-required |
| `usage_from_any` | `value.filter` | [2975](../../src/normalize.rs#L2975) | receiver-type-required |
| `usage_from_any` | `value.is_null` | [2975](../../src/normalize.rs#L2975) | receiver-type-required |
| `usage_from_any` | `first_numeric` | [2976](../../src/normalize.rs#L2976), [2986](../../src/normalize.rs#L2986), [2996](../../src/normalize.rs#L2996), [3011](../../src/normalize.rs#L3011) | [provider::normalize::first_numeric](../../src/normalize.rs#L3027) |
| `usage_from_any` | `first_numeric(             value,             &[                 "prompt_cache_hit_tokens",                 "cached_tokens",                 "cache_read_input_tokens",                 "cachedContentTokenCount",                 "total_cached_tokens",             ],         )         .or_else(&#124;&#124; numeric_string(value.pointer("/input_tokens_details/cached_tokens")))         .or_else` | [2996](../../src/normalize.rs#L2996) | receiver-type-required |
| `usage_from_any` | `first_numeric(             value,             &[                 "prompt_cache_hit_tokens",                 "cached_tokens",                 "cache_read_input_tokens",                 "cachedContentTokenCount",                 "total_cached_tokens",             ],         )         .or_else` | [2996](../../src/normalize.rs#L2996) | receiver-type-required |
| `usage_from_any` | `numeric_string` | [3006](../../src/normalize.rs#L3006), [3007](../../src/normalize.rs#L3007), [3008](../../src/normalize.rs#L3008), [3009](../../src/normalize.rs#L3009), [3010](../../src/normalize.rs#L3010), [3021](../../src/normalize.rs#L3021), [3022](../../src/normalize.rs#L3022), [3023](../../src/normalize.rs#L3023) | [provider::normalize::numeric_string](../../src/normalize.rs#L3098) |
| `usage_from_any` | `value.pointer` | [3006](../../src/normalize.rs#L3006), [3007](../../src/normalize.rs#L3007), [3010](../../src/normalize.rs#L3010), [3021](../../src/normalize.rs#L3021), [3022](../../src/normalize.rs#L3022), [3023](../../src/normalize.rs#L3023) | receiver-type-required |
| `usage_from_any` | `value.get` | [3008](../../src/normalize.rs#L3008), [3009](../../src/normalize.rs#L3009) | receiver-type-required |
| `usage_from_any` | `numeric_string(value.get("cache_creation_input_tokens"))             .or_else` | [3009](../../src/normalize.rs#L3009) | receiver-type-required |
| `usage_from_any` | `first_numeric(             value,             &[                 "reasoningTokens",                 "thoughtsTokenCount",                 "totalThoughtTokens",                 "reasoning_tokens",                 "total_thought_tokens",             ],         )         .or_else(&#124;&#124; numeric_string(value.pointer("/output_tokens_details/reasoning_tokens")))         .or_else(&#124;&#124; numeric_string(value.pointer("/output_tokens_details/thinking_tokens")))         .or_else` | [3011](../../src/normalize.rs#L3011) | receiver-type-required |
| `usage_from_any` | `first_numeric(             value,             &[                 "reasoningTokens",                 "thoughtsTokenCount",                 "totalThoughtTokens",                 "reasoning_tokens",                 "total_thought_tokens",             ],         )         .or_else(&#124;&#124; numeric_string(value.pointer("/output_tokens_details/reasoning_tokens")))         .or_else` | [3011](../../src/normalize.rs#L3011) | receiver-type-required |
| `usage_from_any` | `first_numeric(             value,             &[                 "reasoningTokens",                 "thoughtsTokenCount",                 "totalThoughtTokens",                 "reasoning_tokens",                 "total_thought_tokens",             ],         )         .or_else` | [3011](../../src/normalize.rs#L3011) | receiver-type-required |
| `first_numeric` | `keys.iter().find_map` | [3028](../../src/normalize.rs#L3028) | receiver-type-required |
| `first_numeric` | `keys.iter` | [3028](../../src/normalize.rs#L3028) | receiver-type-required |
| `first_numeric` | `numeric_string` | [3028](../../src/normalize.rs#L3028) | [provider::normalize::numeric_string](../../src/normalize.rs#L3098) |
| `first_numeric` | `value.get` | [3028](../../src/normalize.rs#L3028) | receiver-type-required |
| `streaming_usage_follows_content_and_keeps_zero_and_partial_reports` | `ProviderStreamDecoder::new` | [3038](../../src/normalize.rs#L3038) | external-constructor-callback-or-unresolved |
| `streaming_usage_follows_content_and_keeps_zero_and_partial_reports` | `Some` | [3040](../../src/normalize.rs#L3040), [3041](../../src/normalize.rs#L3041) | external-constructor-callback-or-unresolved |
| `streaming_usage_follows_content_and_keeps_zero_and_partial_reports` | `decoder.push(bytes.as_bytes()).unwrap` | [3048](../../src/normalize.rs#L3048) | receiver-type-required |
| `streaming_usage_follows_content_and_keeps_zero_and_partial_reports` | `decoder.push` | [3048](../../src/normalize.rs#L3048) | receiver-type-required |
| `streaming_usage_follows_content_and_keeps_zero_and_partial_reports` | `bytes.as_bytes` | [3048](../../src/normalize.rs#L3048) | receiver-type-required |
| `streaming_usage_follows_content_and_keeps_zero_and_partial_reports` | `frames.last().unwrap` | [3049](../../src/normalize.rs#L3049) | receiver-type-required |
| `streaming_usage_follows_content_and_keeps_zero_and_partial_reports` | `frames.last` | [3049](../../src/normalize.rs#L3049) | receiver-type-required |
| `streaming_usage_follows_content_and_keeps_zero_and_partial_reports` | `text.is_empty` | [3053](../../src/normalize.rs#L3053) | receiver-type-required |
| `reported_reasoning_survives_partial_usage_without_inventing_missing_values` | `usage_from_any` | [3067](../../src/normalize.rs#L3067), [3074](../../src/normalize.rs#L3074) | external-constructor-callback-or-unresolved |
| `reported_reasoning_survives_partial_usage_without_inventing_missing_values` | `Some` | [3067](../../src/normalize.rs#L3067), [3074](../../src/normalize.rs#L3074) | external-constructor-callback-or-unresolved |
| `reported_reasoning_survives_partial_usage_without_inventing_missing_values` | `merge_usage` | [3072](../../src/normalize.rs#L3072) | external-constructor-callback-or-unresolved |
| `reported_reasoning_survives_partial_usage_without_inventing_missing_values` | `usage_from_any(Some(&json!({"output_tokens":12}))).unwrap` | [3074](../../src/normalize.rs#L3074) | receiver-type-required |
| `numeric_string` | `Some` | [3100](../../src/normalize.rs#L3100), [3101](../../src/normalize.rs#L3101) | external-constructor-callback-or-unresolved |
| `numeric_string` | `value.clone` | [3100](../../src/normalize.rs#L3100) | receiver-type-required |
| `numeric_string` | `value.to_string` | [3101](../../src/normalize.rs#L3101) | receiver-type-required |
| `parse_arguments` | `Ok` | [3110](../../src/normalize.rs#L3110) | external-constructor-callback-or-unresolved |
| `parse_arguments` | `parse_foreign_value(value.as_bytes(), "tool arguments")             .unwrap_or_else` | [3110](../../src/normalize.rs#L3110) | receiver-type-required |
| `parse_arguments` | `parse_foreign_value` | [3110](../../src/normalize.rs#L3110), [3112](../../src/normalize.rs#L3112) | [provider::normalize::parse_foreign_value](../../src/normalize.rs#L3125) |
| `parse_arguments` | `value.as_bytes` | [3110](../../src/normalize.rs#L3110) | receiver-type-required |
| `parse_arguments` | `invalid_arguments_sentinel` | [3111](../../src/normalize.rs#L3111) | [provider::normalize::invalid_arguments_sentinel](../../src/normalize.rs#L873) |
| `parse_arguments` | `serde_json::to_vec(value).map_err` | [3113](../../src/normalize.rs#L3113) | receiver-type-required |
| `parse_arguments` | `serde_json::to_vec` | [3113](../../src/normalize.rs#L3113) | external-constructor-callback-or-unresolved |
| `parse_arguments` | `error.to_string` | [3113](../../src/normalize.rs#L3113) | receiver-type-required |
| `parse_arguments` | `Err` | [3116](../../src/normalize.rs#L3116) | external-constructor-callback-or-unresolved |
| `parse_arguments` | `"tool arguments missing".to_owned` | [3116](../../src/normalize.rs#L3116) | receiver-type-required |
| `parse_ijson` | `IJsonValue::parse(bytes).map_err` | [3121](../../src/normalize.rs#L3121) | receiver-type-required |
| `parse_ijson` | `IJsonValue::parse` | [3121](../../src/normalize.rs#L3121) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `parse_ijson` | `error.to_string` | [3121](../../src/normalize.rs#L3121), [3122](../../src/normalize.rs#L3122) | receiver-type-required |
| `parse_ijson` | `serde_json::to_value(value).map_err` | [3122](../../src/normalize.rs#L3122) | receiver-type-required |
| `parse_ijson` | `serde_json::to_value` | [3122](../../src/normalize.rs#L3122) | external-constructor-callback-or-unresolved |
| `parse_foreign_value` | `parse_ijson` | [3126](../../src/normalize.rs#L3126) | [provider::normalize::parse_ijson](../../src/normalize.rs#L3120) |
| `parse_foreign_value` | `validate_foreign_value` | [3127](../../src/normalize.rs#L3127) | [provider::normalize::validate_foreign_value](../../src/normalize.rs#L3131) |
| `parse_foreign_value` | `Ok` | [3128](../../src/normalize.rs#L3128) | external-constructor-callback-or-unresolved |
| `validate_foreign_value` | `value         .as_object()         .is_some_and` | [3132](../../src/normalize.rs#L3132) | receiver-type-required |
| `validate_foreign_value` | `value         .as_object` | [3132](../../src/normalize.rs#L3132) | receiver-type-required |
| `validate_foreign_value` | `object.len` | [3134](../../src/normalize.rs#L3134) | receiver-type-required |
| `validate_foreign_value` | `object.contains_key` | [3134](../../src/normalize.rs#L3134) | receiver-type-required |
| `validate_foreign_value` | `Err` | [3136](../../src/normalize.rs#L3136) | external-constructor-callback-or-unresolved |
| `validate_foreign_value` | `Ok` | [3140](../../src/normalize.rs#L3140) | external-constructor-callback-or-unresolved |
| `delta_string` | `value         .get(key)         .and_then(Value::as_str)         .map(str::to_owned)         .ok_or_else` | [3145](../../src/normalize.rs#L3145) | receiver-type-required |
| `delta_string` | `value         .get(key)         .and_then(Value::as_str)         .map` | [3145](../../src/normalize.rs#L3145) | receiver-type-required |
| `delta_string` | `value         .get(key)         .and_then` | [3145](../../src/normalize.rs#L3145) | receiver-type-required |
| `delta_string` | `value         .get` | [3145](../../src/normalize.rs#L3145) | receiver-type-required |
| `required_string` | `value         .get(key)         .and_then(Value::as_str)         .filter(&#124;value&#124; !value.is_empty())         .map(str::to_owned)         .ok_or_else` | [3153](../../src/normalize.rs#L3153) | receiver-type-required |
| `required_string` | `value         .get(key)         .and_then(Value::as_str)         .filter(&#124;value&#124; !value.is_empty())         .map` | [3153](../../src/normalize.rs#L3153) | receiver-type-required |
| `required_string` | `value         .get(key)         .and_then(Value::as_str)         .filter` | [3153](../../src/normalize.rs#L3153) | receiver-type-required |
| `required_string` | `value         .get(key)         .and_then` | [3153](../../src/normalize.rs#L3153) | receiver-type-required |
| `required_string` | `value         .get` | [3153](../../src/normalize.rs#L3153) | receiver-type-required |
| `required_string` | `value.is_empty` | [3156](../../src/normalize.rs#L3156) | receiver-type-required |
| `string_at` | `path.iter()         .try_fold(value, &#124;value, key&#124; value.get(*key))         .and_then(Value::as_str)         .map` | [3162](../../src/normalize.rs#L3162) | receiver-type-required |
| `string_at` | `path.iter()         .try_fold(value, &#124;value, key&#124; value.get(*key))         .and_then` | [3162](../../src/normalize.rs#L3162) | receiver-type-required |
| `string_at` | `path.iter()         .try_fold` | [3162](../../src/normalize.rs#L3162) | receiver-type-required |
| `string_at` | `path.iter` | [3162](../../src/normalize.rs#L3162) | receiver-type-required |
| `string_at` | `value.get` | [3163](../../src/normalize.rs#L3163) | receiver-type-required |
| `top_level_cache_hits_are_retained_and_take_precedence` | `usage_from_any(Some(&serde_json::json!({                 "prompt_tokens":256,"completion_tokens":8,                 "prompt_cache_hit_tokens":hit,"prompt_cache_miss_tokens":256-hit,                 "prompt_tokens_details":{"cached_tokens":64}             })))             .unwrap` | [3175](../../src/normalize.rs#L3175) | receiver-type-required |
| `top_level_cache_hits_are_retained_and_take_precedence` | `usage_from_any` | [3175](../../src/normalize.rs#L3175) | external-constructor-callback-or-unresolved |
| `top_level_cache_hits_are_retained_and_take_precedence` | `Some` | [3175](../../src/normalize.rs#L3175) | external-constructor-callback-or-unresolved |
| `nested_cache_fallback_does_not_invent_missing_hits` | `usage_from_any(Some(&serde_json::json!({             "input_tokens":256,"input_tokens_details":{"cached_tokens":64}         })))         .unwrap` | [3189](../../src/normalize.rs#L3189) | receiver-type-required |
| `nested_cache_fallback_does_not_invent_missing_hits` | `usage_from_any` | [3189](../../src/normalize.rs#L3189), [3198](../../src/normalize.rs#L3198) | external-constructor-callback-or-unresolved |
| `nested_cache_fallback_does_not_invent_missing_hits` | `Some` | [3189](../../src/normalize.rs#L3189), [3198](../../src/normalize.rs#L3198) | external-constructor-callback-or-unresolved |
| `nested_cache_fallback_does_not_invent_missing_hits` | `usage_from_any(Some(&serde_json::json!({"input_tokens":256}))).unwrap` | [3198](../../src/normalize.rs#L3198) | receiver-type-required |
