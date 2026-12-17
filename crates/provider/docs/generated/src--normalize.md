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
| [provider::normalize::interactions_status_outcome](../../src/normalize.rs#L632) | function_item | `private` |  |
| [provider::normalize::responses_incomplete_finish_reason](../../src/normalize.rs#L683) | function_item | `private` |  |
| [provider::normalize::responses_failed_error](../../src/normalize.rs#L704) | function_item | `private` |  |
| [provider::normalize::normalize_sse_stream](../../src/normalize.rs#L718) | function_item | `pub` |  |
| [provider::normalize::normalize_dialect_sse_stream](../../src/normalize.rs#L729) | function_item | `pub` |  |
| [provider::normalize::ProviderStreamDecoder](../../src/normalize.rs#L740) | struct_item | `pub` |  |
| [provider::normalize::ProviderStreamDecoder::new](../../src/normalize.rs#L751) | function_item | `pub` |  |
| [provider::normalize::ProviderStreamDecoder::for_dialect](../../src/normalize.rs#L763) | function_item | `pub` |  |
| [provider::normalize::ProviderStreamDecoder::completed_events](../../src/normalize.rs#L775) | function_item | `pub` |  |
| [provider::normalize::ProviderStreamDecoder::completed_fragments](../../src/normalize.rs#L786) | function_item | `pub` |  |
| [provider::normalize::ProviderStreamDecoder::push](../../src/normalize.rs#L791) | function_item | `pub` |  |
| [provider::normalize::ProviderStreamDecoder::finish](../../src/normalize.rs#L798) | function_item | `pub` |  |
| [provider::normalize::ProviderStreamDecoder::consume](../../src/normalize.rs#L810) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator](../../src/normalize.rs#L826) | struct_item | `private` |  |
| [provider::normalize::PartialCall](../../src/normalize.rs#L852) | struct_item | `private` |  |
| [provider::normalize::validate_completed_response_call](../../src/normalize.rs#L860) | function_item | `private` |  |
| [provider::normalize::INVALID_ARGUMENTS_KEY](../../src/normalize.rs#L886) | const_item | `pub` |  |
| [provider::normalize::invalid_arguments_sentinel](../../src/normalize.rs#L888) | function_item | `pub` |  |
| [provider::normalize::invalid_arguments_detail](../../src/normalize.rs#L899) | function_item | `pub` |  |
| [provider::normalize::resolve_call_arguments_or_sentinel](../../src/normalize.rs#L912) | function_item | `private` |  |
| [provider::normalize::resolve_call_arguments](../../src/normalize.rs#L919) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::mark_call_ready](../../src/normalize.rs#L942) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::completed_fragments](../../src/normalize.rs#L968) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::consume](../../src/normalize.rs#L1015) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::responses](../../src/normalize.rs#L1075) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::interactions](../../src/normalize.rs#L1310) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::record_native_search_call](../../src/normalize.rs#L1507) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::anthropic](../../src/normalize.rs#L1532) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::chat](../../src/normalize.rs#L1665) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::google](../../src/normalize.rs#L1777) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::record_stream_error](../../src/normalize.rs#L1841) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::push_text](../../src/normalize.rs#L1851) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::push_reasoning](../../src/normalize.rs#L1856) | function_item | `private` |  |
| [provider::normalize::StreamAccumulator::finish](../../src/normalize.rs#L1861) | function_item | `private` |  |
| [provider::normalize::sealed_from_normalized](../../src/normalize.rs#L2046) | function_item | `private` |  |
| [provider::normalize::complete_responses_fragments](../../src/normalize.rs#L2106) | function_item | `private` |  |
| [provider::normalize::append_string_field](../../src/normalize.rs#L2156) | function_item | `private` |  |
| [provider::normalize::append_map_string](../../src/normalize.rs#L2166) | function_item | `private` |  |
| [provider::normalize::append_interaction_content](../../src/normalize.rs#L2185) | function_item | `private` |  |
| [provider::normalize::merge_delta_fields](../../src/normalize.rs#L2204) | function_item | `private` |  |
| [provider::normalize::merge_object_delta](../../src/normalize.rs#L2228) | function_item | `private` |  |
| [provider::normalize::merge_chat_tool_delta](../../src/normalize.rs#L2245) | function_item | `private` |  |
| [provider::normalize::upsert_response_part](../../src/normalize.rs#L2282) | function_item | `private` |  |
| [provider::normalize::append_response_part_text](../../src/normalize.rs#L2309) | function_item | `private` |  |
| [provider::normalize::append_response_part_refusal](../../src/normalize.rs#L2318) | function_item | `private` |  |
| [provider::normalize::append_response_part_field](../../src/normalize.rs#L2326) | function_item | `private` |  |
| [provider::normalize::is_google_trailing_metadata](../../src/normalize.rs#L2357) | function_item | `private` |  |
| [provider::normalize::message_part_refusal](../../src/normalize.rs#L2373) | function_item | `private` |  |
| [provider::normalize::extract_responses_refusal](../../src/normalize.rs#L2384) | function_item | `private` |  |
| [provider::normalize::required_usize](../../src/normalize.rs#L2395) | function_item | `private` |  |
| [provider::normalize::optional_usize](../../src/normalize.rs#L2403) | function_item | `private` |  |
| [provider::normalize::required_index](../../src/normalize.rs#L2414) | function_item | `private` |  |
| [provider::normalize::merge_usage](../../src/normalize.rs#L2418) | function_item | `private` |  |
| [provider::normalize::finish_from_reason](../../src/normalize.rs#L2437) | function_item | `private` |  |
| [provider::normalize::normalize_legacy_result](../../src/normalize.rs#L2474) | function_item | `private` |  |
| [provider::normalize::native_search_call](../../src/normalize.rs#L2544) | function_item | `private` |  |
| [provider::normalize::normalize_responses](../../src/normalize.rs#L2567) | function_item | `private` |  |
| [provider::normalize::normalize_interactions](../../src/normalize.rs#L2664) | function_item | `private` |  |
| [provider::normalize::normalize_anthropic](../../src/normalize.rs#L2750) | function_item | `private` |  |
| [provider::normalize::normalize_chat](../../src/normalize.rs#L2806) | function_item | `private` |  |
| [provider::normalize::google_function_call_id](../../src/normalize.rs#L2854) | function_item | `private` |  |
| [provider::normalize::normalize_google](../../src/normalize.rs#L2866) | function_item | `private` |  |
| [provider::normalize::terminal](../../src/normalize.rs#L2943) | function_item | `private` |  |
| [provider::normalize::usage_from_legacy](../../src/normalize.rs#L2978) | function_item | `private` |  |
| [provider::normalize::usage_from_any](../../src/normalize.rs#L2989) | function_item | `private` |  |
| [provider::normalize::first_numeric](../../src/normalize.rs#L3042) | function_item | `private` |  |
| [provider::normalize::reasoning_usage_tests::streaming_usage_follows_content_and_keeps_zero_and_partial_reports](../../src/normalize.rs#L3052) | function_item | `private` | test; #[cfg(test)] |
| [provider::normalize::reasoning_usage_tests::reported_reasoning_survives_partial_usage_without_inventing_missing_values](../../src/normalize.rs#L3075) | function_item | `private` | test; #[cfg(test)] |
| [provider::normalize::numeric_string](../../src/normalize.rs#L3113) | function_item | `private` |  |
| [provider::normalize::parse_arguments](../../src/normalize.rs#L3121) | function_item | `private` |  |
| [provider::normalize::parse_ijson](../../src/normalize.rs#L3135) | function_item | `private` |  |
| [provider::normalize::parse_foreign_value](../../src/normalize.rs#L3140) | function_item | `private` |  |
| [provider::normalize::validate_foreign_value](../../src/normalize.rs#L3146) | function_item | `private` |  |
| [provider::normalize::delta_string](../../src/normalize.rs#L3159) | function_item | `private` |  |
| [provider::normalize::required_string](../../src/normalize.rs#L3167) | function_item | `private` |  |
| [provider::normalize::string_at](../../src/normalize.rs#L3176) | function_item | `private` |  |
| [provider::normalize::deepseek_cache_usage_tests::top_level_cache_hits_are_retained_and_take_precedence](../../src/normalize.rs#L3188) | function_item | `private` | test; #[cfg(test)] |
| [provider::normalize::deepseek_cache_usage_tests::nested_cache_fallback_does_not_invent_missing_hits](../../src/normalize.rs#L3203) | function_item | `private` | test; #[cfg(test)] |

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
| `normalize_response` | `parse_ijson` | [185](../../src/normalize.rs#L185) | [provider::normalize::parse_ijson](../../src/normalize.rs#L3135) |
| `normalize_response` | `value.get("error").is_some_and` | [186](../../src/normalize.rs#L186) | receiver-type-required |
| `normalize_response` | `value.get` | [186](../../src/normalize.rs#L186), [192](../../src/normalize.rs#L192), [199](../../src/normalize.rs#L199), [206](../../src/normalize.rs#L206) | receiver-type-required |
| `normalize_response` | `error.is_null` | [186](../../src/normalize.rs#L186) | receiver-type-required |
| `normalize_response` | `Ok` | [187](../../src/normalize.rs#L187) | external-constructor-callback-or-unresolved |
| `normalize_response` | `Vec::new` | [188](../../src/normalize.rs#L188), [189](../../src/normalize.rs#L189), [190](../../src/normalize.rs#L190) | external-constructor-callback-or-unresolved |
| `normalize_response` | `Value::Array` | [190](../../src/normalize.rs#L190) | external-constructor-callback-or-unresolved |
| `normalize_response` | `usage_from_any` | [192](../../src/normalize.rs#L192) | [provider::normalize::usage_from_any](../../src/normalize.rs#L2989) |
| `normalize_response` | `is_context_overflow` | [193](../../src/normalize.rs#L193) | [provider::normalize::is_context_overflow](../../src/normalize.rs#L588) |
| `normalize_response` | `value.get("error").cloned` | [199](../../src/normalize.rs#L199) | receiver-type-required |
| `normalize_response` | `bytes.to_vec` | [203](../../src/normalize.rs#L203) | receiver-type-required |
| `normalize_response` | `value.get("functionCalls").is_some` | [206](../../src/normalize.rs#L206) | receiver-type-required |
| `normalize_response` | `value.get("isFinalAnswer").is_some` | [206](../../src/normalize.rs#L206) | receiver-type-required |
| `normalize_response` | `normalize_legacy_result` | [207](../../src/normalize.rs#L207) | [provider::normalize::normalize_legacy_result](../../src/normalize.rs#L2474) |
| `normalize_response` | `normalize_responses` | [210](../../src/normalize.rs#L210) | [provider::normalize::normalize_responses](../../src/normalize.rs#L2567) |
| `normalize_response` | `normalize_interactions` | [211](../../src/normalize.rs#L211) | [provider::normalize::normalize_interactions](../../src/normalize.rs#L2664) |
| `normalize_response` | `normalize_anthropic` | [212](../../src/normalize.rs#L212) | [provider::normalize::normalize_anthropic](../../src/normalize.rs#L2750) |
| `normalize_response` | `normalize_chat` | [213](../../src/normalize.rs#L213) | [provider::normalize::normalize_chat](../../src/normalize.rs#L2806) |
| `normalize_response` | `normalize_google` | [214](../../src/normalize.rs#L214) | [provider::normalize::normalize_google](../../src/normalize.rs#L2866) |
| `normalize_dialect_response` | `parse_ijson` | [226](../../src/normalize.rs#L226), [263](../../src/normalize.rs#L263), [277](../../src/normalize.rs#L277) | [provider::normalize::parse_ijson](../../src/normalize.rs#L3135) |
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
| `normalize_dialect_response` | `normalize_chat` | [241](../../src/normalize.rs#L241) | [provider::normalize::normalize_chat](../../src/normalize.rs#L2806) |
| `normalize_dialect_response` | `validate_responses_output_container` | [243](../../src/normalize.rs#L243) | [provider::normalize::validate_responses_output_container](../../src/normalize.rs#L286) |
| `normalize_dialect_response` | `normalize_responses` | [244](../../src/normalize.rs#L244) | [provider::normalize::normalize_responses](../../src/normalize.rs#L2567) |
| `normalize_dialect_response` | `value.get("status").and_then` | [245](../../src/normalize.rs#L245) | receiver-type-required |
| `normalize_dialect_response` | `responses_incomplete_finish_reason` | [248](../../src/normalize.rs#L248) | [provider::normalize::responses_incomplete_finish_reason](../../src/normalize.rs#L683) |
| `normalize_dialect_response` | `Some` | [249](../../src/normalize.rs#L249), [254](../../src/normalize.rs#L254), [270](../../src/normalize.rs#L270) | external-constructor-callback-or-unresolved |
| `normalize_dialect_response` | `responses_failed_error` | [253](../../src/normalize.rs#L253) | [provider::normalize::responses_failed_error](../../src/normalize.rs#L704) |
| `normalize_dialect_response` | `"DeepSeek Responses terminal lacks status".to_owned` | [258](../../src/normalize.rs#L258) | receiver-type-required |
| `normalize_dialect_response` | `value.get("functionCalls").is_some` | [265](../../src/normalize.rs#L265) | receiver-type-required |
| `normalize_dialect_response` | `value.get("isFinalAnswer").is_some` | [266](../../src/normalize.rs#L266) | receiver-type-required |
| `normalize_dialect_response` | `normalize_google` | [270](../../src/normalize.rs#L270) | [provider::normalize::normalize_google](../../src/normalize.rs#L2866) |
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
| `repair_tool_arguments` | `parse_foreign_value` | [351](../../src/normalize.rs#L351), [355](../../src/normalize.rs#L355), [358](../../src/normalize.rs#L358) | [provider::normalize::parse_foreign_value](../../src/normalize.rs#L3140) |
| `repair_tool_arguments` | `String::from_utf8(bytes.to_vec())         .map_err` | [353](../../src/normalize.rs#L353) | receiver-type-required |
| `repair_tool_arguments` | `String::from_utf8` | [353](../../src/normalize.rs#L353) | external-constructor-callback-or-unresolved |
| `repair_tool_arguments` | `bytes.to_vec` | [353](../../src/normalize.rs#L353) | receiver-type-required |
| `repair_tool_arguments` | `"provider tool arguments are not UTF-8".to_owned` | [354](../../src/normalize.rs#L354) | receiver-type-required |
| `repair_tool_arguments` | `parse_foreign_value(repaired.as_bytes(), "tool arguments").is_err` | [355](../../src/normalize.rs#L355) | receiver-type-required |
| `repair_tool_arguments` | `repaired.as_bytes` | [355](../../src/normalize.rs#L355), [358](../../src/normalize.rs#L358) | receiver-type-required |
| `repair_tool_arguments` | `repair_bare_object_values` | [356](../../src/normalize.rs#L356) | [provider::normalize::repair_bare_object_values](../../src/normalize.rs#L366) |
| `repair_tool_arguments` | `value.is_object` | [359](../../src/normalize.rs#L359) | receiver-type-required |
| `repair_tool_arguments` | `"provider tool arguments must be an object".to_owned` | [360](../../src/normalize.rs#L360) | receiver-type-required |
| `repair_tool_arguments` | `validate_foreign_value` | [362](../../src/normalize.rs#L362) | [provider::normalize::validate_foreign_value](../../src/normalize.rs#L3146) |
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
| `is_context_overflow` | `error.get` | [592](../../src/normalize.rs#L592), [617](../../src/normalize.rs#L617), [618](../../src/normalize.rs#L618) | receiver-type-required |
| `is_context_overflow` | `error         .get("status")         .and_then(Value::as_str)         .is_some_and` | [606](../../src/normalize.rs#L606) | receiver-type-required |
| `is_context_overflow` | `error         .get("status")         .and_then` | [606](../../src/normalize.rs#L606) | receiver-type-required |
| `is_context_overflow` | `error         .get` | [606](../../src/normalize.rs#L606) | receiver-type-required |
| `is_context_overflow` | `status.eq_ignore_ascii_case` | [609](../../src/normalize.rs#L609) | receiver-type-required |
| `is_context_overflow` | `error             .get("code")             .and_then(Value::as_str)             .is_some_and` | [610](../../src/normalize.rs#L610) | receiver-type-required |
| `is_context_overflow` | `error             .get("code")             .and_then` | [610](../../src/normalize.rs#L610) | receiver-type-required |
| `is_context_overflow` | `error             .get` | [610](../../src/normalize.rs#L610), [620](../../src/normalize.rs#L620) | receiver-type-required |
| `is_context_overflow` | `code.eq_ignore_ascii_case` | [614](../../src/normalize.rs#L614), [615](../../src/normalize.rs#L615) | receiver-type-required |
| `is_context_overflow` | `error.get("code").and_then` | [617](../../src/normalize.rs#L617) | receiver-type-required |
| `is_context_overflow` | `Some` | [617](../../src/normalize.rs#L617) | external-constructor-callback-or-unresolved |
| `is_context_overflow` | `error.get("status").is_none` | [618](../../src/normalize.rs#L618) | receiver-type-required |
| `is_context_overflow` | `error             .get("message")             .and_then(Value::as_str)             .is_some_and` | [620](../../src/normalize.rs#L620) | receiver-type-required |
| `is_context_overflow` | `error             .get("message")             .and_then` | [620](../../src/normalize.rs#L620) | receiver-type-required |
| `is_context_overflow` | `message.to_ascii_lowercase` | [624](../../src/normalize.rs#L624) | receiver-type-required |
| `is_context_overflow` | `lower.contains` | [625](../../src/normalize.rs#L625), [626](../../src/normalize.rs#L626), [627](../../src/normalize.rs#L627), [628](../../src/normalize.rs#L628) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get("error")                 .or_else(&#124;&#124; outer.and_then(&#124;value&#124; value.get("error")))                 .filter(&#124;error&#124; !error.is_null())                 .cloned` | [640](../../src/normalize.rs#L640) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get("error")                 .or_else(&#124;&#124; outer.and_then(&#124;value&#124; value.get("error")))                 .filter` | [640](../../src/normalize.rs#L640) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get("error")                 .or_else` | [640](../../src/normalize.rs#L640) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get` | [640](../../src/normalize.rs#L640), [653](../../src/normalize.rs#L653), [664](../../src/normalize.rs#L664) | receiver-type-required |
| `interactions_status_outcome` | `outer.and_then` | [642](../../src/normalize.rs#L642) | receiver-type-required |
| `interactions_status_outcome` | `value.get` | [642](../../src/normalize.rs#L642) | receiver-type-required |
| `interactions_status_outcome` | `error.is_null` | [643](../../src/normalize.rs#L643) | receiver-type-required |
| `interactions_status_outcome` | `error.as_ref().is_some_and` | [645](../../src/normalize.rs#L645) | receiver-type-required |
| `interactions_status_outcome` | `error.as_ref` | [645](../../src/normalize.rs#L645) | receiver-type-required |
| `interactions_status_outcome` | `Ok` | [650](../../src/normalize.rs#L650), [663](../../src/normalize.rs#L663), [669](../../src/normalize.rs#L669), [675](../../src/normalize.rs#L675), [678](../../src/normalize.rs#L678), [679](../../src/normalize.rs#L679) | external-constructor-callback-or-unresolved |
| `interactions_status_outcome` | `container                 .get("incomplete_details")                 .and_then(&#124;details&#124; details.get("reason"))                 .or_else(&#124;&#124; container.get("incomplete_reason"))                 .or_else(&#124;&#124; container.get("reason"))                 .and_then(Value::as_str)                 .map` | [653](../../src/normalize.rs#L653) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get("incomplete_details")                 .and_then(&#124;details&#124; details.get("reason"))                 .or_else(&#124;&#124; container.get("incomplete_reason"))                 .or_else(&#124;&#124; container.get("reason"))                 .and_then` | [653](../../src/normalize.rs#L653) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get("incomplete_details")                 .and_then(&#124;details&#124; details.get("reason"))                 .or_else(&#124;&#124; container.get("incomplete_reason"))                 .or_else` | [653](../../src/normalize.rs#L653) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get("incomplete_details")                 .and_then(&#124;details&#124; details.get("reason"))                 .or_else` | [653](../../src/normalize.rs#L653) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get("incomplete_details")                 .and_then` | [653](../../src/normalize.rs#L653) | receiver-type-required |
| `interactions_status_outcome` | `details.get` | [655](../../src/normalize.rs#L655) | receiver-type-required |
| `interactions_status_outcome` | `container.get` | [656](../../src/normalize.rs#L656), [657](../../src/normalize.rs#L657) | receiver-type-required |
| `interactions_status_outcome` | `finish_from_reason(Some(&reason), has_calls)                     .unwrap_or` | [661](../../src/normalize.rs#L661) | receiver-type-required |
| `interactions_status_outcome` | `finish_from_reason` | [661](../../src/normalize.rs#L661), [679](../../src/normalize.rs#L679) | [provider::normalize::finish_from_reason](../../src/normalize.rs#L2437) |
| `interactions_status_outcome` | `Some` | [661](../../src/normalize.rs#L661), [663](../../src/normalize.rs#L663), [671](../../src/normalize.rs#L671) | external-constructor-callback-or-unresolved |
| `interactions_status_outcome` | `container                 .get("continuation_token")                 .and_then(Value::as_str)                 .is_some_and` | [664](../../src/normalize.rs#L664) | receiver-type-required |
| `interactions_status_outcome` | `container                 .get("continuation_token")                 .and_then` | [664](../../src/normalize.rs#L664) | receiver-type-required |
| `interactions_status_outcome` | `token.is_empty` | [667](../../src/normalize.rs#L667) | receiver-type-required |
| `interactions_status_outcome` | `"max_output_tokens".to_owned` | [671](../../src/normalize.rs#L671) | receiver-type-required |
| `responses_incomplete_finish_reason` | `response         .get("incomplete_details")         .and_then(&#124;details&#124; details.get("reason"))         .and_then(Value::as_str)         .ok_or` | [684](../../src/normalize.rs#L684) | receiver-type-required |
| `responses_incomplete_finish_reason` | `response         .get("incomplete_details")         .and_then(&#124;details&#124; details.get("reason"))         .and_then` | [684](../../src/normalize.rs#L684) | receiver-type-required |
| `responses_incomplete_finish_reason` | `response         .get("incomplete_details")         .and_then` | [684](../../src/normalize.rs#L684) | receiver-type-required |
| `responses_incomplete_finish_reason` | `response         .get` | [684](../../src/normalize.rs#L684) | receiver-type-required |
| `responses_incomplete_finish_reason` | `details.get` | [686](../../src/normalize.rs#L686) | receiver-type-required |
| `responses_incomplete_finish_reason` | `Err` | [698](../../src/normalize.rs#L698) | external-constructor-callback-or-unresolved |
| `responses_incomplete_finish_reason` | `Ok` | [701](../../src/normalize.rs#L701) | external-constructor-callback-or-unresolved |
| `responses_incomplete_finish_reason` | `reason.to_owned` | [701](../../src/normalize.rs#L701) | receiver-type-required |
| `responses_failed_error` | `response         .get("error")         .filter(&#124;error&#124; error.is_object())         .cloned()         .ok_or` | [705](../../src/normalize.rs#L705) | receiver-type-required |
| `responses_failed_error` | `response         .get("error")         .filter(&#124;error&#124; error.is_object())         .cloned` | [705](../../src/normalize.rs#L705) | receiver-type-required |
| `responses_failed_error` | `response         .get("error")         .filter` | [705](../../src/normalize.rs#L705) | receiver-type-required |
| `responses_failed_error` | `response         .get` | [705](../../src/normalize.rs#L705) | receiver-type-required |
| `responses_failed_error` | `error.is_object` | [707](../../src/normalize.rs#L707) | receiver-type-required |
| `responses_failed_error` | `is_context_overflow` | [710](../../src/normalize.rs#L710) | [provider::normalize::is_context_overflow](../../src/normalize.rs#L588) |
| `responses_failed_error` | `Ok` | [715](../../src/normalize.rs#L715) | external-constructor-callback-or-unresolved |
| `normalize_sse_stream` | `ProviderStreamDecoder::new` | [722](../../src/normalize.rs#L722) | [provider::normalize::ProviderStreamDecoder::new](../../src/normalize.rs#L751) |
| `normalize_sse_stream` | `decoder.push` | [723](../../src/normalize.rs#L723) | receiver-type-required |
| `normalize_sse_stream` | `decoder.finish` | [724](../../src/normalize.rs#L724) | receiver-type-required |
| `normalize_sse_stream` | `frames.extend` | [725](../../src/normalize.rs#L725) | receiver-type-required |
| `normalize_sse_stream` | `Ok` | [726](../../src/normalize.rs#L726) | external-constructor-callback-or-unresolved |
| `normalize_dialect_sse_stream` | `ProviderStreamDecoder::for_dialect` | [733](../../src/normalize.rs#L733) | [provider::normalize::ProviderStreamDecoder::for_dialect](../../src/normalize.rs#L763) |
| `normalize_dialect_sse_stream` | `decoder.push` | [734](../../src/normalize.rs#L734) | receiver-type-required |
| `normalize_dialect_sse_stream` | `decoder.finish` | [735](../../src/normalize.rs#L735) | receiver-type-required |
| `normalize_dialect_sse_stream` | `frames.extend` | [736](../../src/normalize.rs#L736) | receiver-type-required |
| `normalize_dialect_sse_stream` | `Ok` | [737](../../src/normalize.rs#L737) | external-constructor-callback-or-unresolved |
| `new` | `SseDecoder::new` | [755](../../src/normalize.rs#L755) | [provider::sse::SseDecoder::new](../../src/sse.rs#L31) |
| `new` | `StreamAccumulator::default` | [756](../../src/normalize.rs#L756) | external-constructor-callback-or-unresolved |
| `new` | `Vec::new` | [757](../../src/normalize.rs#L757) | external-constructor-callback-or-unresolved |
| `for_dialect` | `dialect.family` | [765](../../src/normalize.rs#L765) | receiver-type-required |
| `for_dialect` | `Some` | [766](../../src/normalize.rs#L766) | external-constructor-callback-or-unresolved |
| `for_dialect` | `SseDecoder::new` | [767](../../src/normalize.rs#L767) | [provider::sse::SseDecoder::new](../../src/sse.rs#L31) |
| `for_dialect` | `StreamAccumulator::default` | [768](../../src/normalize.rs#L768) | external-constructor-callback-or-unresolved |
| `for_dialect` | `Vec::new` | [769](../../src/normalize.rs#L769) | external-constructor-callback-or-unresolved |
| `completed_fragments` | `self.accumulator             .completed_fragments` | [787](../../src/normalize.rs#L787) | receiver-type-required |
| `push` | `self.raw.extend_from_slice` | [792](../../src/normalize.rs#L792) | receiver-type-required |
| `push` | `self.sse.push(bytes).map_err` | [793](../../src/normalize.rs#L793) | receiver-type-required |
| `push` | `self.sse.push` | [793](../../src/normalize.rs#L793) | receiver-type-required |
| `push` | `error.to_string` | [793](../../src/normalize.rs#L793) | receiver-type-required |
| `push` | `self.consume` | [794](../../src/normalize.rs#L794) | [provider::normalize::ProviderStreamDecoder::consume](../../src/normalize.rs#L810) |
| `push` | `Ok` | [795](../../src/normalize.rs#L795) | external-constructor-callback-or-unresolved |
| `push` | `std::mem::take` | [795](../../src/normalize.rs#L795) | external-constructor-callback-or-unresolved |
| `finish` | `std::mem::take(&mut self.sse)             .finish_events()             .map_err` | [799](../../src/normalize.rs#L799) | receiver-type-required |
| `finish` | `std::mem::take(&mut self.sse)             .finish_events` | [799](../../src/normalize.rs#L799) | receiver-type-required |
| `finish` | `std::mem::take` | [799](../../src/normalize.rs#L799), [803](../../src/normalize.rs#L803) | external-constructor-callback-or-unresolved |
| `finish` | `error.to_string` | [801](../../src/normalize.rs#L801) | receiver-type-required |
| `finish` | `self.consume` | [802](../../src/normalize.rs#L802) | [provider::normalize::ProviderStreamDecoder::consume](../../src/normalize.rs#L810) |
| `finish` | `self             .accumulator             .finish` | [804](../../src/normalize.rs#L804) | receiver-type-required |
| `finish` | `Ok` | [807](../../src/normalize.rs#L807) | external-constructor-callback-or-unresolved |
| `consume` | `self.completed_events.saturating_add` | [812](../../src/normalize.rs#L812) | receiver-type-required |
| `consume` | `parse_ijson` | [817](../../src/normalize.rs#L817) | [provider::normalize::parse_ijson](../../src/normalize.rs#L3135) |
| `consume` | `event.data.as_bytes` | [817](../../src/normalize.rs#L817) | receiver-type-required |
| `consume` | `self.accumulator                 .consume` | [818](../../src/normalize.rs#L818) | receiver-type-required |
| `consume` | `Ok` | [821](../../src/normalize.rs#L821) | external-constructor-callback-or-unresolved |
| `validate_completed_response_call` | `Err` | [862](../../src/normalize.rs#L862), [876](../../src/normalize.rs#L876) | external-constructor-callback-or-unresolved |
| `validate_completed_response_call` | `"completed tool identity differs from response manifest".to_owned` | [862](../../src/normalize.rs#L862) | receiver-type-required |
| `validate_completed_response_call` | `required_string` | [864](../../src/normalize.rs#L864) | [provider::normalize::required_string](../../src/normalize.rs#L3167) |
| `validate_completed_response_call` | `parse_ijson` | [866](../../src/normalize.rs#L866), [867](../../src/normalize.rs#L867) | [provider::normalize::parse_ijson](../../src/normalize.rs#L3135) |
| `validate_completed_response_call` | `arguments.as_bytes` | [866](../../src/normalize.rs#L866) | receiver-type-required |
| `validate_completed_response_call` | `call.arguments.as_bytes` | [867](../../src/normalize.rs#L867) | receiver-type-required |
| `validate_completed_response_call` | `"completed tool arguments differ from response manifest".to_owned` | [876](../../src/normalize.rs#L876) | receiver-type-required |
| `validate_completed_response_call` | `Ok` | [878](../../src/normalize.rs#L878) | external-constructor-callback-or-unresolved |
| `invalid_arguments_sentinel` | `raw.len().min` | [889](../../src/normalize.rs#L889) | receiver-type-required |
| `invalid_arguments_sentinel` | `raw.len` | [889](../../src/normalize.rs#L889) | receiver-type-required |
| `invalid_arguments_sentinel` | `raw.is_char_boundary` | [890](../../src/normalize.rs#L890) | receiver-type-required |
| `invalid_arguments_detail` | `arguments         .get(INVALID_ARGUMENTS_KEY)?         .get` | [900](../../src/normalize.rs#L900) | receiver-type-required |
| `invalid_arguments_detail` | `arguments         .get` | [900](../../src/normalize.rs#L900) | receiver-type-required |
| `invalid_arguments_detail` | `Some` | [903](../../src/normalize.rs#L903) | external-constructor-callback-or-unresolved |
| `resolve_call_arguments_or_sentinel` | `resolve_call_arguments(call, dialect)         .unwrap_or_else` | [913](../../src/normalize.rs#L913) | receiver-type-required |
| `resolve_call_arguments_or_sentinel` | `resolve_call_arguments` | [913](../../src/normalize.rs#L913) | [provider::normalize::resolve_call_arguments](../../src/normalize.rs#L919) |
| `resolve_call_arguments_or_sentinel` | `invalid_arguments_sentinel` | [914](../../src/normalize.rs#L914) | [provider::normalize::invalid_arguments_sentinel](../../src/normalize.rs#L888) |
| `resolve_call_arguments` | `call.value_arguments.as_ref` | [920](../../src/normalize.rs#L920) | receiver-type-required |
| `resolve_call_arguments` | `call.arguments.is_empty` | [921](../../src/normalize.rs#L921) | receiver-type-required |
| `resolve_call_arguments` | `value.clone` | [922](../../src/normalize.rs#L922) | receiver-type-required |
| `resolve_call_arguments` | `repair_tool_arguments` | [924](../../src/normalize.rs#L924), [929](../../src/normalize.rs#L929) | [provider::normalize::repair_tool_arguments](../../src/normalize.rs#L343) |
| `resolve_call_arguments` | `call.arguments.as_bytes` | [924](../../src/normalize.rs#L924), [926](../../src/normalize.rs#L926), [929](../../src/normalize.rs#L929), [931](../../src/normalize.rs#L931) | receiver-type-required |
| `resolve_call_arguments` | `parse_ijson` | [926](../../src/normalize.rs#L926), [931](../../src/normalize.rs#L931) | [provider::normalize::parse_ijson](../../src/normalize.rs#L3135) |
| `resolve_call_arguments` | `validate_foreign_value` | [933](../../src/normalize.rs#L933) | [provider::normalize::validate_foreign_value](../../src/normalize.rs#L3146) |
| `resolve_call_arguments` | `Ok` | [934](../../src/normalize.rs#L934) | external-constructor-callback-or-unresolved |
| `mark_call_ready` | `self.calls.get_mut` | [943](../../src/normalize.rs#L943) | receiver-type-required |
| `mark_call_ready` | `Ok` | [944](../../src/normalize.rs#L944), [947](../../src/normalize.rs#L947), [960](../../src/normalize.rs#L960) | external-constructor-callback-or-unresolved |
| `mark_call_ready` | `call.id.is_empty` | [949](../../src/normalize.rs#L949) | receiver-type-required |
| `mark_call_ready` | `call.name.is_empty` | [949](../../src/normalize.rs#L949) | receiver-type-required |
| `mark_call_ready` | `Err` | [950](../../src/normalize.rs#L950) | external-constructor-callback-or-unresolved |
| `mark_call_ready` | `"completed tool arguments lack identity".to_owned` | [950](../../src/normalize.rs#L950) | receiver-type-required |
| `mark_call_ready` | `resolve_call_arguments_or_sentinel` | [952](../../src/normalize.rs#L952) | [provider::normalize::resolve_call_arguments_or_sentinel](../../src/normalize.rs#L912) |
| `mark_call_ready` | `call.id.clone` | [955](../../src/normalize.rs#L955) | receiver-type-required |
| `mark_call_ready` | `call.name.clone` | [956](../../src/normalize.rs#L956) | receiver-type-required |
| `mark_call_ready` | `self.frames.push` | [959](../../src/normalize.rs#L959) | receiver-type-required |
| `mark_call_ready` | `ProviderFrame::ToolCallReady` | [959](../../src/normalize.rs#L959) | external-constructor-callback-or-unresolved |
| `completed_fragments` | `(self.calls.values().any(&#124;call&#124; call.arguments_done)                 && !self.google_parts.is_empty())             .then` | [970](../../src/normalize.rs#L970) | receiver-type-required |
| `completed_fragments` | `self.calls.values().any` | [970](../../src/normalize.rs#L970) | receiver-type-required |
| `completed_fragments` | `self.calls.values` | [970](../../src/normalize.rs#L970) | receiver-type-required |
| `completed_fragments` | `self.google_parts.is_empty` | [971](../../src/normalize.rs#L971) | receiver-type-required |
| `completed_fragments` | `Vec::new` | [987](../../src/normalize.rs#L987) | external-constructor-callback-or-unresolved |
| `completed_fragments` | `self.calls.get(index).filter` | [989](../../src/normalize.rs#L989) | receiver-type-required |
| `completed_fragments` | `self.calls.get` | [989](../../src/normalize.rs#L989) | receiver-type-required |
| `completed_fragments` | `self.completed_items.contains` | [990](../../src/normalize.rs#L990) | receiver-type-required |
| `completed_fragments` | `call.is_none` | [990](../../src/normalize.rs#L990) | receiver-type-required |
| `completed_fragments` | `item.clone` | [993](../../src/normalize.rs#L993) | receiver-type-required |
| `completed_fragments` | `resolve_call_arguments_or_sentinel` | [995](../../src/normalize.rs#L995) | [provider::normalize::resolve_call_arguments_or_sentinel](../../src/normalize.rs#L912) |
| `completed_fragments` | `item.as_object_mut` | [996](../../src/normalize.rs#L996) | receiver-type-required |
| `completed_fragments` | `object.insert` | [998](../../src/normalize.rs#L998), [1002](../../src/normalize.rs#L1002), [1003](../../src/normalize.rs#L1003), [1005](../../src/normalize.rs#L1005), [1007](../../src/normalize.rs#L1007) | receiver-type-required |
| `completed_fragments` | `"arguments".to_owned` | [999](../../src/normalize.rs#L999), [1005](../../src/normalize.rs#L1005) | receiver-type-required |
| `completed_fragments` | `Value::String` | [1000](../../src/normalize.rs#L1000), [1002](../../src/normalize.rs#L1002), [1003](../../src/normalize.rs#L1003) | external-constructor-callback-or-unresolved |
| `completed_fragments` | `serde_json_canonicalizer::to_string(&arguments).ok` | [1000](../../src/normalize.rs#L1000) | receiver-type-required |
| `completed_fragments` | `serde_json_canonicalizer::to_string` | [1000](../../src/normalize.rs#L1000) | external-constructor-callback-or-unresolved |
| `completed_fragments` | `"call_id".to_owned` | [1002](../../src/normalize.rs#L1002) | receiver-type-required |
| `completed_fragments` | `call.id.clone` | [1002](../../src/normalize.rs#L1002) | receiver-type-required |
| `completed_fragments` | `"name".to_owned` | [1003](../../src/normalize.rs#L1003) | receiver-type-required |
| `completed_fragments` | `call.name.clone` | [1003](../../src/normalize.rs#L1003) | receiver-type-required |
| `completed_fragments` | `"input".to_owned` | [1007](../../src/normalize.rs#L1007) | receiver-type-required |
| `completed_fragments` | `fragments.push` | [1010](../../src/normalize.rs#L1010) | receiver-type-required |
| `completed_fragments` | `(!fragments.is_empty()).then_some` | [1012](../../src/normalize.rs#L1012) | receiver-type-required |
| `completed_fragments` | `fragments.is_empty` | [1012](../../src/normalize.rs#L1012) | receiver-type-required |
| `completed_fragments` | `Value::Array` | [1012](../../src/normalize.rs#L1012) | external-constructor-callback-or-unresolved |
| `consume` | `is_google_trailing_metadata` | [1022](../../src/normalize.rs#L1022) | [provider::normalize::is_google_trailing_metadata](../../src/normalize.rs#L2357) |
| `consume` | `Err` | [1024](../../src/normalize.rs#L1024) | external-constructor-callback-or-unresolved |
| `consume` | `"provider data follows terminal".to_owned` | [1024](../../src/normalize.rs#L1024) | receiver-type-required |
| `consume` | `self.responses` | [1027](../../src/normalize.rs#L1027) | [provider::normalize::StreamAccumulator::responses](../../src/normalize.rs#L1075) |
| `consume` | `self.interactions` | [1028](../../src/normalize.rs#L1028) | [provider::normalize::StreamAccumulator::interactions](../../src/normalize.rs#L1310) |
| `consume` | `self.anthropic` | [1029](../../src/normalize.rs#L1029) | [provider::normalize::StreamAccumulator::anthropic](../../src/normalize.rs#L1532) |
| `consume` | `self.chat` | [1030](../../src/normalize.rs#L1030) | [provider::normalize::StreamAccumulator::chat](../../src/normalize.rs#L1665) |
| `consume` | `self.google` | [1031](../../src/normalize.rs#L1031) | [provider::normalize::StreamAccumulator::google](../../src/normalize.rs#L1777) |
| `consume` | `value.get("type").and_then` | [1035](../../src/normalize.rs#L1035) | receiver-type-required |
| `consume` | `value.get` | [1035](../../src/normalize.rs#L1035), [1048](../../src/normalize.rs#L1048), [1059](../../src/normalize.rs#L1059), [1062](../../src/normalize.rs#L1062), [1064](../../src/normalize.rs#L1064), [1065](../../src/normalize.rs#L1065), [1066](../../src/normalize.rs#L1066) | receiver-type-required |
| `consume` | `value.get("response").and_then` | [1048](../../src/normalize.rs#L1048) | receiver-type-required |
| `consume` | `v.get` | [1048](../../src/normalize.rs#L1048), [1059](../../src/normalize.rs#L1059), [1062](../../src/normalize.rs#L1062) | receiver-type-required |
| `consume` | `value.get("interaction").and_then` | [1059](../../src/normalize.rs#L1059) | receiver-type-required |
| `consume` | `Some` | [1061](../../src/normalize.rs#L1061), [1064](../../src/normalize.rs#L1064) | external-constructor-callback-or-unresolved |
| `consume` | `value.get("message").and_then` | [1062](../../src/normalize.rs#L1062) | receiver-type-required |
| `consume` | `usage_from_any` | [1069](../../src/normalize.rs#L1069) | [provider::normalize::usage_from_any](../../src/normalize.rs#L2989) |
| `consume` | `self.frames.push` | [1070](../../src/normalize.rs#L1070) | receiver-type-required |
| `consume` | `ProviderFrame::UsageDelta` | [1070](../../src/normalize.rs#L1070) | external-constructor-callback-or-unresolved |
| `consume` | `Ok` | [1072](../../src/normalize.rs#L1072) | external-constructor-callback-or-unresolved |
| `responses` | `value.get("type").and_then` | [1076](../../src/normalize.rs#L1076) | receiver-type-required |
| `responses` | `value.get` | [1076](../../src/normalize.rs#L1076), [1099](../../src/normalize.rs#L1099), [1113](../../src/normalize.rs#L1113), [1119](../../src/normalize.rs#L1119), [1134](../../src/normalize.rs#L1134), [1249](../../src/normalize.rs#L1249), [1278](../../src/normalize.rs#L1278), [1285](../../src/normalize.rs#L1285) | receiver-type-required |
| `responses` | `delta_string` | [1078](../../src/normalize.rs#L1078), [1083](../../src/normalize.rs#L1083), [1088](../../src/normalize.rs#L1088), [1093](../../src/normalize.rs#L1093), [1125](../../src/normalize.rs#L1125) | [provider::normalize::delta_string](../../src/normalize.rs#L3159) |
| `responses` | `append_response_part_text` | [1079](../../src/normalize.rs#L1079), [1084](../../src/normalize.rs#L1084), [1089](../../src/normalize.rs#L1089) | [provider::normalize::append_response_part_text](../../src/normalize.rs#L2309) |
| `responses` | `self.push_text` | [1080](../../src/normalize.rs#L1080) | [provider::normalize::StreamAccumulator::push_text](../../src/normalize.rs#L1851) |
| `responses` | `self.push_reasoning` | [1085](../../src/normalize.rs#L1085), [1090](../../src/normalize.rs#L1090) | [provider::normalize::StreamAccumulator::push_reasoning](../../src/normalize.rs#L1856) |
| `responses` | `append_response_part_refusal` | [1094](../../src/normalize.rs#L1094) | [provider::normalize::append_response_part_refusal](../../src/normalize.rs#L2318) |
| `responses` | `self.refusal_text.push_str` | [1095](../../src/normalize.rs#L1095), [1101](../../src/normalize.rs#L1101) | receiver-type-required |
| `responses` | `self.refusal_text.is_empty` | [1098](../../src/normalize.rs#L1098), [1193](../../src/normalize.rs#L1193) | receiver-type-required |
| `responses` | `value.get("refusal").and_then` | [1099](../../src/normalize.rs#L1099) | receiver-type-required |
| `responses` | `value                     .get("output_index")                     .and_then(Value::as_u64)                     .unwrap_or` | [1105](../../src/normalize.rs#L1105), [1242](../../src/normalize.rs#L1242) | receiver-type-required |
| `responses` | `value                     .get("output_index")                     .and_then` | [1105](../../src/normalize.rs#L1105), [1242](../../src/normalize.rs#L1242) | receiver-type-required |
| `responses` | `value                     .get` | [1105](../../src/normalize.rs#L1105), [1166](../../src/normalize.rs#L1166), [1210](../../src/normalize.rs#L1210), [1242](../../src/normalize.rs#L1242) | receiver-type-required |
| `responses` | `self.calls.entry(index).or_default` | [1109](../../src/normalize.rs#L1109), [1141](../../src/normalize.rs#L1141), [1150](../../src/normalize.rs#L1150), [1246](../../src/normalize.rs#L1246) | receiver-type-required |
| `responses` | `self.calls.entry` | [1109](../../src/normalize.rs#L1109), [1141](../../src/normalize.rs#L1141), [1150](../../src/normalize.rs#L1150), [1246](../../src/normalize.rs#L1246) | receiver-type-required |
| `responses` | `Err` | [1111](../../src/normalize.rs#L1111), [1115](../../src/normalize.rs#L1115), [1121](../../src/normalize.rs#L1121), [1136](../../src/normalize.rs#L1136), [1148](../../src/normalize.rs#L1148), [1153](../../src/normalize.rs#L1153), [1164](../../src/normalize.rs#L1164), [1171](../../src/normalize.rs#L1171), [1223](../../src/normalize.rs#L1223), [1251](../../src/normalize.rs#L1251), [1257](../../src/normalize.rs#L1257), [1280](../../src/normalize.rs#L1280), [1287](../../src/normalize.rs#L1287), [1305](../../src/normalize.rs#L1305) | external-constructor-callback-or-unresolved |
| `responses` | `"tool arguments delta follows arguments.done".to_owned` | [1111](../../src/normalize.rs#L1111) | receiver-type-required |
| `responses` | `value.get("call_id").and_then` | [1113](../../src/normalize.rs#L1113) | receiver-type-required |
| `responses` | `call.id.is_empty` | [1114](../../src/normalize.rs#L1114), [1152](../../src/normalize.rs#L1152) | receiver-type-required |
| `responses` | `"tool identity changed during arguments stream".to_owned` | [1115](../../src/normalize.rs#L1115) | receiver-type-required |
| `responses` | `id.to_owned` | [1117](../../src/normalize.rs#L1117) | receiver-type-required |
| `responses` | `value.get("name").and_then` | [1119](../../src/normalize.rs#L1119), [1249](../../src/normalize.rs#L1249) | receiver-type-required |
| `responses` | `call.name.is_empty` | [1120](../../src/normalize.rs#L1120), [1129](../../src/normalize.rs#L1129), [1250](../../src/normalize.rs#L1250), [1264](../../src/normalize.rs#L1264) | receiver-type-required |
| `responses` | `"tool name changed during arguments stream".to_owned` | [1121](../../src/normalize.rs#L1121), [1251](../../src/normalize.rs#L1251) | receiver-type-required |
| `responses` | `name.to_owned` | [1123](../../src/normalize.rs#L1123), [1253](../../src/normalize.rs#L1253) | receiver-type-required |
| `responses` | `call.arguments.push_str` | [1126](../../src/normalize.rs#L1126) | receiver-type-required |
| `responses` | `self.frames.push` | [1127](../../src/normalize.rs#L1127), [1262](../../src/normalize.rs#L1262) | receiver-type-required |
| `responses` | `call.id.clone` | [1128](../../src/normalize.rs#L1128), [1263](../../src/normalize.rs#L1263) | receiver-type-required |
| `responses` | `(!call.name.is_empty()).then` | [1129](../../src/normalize.rs#L1129), [1264](../../src/normalize.rs#L1264) | receiver-type-required |
| `responses` | `call.name.clone` | [1129](../../src/normalize.rs#L1129), [1264](../../src/normalize.rs#L1264) | receiver-type-required |
| `responses` | `value.get("item").ok_or` | [1134](../../src/normalize.rs#L1134), [1285](../../src/normalize.rs#L1285) | receiver-type-required |
| `responses` | `item.is_object` | [1135](../../src/normalize.rs#L1135), [1286](../../src/normalize.rs#L1286) | receiver-type-required |
| `responses` | `item.get("type").and_then(Value::as_str).is_none` | [1135](../../src/normalize.rs#L1135), [1286](../../src/normalize.rs#L1286) | receiver-type-required |
| `responses` | `item.get("type").and_then` | [1135](../../src/normalize.rs#L1135), [1140](../../src/normalize.rs#L1140), [1286](../../src/normalize.rs#L1286) | receiver-type-required |
| `responses` | `item.get` | [1135](../../src/normalize.rs#L1135), [1140](../../src/normalize.rs#L1140), [1286](../../src/normalize.rs#L1286) | receiver-type-required |
| `responses` | `"output_item.added has an invalid item".to_owned` | [1136](../../src/normalize.rs#L1136) | receiver-type-required |
| `responses` | `optional_usize(value, "output_index")?.unwrap_or` | [1138](../../src/normalize.rs#L1138), [1289](../../src/normalize.rs#L1289) | receiver-type-required |
| `responses` | `optional_usize` | [1138](../../src/normalize.rs#L1138), [1289](../../src/normalize.rs#L1289) | [provider::normalize::optional_usize](../../src/normalize.rs#L2403) |
| `responses` | `self.response_items.insert` | [1139](../../src/normalize.rs#L1139), [1293](../../src/normalize.rs#L1293) | receiver-type-required |
| `responses` | `item.clone` | [1139](../../src/normalize.rs#L1139), [1293](../../src/normalize.rs#L1293) | receiver-type-required |
| `responses` | `Some` | [1140](../../src/normalize.rs#L1140), [1197](../../src/normalize.rs#L1197), [1208](../../src/normalize.rs#L1208), [1222](../../src/normalize.rs#L1222), [1226](../../src/normalize.rs#L1226), [1229](../../src/normalize.rs#L1229), [1234](../../src/normalize.rs#L1234) | external-constructor-callback-or-unresolved |
| `responses` | `required_string` | [1142](../../src/normalize.rs#L1142), [1143](../../src/normalize.rs#L1143), [1151](../../src/normalize.rs#L1151), [1255](../../src/normalize.rs#L1255) | [provider::normalize::required_string](../../src/normalize.rs#L3167) |
| `responses` | `dialect.is_some_and` | [1145](../../src/normalize.rs#L1145) | receiver-type-required |
| `responses` | `"native client tool search requires OpenAI Responses".into` | [1148](../../src/normalize.rs#L1148) | receiver-type-required |
| `responses` | `id.is_empty` | [1152](../../src/normalize.rs#L1152) | receiver-type-required |
| `responses` | `"native search call changed identity".into` | [1153](../../src/normalize.rs#L1153) | receiver-type-required |
| `responses` | `"tool_search".into` | [1156](../../src/normalize.rs#L1156) | receiver-type-required |
| `responses` | `"duplicate provider terminal".to_owned` | [1164](../../src/normalize.rs#L1164) | receiver-type-required |
| `responses` | `value                     .get("response")                     .ok_or` | [1166](../../src/normalize.rs#L1166) | receiver-type-required |
| `responses` | `response.get` | [1169](../../src/normalize.rs#L1169), [1203](../../src/normalize.rs#L1203), [1214](../../src/normalize.rs#L1214) | receiver-type-required |
| `responses` | `output.is_array` | [1170](../../src/normalize.rs#L1170) | receiver-type-required |
| `responses` | `"Responses terminal output must be an array".to_owned` | [1171](../../src/normalize.rs#L1171) | receiver-type-required |
| `responses` | `output                                 .as_array()                                 .expect("validated output")                                 .get(*index)                                 .ok_or` | [1175](../../src/normalize.rs#L1175) | receiver-type-required |
| `responses` | `output                                 .as_array()                                 .expect("validated output")                                 .get` | [1175](../../src/normalize.rs#L1175) | receiver-type-required |
| `responses` | `output                                 .as_array()                                 .expect` | [1175](../../src/normalize.rs#L1175) | receiver-type-required |
| `responses` | `output                                 .as_array` | [1175](../../src/normalize.rs#L1175) | receiver-type-required |
| `responses` | `validate_completed_response_call` | [1180](../../src/normalize.rs#L1180), [1291](../../src/normalize.rs#L1291) | [provider::normalize::validate_completed_response_call](../../src/normalize.rs#L860) |
| `responses` | `output                         .as_array()                         .expect("validated output")                         .iter()                         .enumerate` | [1183](../../src/normalize.rs#L1183) | receiver-type-required |
| `responses` | `output                         .as_array()                         .expect("validated output")                         .iter` | [1183](../../src/normalize.rs#L1183) | receiver-type-required |
| `responses` | `output                         .as_array()                         .expect` | [1183](../../src/normalize.rs#L1183) | receiver-type-required |
| `responses` | `output                         .as_array` | [1183](../../src/normalize.rs#L1183) | receiver-type-required |
| `responses` | `self.record_native_search_call` | [1190](../../src/normalize.rs#L1190), [1296](../../src/normalize.rs#L1296) | [provider::normalize::StreamAccumulator::record_native_search_call](../../src/normalize.rs#L1507) |
| `responses` | `extract_responses_refusal` | [1195](../../src/normalize.rs#L1195) | [provider::normalize::extract_responses_refusal](../../src/normalize.rs#L2384) |
| `responses` | `output.as_array().expect` | [1195](../../src/normalize.rs#L1195) | receiver-type-required |
| `responses` | `output.as_array` | [1195](../../src/normalize.rs#L1195) | receiver-type-required |
| `responses` | `output.clone` | [1197](../../src/normalize.rs#L1197) | receiver-type-required |
| `responses` | `response                     .get("id")                     .and_then(Value::as_str)                     .map` | [1199](../../src/normalize.rs#L1199) | receiver-type-required |
| `responses` | `response                     .get("id")                     .and_then` | [1199](../../src/normalize.rs#L1199) | receiver-type-required |
| `responses` | `response                     .get` | [1199](../../src/normalize.rs#L1199), [1204](../../src/normalize.rs#L1204) | receiver-type-required |
| `responses` | `usage_from_any` | [1203](../../src/normalize.rs#L1203) | [provider::normalize::usage_from_any](../../src/normalize.rs#L2989) |
| `responses` | `response                     .get("input_transformations")                     .filter` | [1204](../../src/normalize.rs#L1204) | receiver-type-required |
| `responses` | `v.is_array` | [1206](../../src/normalize.rs#L1206) | receiver-type-required |
| `responses` | `changes.clone` | [1208](../../src/normalize.rs#L1208) | receiver-type-required |
| `responses` | `value                     .get("type")                     .and_then(Value::as_str)                     .unwrap_or_default` | [1210](../../src/normalize.rs#L1210) | receiver-type-required |
| `responses` | `value                     .get("type")                     .and_then` | [1210](../../src/normalize.rs#L1210) | receiver-type-required |
| `responses` | `response.get("status").and_then` | [1214](../../src/normalize.rs#L1214) | receiver-type-required |
| `responses` | `responses_incomplete_finish_reason` | [1228](../../src/normalize.rs#L1228) | [provider::normalize::responses_incomplete_finish_reason](../../src/normalize.rs#L683) |
| `responses` | `responses_failed_error` | [1233](../../src/normalize.rs#L1233) | [provider::normalize::responses_failed_error](../../src/normalize.rs#L704) |
| `responses` | `finish_from_reason` | [1237](../../src/normalize.rs#L1237) | [provider::normalize::finish_from_reason](../../src/normalize.rs#L2437) |
| `responses` | `self.calls.is_empty` | [1237](../../src/normalize.rs#L1237) | receiver-type-required |
| `responses` | `call.arguments.is_empty` | [1256](../../src/normalize.rs#L1256), [1261](../../src/normalize.rs#L1261) | receiver-type-required |
| `responses` | `"arguments.done differs from streamed tool arguments".to_owned` | [1257](../../src/normalize.rs#L1257) | receiver-type-required |
| `responses` | `arguments.is_empty` | [1261](../../src/normalize.rs#L1261) | receiver-type-required |
| `responses` | `arguments.clone` | [1265](../../src/normalize.rs#L1265) | receiver-type-required |
| `responses` | `self.mark_call_ready` | [1272](../../src/normalize.rs#L1272) | [provider::normalize::StreamAccumulator::mark_call_ready](../../src/normalize.rs#L942) |
| `responses` | `value.get("part").ok_or` | [1278](../../src/normalize.rs#L1278) | receiver-type-required |
| `responses` | `part.is_object` | [1279](../../src/normalize.rs#L1279) | receiver-type-required |
| `responses` | `part.get("type").and_then(Value::as_str).is_none` | [1279](../../src/normalize.rs#L1279) | receiver-type-required |
| `responses` | `part.get("type").and_then` | [1279](../../src/normalize.rs#L1279) | receiver-type-required |
| `responses` | `part.get` | [1279](../../src/normalize.rs#L1279) | receiver-type-required |
| `responses` | `"content_part event has an invalid part".to_owned` | [1280](../../src/normalize.rs#L1280) | receiver-type-required |
| `responses` | `upsert_response_part` | [1282](../../src/normalize.rs#L1282) | [provider::normalize::upsert_response_part](../../src/normalize.rs#L2282) |
| `responses` | `part.clone` | [1282](../../src/normalize.rs#L1282) | receiver-type-required |
| `responses` | `"output_item.done has an invalid item".to_owned` | [1287](../../src/normalize.rs#L1287) | receiver-type-required |
| `responses` | `self.calls.get(&index).filter` | [1290](../../src/normalize.rs#L1290) | receiver-type-required |
| `responses` | `self.calls.get` | [1290](../../src/normalize.rs#L1290) | receiver-type-required |
| `responses` | `self.completed_items.insert` | [1294](../../src/normalize.rs#L1294) | receiver-type-required |
| `responses` | `self.record_stream_error` | [1300](../../src/normalize.rs#L1300) | [provider::normalize::StreamAccumulator::record_stream_error](../../src/normalize.rs#L1841) |
| `responses` | `"provider event lacks type".to_owned` | [1305](../../src/normalize.rs#L1305) | receiver-type-required |
| `responses` | `Ok` | [1307](../../src/normalize.rs#L1307) | external-constructor-callback-or-unresolved |
| `interactions` | `value             .get("event_type")             .or_else(&#124;&#124; value.get("type"))             .and_then` | [1311](../../src/normalize.rs#L1311) | receiver-type-required |
| `interactions` | `value             .get("event_type")             .or_else` | [1311](../../src/normalize.rs#L1311) | receiver-type-required |
| `interactions` | `value             .get` | [1311](../../src/normalize.rs#L1311) | receiver-type-required |
| `interactions` | `value.get` | [1313](../../src/normalize.rs#L1313), [1337](../../src/normalize.rs#L1337), [1366](../../src/normalize.rs#L1366) | receiver-type-required |
| `interactions` | `value                     .get("interaction")                     .ok_or` | [1317](../../src/normalize.rs#L1317), [1474](../../src/normalize.rs#L1474) | receiver-type-required |
| `interactions` | `value                     .get` | [1317](../../src/normalize.rs#L1317), [1335](../../src/normalize.rs#L1335), [1474](../../src/normalize.rs#L1474) | receiver-type-required |
| `interactions` | `Some` | [1320](../../src/normalize.rs#L1320), [1390](../../src/normalize.rs#L1390), [1444](../../src/normalize.rs#L1444), [1486](../../src/normalize.rs#L1486), [1491](../../src/normalize.rs#L1491), [1495](../../src/normalize.rs#L1495) | external-constructor-callback-or-unresolved |
| `interactions` | `required_string` | [1320](../../src/normalize.rs#L1320), [1330](../../src/normalize.rs#L1330), [1359](../../src/normalize.rs#L1359), [1360](../../src/normalize.rs#L1360), [1391](../../src/normalize.rs#L1391), [1412](../../src/normalize.rs#L1412), [1449](../../src/normalize.rs#L1449) | [provider::normalize::required_string](../../src/normalize.rs#L3167) |
| `interactions` | `self.frames.push` | [1321](../../src/normalize.rs#L1321), [1331](../../src/normalize.rs#L1331), [1438](../../src/normalize.rs#L1438) | receiver-type-required |
| `interactions` | `ProviderFrame::Status` | [1321](../../src/normalize.rs#L1321), [1331](../../src/normalize.rs#L1331) | external-constructor-callback-or-unresolved |
| `interactions` | `interaction                         .get("status")                         .and_then(Value::as_str)                         .unwrap_or("in_progress")                         .to_owned` | [1322](../../src/normalize.rs#L1322) | receiver-type-required |
| `interactions` | `interaction                         .get("status")                         .and_then(Value::as_str)                         .unwrap_or` | [1322](../../src/normalize.rs#L1322) | receiver-type-required |
| `interactions` | `interaction                         .get("status")                         .and_then` | [1322](../../src/normalize.rs#L1322) | receiver-type-required |
| `interactions` | `interaction                         .get` | [1322](../../src/normalize.rs#L1322) | receiver-type-required |
| `interactions` | `required_index` | [1334](../../src/normalize.rs#L1334), [1365](../../src/normalize.rs#L1365), [1466](../../src/normalize.rs#L1466) | [provider::normalize::required_index](../../src/normalize.rs#L2414) |
| `interactions` | `value                     .get("step")                     .or_else(&#124;&#124; value.get("content"))                     .ok_or` | [1335](../../src/normalize.rs#L1335) | receiver-type-required |
| `interactions` | `value                     .get("step")                     .or_else` | [1335](../../src/normalize.rs#L1335) | receiver-type-required |
| `interactions` | `step.get("type").and_then` | [1339](../../src/normalize.rs#L1339) | receiver-type-required |
| `interactions` | `step.get` | [1339](../../src/normalize.rs#L1339), [1344](../../src/normalize.rs#L1344), [1361](../../src/normalize.rs#L1361) | receiver-type-required |
| `interactions` | `Err` | [1340](../../src/normalize.rs#L1340), [1462](../../src/normalize.rs#L1462), [1472](../../src/normalize.rs#L1472), [1484](../../src/normalize.rs#L1484), [1502](../../src/normalize.rs#L1502) | external-constructor-callback-or-unresolved |
| `interactions` | `"step.start has an invalid step".to_owned` | [1340](../../src/normalize.rs#L1340) | receiver-type-required |
| `interactions` | `step.get("text").and_then` | [1344](../../src/normalize.rs#L1344) | receiver-type-required |
| `interactions` | `text.is_empty` | [1345](../../src/normalize.rs#L1345) | receiver-type-required |
| `interactions` | `append_interaction_content` | [1347](../../src/normalize.rs#L1347), [1370](../../src/normalize.rs#L1370), [1380](../../src/normalize.rs#L1380), [1392](../../src/normalize.rs#L1392), [1402](../../src/normalize.rs#L1402) | [provider::normalize::append_interaction_content](../../src/normalize.rs#L2185) |
| `interactions` | `self.push_text` | [1351](../../src/normalize.rs#L1351), [1376](../../src/normalize.rs#L1376) | [provider::normalize::StreamAccumulator::push_text](../../src/normalize.rs#L1851) |
| `interactions` | `text.to_owned` | [1351](../../src/normalize.rs#L1351) | receiver-type-required |
| `interactions` | `self.interaction_steps.insert` | [1353](../../src/normalize.rs#L1353), [1355](../../src/normalize.rs#L1355) | receiver-type-required |
| `interactions` | `step.clone` | [1355](../../src/normalize.rs#L1355) | receiver-type-required |
| `interactions` | `self.calls.entry(index).or_default` | [1358](../../src/normalize.rs#L1358), [1422](../../src/normalize.rs#L1422) | receiver-type-required |
| `interactions` | `self.calls.entry` | [1358](../../src/normalize.rs#L1358), [1422](../../src/normalize.rs#L1422) | receiver-type-required |
| `interactions` | `step.get("arguments").cloned` | [1361](../../src/normalize.rs#L1361) | receiver-type-required |
| `interactions` | `value.get("delta").ok_or` | [1366](../../src/normalize.rs#L1366) | receiver-type-required |
| `interactions` | `delta.get("type").and_then` | [1367](../../src/normalize.rs#L1367) | receiver-type-required |
| `interactions` | `delta.get` | [1367](../../src/normalize.rs#L1367), [1389](../../src/normalize.rs#L1389), [1423](../../src/normalize.rs#L1423), [1427](../../src/normalize.rs#L1427), [1434](../../src/normalize.rs#L1434) | receiver-type-required |
| `interactions` | `delta_string` | [1369](../../src/normalize.rs#L1369), [1379](../../src/normalize.rs#L1379), [1401](../../src/normalize.rs#L1401) | [provider::normalize::delta_string](../../src/normalize.rs#L3159) |
| `interactions` | `self.interaction_steps.entry(index).or_insert_with` | [1371](../../src/normalize.rs#L1371), [1381](../../src/normalize.rs#L1381), [1393](../../src/normalize.rs#L1393), [1403](../../src/normalize.rs#L1403) | receiver-type-required |
| `interactions` | `self.interaction_steps.entry` | [1371](../../src/normalize.rs#L1371), [1381](../../src/normalize.rs#L1381), [1393](../../src/normalize.rs#L1393), [1403](../../src/normalize.rs#L1403) | receiver-type-required |
| `interactions` | `self.push_reasoning` | [1386](../../src/normalize.rs#L1386), [1398](../../src/normalize.rs#L1398), [1408](../../src/normalize.rs#L1408) | [provider::normalize::StreamAccumulator::push_reasoning](../../src/normalize.rs#L1856) |
| `interactions` | `content.get("type").and_then` | [1390](../../src/normalize.rs#L1390) | receiver-type-required |
| `interactions` | `content.get` | [1390](../../src/normalize.rs#L1390) | receiver-type-required |
| `interactions` | `content.clone` | [1396](../../src/normalize.rs#L1396) | receiver-type-required |
| `interactions` | `self                             .interaction_steps                             .entry(index)                             .or_insert_with` | [1413](../../src/normalize.rs#L1413) | receiver-type-required |
| `interactions` | `self                             .interaction_steps                             .entry` | [1413](../../src/normalize.rs#L1413) | receiver-type-required |
| `interactions` | `step.as_object_mut()                             .ok_or("interaction step must be an object")?                             .insert` | [1417](../../src/normalize.rs#L1417) | receiver-type-required |
| `interactions` | `step.as_object_mut()                             .ok_or` | [1417](../../src/normalize.rs#L1417) | receiver-type-required |
| `interactions` | `step.as_object_mut` | [1417](../../src/normalize.rs#L1417) | receiver-type-required |
| `interactions` | `"signature".to_owned` | [1419](../../src/normalize.rs#L1419) | receiver-type-required |
| `interactions` | `Value::String` | [1419](../../src/normalize.rs#L1419) | external-constructor-callback-or-unresolved |
| `interactions` | `delta.get("id").and_then` | [1423](../../src/normalize.rs#L1423) | receiver-type-required |
| `interactions` | `id.to_owned` | [1424](../../src/normalize.rs#L1424) | receiver-type-required |
| `interactions` | `call.name.is_empty` | [1426](../../src/normalize.rs#L1426) | receiver-type-required |
| `interactions` | `delta.get("name").and_then(Value::as_str).map` | [1427](../../src/normalize.rs#L1427) | receiver-type-required |
| `interactions` | `delta.get("name").and_then` | [1427](../../src/normalize.rs#L1427) | receiver-type-required |
| `interactions` | `name.clone` | [1432](../../src/normalize.rs#L1432) | receiver-type-required |
| `interactions` | `call.arguments.push_str` | [1437](../../src/normalize.rs#L1437) | receiver-type-required |
| `interactions` | `call.id.clone` | [1439](../../src/normalize.rs#L1439) | receiver-type-required |
| `interactions` | `piece.clone` | [1441](../../src/normalize.rs#L1441) | receiver-type-required |
| `interactions` | `value.clone` | [1444](../../src/normalize.rs#L1444) | receiver-type-required |
| `interactions` | `self.calls                             .entry(index)                             .or_default()                             .arguments                             .push_str` | [1450](../../src/normalize.rs#L1450) | receiver-type-required |
| `interactions` | `self.calls                             .entry(index)                             .or_default` | [1450](../../src/normalize.rs#L1450) | receiver-type-required |
| `interactions` | `self.calls                             .entry` | [1450](../../src/normalize.rs#L1450) | receiver-type-required |
| `interactions` | `merge_delta_fields` | [1456](../../src/normalize.rs#L1456) | [provider::normalize::merge_delta_fields](../../src/normalize.rs#L2204) |
| `interactions` | `self.interaction_steps                             .entry(index)                             .or_insert_with` | [1457](../../src/normalize.rs#L1457) | receiver-type-required |
| `interactions` | `self.interaction_steps                             .entry` | [1457](../../src/normalize.rs#L1457) | receiver-type-required |
| `interactions` | `"interactions delta lacks type".to_owned` | [1462](../../src/normalize.rs#L1462) | receiver-type-required |
| `interactions` | `self.mark_call_ready` | [1467](../../src/normalize.rs#L1467) | [provider::normalize::StreamAccumulator::mark_call_ready](../../src/normalize.rs#L942) |
| `interactions` | `self.completed_items.insert` | [1468](../../src/normalize.rs#L1468) | receiver-type-required |
| `interactions` | `"duplicate provider terminal".to_owned` | [1472](../../src/normalize.rs#L1472) | receiver-type-required |
| `interactions` | `interaction                     .get("id")                     .and_then(Value::as_str)                     .map(str::to_owned)                     .or` | [1477](../../src/normalize.rs#L1477) | receiver-type-required |
| `interactions` | `interaction                     .get("id")                     .and_then(Value::as_str)                     .map` | [1477](../../src/normalize.rs#L1477) | receiver-type-required |
| `interactions` | `interaction                     .get("id")                     .and_then` | [1477](../../src/normalize.rs#L1477) | receiver-type-required |
| `interactions` | `interaction                     .get` | [1477](../../src/normalize.rs#L1477) | receiver-type-required |
| `interactions` | `self.response_identity.take` | [1481](../../src/normalize.rs#L1481) | receiver-type-required |
| `interactions` | `interaction.get` | [1482](../../src/normalize.rs#L1482), [1488](../../src/normalize.rs#L1488), [1492](../../src/normalize.rs#L1492) | receiver-type-required |
| `interactions` | `steps.is_array` | [1483](../../src/normalize.rs#L1483) | receiver-type-required |
| `interactions` | `"completed interaction steps must be an array".to_owned` | [1484](../../src/normalize.rs#L1484) | receiver-type-required |
| `interactions` | `steps.clone` | [1486](../../src/normalize.rs#L1486) | receiver-type-required |
| `interactions` | `usage_from_any` | [1488](../../src/normalize.rs#L1488) | [provider::normalize::usage_from_any](../../src/normalize.rs#L2989) |
| `interactions` | `interactions_status_outcome` | [1489](../../src/normalize.rs#L1489) | [provider::normalize::interactions_status_outcome](../../src/normalize.rs#L632) |
| `interactions` | `interaction.get("status").and_then` | [1492](../../src/normalize.rs#L1492) | receiver-type-required |
| `interactions` | `self.calls.is_empty` | [1493](../../src/normalize.rs#L1493) | receiver-type-required |
| `interactions` | `self.record_stream_error` | [1500](../../src/normalize.rs#L1500) | [provider::normalize::StreamAccumulator::record_stream_error](../../src/normalize.rs#L1841) |
| `interactions` | `"provider event lacks event_type/type".to_owned` | [1502](../../src/normalize.rs#L1502) | receiver-type-required |
| `interactions` | `Ok` | [1504](../../src/normalize.rs#L1504) | external-constructor-callback-or-unresolved |
| `record_native_search_call` | `dialect.is_some_and` | [1513](../../src/normalize.rs#L1513) | receiver-type-required |
| `record_native_search_call` | `Err` | [1514](../../src/normalize.rs#L1514), [1524](../../src/normalize.rs#L1524) | external-constructor-callback-or-unresolved |
| `record_native_search_call` | `"native client tool search requires OpenAI Responses".into` | [1514](../../src/normalize.rs#L1514) | receiver-type-required |
| `record_native_search_call` | `native_search_call` | [1516](../../src/normalize.rs#L1516) | [provider::normalize::native_search_call](../../src/normalize.rs#L2544) |
| `record_native_search_call` | `serde_json_canonicalizer::to_string(&native.arguments).map_err` | [1518](../../src/normalize.rs#L1518) | receiver-type-required |
| `record_native_search_call` | `serde_json_canonicalizer::to_string` | [1518](../../src/normalize.rs#L1518) | external-constructor-callback-or-unresolved |
| `record_native_search_call` | `e.to_string` | [1518](../../src/normalize.rs#L1518) | receiver-type-required |
| `record_native_search_call` | `self.calls.entry(index).or_default` | [1519](../../src/normalize.rs#L1519) | receiver-type-required |
| `record_native_search_call` | `self.calls.entry` | [1519](../../src/normalize.rs#L1519) | receiver-type-required |
| `record_native_search_call` | `call.id.is_empty` | [1520](../../src/normalize.rs#L1520) | receiver-type-required |
| `record_native_search_call` | `call.name.is_empty` | [1521](../../src/normalize.rs#L1521) | receiver-type-required |
| `record_native_search_call` | `call.arguments.is_empty` | [1522](../../src/normalize.rs#L1522) | receiver-type-required |
| `record_native_search_call` | `"native search call changed identity or arguments".into` | [1524](../../src/normalize.rs#L1524) | receiver-type-required |
| `record_native_search_call` | `Ok` | [1529](../../src/normalize.rs#L1529) | external-constructor-callback-or-unresolved |
| `anthropic` | `value.get("type").and_then` | [1534](../../src/normalize.rs#L1534) | receiver-type-required |
| `anthropic` | `value.get` | [1534](../../src/normalize.rs#L1534), [1536](../../src/normalize.rs#L1536), [1547](../../src/normalize.rs#L1547), [1579](../../src/normalize.rs#L1579), [1638](../../src/normalize.rs#L1638), [1648](../../src/normalize.rs#L1648), [1653](../../src/normalize.rs#L1653) | receiver-type-required |
| `anthropic` | `value.get("message").ok_or` | [1536](../../src/normalize.rs#L1536) | receiver-type-required |
| `anthropic` | `message.get("id").and_then(Value::as_str).map` | [1538](../../src/normalize.rs#L1538) | receiver-type-required |
| `anthropic` | `message.get("id").and_then` | [1538](../../src/normalize.rs#L1538) | receiver-type-required |
| `anthropic` | `message.get` | [1538](../../src/normalize.rs#L1538), [1539](../../src/normalize.rs#L1539) | receiver-type-required |
| `anthropic` | `usage_from_any` | [1539](../../src/normalize.rs#L1539), [1653](../../src/normalize.rs#L1653) | [provider::normalize::usage_from_any](../../src/normalize.rs#L2989) |
| `anthropic` | `message                     .get("input_transformations")                     .filter(&#124;v&#124; v.is_array())                     .cloned` | [1540](../../src/normalize.rs#L1540) | receiver-type-required |
| `anthropic` | `message                     .get("input_transformations")                     .filter` | [1540](../../src/normalize.rs#L1540) | receiver-type-required |
| `anthropic` | `message                     .get` | [1540](../../src/normalize.rs#L1540) | receiver-type-required |
| `anthropic` | `v.is_array` | [1542](../../src/normalize.rs#L1542), [1649](../../src/normalize.rs#L1649) | receiver-type-required |
| `anthropic` | `required_index` | [1546](../../src/normalize.rs#L1546), [1578](../../src/normalize.rs#L1578), [1626](../../src/normalize.rs#L1626) | [provider::normalize::required_index](../../src/normalize.rs#L2414) |
| `anthropic` | `value.get("content_block").ok_or` | [1547](../../src/normalize.rs#L1547) | receiver-type-required |
| `anthropic` | `block.is_object` | [1548](../../src/normalize.rs#L1548) | receiver-type-required |
| `anthropic` | `block.get("type").and_then(Value::as_str).is_none` | [1548](../../src/normalize.rs#L1548) | receiver-type-required |
| `anthropic` | `block.get("type").and_then` | [1548](../../src/normalize.rs#L1548), [1552](../../src/normalize.rs#L1552) | receiver-type-required |
| `anthropic` | `block.get` | [1548](../../src/normalize.rs#L1548), [1552](../../src/normalize.rs#L1552), [1571](../../src/normalize.rs#L1571) | receiver-type-required |
| `anthropic` | `Err` | [1549](../../src/normalize.rs#L1549), [1574](../../src/normalize.rs#L1574), [1607](../../src/normalize.rs#L1607), [1622](../../src/normalize.rs#L1622), [1660](../../src/normalize.rs#L1660) | external-constructor-callback-or-unresolved |
| `anthropic` | `"anthropic content block lacks type".to_owned` | [1549](../../src/normalize.rs#L1549), [1574](../../src/normalize.rs#L1574) | receiver-type-required |
| `anthropic` | `self.anthropic_blocks.insert` | [1551](../../src/normalize.rs#L1551) | receiver-type-required |
| `anthropic` | `block.clone` | [1551](../../src/normalize.rs#L1551) | receiver-type-required |
| `anthropic` | `self.push_text` | [1553](../../src/normalize.rs#L1553), [1584](../../src/normalize.rs#L1584) | [provider::normalize::StreamAccumulator::push_text](../../src/normalize.rs#L1851) |
| `anthropic` | `block                             .get("text")                             .and_then(Value::as_str)                             .unwrap_or("")                             .to_owned` | [1554](../../src/normalize.rs#L1554) | receiver-type-required |
| `anthropic` | `block                             .get("text")                             .and_then(Value::as_str)                             .unwrap_or` | [1554](../../src/normalize.rs#L1554) | receiver-type-required |
| `anthropic` | `block                             .get("text")                             .and_then` | [1554](../../src/normalize.rs#L1554) | receiver-type-required |
| `anthropic` | `block                             .get` | [1554](../../src/normalize.rs#L1554), [1561](../../src/normalize.rs#L1561) | receiver-type-required |
| `anthropic` | `self.push_reasoning` | [1560](../../src/normalize.rs#L1560), [1593](../../src/normalize.rs#L1593) | [provider::normalize::StreamAccumulator::push_reasoning](../../src/normalize.rs#L1856) |
| `anthropic` | `block                             .get("thinking")                             .and_then(Value::as_str)                             .unwrap_or("")                             .to_owned` | [1561](../../src/normalize.rs#L1561) | receiver-type-required |
| `anthropic` | `block                             .get("thinking")                             .and_then(Value::as_str)                             .unwrap_or` | [1561](../../src/normalize.rs#L1561) | receiver-type-required |
| `anthropic` | `block                             .get("thinking")                             .and_then` | [1561](../../src/normalize.rs#L1561) | receiver-type-required |
| `anthropic` | `self.calls.entry(index).or_default` | [1568](../../src/normalize.rs#L1568), [1605](../../src/normalize.rs#L1605) | receiver-type-required |
| `anthropic` | `self.calls.entry` | [1568](../../src/normalize.rs#L1568), [1605](../../src/normalize.rs#L1605) | receiver-type-required |
| `anthropic` | `required_string` | [1569](../../src/normalize.rs#L1569), [1570](../../src/normalize.rs#L1570), [1596](../../src/normalize.rs#L1596) | [provider::normalize::required_string](../../src/normalize.rs#L3167) |
| `anthropic` | `block.get("input").cloned` | [1571](../../src/normalize.rs#L1571) | receiver-type-required |
| `anthropic` | `value.get("delta").ok_or` | [1579](../../src/normalize.rs#L1579), [1638](../../src/normalize.rs#L1638) | receiver-type-required |
| `anthropic` | `delta.get("type").and_then` | [1580](../../src/normalize.rs#L1580) | receiver-type-required |
| `anthropic` | `delta.get` | [1580](../../src/normalize.rs#L1580), [1640](../../src/normalize.rs#L1640), [1643](../../src/normalize.rs#L1643) | receiver-type-required |
| `anthropic` | `delta_string` | [1582](../../src/normalize.rs#L1582), [1587](../../src/normalize.rs#L1587), [1604](../../src/normalize.rs#L1604) | [provider::normalize::delta_string](../../src/normalize.rs#L3159) |
| `anthropic` | `append_string_field` | [1583](../../src/normalize.rs#L1583), [1588](../../src/normalize.rs#L1588), [1597](../../src/normalize.rs#L1597) | [provider::normalize::append_string_field](../../src/normalize.rs#L2156) |
| `anthropic` | `self.anthropic_blocks.get_mut` | [1583](../../src/normalize.rs#L1583), [1589](../../src/normalize.rs#L1589), [1598](../../src/normalize.rs#L1598) | receiver-type-required |
| `anthropic` | `"tool arguments changed after the block stopped".to_owned` | [1607](../../src/normalize.rs#L1607) | receiver-type-required |
| `anthropic` | `call.arguments.push_str` | [1609](../../src/normalize.rs#L1609) | receiver-type-required |
| `anthropic` | `self.frames.push` | [1610](../../src/normalize.rs#L1610) | receiver-type-required |
| `anthropic` | `call.id.clone` | [1611](../../src/normalize.rs#L1611) | receiver-type-required |
| `anthropic` | `(!call.name.is_empty()).then` | [1612](../../src/normalize.rs#L1612) | receiver-type-required |
| `anthropic` | `call.name.is_empty` | [1612](../../src/normalize.rs#L1612) | receiver-type-required |
| `anthropic` | `call.name.clone` | [1612](../../src/normalize.rs#L1612) | receiver-type-required |
| `anthropic` | `merge_delta_fields` | [1616](../../src/normalize.rs#L1616) | [provider::normalize::merge_delta_fields](../../src/normalize.rs#L2204) |
| `anthropic` | `self.anthropic_blocks                             .get_mut(&index)                             .ok_or` | [1617](../../src/normalize.rs#L1617) | receiver-type-required |
| `anthropic` | `self.anthropic_blocks                             .get_mut` | [1617](../../src/normalize.rs#L1617) | receiver-type-required |
| `anthropic` | `"anthropic delta lacks type".to_owned` | [1622](../../src/normalize.rs#L1622) | receiver-type-required |
| `anthropic` | `self.mark_call_ready` | [1627](../../src/normalize.rs#L1627), [1633](../../src/normalize.rs#L1633) | [provider::normalize::StreamAccumulator::mark_call_ready](../../src/normalize.rs#L942) |
| `anthropic` | `self.completed_items.insert` | [1628](../../src/normalize.rs#L1628) | receiver-type-required |
| `anthropic` | `self.calls.keys().copied().collect::<Vec<_>>` | [1631](../../src/normalize.rs#L1631) | receiver-type-required |
| `anthropic` | `self.calls.keys().copied` | [1631](../../src/normalize.rs#L1631) | receiver-type-required |
| `anthropic` | `self.calls.keys` | [1631](../../src/normalize.rs#L1631) | receiver-type-required |
| `anthropic` | `Some` | [1639](../../src/normalize.rs#L1639), [1644](../../src/normalize.rs#L1644), [1651](../../src/normalize.rs#L1651) | external-constructor-callback-or-unresolved |
| `anthropic` | `finish_from_reason` | [1639](../../src/normalize.rs#L1639) | [provider::normalize::finish_from_reason](../../src/normalize.rs#L2437) |
| `anthropic` | `delta.get("stop_reason").and_then` | [1640](../../src/normalize.rs#L1640) | receiver-type-required |
| `anthropic` | `self.calls.is_empty` | [1641](../../src/normalize.rs#L1641) | receiver-type-required |
| `anthropic` | `delta.get("stop_details").filter` | [1643](../../src/normalize.rs#L1643) | receiver-type-required |
| `anthropic` | `value.is_null` | [1643](../../src/normalize.rs#L1643) | receiver-type-required |
| `anthropic` | `details.clone` | [1644](../../src/normalize.rs#L1644) | receiver-type-required |
| `anthropic` | `delta                     .get("input_transformations")                     .or_else(&#124;&#124; value.get("input_transformations"))                     .filter` | [1646](../../src/normalize.rs#L1646) | receiver-type-required |
| `anthropic` | `delta                     .get("input_transformations")                     .or_else` | [1646](../../src/normalize.rs#L1646) | receiver-type-required |
| `anthropic` | `delta                     .get` | [1646](../../src/normalize.rs#L1646) | receiver-type-required |
| `anthropic` | `changes.clone` | [1651](../../src/normalize.rs#L1651) | receiver-type-required |
| `anthropic` | `merge_usage` | [1654](../../src/normalize.rs#L1654) | [provider::normalize::merge_usage](../../src/normalize.rs#L2418) |
| `anthropic` | `self.record_stream_error` | [1658](../../src/normalize.rs#L1658) | [provider::normalize::StreamAccumulator::record_stream_error](../../src/normalize.rs#L1841) |
| `anthropic` | `"provider event lacks type".to_owned` | [1660](../../src/normalize.rs#L1660) | receiver-type-required |
| `anthropic` | `Ok` | [1662](../../src/normalize.rs#L1662) | external-constructor-callback-or-unresolved |
| `chat` | `self             .response_identity             .take()             .or_else` | [1666](../../src/normalize.rs#L1666) | receiver-type-required |
| `chat` | `self             .response_identity             .take` | [1666](../../src/normalize.rs#L1666) | receiver-type-required |
| `chat` | `value.get("id").and_then(Value::as_str).map` | [1669](../../src/normalize.rs#L1669) | receiver-type-required |
| `chat` | `value.get("id").and_then` | [1669](../../src/normalize.rs#L1669) | receiver-type-required |
| `chat` | `value.get` | [1669](../../src/normalize.rs#L1669), [1670](../../src/normalize.rs#L1670), [1684](../../src/normalize.rs#L1684) | receiver-type-required |
| `chat` | `usage_from_any` | [1670](../../src/normalize.rs#L1670), [1684](../../src/normalize.rs#L1684), [1685](../../src/normalize.rs#L1685) | [provider::normalize::usage_from_any](../../src/normalize.rs#L2989) |
| `chat` | `Some` | [1671](../../src/normalize.rs#L1671), [1682](../../src/normalize.rs#L1682), [1683](../../src/normalize.rs#L1683), [1687](../../src/normalize.rs#L1687), [1765](../../src/normalize.rs#L1765) | external-constructor-callback-or-unresolved |
| `chat` | `value             .get("choices")             .and_then(Value::as_array)             .into_iter()             .flatten` | [1673](../../src/normalize.rs#L1673) | receiver-type-required |
| `chat` | `value             .get("choices")             .and_then(Value::as_array)             .into_iter` | [1673](../../src/normalize.rs#L1673) | receiver-type-required |
| `chat` | `value             .get("choices")             .and_then` | [1673](../../src/normalize.rs#L1673) | receiver-type-required |
| `chat` | `value             .get` | [1673](../../src/normalize.rs#L1673) | receiver-type-required |
| `chat` | `choice.get("index").and_then` | [1683](../../src/normalize.rs#L1683) | receiver-type-required |
| `chat` | `choice.get` | [1683](../../src/normalize.rs#L1683), [1685](../../src/normalize.rs#L1685), [1689](../../src/normalize.rs#L1689), [1763](../../src/normalize.rs#L1763) | receiver-type-required |
| `chat` | `usage_from_any(value.get("usage")).is_none` | [1684](../../src/normalize.rs#L1684) | receiver-type-required |
| `chat` | `delta                     .as_object()                     .ok_or` | [1690](../../src/normalize.rs#L1690) | receiver-type-required |
| `chat` | `delta                     .as_object` | [1690](../../src/normalize.rs#L1690) | receiver-type-required |
| `chat` | `self.finish_reason.is_some` | [1693](../../src/normalize.rs#L1693) | receiver-type-required |
| `chat` | `delta_object.values().any` | [1694](../../src/normalize.rs#L1694) | receiver-type-required |
| `chat` | `delta_object.values` | [1694](../../src/normalize.rs#L1694) | receiver-type-required |
| `chat` | `value.is_null` | [1694](../../src/normalize.rs#L1694) | receiver-type-required |
| `chat` | `Err` | [1696](../../src/normalize.rs#L1696) | external-constructor-callback-or-unresolved |
| `chat` | `"chat content follows finish_reason".to_owned` | [1696](../../src/normalize.rs#L1696) | receiver-type-required |
| `chat` | `self.chat_message.insert` | [1705](../../src/normalize.rs#L1705) | receiver-type-required |
| `chat` | `key.clone` | [1705](../../src/normalize.rs#L1705) | receiver-type-required |
| `chat` | `value.clone` | [1705](../../src/normalize.rs#L1705) | receiver-type-required |
| `chat` | `delta.get("content").and_then` | [1707](../../src/normalize.rs#L1707) | receiver-type-required |
| `chat` | `delta.get` | [1707](../../src/normalize.rs#L1707), [1711](../../src/normalize.rs#L1711), [1716](../../src/normalize.rs#L1716) | receiver-type-required |
| `chat` | `append_map_string` | [1708](../../src/normalize.rs#L1708), [1717](../../src/normalize.rs#L1717) | [provider::normalize::append_map_string](../../src/normalize.rs#L2166) |
| `chat` | `self.push_text` | [1709](../../src/normalize.rs#L1709) | [provider::normalize::StreamAccumulator::push_text](../../src/normalize.rs#L1851) |
| `chat` | `text.to_owned` | [1709](../../src/normalize.rs#L1709) | receiver-type-required |
| `chat` | `delta.get("reasoning_content").is_some` | [1711](../../src/normalize.rs#L1711) | receiver-type-required |
| `chat` | `delta.get(reasoning_field).and_then` | [1716](../../src/normalize.rs#L1716) | receiver-type-required |
| `chat` | `self.push_reasoning` | [1718](../../src/normalize.rs#L1718) | [provider::normalize::StreamAccumulator::push_reasoning](../../src/normalize.rs#L1856) |
| `chat` | `reasoning.to_owned` | [1718](../../src/normalize.rs#L1718) | receiver-type-required |
| `chat` | `delta                     .get("tool_calls")                     .and_then(Value::as_array)                     .into_iter()                     .flatten` | [1720](../../src/normalize.rs#L1720) | receiver-type-required |
| `chat` | `delta                     .get("tool_calls")                     .and_then(Value::as_array)                     .into_iter` | [1720](../../src/normalize.rs#L1720) | receiver-type-required |
| `chat` | `delta                     .get("tool_calls")                     .and_then` | [1720](../../src/normalize.rs#L1720) | receiver-type-required |
| `chat` | `delta                     .get` | [1720](../../src/normalize.rs#L1720) | receiver-type-required |
| `chat` | `item.get("index").and_then(Value::as_u64).unwrap_or` | [1726](../../src/normalize.rs#L1726) | receiver-type-required |
| `chat` | `item.get("index").and_then` | [1726](../../src/normalize.rs#L1726) | receiver-type-required |
| `chat` | `item.get` | [1726](../../src/normalize.rs#L1726), [1734](../../src/normalize.rs#L1734), [1737](../../src/normalize.rs#L1737) | receiver-type-required |
| `chat` | `merge_chat_tool_delta` | [1727](../../src/normalize.rs#L1727) | [provider::normalize::merge_chat_tool_delta](../../src/normalize.rs#L2245) |
| `chat` | `self.chat_tool_calls                             .entry(index)                             .or_insert_with` | [1728](../../src/normalize.rs#L1728) | receiver-type-required |
| `chat` | `self.chat_tool_calls                             .entry` | [1728](../../src/normalize.rs#L1728) | receiver-type-required |
| `chat` | `self.calls.entry(index).or_default` | [1733](../../src/normalize.rs#L1733) | receiver-type-required |
| `chat` | `self.calls.entry` | [1733](../../src/normalize.rs#L1733) | receiver-type-required |
| `chat` | `item.get("id").and_then` | [1734](../../src/normalize.rs#L1734) | receiver-type-required |
| `chat` | `id.to_owned` | [1735](../../src/normalize.rs#L1735) | receiver-type-required |
| `chat` | `call.name.is_empty` | [1738](../../src/normalize.rs#L1738) | receiver-type-required |
| `chat` | `function                                 .get("name")                                 .and_then(Value::as_str)                                 .map` | [1739](../../src/normalize.rs#L1739) | receiver-type-required |
| `chat` | `function                                 .get("name")                                 .and_then` | [1739](../../src/normalize.rs#L1739) | receiver-type-required |
| `chat` | `function                                 .get` | [1739](../../src/normalize.rs#L1739) | receiver-type-required |
| `chat` | `name.clone` | [1747](../../src/normalize.rs#L1747) | receiver-type-required |
| `chat` | `function                             .get("arguments")                             .and_then(Value::as_str)                             .unwrap_or("")                             .to_owned` | [1749](../../src/normalize.rs#L1749) | receiver-type-required |
| `chat` | `function                             .get("arguments")                             .and_then(Value::as_str)                             .unwrap_or` | [1749](../../src/normalize.rs#L1749) | receiver-type-required |
| `chat` | `function                             .get("arguments")                             .and_then` | [1749](../../src/normalize.rs#L1749) | receiver-type-required |
| `chat` | `function                             .get` | [1749](../../src/normalize.rs#L1749) | receiver-type-required |
| `chat` | `call.arguments.push_str` | [1754](../../src/normalize.rs#L1754) | receiver-type-required |
| `chat` | `self.frames.push` | [1755](../../src/normalize.rs#L1755) | receiver-type-required |
| `chat` | `call.id.clone` | [1756](../../src/normalize.rs#L1756) | receiver-type-required |
| `chat` | `choice.get("finish_reason").and_then` | [1763](../../src/normalize.rs#L1763) | receiver-type-required |
| `chat` | `finish_from_reason` | [1765](../../src/normalize.rs#L1765) | [provider::normalize::finish_from_reason](../../src/normalize.rs#L2437) |
| `chat` | `self.calls.is_empty` | [1765](../../src/normalize.rs#L1765) | receiver-type-required |
| `chat` | `self.calls.keys().copied().collect::<Vec<_>>` | [1768](../../src/normalize.rs#L1768) | receiver-type-required |
| `chat` | `self.calls.keys().copied` | [1768](../../src/normalize.rs#L1768) | receiver-type-required |
| `chat` | `self.calls.keys` | [1768](../../src/normalize.rs#L1768) | receiver-type-required |
| `chat` | `self.mark_call_ready` | [1770](../../src/normalize.rs#L1770) | [provider::normalize::StreamAccumulator::mark_call_ready](../../src/normalize.rs#L942) |
| `chat` | `Ok` | [1774](../../src/normalize.rs#L1774) | external-constructor-callback-or-unresolved |
| `google` | `self.response_identity.take().or_else` | [1778](../../src/normalize.rs#L1778) | receiver-type-required |
| `google` | `self.response_identity.take` | [1778](../../src/normalize.rs#L1778) | receiver-type-required |
| `google` | `value                 .get("responseId")                 .and_then(Value::as_str)                 .map` | [1779](../../src/normalize.rs#L1779) | receiver-type-required |
| `google` | `value                 .get("responseId")                 .and_then` | [1779](../../src/normalize.rs#L1779) | receiver-type-required |
| `google` | `value                 .get` | [1779](../../src/normalize.rs#L1779), [1788](../../src/normalize.rs#L1788) | receiver-type-required |
| `google` | `usage_from_any` | [1784](../../src/normalize.rs#L1784) | [provider::normalize::usage_from_any](../../src/normalize.rs#L2989) |
| `google` | `value.get` | [1784](../../src/normalize.rs#L1784), [1787](../../src/normalize.rs#L1787), [1794](../../src/normalize.rs#L1794) | receiver-type-required |
| `google` | `Some` | [1785](../../src/normalize.rs#L1785), [1793](../../src/normalize.rs#L1793), [1834](../../src/normalize.rs#L1834) | external-constructor-callback-or-unresolved |
| `google` | `value.get("promptFeedback").is_some` | [1787](../../src/normalize.rs#L1787) | receiver-type-required |
| `google` | `value                 .get("candidates")                 .and_then(Value::as_array)                 .is_none_or` | [1788](../../src/normalize.rs#L1788) | receiver-type-required |
| `google` | `value                 .get("candidates")                 .and_then` | [1788](../../src/normalize.rs#L1788) | receiver-type-required |
| `google` | `value.get("promptFeedback").cloned` | [1794](../../src/normalize.rs#L1794) | receiver-type-required |
| `google` | `Ok` | [1796](../../src/normalize.rs#L1796), [1838](../../src/normalize.rs#L1838) | external-constructor-callback-or-unresolved |
| `google` | `value             .get("candidates")             .and_then(Value::as_array)             .into_iter()             .flatten` | [1798](../../src/normalize.rs#L1798) | receiver-type-required |
| `google` | `value             .get("candidates")             .and_then(Value::as_array)             .into_iter` | [1798](../../src/normalize.rs#L1798) | receiver-type-required |
| `google` | `value             .get("candidates")             .and_then` | [1798](../../src/normalize.rs#L1798) | receiver-type-required |
| `google` | `value             .get` | [1798](../../src/normalize.rs#L1798) | receiver-type-required |
| `google` | `candidate                 .pointer("/content/parts")                 .and_then(Value::as_array)                 .into_iter()                 .flatten` | [1804](../../src/normalize.rs#L1804) | receiver-type-required |
| `google` | `candidate                 .pointer("/content/parts")                 .and_then(Value::as_array)                 .into_iter` | [1804](../../src/normalize.rs#L1804) | receiver-type-required |
| `google` | `candidate                 .pointer("/content/parts")                 .and_then` | [1804](../../src/normalize.rs#L1804) | receiver-type-required |
| `google` | `candidate                 .pointer` | [1804](../../src/normalize.rs#L1804) | receiver-type-required |
| `google` | `self.google_parts.push` | [1810](../../src/normalize.rs#L1810) | receiver-type-required |
| `google` | `part.clone` | [1810](../../src/normalize.rs#L1810) | receiver-type-required |
| `google` | `part.get("text").and_then` | [1811](../../src/normalize.rs#L1811) | receiver-type-required |
| `google` | `part.get` | [1811](../../src/normalize.rs#L1811), [1822](../../src/normalize.rs#L1822) | receiver-type-required |
| `google` | `part                         .get("thought")                         .and_then(Value::as_bool)                         .unwrap_or` | [1812](../../src/normalize.rs#L1812) | receiver-type-required |
| `google` | `part                         .get("thought")                         .and_then` | [1812](../../src/normalize.rs#L1812) | receiver-type-required |
| `google` | `part                         .get` | [1812](../../src/normalize.rs#L1812) | receiver-type-required |
| `google` | `self.push_reasoning` | [1817](../../src/normalize.rs#L1817) | [provider::normalize::StreamAccumulator::push_reasoning](../../src/normalize.rs#L1856) |
| `google` | `text.to_owned` | [1817](../../src/normalize.rs#L1817), [1819](../../src/normalize.rs#L1819) | receiver-type-required |
| `google` | `self.push_text` | [1819](../../src/normalize.rs#L1819) | [provider::normalize::StreamAccumulator::push_text](../../src/normalize.rs#L1851) |
| `google` | `self.calls.len` | [1823](../../src/normalize.rs#L1823) | receiver-type-required |
| `google` | `google_function_call_id` | [1824](../../src/normalize.rs#L1824) | [provider::normalize::google_function_call_id](../../src/normalize.rs#L2854) |
| `google` | `self.calls.entry(index).or_default` | [1825](../../src/normalize.rs#L1825) | receiver-type-required |
| `google` | `self.calls.entry` | [1825](../../src/normalize.rs#L1825) | receiver-type-required |
| `google` | `required_string` | [1827](../../src/normalize.rs#L1827) | [provider::normalize::required_string](../../src/normalize.rs#L3167) |
| `google` | `function.get("args").cloned` | [1828](../../src/normalize.rs#L1828) | receiver-type-required |
| `google` | `function.get` | [1828](../../src/normalize.rs#L1828) | receiver-type-required |
| `google` | `self.mark_call_ready` | [1829](../../src/normalize.rs#L1829) | [provider::normalize::StreamAccumulator::mark_call_ready](../../src/normalize.rs#L942) |
| `google` | `candidate.get("finishReason").and_then` | [1832](../../src/normalize.rs#L1832) | receiver-type-required |
| `google` | `candidate.get` | [1832](../../src/normalize.rs#L1832) | receiver-type-required |
| `google` | `finish_from_reason` | [1834](../../src/normalize.rs#L1834) | [provider::normalize::finish_from_reason](../../src/normalize.rs#L2437) |
| `google` | `self.calls.is_empty` | [1834](../../src/normalize.rs#L1834) | receiver-type-required |
| `record_stream_error` | `Some` | [1842](../../src/normalize.rs#L1842), [1843](../../src/normalize.rs#L1843) | external-constructor-callback-or-unresolved |
| `record_stream_error` | `value.get("error").unwrap_or(value).clone` | [1842](../../src/normalize.rs#L1842) | receiver-type-required |
| `record_stream_error` | `value.get("error").unwrap_or` | [1842](../../src/normalize.rs#L1842) | receiver-type-required |
| `record_stream_error` | `value.get` | [1842](../../src/normalize.rs#L1842) | receiver-type-required |
| `record_stream_error` | `is_context_overflow` | [1843](../../src/normalize.rs#L1843) | [provider::normalize::is_context_overflow](../../src/normalize.rs#L588) |
| `push_text` | `self.text.push_str` | [1852](../../src/normalize.rs#L1852) | receiver-type-required |
| `push_text` | `self.frames.push` | [1853](../../src/normalize.rs#L1853) | receiver-type-required |
| `push_text` | `ProviderFrame::TextDelta` | [1853](../../src/normalize.rs#L1853) | external-constructor-callback-or-unresolved |
| `push_reasoning` | `self.reasoning.push_str` | [1857](../../src/normalize.rs#L1857) | receiver-type-required |
| `push_reasoning` | `self.frames.push` | [1858](../../src/normalize.rs#L1858) | receiver-type-required |
| `push_reasoning` | `ProviderFrame::ReasoningDelta` | [1858](../../src/normalize.rs#L1858) | external-constructor-callback-or-unresolved |
| `finish` | `Err` | [1868](../../src/normalize.rs#L1868), [1882](../../src/normalize.rs#L1882), [1928](../../src/normalize.rs#L1928) | external-constructor-callback-or-unresolved |
| `finish` | `"provider stream ended without terminal".to_owned` | [1868](../../src/normalize.rs#L1868) | receiver-type-required |
| `finish` | `Vec::new` | [1870](../../src/normalize.rs#L1870), [1879](../../src/normalize.rs#L1879) | external-constructor-callback-or-unresolved |
| `finish` | `self.reasoning.is_empty` | [1871](../../src/normalize.rs#L1871) | receiver-type-required |
| `finish` | `content.push` | [1872](../../src/normalize.rs#L1872), [1877](../../src/normalize.rs#L1877) | receiver-type-required |
| `finish` | `ContentBlock::Reasoning` | [1872](../../src/normalize.rs#L1872) | external-constructor-callback-or-unresolved |
| `finish` | `self.reasoning.trim_end().to_owned` | [1873](../../src/normalize.rs#L1873) | receiver-type-required |
| `finish` | `self.reasoning.trim_end` | [1873](../../src/normalize.rs#L1873) | receiver-type-required |
| `finish` | `self.text.is_empty` | [1876](../../src/normalize.rs#L1876) | receiver-type-required |
| `finish` | `ContentBlock::Text` | [1877](../../src/normalize.rs#L1877) | external-constructor-callback-or-unresolved |
| `finish` | `call.id.is_empty` | [1881](../../src/normalize.rs#L1881) | receiver-type-required |
| `finish` | `call.name.is_empty` | [1881](../../src/normalize.rs#L1881) | receiver-type-required |
| `finish` | `"missing tool call identity".to_owned` | [1882](../../src/normalize.rs#L1882) | receiver-type-required |
| `finish` | `resolve_call_arguments_or_sentinel` | [1884](../../src/normalize.rs#L1884) | [provider::normalize::resolve_call_arguments_or_sentinel](../../src/normalize.rs#L912) |
| `finish` | `self.anthropic_blocks.get_mut` | [1885](../../src/normalize.rs#L1885) | receiver-type-required |
| `finish` | `block                     .as_object_mut()                     .ok_or("anthropic content block must be an object")?                     .insert` | [1886](../../src/normalize.rs#L1886) | receiver-type-required |
| `finish` | `block                     .as_object_mut()                     .ok_or` | [1886](../../src/normalize.rs#L1886) | receiver-type-required |
| `finish` | `block                     .as_object_mut` | [1886](../../src/normalize.rs#L1886) | receiver-type-required |
| `finish` | `"input".to_owned` | [1889](../../src/normalize.rs#L1889) | receiver-type-required |
| `finish` | `arguments.clone` | [1889](../../src/normalize.rs#L1889), [1894](../../src/normalize.rs#L1894) | receiver-type-required |
| `finish` | `self.interaction_steps.get_mut` | [1891](../../src/normalize.rs#L1891) | receiver-type-required |
| `finish` | `step.as_object_mut()                     .ok_or("interaction step must be an object")?                     .insert` | [1892](../../src/normalize.rs#L1892) | receiver-type-required |
| `finish` | `step.as_object_mut()                     .ok_or` | [1892](../../src/normalize.rs#L1892) | receiver-type-required |
| `finish` | `step.as_object_mut` | [1892](../../src/normalize.rs#L1892) | receiver-type-required |
| `finish` | `"arguments".to_owned` | [1894](../../src/normalize.rs#L1894), [1901](../../src/normalize.rs#L1901), [1948](../../src/normalize.rs#L1948) | receiver-type-required |
| `finish` | `self.response_items.get_mut` | [1896](../../src/normalize.rs#L1896) | receiver-type-required |
| `finish` | `item                     .as_object_mut()                     .ok_or` | [1897](../../src/normalize.rs#L1897) | receiver-type-required |
| `finish` | `item                     .as_object_mut` | [1897](../../src/normalize.rs#L1897) | receiver-type-required |
| `finish` | `object.insert` | [1900](../../src/normalize.rs#L1900), [1907](../../src/normalize.rs#L1907), [1908](../../src/normalize.rs#L1908), [1937](../../src/normalize.rs#L1937) | receiver-type-required |
| `finish` | `Value::String` | [1902](../../src/normalize.rs#L1902), [1907](../../src/normalize.rs#L1907), [1908](../../src/normalize.rs#L1908), [1937](../../src/normalize.rs#L1937), [1940](../../src/normalize.rs#L1940), [1946](../../src/normalize.rs#L1946), [1949](../../src/normalize.rs#L1949), [1962](../../src/normalize.rs#L1962) | external-constructor-callback-or-unresolved |
| `finish` | `serde_json_canonicalizer::to_string(&arguments)                             .map_err` | [1903](../../src/normalize.rs#L1903) | receiver-type-required |
| `finish` | `serde_json_canonicalizer::to_string` | [1903](../../src/normalize.rs#L1903), [1950](../../src/normalize.rs#L1950) | external-constructor-callback-or-unresolved |
| `finish` | `error.to_string` | [1904](../../src/normalize.rs#L1904), [1951](../../src/normalize.rs#L1951) | receiver-type-required |
| `finish` | `"call_id".to_owned` | [1907](../../src/normalize.rs#L1907) | receiver-type-required |
| `finish` | `call.id.clone` | [1907](../../src/normalize.rs#L1907) | receiver-type-required |
| `finish` | `"name".to_owned` | [1908](../../src/normalize.rs#L1908), [1946](../../src/normalize.rs#L1946) | receiver-type-required |
| `finish` | `call.name.clone` | [1908](../../src/normalize.rs#L1908), [1946](../../src/normalize.rs#L1946) | receiver-type-required |
| `finish` | `tool_calls.push` | [1910](../../src/normalize.rs#L1910) | receiver-type-required |
| `finish` | `self.finish_reason.unwrap_or` | [1916](../../src/normalize.rs#L1916) | receiver-type-required |
| `finish` | `tool_calls.is_empty` | [1917](../../src/normalize.rs#L1917), [1930](../../src/normalize.rs#L1930), [2016](../../src/normalize.rs#L2016) | receiver-type-required |
| `finish` | `std::collections::BTreeSet::new` | [1923](../../src/normalize.rs#L1923) | external-constructor-callback-or-unresolved |
| `finish` | `tool_calls             .iter()             .any` | [1924](../../src/normalize.rs#L1924) | receiver-type-required |
| `finish` | `tool_calls             .iter` | [1924](../../src/normalize.rs#L1924) | receiver-type-required |
| `finish` | `ids.insert` | [1926](../../src/normalize.rs#L1926) | receiver-type-required |
| `finish` | `call.call_id.clone` | [1926](../../src/normalize.rs#L1926), [1937](../../src/normalize.rs#L1937) | receiver-type-required |
| `finish` | `"duplicate tool call identity".to_owned` | [1928](../../src/normalize.rs#L1928) | receiver-type-required |
| `finish` | `native_calls.values_mut().zip` | [1932](../../src/normalize.rs#L1932) | receiver-type-required |
| `finish` | `native_calls.values_mut` | [1932](../../src/normalize.rs#L1932) | receiver-type-required |
| `finish` | `tool_calls.iter` | [1932](../../src/normalize.rs#L1932) | receiver-type-required |
| `finish` | `native                     .as_object_mut()                     .ok_or` | [1933](../../src/normalize.rs#L1933) | receiver-type-required |
| `finish` | `native                     .as_object_mut` | [1933](../../src/normalize.rs#L1933) | receiver-type-required |
| `finish` | `object.remove` | [1936](../../src/normalize.rs#L1936) | receiver-type-required |
| `finish` | `"id".to_owned` | [1937](../../src/normalize.rs#L1937) | receiver-type-required |
| `finish` | `object                     .entry("type".to_owned())                     .or_insert_with` | [1938](../../src/normalize.rs#L1938) | receiver-type-required |
| `finish` | `object                     .entry` | [1938](../../src/normalize.rs#L1938), [1941](../../src/normalize.rs#L1941) | receiver-type-required |
| `finish` | `"type".to_owned` | [1939](../../src/normalize.rs#L1939) | receiver-type-required |
| `finish` | `"function".to_owned` | [1940](../../src/normalize.rs#L1940), [1942](../../src/normalize.rs#L1942) | receiver-type-required |
| `finish` | `object                     .entry("function".to_owned())                     .or_insert_with(&#124;&#124; serde_json::json!({}))                     .as_object_mut()                     .ok_or` | [1941](../../src/normalize.rs#L1941) | receiver-type-required |
| `finish` | `object                     .entry("function".to_owned())                     .or_insert_with(&#124;&#124; serde_json::json!({}))                     .as_object_mut` | [1941](../../src/normalize.rs#L1941) | receiver-type-required |
| `finish` | `object                     .entry("function".to_owned())                     .or_insert_with` | [1941](../../src/normalize.rs#L1941) | receiver-type-required |
| `finish` | `function.insert` | [1946](../../src/normalize.rs#L1946), [1947](../../src/normalize.rs#L1947) | receiver-type-required |
| `finish` | `serde_json_canonicalizer::to_string(&call.arguments)                             .map_err` | [1950](../../src/normalize.rs#L1950) | receiver-type-required |
| `finish` | `self.chat_message.insert` | [1955](../../src/normalize.rs#L1955) | receiver-type-required |
| `finish` | `"tool_calls".to_owned` | [1956](../../src/normalize.rs#L1956) | receiver-type-required |
| `finish` | `Value::Array` | [1957](../../src/normalize.rs#L1957), [1969](../../src/normalize.rs#L1969), [1972](../../src/normalize.rs#L1972), [1975](../../src/normalize.rs#L1975) | external-constructor-callback-or-unresolved |
| `finish` | `native_calls.into_values().collect` | [1957](../../src/normalize.rs#L1957) | receiver-type-required |
| `finish` | `native_calls.into_values` | [1957](../../src/normalize.rs#L1957) | receiver-type-required |
| `finish` | `self.chat_message.contains_key` | [1960](../../src/normalize.rs#L1960) | receiver-type-required |
| `finish` | `self.chat_message                 .insert` | [1961](../../src/normalize.rs#L1961) | receiver-type-required |
| `finish` | `"role".to_owned` | [1962](../../src/normalize.rs#L1962) | receiver-type-required |
| `finish` | `"assistant".to_owned` | [1962](../../src/normalize.rs#L1962) | receiver-type-required |
| `finish` | `self             .terminal_fragments             .take()             .unwrap_or_else` | [1964](../../src/normalize.rs#L1964) | receiver-type-required |
| `finish` | `self             .terminal_fragments             .take` | [1964](../../src/normalize.rs#L1964) | receiver-type-required |
| `finish` | `self.response_items.is_empty` | [1968](../../src/normalize.rs#L1968) | receiver-type-required |
| `finish` | `self.response_items.into_values().collect` | [1969](../../src/normalize.rs#L1969) | receiver-type-required |
| `finish` | `self.response_items.into_values` | [1969](../../src/normalize.rs#L1969) | receiver-type-required |
| `finish` | `self.anthropic_blocks.is_empty` | [1971](../../src/normalize.rs#L1971) | receiver-type-required |
| `finish` | `self.anthropic_blocks.into_values().collect` | [1972](../../src/normalize.rs#L1972) | receiver-type-required |
| `finish` | `self.anthropic_blocks.into_values` | [1972](../../src/normalize.rs#L1972) | receiver-type-required |
| `finish` | `self.interaction_steps.is_empty` | [1974](../../src/normalize.rs#L1974) | receiver-type-required |
| `finish` | `self.interaction_steps.into_values().collect` | [1975](../../src/normalize.rs#L1975) | receiver-type-required |
| `finish` | `self.interaction_steps.into_values` | [1975](../../src/normalize.rs#L1975) | receiver-type-required |
| `finish` | `self.chat_message.is_empty` | [1977](../../src/normalize.rs#L1977) | receiver-type-required |
| `finish` | `Value::Object` | [1978](../../src/normalize.rs#L1978) | external-constructor-callback-or-unresolved |
| `finish` | `self.google_parts.is_empty` | [1980](../../src/normalize.rs#L1980) | receiver-type-required |
| `finish` | `sealed_from_normalized` | [1984](../../src/normalize.rs#L1984) | [provider::normalize::sealed_from_normalized](../../src/normalize.rs#L2046) |
| `finish` | `complete_responses_fragments` | [1987](../../src/normalize.rs#L1987) | [provider::normalize::complete_responses_fragments](../../src/normalize.rs#L2106) |
| `finish` | `content                 .iter()                 .any` | [1994](../../src/normalize.rs#L1994) | receiver-type-required |
| `finish` | `content                 .iter` | [1994](../../src/normalize.rs#L1994) | receiver-type-required |
| `finish` | `normalize_responses` | [1998](../../src/normalize.rs#L1998) | [provider::normalize::normalize_responses](../../src/normalize.rs#L2567) |
| `finish` | `content.extend` | [2004](../../src/normalize.rs#L2004) | receiver-type-required |
| `finish` | `terminal_output                     .content                     .into_iter()                     .filter` | [2005](../../src/normalize.rs#L2005) | receiver-type-required |
| `finish` | `terminal_output                     .content                     .into_iter` | [2005](../../src/normalize.rs#L2005) | receiver-type-required |
| `finish` | `content             .iter()             .any` | [2011](../../src/normalize.rs#L2011) | receiver-type-required |
| `finish` | `content             .iter` | [2011](../../src/normalize.rs#L2011) | receiver-type-required |
| `finish` | `self.refusal_text.is_empty` | [2015](../../src/normalize.rs#L2015) | receiver-type-required |
| `finish` | `self.stop_details.get_or_insert_with` | [2022](../../src/normalize.rs#L2022) | receiver-type-required |
| `finish` | `Ok` | [2026](../../src/normalize.rs#L2026) | external-constructor-callback-or-unresolved |
| `finish` | `bytes.to_vec` | [2040](../../src/normalize.rs#L2040) | receiver-type-required |
| `sealed_from_normalized` | `content.iter().filter_map` | [2052](../../src/normalize.rs#L2052), [2056](../../src/normalize.rs#L2056) | receiver-type-required |
| `sealed_from_normalized` | `content.iter` | [2052](../../src/normalize.rs#L2052), [2056](../../src/normalize.rs#L2056) | receiver-type-required |
| `sealed_from_normalized` | `Some` | [2053](../../src/normalize.rs#L2053), [2057](../../src/normalize.rs#L2057), [2061](../../src/normalize.rs#L2061) | external-constructor-callback-or-unresolved |
| `sealed_from_normalized` | `text.as_str` | [2053](../../src/normalize.rs#L2053), [2057](../../src/normalize.rs#L2057) | receiver-type-required |
| `sealed_from_normalized` | `Value::Array` | [2061](../../src/normalize.rs#L2061), [2068](../../src/normalize.rs#L2068), [2075](../../src/normalize.rs#L2075), [2096](../../src/normalize.rs#L2096) | external-constructor-callback-or-unresolved |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"reasoning_text"}],"type":"reasoning"}))                 .chain(text_parts.map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"output_text"}],"role":"assistant","type":"message"})))                 .chain(calls.iter().map(&#124;call&#124; serde_json::json!({"arguments":serde_json_canonicalizer::to_string(&call.arguments).expect("validated I-JSON"),"call_id":call.call_id,"name":call.name,"type":"function_call"})))                 .collect` | [2062](../../src/normalize.rs#L2062) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"reasoning_text"}],"type":"reasoning"}))                 .chain(text_parts.map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"output_text"}],"role":"assistant","type":"message"})))                 .chain` | [2062](../../src/normalize.rs#L2062) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"reasoning_text"}],"type":"reasoning"}))                 .chain` | [2062](../../src/normalize.rs#L2062) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map` | [2062](../../src/normalize.rs#L2062), [2069](../../src/normalize.rs#L2069), [2076](../../src/normalize.rs#L2076), [2097](../../src/normalize.rs#L2097) | receiver-type-required |
| `sealed_from_normalized` | `text_parts.map` | [2064](../../src/normalize.rs#L2064), [2071](../../src/normalize.rs#L2071), [2078](../../src/normalize.rs#L2078), [2099](../../src/normalize.rs#L2099) | receiver-type-required |
| `sealed_from_normalized` | `calls.iter().map` | [2065](../../src/normalize.rs#L2065), [2072](../../src/normalize.rs#L2072), [2079](../../src/normalize.rs#L2079), [2100](../../src/normalize.rs#L2100) | receiver-type-required |
| `sealed_from_normalized` | `calls.iter` | [2065](../../src/normalize.rs#L2065), [2072](../../src/normalize.rs#L2072), [2079](../../src/normalize.rs#L2079), [2100](../../src/normalize.rs#L2100) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"summary":[{"text":text,"type":"summary_text"}],"type":"reasoning"}))                 .chain(text_parts.map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"output_text"}],"role":"assistant","type":"message"})))                 .chain(calls.iter().map(&#124;call&#124; serde_json::json!({"arguments":serde_json_canonicalizer::to_string(&call.arguments).expect("validated I-JSON"),"call_id":call.call_id,"name":call.name,"type":"function_call"})))                 .collect` | [2069](../../src/normalize.rs#L2069) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"summary":[{"text":text,"type":"summary_text"}],"type":"reasoning"}))                 .chain(text_parts.map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"output_text"}],"role":"assistant","type":"message"})))                 .chain` | [2069](../../src/normalize.rs#L2069) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"summary":[{"text":text,"type":"summary_text"}],"type":"reasoning"}))                 .chain` | [2069](../../src/normalize.rs#L2069) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"thinking":text,"type":"thinking"}))                 .chain(text_parts.map(&#124;text&#124; serde_json::json!({"text":text,"type":"text"})))                 .chain(calls.iter().map(&#124;call&#124; serde_json::json!({"id":call.call_id,"input":call.arguments,"name":call.name,"type":"tool_use"})))                 .collect` | [2076](../../src/normalize.rs#L2076) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"thinking":text,"type":"thinking"}))                 .chain(text_parts.map(&#124;text&#124; serde_json::json!({"text":text,"type":"text"})))                 .chain` | [2076](../../src/normalize.rs#L2076) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"thinking":text,"type":"thinking"}))                 .chain` | [2076](../../src/normalize.rs#L2076) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"summary":[{"text":text,"type":"text"}],"type":"thought"}))                 .chain(text_parts.map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"text"}],"type":"model_output"})))                 .chain(calls.iter().map(&#124;call&#124; serde_json::json!({"arguments":call.arguments,"id":call.call_id,"name":call.name,"type":"function_call"})))                 .collect` | [2097](../../src/normalize.rs#L2097) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"summary":[{"text":text,"type":"text"}],"type":"thought"}))                 .chain(text_parts.map(&#124;text&#124; serde_json::json!({"content":[{"text":text,"type":"text"}],"type":"model_output"})))                 .chain` | [2097](../../src/normalize.rs#L2097) | receiver-type-required |
| `sealed_from_normalized` | `reasoning_parts                 .map(&#124;text&#124; serde_json::json!({"summary":[{"text":text,"type":"text"}],"type":"thought"}))                 .chain` | [2097](../../src/normalize.rs#L2097) | receiver-type-required |
| `complete_responses_fragments` | `fragments         .iter()         .any` | [2115](../../src/normalize.rs#L2115), [2118](../../src/normalize.rs#L2118) | receiver-type-required |
| `complete_responses_fragments` | `fragments         .iter` | [2115](../../src/normalize.rs#L2115), [2118](../../src/normalize.rs#L2118), [2121](../../src/normalize.rs#L2121) | receiver-type-required |
| `complete_responses_fragments` | `item.get("type").and_then` | [2117](../../src/normalize.rs#L2117), [2120](../../src/normalize.rs#L2120), [2138](../../src/normalize.rs#L2138) | receiver-type-required |
| `complete_responses_fragments` | `item.get` | [2117](../../src/normalize.rs#L2117), [2120](../../src/normalize.rs#L2120), [2129](../../src/normalize.rs#L2129), [2138](../../src/normalize.rs#L2138) | receiver-type-required |
| `complete_responses_fragments` | `Some` | [2117](../../src/normalize.rs#L2117), [2120](../../src/normalize.rs#L2120) | external-constructor-callback-or-unresolved |
| `complete_responses_fragments` | `fragments         .iter()         .filter(&#124;item&#124; {             matches!(                 item.get("type").and_then(Value::as_str),                 Some("function_call" &#124; "tool_search_call")             )         })         .filter_map(&#124;item&#124; item.get("call_id").and_then(Value::as_str))         .collect::<std::collections::BTreeSet<_>>` | [2121](../../src/normalize.rs#L2121) | receiver-type-required |
| `complete_responses_fragments` | `fragments         .iter()         .filter(&#124;item&#124; {             matches!(                 item.get("type").and_then(Value::as_str),                 Some("function_call" &#124; "tool_search_call")             )         })         .filter_map` | [2121](../../src/normalize.rs#L2121) | receiver-type-required |
| `complete_responses_fragments` | `fragments         .iter()         .filter` | [2121](../../src/normalize.rs#L2121) | receiver-type-required |
| `complete_responses_fragments` | `item.get("call_id").and_then` | [2129](../../src/normalize.rs#L2129) | receiver-type-required |
| `complete_responses_fragments` | `sealed_from_normalized` | [2132](../../src/normalize.rs#L2132) | [provider::normalize::sealed_from_normalized](../../src/normalize.rs#L2046) |
| `complete_responses_fragments` | `Vec::new` | [2136](../../src/normalize.rs#L2136) | external-constructor-callback-or-unresolved |
| `complete_responses_fragments` | `missing.push` | [2139](../../src/normalize.rs#L2139), [2140](../../src/normalize.rs#L2140), [2147](../../src/normalize.rs#L2147) | receiver-type-required |
| `complete_responses_fragments` | `item                     .get("call_id")                     .and_then(Value::as_str)                     .is_some_and` | [2142](../../src/normalize.rs#L2142) | receiver-type-required |
| `complete_responses_fragments` | `item                     .get("call_id")                     .and_then` | [2142](../../src/normalize.rs#L2142) | receiver-type-required |
| `complete_responses_fragments` | `item                     .get` | [2142](../../src/normalize.rs#L2142) | receiver-type-required |
| `complete_responses_fragments` | `call_ids.contains` | [2145](../../src/normalize.rs#L2145) | receiver-type-required |
| `complete_responses_fragments` | `missing.append` | [2152](../../src/normalize.rs#L2152) | receiver-type-required |
| `complete_responses_fragments` | `Value::Array` | [2153](../../src/normalize.rs#L2153) | external-constructor-callback-or-unresolved |
| `append_string_field` | `Ok` | [2158](../../src/normalize.rs#L2158) | external-constructor-callback-or-unresolved |
| `append_string_field` | `value         .as_object_mut()         .ok_or_else` | [2160](../../src/normalize.rs#L2160) | receiver-type-required |
| `append_string_field` | `value         .as_object_mut` | [2160](../../src/normalize.rs#L2160) | receiver-type-required |
| `append_string_field` | `"provider native fragment must be an object".to_owned` | [2162](../../src/normalize.rs#L2162) | receiver-type-required |
| `append_string_field` | `append_map_string` | [2163](../../src/normalize.rs#L2163) | [provider::normalize::append_map_string](../../src/normalize.rs#L2166) |
| `append_map_string` | `object.get_mut` | [2171](../../src/normalize.rs#L2171) | receiver-type-required |
| `append_map_string` | `value.push_str` | [2172](../../src/normalize.rs#L2172) | receiver-type-required |
| `append_map_string` | `Err` | [2174](../../src/normalize.rs#L2174) | external-constructor-callback-or-unresolved |
| `append_map_string` | `object.insert` | [2179](../../src/normalize.rs#L2179) | receiver-type-required |
| `append_map_string` | `field.to_owned` | [2179](../../src/normalize.rs#L2179) | receiver-type-required |
| `append_map_string` | `Value::String` | [2179](../../src/normalize.rs#L2179) | external-constructor-callback-or-unresolved |
| `append_map_string` | `piece.to_owned` | [2179](../../src/normalize.rs#L2179) | receiver-type-required |
| `append_map_string` | `Ok` | [2182](../../src/normalize.rs#L2182) | external-constructor-callback-or-unresolved |
| `append_interaction_content` | `step         .as_object_mut()         .ok_or_else` | [2186](../../src/normalize.rs#L2186) | receiver-type-required |
| `append_interaction_content` | `step         .as_object_mut` | [2186](../../src/normalize.rs#L2186) | receiver-type-required |
| `append_interaction_content` | `"interaction step must be an object".to_owned` | [2188](../../src/normalize.rs#L2188) | receiver-type-required |
| `append_interaction_content` | `object.get("type").and_then` | [2189](../../src/normalize.rs#L2189) | receiver-type-required |
| `append_interaction_content` | `object.get` | [2189](../../src/normalize.rs#L2189) | receiver-type-required |
| `append_interaction_content` | `Some` | [2189](../../src/normalize.rs#L2189) | external-constructor-callback-or-unresolved |
| `append_interaction_content` | `object         .entry(field.to_owned())         .or_insert_with` | [2194](../../src/normalize.rs#L2194) | receiver-type-required |
| `append_interaction_content` | `object         .entry` | [2194](../../src/normalize.rs#L2194) | receiver-type-required |
| `append_interaction_content` | `field.to_owned` | [2195](../../src/normalize.rs#L2195) | receiver-type-required |
| `append_interaction_content` | `Value::Array` | [2196](../../src/normalize.rs#L2196) | external-constructor-callback-or-unresolved |
| `append_interaction_content` | `Vec::new` | [2196](../../src/normalize.rs#L2196) | external-constructor-callback-or-unresolved |
| `append_interaction_content` | `parts.push` | [2198](../../src/normalize.rs#L2198) | receiver-type-required |
| `append_interaction_content` | `Err` | [2199](../../src/normalize.rs#L2199) | external-constructor-callback-or-unresolved |
| `append_interaction_content` | `Ok` | [2201](../../src/normalize.rs#L2201) | external-constructor-callback-or-unresolved |
| `merge_delta_fields` | `target         .as_object_mut()         .ok_or_else` | [2205](../../src/normalize.rs#L2205) | receiver-type-required |
| `merge_delta_fields` | `target         .as_object_mut` | [2205](../../src/normalize.rs#L2205) | receiver-type-required |
| `merge_delta_fields` | `"provider native fragment must be an object".to_owned` | [2207](../../src/normalize.rs#L2207) | receiver-type-required |
| `merge_delta_fields` | `delta         .as_object()         .ok_or_else` | [2208](../../src/normalize.rs#L2208) | receiver-type-required |
| `merge_delta_fields` | `delta         .as_object` | [2208](../../src/normalize.rs#L2208) | receiver-type-required |
| `merge_delta_fields` | `"provider delta must be an object".to_owned` | [2210](../../src/normalize.rs#L2210) | receiver-type-required |
| `merge_delta_fields` | `target.get_mut` | [2215](../../src/normalize.rs#L2215) | receiver-type-required |
| `merge_delta_fields` | `existing.push_str` | [2216](../../src/normalize.rs#L2216) | receiver-type-required |
| `merge_delta_fields` | `merge_object_delta` | [2218](../../src/normalize.rs#L2218) | [provider::normalize::merge_object_delta](../../src/normalize.rs#L2228) |
| `merge_delta_fields` | `target.insert` | [2221](../../src/normalize.rs#L2221) | receiver-type-required |
| `merge_delta_fields` | `key.clone` | [2221](../../src/normalize.rs#L2221) | receiver-type-required |
| `merge_delta_fields` | `value.clone` | [2221](../../src/normalize.rs#L2221) | receiver-type-required |
| `merge_delta_fields` | `Ok` | [2225](../../src/normalize.rs#L2225) | external-constructor-callback-or-unresolved |
| `merge_object_delta` | `target.get_mut` | [2233](../../src/normalize.rs#L2233) | receiver-type-required |
| `merge_object_delta` | `existing.push_str` | [2234](../../src/normalize.rs#L2234) | receiver-type-required |
| `merge_object_delta` | `merge_object_delta` | [2236](../../src/normalize.rs#L2236) | [provider::normalize::merge_object_delta](../../src/normalize.rs#L2228) |
| `merge_object_delta` | `target.insert` | [2239](../../src/normalize.rs#L2239) | receiver-type-required |
| `merge_object_delta` | `key.clone` | [2239](../../src/normalize.rs#L2239) | receiver-type-required |
| `merge_object_delta` | `value.clone` | [2239](../../src/normalize.rs#L2239) | receiver-type-required |
| `merge_chat_tool_delta` | `target         .as_object_mut()         .ok_or_else` | [2246](../../src/normalize.rs#L2246) | receiver-type-required |
| `merge_chat_tool_delta` | `target         .as_object_mut` | [2246](../../src/normalize.rs#L2246) | receiver-type-required |
| `merge_chat_tool_delta` | `"chat tool call must be an object".to_owned` | [2248](../../src/normalize.rs#L2248) | receiver-type-required |
| `merge_chat_tool_delta` | `item         .as_object()         .ok_or_else` | [2249](../../src/normalize.rs#L2249) | receiver-type-required |
| `merge_chat_tool_delta` | `item         .as_object` | [2249](../../src/normalize.rs#L2249) | receiver-type-required |
| `merge_chat_tool_delta` | `"chat tool call delta must be an object".to_owned` | [2251](../../src/normalize.rs#L2251) | receiver-type-required |
| `merge_chat_tool_delta` | `value                 .as_object()                 .ok_or_else` | [2257](../../src/normalize.rs#L2257) | receiver-type-required |
| `merge_chat_tool_delta` | `value                 .as_object` | [2257](../../src/normalize.rs#L2257) | receiver-type-required |
| `merge_chat_tool_delta` | `"chat tool call function must be an object".to_owned` | [2259](../../src/normalize.rs#L2259), [2264](../../src/normalize.rs#L2264) | receiver-type-required |
| `merge_chat_tool_delta` | `target                 .entry(key.clone())                 .or_insert_with(&#124;&#124; serde_json::json!({}))                 .as_object_mut()                 .ok_or_else` | [2260](../../src/normalize.rs#L2260) | receiver-type-required |
| `merge_chat_tool_delta` | `target                 .entry(key.clone())                 .or_insert_with(&#124;&#124; serde_json::json!({}))                 .as_object_mut` | [2260](../../src/normalize.rs#L2260) | receiver-type-required |
| `merge_chat_tool_delta` | `target                 .entry(key.clone())                 .or_insert_with` | [2260](../../src/normalize.rs#L2260) | receiver-type-required |
| `merge_chat_tool_delta` | `target                 .entry` | [2260](../../src/normalize.rs#L2260) | receiver-type-required |
| `merge_chat_tool_delta` | `key.clone` | [2261](../../src/normalize.rs#L2261), [2276](../../src/normalize.rs#L2276) | receiver-type-required |
| `merge_chat_tool_delta` | `value                         .as_str()                         .ok_or_else` | [2267](../../src/normalize.rs#L2267) | receiver-type-required |
| `merge_chat_tool_delta` | `value                         .as_str` | [2267](../../src/normalize.rs#L2267) | receiver-type-required |
| `merge_chat_tool_delta` | `"chat tool arguments delta must be a string".to_owned` | [2269](../../src/normalize.rs#L2269) | receiver-type-required |
| `merge_chat_tool_delta` | `append_map_string` | [2270](../../src/normalize.rs#L2270) | [provider::normalize::append_map_string](../../src/normalize.rs#L2166) |
| `merge_chat_tool_delta` | `native.insert` | [2272](../../src/normalize.rs#L2272) | receiver-type-required |
| `merge_chat_tool_delta` | `field.clone` | [2272](../../src/normalize.rs#L2272) | receiver-type-required |
| `merge_chat_tool_delta` | `value.clone` | [2272](../../src/normalize.rs#L2272), [2276](../../src/normalize.rs#L2276) | receiver-type-required |
| `merge_chat_tool_delta` | `target.insert` | [2276](../../src/normalize.rs#L2276) | receiver-type-required |
| `merge_chat_tool_delta` | `Ok` | [2279](../../src/normalize.rs#L2279) | external-constructor-callback-or-unresolved |
| `upsert_response_part` | `optional_usize(event, "output_index")?.unwrap_or` | [2287](../../src/normalize.rs#L2287) | receiver-type-required |
| `upsert_response_part` | `optional_usize` | [2287](../../src/normalize.rs#L2287), [2288](../../src/normalize.rs#L2288) | [provider::normalize::optional_usize](../../src/normalize.rs#L2403) |
| `upsert_response_part` | `optional_usize(event, "content_index")?.unwrap_or` | [2288](../../src/normalize.rs#L2288) | receiver-type-required |
| `upsert_response_part` | `items         .entry(output_index)         .or_insert_with` | [2289](../../src/normalize.rs#L2289) | receiver-type-required |
| `upsert_response_part` | `items         .entry` | [2289](../../src/normalize.rs#L2289) | receiver-type-required |
| `upsert_response_part` | `item         .as_object_mut()         .ok_or_else(&#124;&#124; "Responses output item must be an object".to_owned())?         .entry("content".to_owned())         .or_insert_with(&#124;&#124; Value::Array(Vec::new()))         .as_array_mut()         .ok_or_else` | [2292](../../src/normalize.rs#L2292) | receiver-type-required |
| `upsert_response_part` | `item         .as_object_mut()         .ok_or_else(&#124;&#124; "Responses output item must be an object".to_owned())?         .entry("content".to_owned())         .or_insert_with(&#124;&#124; Value::Array(Vec::new()))         .as_array_mut` | [2292](../../src/normalize.rs#L2292) | receiver-type-required |
| `upsert_response_part` | `item         .as_object_mut()         .ok_or_else(&#124;&#124; "Responses output item must be an object".to_owned())?         .entry("content".to_owned())         .or_insert_with` | [2292](../../src/normalize.rs#L2292) | receiver-type-required |
| `upsert_response_part` | `item         .as_object_mut()         .ok_or_else(&#124;&#124; "Responses output item must be an object".to_owned())?         .entry` | [2292](../../src/normalize.rs#L2292) | receiver-type-required |
| `upsert_response_part` | `item         .as_object_mut()         .ok_or_else` | [2292](../../src/normalize.rs#L2292) | receiver-type-required |
| `upsert_response_part` | `item         .as_object_mut` | [2292](../../src/normalize.rs#L2292) | receiver-type-required |
| `upsert_response_part` | `"Responses output item must be an object".to_owned` | [2294](../../src/normalize.rs#L2294) | receiver-type-required |
| `upsert_response_part` | `"content".to_owned` | [2295](../../src/normalize.rs#L2295) | receiver-type-required |
| `upsert_response_part` | `Value::Array` | [2296](../../src/normalize.rs#L2296) | external-constructor-callback-or-unresolved |
| `upsert_response_part` | `Vec::new` | [2296](../../src/normalize.rs#L2296) | external-constructor-callback-or-unresolved |
| `upsert_response_part` | `"Responses message content must be an array".to_owned` | [2298](../../src/normalize.rs#L2298) | receiver-type-required |
| `upsert_response_part` | `content_index.cmp` | [2299](../../src/normalize.rs#L2299) | receiver-type-required |
| `upsert_response_part` | `content.len` | [2299](../../src/normalize.rs#L2299) | receiver-type-required |
| `upsert_response_part` | `content.push` | [2301](../../src/normalize.rs#L2301) | receiver-type-required |
| `upsert_response_part` | `Err` | [2303](../../src/normalize.rs#L2303) | external-constructor-callback-or-unresolved |
| `upsert_response_part` | `"Responses content part index is not contiguous".to_owned` | [2303](../../src/normalize.rs#L2303) | receiver-type-required |
| `upsert_response_part` | `Ok` | [2306](../../src/normalize.rs#L2306) | external-constructor-callback-or-unresolved |
| `append_response_part_text` | `append_response_part_field` | [2315](../../src/normalize.rs#L2315) | [provider::normalize::append_response_part_field](../../src/normalize.rs#L2326) |
| `append_response_part_refusal` | `append_response_part_field` | [2323](../../src/normalize.rs#L2323) | [provider::normalize::append_response_part_field](../../src/normalize.rs#L2326) |
| `append_response_part_refusal` | `Some` | [2323](../../src/normalize.rs#L2323) | external-constructor-callback-or-unresolved |
| `append_response_part_field` | `event.get("output_index").and_then` | [2334](../../src/normalize.rs#L2334) | receiver-type-required |
| `append_response_part_field` | `event.get` | [2334](../../src/normalize.rs#L2334), [2335](../../src/normalize.rs#L2335) | receiver-type-required |
| `append_response_part_field` | `event.get("content_index").and_then` | [2335](../../src/normalize.rs#L2335) | receiver-type-required |
| `append_response_part_field` | `Ok` | [2337](../../src/normalize.rs#L2337), [2340](../../src/normalize.rs#L2340), [2343](../../src/normalize.rs#L2343), [2346](../../src/normalize.rs#L2346) | external-constructor-callback-or-unresolved |
| `append_response_part_field` | `items.get_mut` | [2339](../../src/normalize.rs#L2339) | receiver-type-required |
| `append_response_part_field` | `item.get_mut(field).and_then` | [2342](../../src/normalize.rs#L2342) | receiver-type-required |
| `append_response_part_field` | `item.get_mut` | [2342](../../src/normalize.rs#L2342) | receiver-type-required |
| `append_response_part_field` | `parts.get_mut` | [2345](../../src/normalize.rs#L2345) | receiver-type-required |
| `append_response_part_field` | `part.get(key).is_some` | [2349](../../src/normalize.rs#L2349) | receiver-type-required |
| `append_response_part_field` | `part.get` | [2349](../../src/normalize.rs#L2349), [2350](../../src/normalize.rs#L2350) | receiver-type-required |
| `append_response_part_field` | `part.get("text").is_some` | [2350](../../src/normalize.rs#L2350) | receiver-type-required |
| `append_response_part_field` | `append_string_field` | [2354](../../src/normalize.rs#L2354) | [provider::normalize::append_string_field](../../src/normalize.rs#L2156) |
| `append_response_part_field` | `Some` | [2354](../../src/normalize.rs#L2354) | external-constructor-callback-or-unresolved |
| `is_google_trailing_metadata` | `value.get("promptFeedback").is_none` | [2358](../../src/normalize.rs#L2358) | receiver-type-required |
| `is_google_trailing_metadata` | `value.get` | [2358](../../src/normalize.rs#L2358) | receiver-type-required |
| `is_google_trailing_metadata` | `value             .get("candidates")             .and_then(Value::as_array)             .is_none_or` | [2359](../../src/normalize.rs#L2359) | receiver-type-required |
| `is_google_trailing_metadata` | `value             .get("candidates")             .and_then` | [2359](../../src/normalize.rs#L2359) | receiver-type-required |
| `is_google_trailing_metadata` | `value             .get` | [2359](../../src/normalize.rs#L2359) | receiver-type-required |
| `is_google_trailing_metadata` | `candidates.iter().all` | [2363](../../src/normalize.rs#L2363) | receiver-type-required |
| `is_google_trailing_metadata` | `candidates.iter` | [2363](../../src/normalize.rs#L2363) | receiver-type-required |
| `is_google_trailing_metadata` | `candidate.get("finishReason").is_none` | [2364](../../src/normalize.rs#L2364) | receiver-type-required |
| `is_google_trailing_metadata` | `candidate.get` | [2364](../../src/normalize.rs#L2364) | receiver-type-required |
| `is_google_trailing_metadata` | `candidate                             .pointer("/content/parts")                             .and_then(Value::as_array)                             .is_none_or` | [2365](../../src/normalize.rs#L2365) | receiver-type-required |
| `is_google_trailing_metadata` | `candidate                             .pointer("/content/parts")                             .and_then` | [2365](../../src/normalize.rs#L2365) | receiver-type-required |
| `is_google_trailing_metadata` | `candidate                             .pointer` | [2365](../../src/normalize.rs#L2365) | receiver-type-required |
| `message_part_refusal` | `(part.get("type").and_then(Value::as_str) == Some("refusal"))         .then(&#124;&#124; {             part.get("refusal")                 .or_else(&#124;&#124; part.get("text"))                 .and_then(Value::as_str)         })         .flatten()         .filter` | [2374](../../src/normalize.rs#L2374) | receiver-type-required |
| `message_part_refusal` | `(part.get("type").and_then(Value::as_str) == Some("refusal"))         .then(&#124;&#124; {             part.get("refusal")                 .or_else(&#124;&#124; part.get("text"))                 .and_then(Value::as_str)         })         .flatten` | [2374](../../src/normalize.rs#L2374) | receiver-type-required |
| `message_part_refusal` | `(part.get("type").and_then(Value::as_str) == Some("refusal"))         .then` | [2374](../../src/normalize.rs#L2374) | receiver-type-required |
| `message_part_refusal` | `part.get("type").and_then` | [2374](../../src/normalize.rs#L2374) | receiver-type-required |
| `message_part_refusal` | `part.get` | [2374](../../src/normalize.rs#L2374), [2376](../../src/normalize.rs#L2376), [2377](../../src/normalize.rs#L2377) | receiver-type-required |
| `message_part_refusal` | `Some` | [2374](../../src/normalize.rs#L2374) | external-constructor-callback-or-unresolved |
| `message_part_refusal` | `part.get("refusal")                 .or_else(&#124;&#124; part.get("text"))                 .and_then` | [2376](../../src/normalize.rs#L2376) | receiver-type-required |
| `message_part_refusal` | `part.get("refusal")                 .or_else` | [2376](../../src/normalize.rs#L2376) | receiver-type-required |
| `message_part_refusal` | `text.is_empty` | [2381](../../src/normalize.rs#L2381) | receiver-type-required |
| `extract_responses_refusal` | `output         .iter()         .filter(&#124;item&#124; item.get("type").and_then(Value::as_str) == Some("message"))         .filter_map(&#124;item&#124; item.get("content").and_then(Value::as_array))         .flatten()         .filter_map(message_part_refusal)         .collect::<Vec<_>>()         .join` | [2385](../../src/normalize.rs#L2385) | receiver-type-required |
| `extract_responses_refusal` | `output         .iter()         .filter(&#124;item&#124; item.get("type").and_then(Value::as_str) == Some("message"))         .filter_map(&#124;item&#124; item.get("content").and_then(Value::as_array))         .flatten()         .filter_map(message_part_refusal)         .collect::<Vec<_>>` | [2385](../../src/normalize.rs#L2385) | receiver-type-required |
| `extract_responses_refusal` | `output         .iter()         .filter(&#124;item&#124; item.get("type").and_then(Value::as_str) == Some("message"))         .filter_map(&#124;item&#124; item.get("content").and_then(Value::as_array))         .flatten()         .filter_map` | [2385](../../src/normalize.rs#L2385) | receiver-type-required |
| `extract_responses_refusal` | `output         .iter()         .filter(&#124;item&#124; item.get("type").and_then(Value::as_str) == Some("message"))         .filter_map(&#124;item&#124; item.get("content").and_then(Value::as_array))         .flatten` | [2385](../../src/normalize.rs#L2385) | receiver-type-required |
| `extract_responses_refusal` | `output         .iter()         .filter(&#124;item&#124; item.get("type").and_then(Value::as_str) == Some("message"))         .filter_map` | [2385](../../src/normalize.rs#L2385) | receiver-type-required |
| `extract_responses_refusal` | `output         .iter()         .filter` | [2385](../../src/normalize.rs#L2385) | receiver-type-required |
| `extract_responses_refusal` | `output         .iter` | [2385](../../src/normalize.rs#L2385) | receiver-type-required |
| `extract_responses_refusal` | `item.get("type").and_then` | [2387](../../src/normalize.rs#L2387) | receiver-type-required |
| `extract_responses_refusal` | `item.get` | [2387](../../src/normalize.rs#L2387), [2388](../../src/normalize.rs#L2388) | receiver-type-required |
| `extract_responses_refusal` | `Some` | [2387](../../src/normalize.rs#L2387) | external-constructor-callback-or-unresolved |
| `extract_responses_refusal` | `item.get("content").and_then` | [2388](../../src/normalize.rs#L2388) | receiver-type-required |
| `required_usize` | `value         .get(field)         .and_then(Value::as_u64)         .and_then(&#124;value&#124; usize::try_from(value).ok())         .ok_or_else` | [2396](../../src/normalize.rs#L2396) | receiver-type-required |
| `required_usize` | `value         .get(field)         .and_then(Value::as_u64)         .and_then` | [2396](../../src/normalize.rs#L2396) | receiver-type-required |
| `required_usize` | `value         .get(field)         .and_then` | [2396](../../src/normalize.rs#L2396) | receiver-type-required |
| `required_usize` | `value         .get` | [2396](../../src/normalize.rs#L2396) | receiver-type-required |
| `required_usize` | `usize::try_from(value).ok` | [2399](../../src/normalize.rs#L2399) | receiver-type-required |
| `required_usize` | `usize::try_from` | [2399](../../src/normalize.rs#L2399) | external-constructor-callback-or-unresolved |
| `optional_usize` | `value.get` | [2404](../../src/normalize.rs#L2404) | receiver-type-required |
| `optional_usize` | `value             .as_u64()             .and_then(&#124;value&#124; usize::try_from(value).ok())             .map(Some)             .ok_or_else` | [2405](../../src/normalize.rs#L2405) | receiver-type-required |
| `optional_usize` | `value             .as_u64()             .and_then(&#124;value&#124; usize::try_from(value).ok())             .map` | [2405](../../src/normalize.rs#L2405) | receiver-type-required |
| `optional_usize` | `value             .as_u64()             .and_then` | [2405](../../src/normalize.rs#L2405) | receiver-type-required |
| `optional_usize` | `value             .as_u64` | [2405](../../src/normalize.rs#L2405) | receiver-type-required |
| `optional_usize` | `usize::try_from(value).ok` | [2407](../../src/normalize.rs#L2407) | receiver-type-required |
| `optional_usize` | `usize::try_from` | [2407](../../src/normalize.rs#L2407) | external-constructor-callback-or-unresolved |
| `optional_usize` | `Ok` | [2410](../../src/normalize.rs#L2410) | external-constructor-callback-or-unresolved |
| `required_index` | `required_usize` | [2415](../../src/normalize.rs#L2415) | [provider::normalize::required_usize](../../src/normalize.rs#L2395) |
| `merge_usage` | `target.get_or_insert_with` | [2419](../../src/normalize.rs#L2419) | receiver-type-required |
| `merge_usage` | `incoming.input_tokens.is_some` | [2420](../../src/normalize.rs#L2420) | receiver-type-required |
| `merge_usage` | `incoming.output_tokens.is_some` | [2423](../../src/normalize.rs#L2423) | receiver-type-required |
| `merge_usage` | `incoming.cache_write.is_some` | [2426](../../src/normalize.rs#L2426) | receiver-type-required |
| `merge_usage` | `incoming.cache_read.is_some` | [2429](../../src/normalize.rs#L2429) | receiver-type-required |
| `merge_usage` | `incoming.reasoning_tokens.is_some` | [2432](../../src/normalize.rs#L2432) | receiver-type-required |
| `finish_from_reason` | `reason.unwrap_or("completed").to_ascii_lowercase().as_str` | [2438](../../src/normalize.rs#L2438) | receiver-type-required |
| `finish_from_reason` | `reason.unwrap_or("completed").to_ascii_lowercase` | [2438](../../src/normalize.rs#L2438) | receiver-type-required |
| `finish_from_reason` | `reason.unwrap_or` | [2438](../../src/normalize.rs#L2438) | receiver-type-required |
| `finish_from_reason` | `Ok` | [2439](../../src/normalize.rs#L2439), [2444](../../src/normalize.rs#L2444), [2445](../../src/normalize.rs#L2445), [2446](../../src/normalize.rs#L2446), [2450](../../src/normalize.rs#L2450), [2461](../../src/normalize.rs#L2461), [2469](../../src/normalize.rs#L2469) | external-constructor-callback-or-unresolved |
| `finish_from_reason` | `Err` | [2470](../../src/normalize.rs#L2470) | external-constructor-callback-or-unresolved |
| `normalize_legacy_result` | `value.get("error").and_then` | [2475](../../src/normalize.rs#L2475) | receiver-type-required |
| `normalize_legacy_result` | `value.get` | [2475](../../src/normalize.rs#L2475), [2481](../../src/normalize.rs#L2481), [2496](../../src/normalize.rs#L2496), [2501](../../src/normalize.rs#L2501), [2533](../../src/normalize.rs#L2533) | receiver-type-required |
| `normalize_legacy_result` | `Ok` | [2476](../../src/normalize.rs#L2476), [2516](../../src/normalize.rs#L2516), [2528](../../src/normalize.rs#L2528) | external-constructor-callback-or-unresolved |
| `normalize_legacy_result` | `Vec::new` | [2477](../../src/normalize.rs#L2477), [2478](../../src/normalize.rs#L2478), [2495](../../src/normalize.rs#L2495) | external-constructor-callback-or-unresolved |
| `normalize_legacy_result` | `value.clone` | [2479](../../src/normalize.rs#L2479), [2531](../../src/normalize.rs#L2531) | receiver-type-required |
| `normalize_legacy_result` | `string_at` | [2480](../../src/normalize.rs#L2480), [2532](../../src/normalize.rs#L2532) | [provider::normalize::string_at](../../src/normalize.rs#L3176) |
| `normalize_legacy_result` | `usage_from_legacy` | [2481](../../src/normalize.rs#L2481), [2533](../../src/normalize.rs#L2533) | [provider::normalize::usage_from_legacy](../../src/normalize.rs#L2978) |
| `normalize_legacy_result` | `error.contains` | [2482](../../src/normalize.rs#L2482) | receiver-type-required |
| `normalize_legacy_result` | `Some` | [2488](../../src/normalize.rs#L2488) | external-constructor-callback-or-unresolved |
| `normalize_legacy_result` | `Value::String` | [2488](../../src/normalize.rs#L2488) | external-constructor-callback-or-unresolved |
| `normalize_legacy_result` | `error.to_owned` | [2488](../../src/normalize.rs#L2488) | receiver-type-required |
| `normalize_legacy_result` | `bytes.to_vec` | [2492](../../src/normalize.rs#L2492), [2540](../../src/normalize.rs#L2540) | receiver-type-required |
| `normalize_legacy_result` | `value.get("reasoningData").and_then` | [2496](../../src/normalize.rs#L2496) | receiver-type-required |
| `normalize_legacy_result` | `reasoning.is_empty` | [2497](../../src/normalize.rs#L2497) | receiver-type-required |
| `normalize_legacy_result` | `content.push` | [2499](../../src/normalize.rs#L2499), [2504](../../src/normalize.rs#L2504) | receiver-type-required |
| `normalize_legacy_result` | `ContentBlock::Reasoning` | [2499](../../src/normalize.rs#L2499) | external-constructor-callback-or-unresolved |
| `normalize_legacy_result` | `reasoning.to_owned` | [2499](../../src/normalize.rs#L2499) | receiver-type-required |
| `normalize_legacy_result` | `value.get("text").and_then` | [2501](../../src/normalize.rs#L2501) | receiver-type-required |
| `normalize_legacy_result` | `text.is_empty` | [2502](../../src/normalize.rs#L2502) | receiver-type-required |
| `normalize_legacy_result` | `ContentBlock::Text` | [2504](../../src/normalize.rs#L2504) | external-constructor-callback-or-unresolved |
| `normalize_legacy_result` | `text.to_owned` | [2504](../../src/normalize.rs#L2504) | receiver-type-required |
| `normalize_legacy_result` | `value         .get("functionCalls")         .and_then(Value::as_array)         .into_iter()         .flatten()         .map(&#124;call&#124; {             let arguments = call                 .get("arguments")                 .and_then(Value::as_str)                 .ok_or_else(&#124;&#124; "tool arguments missing".to_owned())?;             Ok(ToolCall {                 call_id: required_string(call, "id")?,                 name: required_string(call, "name")?,                 arguments: parse_foreign_value(arguments.as_bytes(), "tool arguments")?,             })         })         .collect::<Result<Vec<_>, String>>` | [2506](../../src/normalize.rs#L2506) | receiver-type-required |
| `normalize_legacy_result` | `value         .get("functionCalls")         .and_then(Value::as_array)         .into_iter()         .flatten()         .map` | [2506](../../src/normalize.rs#L2506) | receiver-type-required |
| `normalize_legacy_result` | `value         .get("functionCalls")         .and_then(Value::as_array)         .into_iter()         .flatten` | [2506](../../src/normalize.rs#L2506) | receiver-type-required |
| `normalize_legacy_result` | `value         .get("functionCalls")         .and_then(Value::as_array)         .into_iter` | [2506](../../src/normalize.rs#L2506) | receiver-type-required |
| `normalize_legacy_result` | `value         .get("functionCalls")         .and_then` | [2506](../../src/normalize.rs#L2506) | receiver-type-required |
| `normalize_legacy_result` | `value         .get` | [2506](../../src/normalize.rs#L2506) | receiver-type-required |
| `normalize_legacy_result` | `call                 .get("arguments")                 .and_then(Value::as_str)                 .ok_or_else` | [2512](../../src/normalize.rs#L2512) | receiver-type-required |
| `normalize_legacy_result` | `call                 .get("arguments")                 .and_then` | [2512](../../src/normalize.rs#L2512) | receiver-type-required |
| `normalize_legacy_result` | `call                 .get` | [2512](../../src/normalize.rs#L2512) | receiver-type-required |
| `normalize_legacy_result` | `"tool arguments missing".to_owned` | [2515](../../src/normalize.rs#L2515) | receiver-type-required |
| `normalize_legacy_result` | `required_string` | [2517](../../src/normalize.rs#L2517), [2518](../../src/normalize.rs#L2518) | [provider::normalize::required_string](../../src/normalize.rs#L3167) |
| `normalize_legacy_result` | `parse_foreign_value` | [2519](../../src/normalize.rs#L2519) | [provider::normalize::parse_foreign_value](../../src/normalize.rs#L3140) |
| `normalize_legacy_result` | `arguments.as_bytes` | [2519](../../src/normalize.rs#L2519) | receiver-type-required |
| `normalize_legacy_result` | `tool_calls.is_empty` | [2523](../../src/normalize.rs#L2523) | receiver-type-required |
| `native_search_call` | `Err` | [2546](../../src/normalize.rs#L2546), [2549](../../src/normalize.rs#L2549), [2553](../../src/normalize.rs#L2553) | external-constructor-callback-or-unresolved |
| `native_search_call` | `"native search call must be a completed client execution".into` | [2546](../../src/normalize.rs#L2546) | receiver-type-required |
| `native_search_call` | `item.get("name").is_some_and` | [2548](../../src/normalize.rs#L2548) | receiver-type-required |
| `native_search_call` | `item.get` | [2548](../../src/normalize.rs#L2548) | receiver-type-required |
| `native_search_call` | `"native search call has an unexpected name".into` | [2549](../../src/normalize.rs#L2549) | receiver-type-required |
| `native_search_call` | `required_string` | [2551](../../src/normalize.rs#L2551) | [provider::normalize::required_string](../../src/normalize.rs#L3167) |
| `native_search_call` | `call_id.is_empty` | [2552](../../src/normalize.rs#L2552) | receiver-type-required |
| `native_search_call` | `"native search call lacks call identity".into` | [2553](../../src/normalize.rs#L2553) | receiver-type-required |
| `native_search_call` | `item         .get("arguments")         .filter(&#124;v&#124; v.is_object())         .ok_or("native search arguments must be an object")?         .clone` | [2555](../../src/normalize.rs#L2555) | receiver-type-required |
| `native_search_call` | `item         .get("arguments")         .filter(&#124;v&#124; v.is_object())         .ok_or` | [2555](../../src/normalize.rs#L2555) | receiver-type-required |
| `native_search_call` | `item         .get("arguments")         .filter` | [2555](../../src/normalize.rs#L2555) | receiver-type-required |
| `native_search_call` | `item         .get` | [2555](../../src/normalize.rs#L2555) | receiver-type-required |
| `native_search_call` | `v.is_object` | [2557](../../src/normalize.rs#L2557) | receiver-type-required |
| `native_search_call` | `Ok` | [2560](../../src/normalize.rs#L2560) | external-constructor-callback-or-unresolved |
| `native_search_call` | `"tool_search".into` | [2562](../../src/normalize.rs#L2562) | receiver-type-required |
| `normalize_responses` | `Vec::new` | [2568](../../src/normalize.rs#L2568), [2569](../../src/normalize.rs#L2569), [2570](../../src/normalize.rs#L2570), [2628](../../src/normalize.rs#L2628) | external-constructor-callback-or-unresolved |
| `normalize_responses` | `value         .get("output")         .and_then(Value::as_array)         .into_iter()         .flatten` | [2571](../../src/normalize.rs#L2571) | receiver-type-required |
| `normalize_responses` | `value         .get("output")         .and_then(Value::as_array)         .into_iter` | [2571](../../src/normalize.rs#L2571) | receiver-type-required |
| `normalize_responses` | `value         .get("output")         .and_then` | [2571](../../src/normalize.rs#L2571) | receiver-type-required |
| `normalize_responses` | `value         .get` | [2571](../../src/normalize.rs#L2571), [2645](../../src/normalize.rs#L2645) | receiver-type-required |
| `normalize_responses` | `item.get("type").and_then` | [2577](../../src/normalize.rs#L2577) | receiver-type-required |
| `normalize_responses` | `item.get` | [2577](../../src/normalize.rs#L2577), [2596](../../src/normalize.rs#L2596), [2614](../../src/normalize.rs#L2614) | receiver-type-required |
| `normalize_responses` | `item                     .get("content")                     .and_then(Value::as_array)                     .ok_or_else` | [2579](../../src/normalize.rs#L2579) | receiver-type-required |
| `normalize_responses` | `item                     .get("content")                     .and_then` | [2579](../../src/normalize.rs#L2579) | receiver-type-required |
| `normalize_responses` | `item                     .get` | [2579](../../src/normalize.rs#L2579) | receiver-type-required |
| `normalize_responses` | `"Responses message lacks content array".to_owned` | [2582](../../src/normalize.rs#L2582) | receiver-type-required |
| `normalize_responses` | `part.is_object` | [2584](../../src/normalize.rs#L2584), [2600](../../src/normalize.rs#L2600) | receiver-type-required |
| `normalize_responses` | `part.get("type").and_then(Value::as_str).is_none` | [2584](../../src/normalize.rs#L2584), [2600](../../src/normalize.rs#L2600) | receiver-type-required |
| `normalize_responses` | `part.get("type").and_then` | [2584](../../src/normalize.rs#L2584), [2589](../../src/normalize.rs#L2589), [2600](../../src/normalize.rs#L2600) | receiver-type-required |
| `normalize_responses` | `part.get` | [2584](../../src/normalize.rs#L2584), [2589](../../src/normalize.rs#L2589), [2590](../../src/normalize.rs#L2590), [2600](../../src/normalize.rs#L2600), [2603](../../src/normalize.rs#L2603) | receiver-type-required |
| `normalize_responses` | `Err` | [2585](../../src/normalize.rs#L2585), [2601](../../src/normalize.rs#L2601), [2617](../../src/normalize.rs#L2617) | external-constructor-callback-or-unresolved |
| `normalize_responses` | `"Responses message part lacks type".to_owned` | [2585](../../src/normalize.rs#L2585) | receiver-type-required |
| `normalize_responses` | `message_part_refusal` | [2587](../../src/normalize.rs#L2587) | [provider::normalize::message_part_refusal](../../src/normalize.rs#L2373) |
| `normalize_responses` | `refusal_parts.push` | [2588](../../src/normalize.rs#L2588) | receiver-type-required |
| `normalize_responses` | `refusal.to_owned` | [2588](../../src/normalize.rs#L2588) | receiver-type-required |
| `normalize_responses` | `Some` | [2589](../../src/normalize.rs#L2589), [2632](../../src/normalize.rs#L2632), [2636](../../src/normalize.rs#L2636), [2638](../../src/normalize.rs#L2638), [2640](../../src/normalize.rs#L2640), [2642](../../src/normalize.rs#L2642) | external-constructor-callback-or-unresolved |
| `normalize_responses` | `part.get("text").and_then` | [2590](../../src/normalize.rs#L2590), [2603](../../src/normalize.rs#L2603) | receiver-type-required |
| `normalize_responses` | `content.push` | [2592](../../src/normalize.rs#L2592), [2597](../../src/normalize.rs#L2597), [2604](../../src/normalize.rs#L2604) | receiver-type-required |
| `normalize_responses` | `ContentBlock::Text` | [2592](../../src/normalize.rs#L2592) | external-constructor-callback-or-unresolved |
| `normalize_responses` | `text.to_owned` | [2592](../../src/normalize.rs#L2592), [2604](../../src/normalize.rs#L2604) | receiver-type-required |
| `normalize_responses` | `item.get("summary").or_else` | [2596](../../src/normalize.rs#L2596) | receiver-type-required |
| `normalize_responses` | `ContentBlock::Reasoning` | [2597](../../src/normalize.rs#L2597), [2604](../../src/normalize.rs#L2604) | external-constructor-callback-or-unresolved |
| `normalize_responses` | `text.clone` | [2597](../../src/normalize.rs#L2597) | receiver-type-required |
| `normalize_responses` | `"Responses reasoning part lacks type".to_owned` | [2601](../../src/normalize.rs#L2601) | receiver-type-required |
| `normalize_responses` | `tool_calls.push` | [2610](../../src/normalize.rs#L2610), [2611](../../src/normalize.rs#L2611) | receiver-type-required |
| `normalize_responses` | `native_search_call` | [2610](../../src/normalize.rs#L2610) | [provider::normalize::native_search_call](../../src/normalize.rs#L2544) |
| `normalize_responses` | `required_string` | [2612](../../src/normalize.rs#L2612), [2613](../../src/normalize.rs#L2613) | [provider::normalize::required_string](../../src/normalize.rs#L3167) |
| `normalize_responses` | `parse_arguments` | [2614](../../src/normalize.rs#L2614) | [provider::normalize::parse_arguments](../../src/normalize.rs#L3121) |
| `normalize_responses` | `"Responses output item lacks type".to_owned` | [2617](../../src/normalize.rs#L2617) | receiver-type-required |
| `normalize_responses` | `value.get("status").and_then` | [2620](../../src/normalize.rs#L2620) | receiver-type-required |
| `normalize_responses` | `value.get` | [2620](../../src/normalize.rs#L2620), [2629](../../src/normalize.rs#L2629), [2630](../../src/normalize.rs#L2630) | receiver-type-required |
| `normalize_responses` | `terminal` | [2621](../../src/normalize.rs#L2621) | [provider::normalize::terminal](../../src/normalize.rs#L2943) |
| `normalize_responses` | `value             .get("output")             .cloned()             .unwrap_or` | [2625](../../src/normalize.rs#L2625) | receiver-type-required |
| `normalize_responses` | `value             .get("output")             .cloned` | [2625](../../src/normalize.rs#L2625) | receiver-type-required |
| `normalize_responses` | `value             .get` | [2625](../../src/normalize.rs#L2625) | receiver-type-required |
| `normalize_responses` | `Value::Array` | [2628](../../src/normalize.rs#L2628) | external-constructor-callback-or-unresolved |
| `normalize_responses` | `value.get("id").and_then` | [2629](../../src/normalize.rs#L2629) | receiver-type-required |
| `normalize_responses` | `responses_incomplete_finish_reason` | [2637](../../src/normalize.rs#L2637) | [provider::normalize::responses_incomplete_finish_reason](../../src/normalize.rs#L683) |
| `normalize_responses` | `responses_failed_error` | [2641](../../src/normalize.rs#L2641) | [provider::normalize::responses_failed_error](../../src/normalize.rs#L704) |
| `normalize_responses` | `value         .get("input_transformations")         .filter(&#124;v&#124; v.is_array())         .cloned` | [2645](../../src/normalize.rs#L2645) | receiver-type-required |
| `normalize_responses` | `value         .get("input_transformations")         .filter` | [2645](../../src/normalize.rs#L2645) | receiver-type-required |
| `normalize_responses` | `v.is_array` | [2647](../../src/normalize.rs#L2647) | receiver-type-required |
| `normalize_responses` | `term         .content         .iter()         .any` | [2649](../../src/normalize.rs#L2649) | receiver-type-required |
| `normalize_responses` | `term         .content         .iter` | [2649](../../src/normalize.rs#L2649) | receiver-type-required |
| `normalize_responses` | `refusal_parts.is_empty` | [2653](../../src/normalize.rs#L2653) | receiver-type-required |
| `normalize_responses` | `term.tool_calls.is_empty` | [2653](../../src/normalize.rs#L2653) | receiver-type-required |
| `normalize_responses` | `term.stop_details.get_or_insert_with` | [2657](../../src/normalize.rs#L2657) | receiver-type-required |
| `normalize_responses` | `Ok` | [2661](../../src/normalize.rs#L2661) | external-constructor-callback-or-unresolved |
| `normalize_interactions` | `value.get("object").and_then` | [2665](../../src/normalize.rs#L2665) | receiver-type-required |
| `normalize_interactions` | `value.get` | [2665](../../src/normalize.rs#L2665), [2668](../../src/normalize.rs#L2668), [2669](../../src/normalize.rs#L2669), [2740](../../src/normalize.rs#L2740), [2741](../../src/normalize.rs#L2741) | receiver-type-required |
| `normalize_interactions` | `Some` | [2665](../../src/normalize.rs#L2665), [2742](../../src/normalize.rs#L2742) | external-constructor-callback-or-unresolved |
| `normalize_interactions` | `Err` | [2666](../../src/normalize.rs#L2666), [2672](../../src/normalize.rs#L2672), [2689](../../src/normalize.rs#L2689), [2717](../../src/normalize.rs#L2717), [2727](../../src/normalize.rs#L2727) | external-constructor-callback-or-unresolved |
| `normalize_interactions` | `"interactions response lacks object=interaction".to_owned` | [2666](../../src/normalize.rs#L2666) | receiver-type-required |
| `normalize_interactions` | `value.get("status").and_then` | [2668](../../src/normalize.rs#L2668) | receiver-type-required |
| `normalize_interactions` | `value.get("steps").and_then` | [2669](../../src/normalize.rs#L2669) | receiver-type-required |
| `normalize_interactions` | `steps.as_slice` | [2670](../../src/normalize.rs#L2670) | receiver-type-required |
| `normalize_interactions` | `"interactions response lacks steps".to_owned` | [2672](../../src/normalize.rs#L2672) | receiver-type-required |
| `normalize_interactions` | `Vec::new` | [2674](../../src/normalize.rs#L2674), [2675](../../src/normalize.rs#L2675), [2739](../../src/normalize.rs#L2739) | external-constructor-callback-or-unresolved |
| `normalize_interactions` | `step.get("type").and_then` | [2677](../../src/normalize.rs#L2677) | receiver-type-required |
| `normalize_interactions` | `step.get` | [2677](../../src/normalize.rs#L2677), [2680](../../src/normalize.rs#L2680), [2724](../../src/normalize.rs#L2724) | receiver-type-required |
| `normalize_interactions` | `text.is_empty` | [2681](../../src/normalize.rs#L2681), [2692](../../src/normalize.rs#L2692) | receiver-type-required |
| `normalize_interactions` | `content.push` | [2682](../../src/normalize.rs#L2682), [2694](../../src/normalize.rs#L2694), [2711](../../src/normalize.rs#L2711), [2714](../../src/normalize.rs#L2714) | receiver-type-required |
| `normalize_interactions` | `ContentBlock::Reasoning` | [2682](../../src/normalize.rs#L2682), [2694](../../src/normalize.rs#L2694), [2714](../../src/normalize.rs#L2714) | external-constructor-callback-or-unresolved |
| `normalize_interactions` | `text.clone` | [2682](../../src/normalize.rs#L2682) | receiver-type-required |
| `normalize_interactions` | `part.is_object` | [2686](../../src/normalize.rs#L2686) | receiver-type-required |
| `normalize_interactions` | `part.get("type").and_then(Value::as_str).is_none` | [2687](../../src/normalize.rs#L2687) | receiver-type-required |
| `normalize_interactions` | `part.get("type").and_then` | [2687](../../src/normalize.rs#L2687), [2709](../../src/normalize.rs#L2709) | receiver-type-required |
| `normalize_interactions` | `part.get` | [2687](../../src/normalize.rs#L2687), [2691](../../src/normalize.rs#L2691), [2709](../../src/normalize.rs#L2709) | receiver-type-required |
| `normalize_interactions` | `"interactions thought part lacks type".to_owned` | [2689](../../src/normalize.rs#L2689) | receiver-type-required |
| `normalize_interactions` | `part.get("text").and_then` | [2691](../../src/normalize.rs#L2691) | receiver-type-required |
| `normalize_interactions` | `text.to_owned` | [2694](../../src/normalize.rs#L2694) | receiver-type-required |
| `normalize_interactions` | `step                     .get("content")                     .and_then(Value::as_array)                     .into_iter()                     .flatten` | [2703](../../src/normalize.rs#L2703) | receiver-type-required |
| `normalize_interactions` | `step                     .get("content")                     .and_then(Value::as_array)                     .into_iter` | [2703](../../src/normalize.rs#L2703) | receiver-type-required |
| `normalize_interactions` | `step                     .get("content")                     .and_then` | [2703](../../src/normalize.rs#L2703) | receiver-type-required |
| `normalize_interactions` | `step                     .get` | [2703](../../src/normalize.rs#L2703) | receiver-type-required |
| `normalize_interactions` | `ContentBlock::Text` | [2711](../../src/normalize.rs#L2711) | external-constructor-callback-or-unresolved |
| `normalize_interactions` | `required_string` | [2711](../../src/normalize.rs#L2711), [2714](../../src/normalize.rs#L2714), [2722](../../src/normalize.rs#L2722), [2723](../../src/normalize.rs#L2723) | [provider::normalize::required_string](../../src/normalize.rs#L3167) |
| `normalize_interactions` | `"interactions content lacks type".to_owned` | [2717](../../src/normalize.rs#L2717) | receiver-type-required |
| `normalize_interactions` | `calls.push` | [2721](../../src/normalize.rs#L2721) | receiver-type-required |
| `normalize_interactions` | `parse_arguments` | [2724](../../src/normalize.rs#L2724) | [provider::normalize::parse_arguments](../../src/normalize.rs#L3121) |
| `normalize_interactions` | `"interactions step lacks type".to_owned` | [2727](../../src/normalize.rs#L2727) | receiver-type-required |
| `normalize_interactions` | `interactions_status_outcome` | [2731](../../src/normalize.rs#L2731) | [provider::normalize::interactions_status_outcome](../../src/normalize.rs#L632) |
| `normalize_interactions` | `calls.is_empty` | [2731](../../src/normalize.rs#L2731) | receiver-type-required |
| `normalize_interactions` | `terminal` | [2732](../../src/normalize.rs#L2732) | [provider::normalize::terminal](../../src/normalize.rs#L2943) |
| `normalize_interactions` | `value             .get("steps")             .cloned()             .unwrap_or` | [2736](../../src/normalize.rs#L2736) | receiver-type-required |
| `normalize_interactions` | `value             .get("steps")             .cloned` | [2736](../../src/normalize.rs#L2736) | receiver-type-required |
| `normalize_interactions` | `value             .get` | [2736](../../src/normalize.rs#L2736) | receiver-type-required |
| `normalize_interactions` | `Value::Array` | [2739](../../src/normalize.rs#L2739) | external-constructor-callback-or-unresolved |
| `normalize_interactions` | `value.get("id").and_then` | [2740](../../src/normalize.rs#L2740) | receiver-type-required |
| `normalize_interactions` | `Ok` | [2747](../../src/normalize.rs#L2747) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `Vec::new` | [2751](../../src/normalize.rs#L2751), [2752](../../src/normalize.rs#L2752), [2790](../../src/normalize.rs#L2790) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `value         .get("content")         .and_then(Value::as_array)         .ok_or_else` | [2753](../../src/normalize.rs#L2753) | receiver-type-required |
| `normalize_anthropic` | `value         .get("content")         .and_then` | [2753](../../src/normalize.rs#L2753) | receiver-type-required |
| `normalize_anthropic` | `value         .get` | [2753](../../src/normalize.rs#L2753), [2795](../../src/normalize.rs#L2795), [2799](../../src/normalize.rs#L2799) | receiver-type-required |
| `normalize_anthropic` | `"Anthropic response lacks content array".to_owned` | [2756](../../src/normalize.rs#L2756) | receiver-type-required |
| `normalize_anthropic` | `part.get("type").and_then` | [2758](../../src/normalize.rs#L2758) | receiver-type-required |
| `normalize_anthropic` | `part.get` | [2758](../../src/normalize.rs#L2758), [2761](../../src/normalize.rs#L2761), [2772](../../src/normalize.rs#L2772) | receiver-type-required |
| `normalize_anthropic` | `content.push` | [2759](../../src/normalize.rs#L2759), [2764](../../src/normalize.rs#L2764) | receiver-type-required |
| `normalize_anthropic` | `ContentBlock::Text` | [2759](../../src/normalize.rs#L2759) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `required_string` | [2759](../../src/normalize.rs#L2759), [2768](../../src/normalize.rs#L2768), [2769](../../src/normalize.rs#L2769) | [provider::normalize::required_string](../../src/normalize.rs#L3167) |
| `normalize_anthropic` | `part.get("thinking").and_then` | [2761](../../src/normalize.rs#L2761) | receiver-type-required |
| `normalize_anthropic` | `thinking.is_empty` | [2762](../../src/normalize.rs#L2762) | receiver-type-required |
| `normalize_anthropic` | `ContentBlock::Reasoning` | [2764](../../src/normalize.rs#L2764) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `thinking.to_owned` | [2764](../../src/normalize.rs#L2764) | receiver-type-required |
| `normalize_anthropic` | `calls.push` | [2767](../../src/normalize.rs#L2767) | receiver-type-required |
| `normalize_anthropic` | `parse_foreign_value` | [2770](../../src/normalize.rs#L2770) | [provider::normalize::parse_foreign_value](../../src/normalize.rs#L3140) |
| `normalize_anthropic` | `serde_json::to_vec(                         part.get("input")                             .unwrap_or(&Value::Object(Default::default())),                     )                     .map_err` | [2771](../../src/normalize.rs#L2771) | receiver-type-required |
| `normalize_anthropic` | `serde_json::to_vec` | [2771](../../src/normalize.rs#L2771) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `part.get("input")                             .unwrap_or` | [2772](../../src/normalize.rs#L2772) | receiver-type-required |
| `normalize_anthropic` | `Value::Object` | [2773](../../src/normalize.rs#L2773) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `Default::default` | [2773](../../src/normalize.rs#L2773) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `error.to_string` | [2775](../../src/normalize.rs#L2775) | receiver-type-required |
| `normalize_anthropic` | `Err` | [2780](../../src/normalize.rs#L2780) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `"Anthropic content block lacks type".to_owned` | [2780](../../src/normalize.rs#L2780) | receiver-type-required |
| `normalize_anthropic` | `terminal` | [2783](../../src/normalize.rs#L2783) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `value             .get("content")             .cloned()             .unwrap_or` | [2787](../../src/normalize.rs#L2787) | receiver-type-required |
| `normalize_anthropic` | `value             .get("content")             .cloned` | [2787](../../src/normalize.rs#L2787) | receiver-type-required |
| `normalize_anthropic` | `value             .get` | [2787](../../src/normalize.rs#L2787) | receiver-type-required |
| `normalize_anthropic` | `Value::Array` | [2790](../../src/normalize.rs#L2790) | external-constructor-callback-or-unresolved |
| `normalize_anthropic` | `value.get("id").and_then` | [2791](../../src/normalize.rs#L2791) | receiver-type-required |
| `normalize_anthropic` | `value.get` | [2791](../../src/normalize.rs#L2791), [2792](../../src/normalize.rs#L2792), [2793](../../src/normalize.rs#L2793) | receiver-type-required |
| `normalize_anthropic` | `value.get("stop_reason").and_then` | [2793](../../src/normalize.rs#L2793) | receiver-type-required |
| `normalize_anthropic` | `value         .get("stop_details")         .filter(&#124;value&#124; !value.is_null())         .cloned` | [2795](../../src/normalize.rs#L2795) | receiver-type-required |
| `normalize_anthropic` | `value         .get("stop_details")         .filter` | [2795](../../src/normalize.rs#L2795) | receiver-type-required |
| `normalize_anthropic` | `value.is_null` | [2797](../../src/normalize.rs#L2797) | receiver-type-required |
| `normalize_anthropic` | `value         .get("input_transformations")         .filter(&#124;v&#124; v.is_array())         .cloned` | [2799](../../src/normalize.rs#L2799) | receiver-type-required |
| `normalize_anthropic` | `value         .get("input_transformations")         .filter` | [2799](../../src/normalize.rs#L2799) | receiver-type-required |
| `normalize_anthropic` | `v.is_array` | [2801](../../src/normalize.rs#L2801) | receiver-type-required |
| `normalize_anthropic` | `Ok` | [2803](../../src/normalize.rs#L2803) | external-constructor-callback-or-unresolved |
| `normalize_chat` | `value         .get("choices")         .and_then(Value::as_array)         .and_then(&#124;values&#124; values.first())         .ok_or_else` | [2807](../../src/normalize.rs#L2807) | receiver-type-required |
| `normalize_chat` | `value         .get("choices")         .and_then(Value::as_array)         .and_then` | [2807](../../src/normalize.rs#L2807) | receiver-type-required |
| `normalize_chat` | `value         .get("choices")         .and_then` | [2807](../../src/normalize.rs#L2807) | receiver-type-required |
| `normalize_chat` | `value         .get` | [2807](../../src/normalize.rs#L2807) | receiver-type-required |
| `normalize_chat` | `values.first` | [2810](../../src/normalize.rs#L2810) | receiver-type-required |
| `normalize_chat` | `"chat response has no choice".to_owned` | [2811](../../src/normalize.rs#L2811) | receiver-type-required |
| `normalize_chat` | `choice         .get("message")         .ok_or_else` | [2812](../../src/normalize.rs#L2812) | receiver-type-required |
| `normalize_chat` | `choice         .get` | [2812](../../src/normalize.rs#L2812) | receiver-type-required |
| `normalize_chat` | `"chat choice has no message".to_owned` | [2814](../../src/normalize.rs#L2814) | receiver-type-required |
| `normalize_chat` | `message.is_object` | [2815](../../src/normalize.rs#L2815) | receiver-type-required |
| `normalize_chat` | `Err` | [2816](../../src/normalize.rs#L2816) | external-constructor-callback-or-unresolved |
| `normalize_chat` | `"chat choice message must be an object".to_owned` | [2816](../../src/normalize.rs#L2816) | receiver-type-required |
| `normalize_chat` | `Vec::new` | [2818](../../src/normalize.rs#L2818) | external-constructor-callback-or-unresolved |
| `normalize_chat` | `message.get("reasoning_content").and_then` | [2819](../../src/normalize.rs#L2819) | receiver-type-required |
| `normalize_chat` | `message.get` | [2819](../../src/normalize.rs#L2819), [2822](../../src/normalize.rs#L2822) | receiver-type-required |
| `normalize_chat` | `content.push` | [2820](../../src/normalize.rs#L2820), [2825](../../src/normalize.rs#L2825) | receiver-type-required |
| `normalize_chat` | `ContentBlock::Reasoning` | [2820](../../src/normalize.rs#L2820) | external-constructor-callback-or-unresolved |
| `normalize_chat` | `reasoning.to_owned` | [2820](../../src/normalize.rs#L2820) | receiver-type-required |
| `normalize_chat` | `message.get("content").and_then` | [2822](../../src/normalize.rs#L2822) | receiver-type-required |
| `normalize_chat` | `text.is_empty` | [2823](../../src/normalize.rs#L2823) | receiver-type-required |
| `normalize_chat` | `ContentBlock::Text` | [2825](../../src/normalize.rs#L2825) | external-constructor-callback-or-unresolved |
| `normalize_chat` | `text.to_owned` | [2825](../../src/normalize.rs#L2825) | receiver-type-required |
| `normalize_chat` | `message         .get("tool_calls")         .and_then(Value::as_array)         .into_iter()         .flatten()         .map(&#124;call&#124; {             let function = call                 .get("function")                 .ok_or_else(&#124;&#124; "chat tool call has no function".to_owned())?;             Ok(ToolCall {                 call_id: required_string(call, "id")?,                 name: required_string(function, "name")?,                 arguments: parse_arguments(function.get("arguments"))?,             })         })         .collect::<Result<Vec<_>, String>>` | [2827](../../src/normalize.rs#L2827) | receiver-type-required |
| `normalize_chat` | `message         .get("tool_calls")         .and_then(Value::as_array)         .into_iter()         .flatten()         .map` | [2827](../../src/normalize.rs#L2827) | receiver-type-required |
| `normalize_chat` | `message         .get("tool_calls")         .and_then(Value::as_array)         .into_iter()         .flatten` | [2827](../../src/normalize.rs#L2827) | receiver-type-required |
| `normalize_chat` | `message         .get("tool_calls")         .and_then(Value::as_array)         .into_iter` | [2827](../../src/normalize.rs#L2827) | receiver-type-required |
| `normalize_chat` | `message         .get("tool_calls")         .and_then` | [2827](../../src/normalize.rs#L2827) | receiver-type-required |
| `normalize_chat` | `message         .get` | [2827](../../src/normalize.rs#L2827) | receiver-type-required |
| `normalize_chat` | `call                 .get("function")                 .ok_or_else` | [2833](../../src/normalize.rs#L2833) | receiver-type-required |
| `normalize_chat` | `call                 .get` | [2833](../../src/normalize.rs#L2833) | receiver-type-required |
| `normalize_chat` | `"chat tool call has no function".to_owned` | [2835](../../src/normalize.rs#L2835) | receiver-type-required |
| `normalize_chat` | `Ok` | [2836](../../src/normalize.rs#L2836) | external-constructor-callback-or-unresolved |
| `normalize_chat` | `required_string` | [2837](../../src/normalize.rs#L2837), [2838](../../src/normalize.rs#L2838) | [provider::normalize::required_string](../../src/normalize.rs#L3167) |
| `normalize_chat` | `parse_arguments` | [2839](../../src/normalize.rs#L2839) | [provider::normalize::parse_arguments](../../src/normalize.rs#L3121) |
| `normalize_chat` | `function.get` | [2839](../../src/normalize.rs#L2839) | receiver-type-required |
| `normalize_chat` | `terminal` | [2843](../../src/normalize.rs#L2843) | [provider::normalize::terminal](../../src/normalize.rs#L2943) |
| `normalize_chat` | `message.clone` | [2847](../../src/normalize.rs#L2847) | receiver-type-required |
| `normalize_chat` | `value.get("id").and_then` | [2848](../../src/normalize.rs#L2848) | receiver-type-required |
| `normalize_chat` | `value.get` | [2848](../../src/normalize.rs#L2848), [2849](../../src/normalize.rs#L2849) | receiver-type-required |
| `normalize_chat` | `choice.get("finish_reason").and_then` | [2850](../../src/normalize.rs#L2850) | receiver-type-required |
| `normalize_chat` | `choice.get` | [2850](../../src/normalize.rs#L2850) | receiver-type-required |
| `google_function_call_id` | `function.get("id").is_some` | [2859](../../src/normalize.rs#L2859) | receiver-type-required |
| `google_function_call_id` | `function.get` | [2859](../../src/normalize.rs#L2859) | receiver-type-required |
| `google_function_call_id` | `Some` | [2859](../../src/normalize.rs#L2859) | external-constructor-callback-or-unresolved |
| `google_function_call_id` | `required_string` | [2860](../../src/normalize.rs#L2860) | [provider::normalize::required_string](../../src/normalize.rs#L3167) |
| `google_function_call_id` | `Ok` | [2862](../../src/normalize.rs#L2862) | external-constructor-callback-or-unresolved |
| `normalize_google` | `value.get("promptFeedback").is_some` | [2871](../../src/normalize.rs#L2871) | receiver-type-required |
| `normalize_google` | `value.get` | [2871](../../src/normalize.rs#L2871), [2882](../../src/normalize.rs#L2882), [2883](../../src/normalize.rs#L2883), [2886](../../src/normalize.rs#L2886), [2937](../../src/normalize.rs#L2937), [2938](../../src/normalize.rs#L2938) | receiver-type-required |
| `normalize_google` | `value             .get("candidates")             .and_then(Value::as_array)             .is_none_or` | [2872](../../src/normalize.rs#L2872) | receiver-type-required |
| `normalize_google` | `value             .get("candidates")             .and_then` | [2872](../../src/normalize.rs#L2872) | receiver-type-required |
| `normalize_google` | `value             .get` | [2872](../../src/normalize.rs#L2872) | receiver-type-required |
| `normalize_google` | `terminal` | [2877](../../src/normalize.rs#L2877), [2929](../../src/normalize.rs#L2929) | [provider::normalize::terminal](../../src/normalize.rs#L2943) |
| `normalize_google` | `Vec::new` | [2879](../../src/normalize.rs#L2879), [2880](../../src/normalize.rs#L2880), [2881](../../src/normalize.rs#L2881), [2894](../../src/normalize.rs#L2894), [2895](../../src/normalize.rs#L2895) | external-constructor-callback-or-unresolved |
| `normalize_google` | `Value::Array` | [2881](../../src/normalize.rs#L2881) | external-constructor-callback-or-unresolved |
| `normalize_google` | `value.get("responseId").and_then` | [2882](../../src/normalize.rs#L2882), [2937](../../src/normalize.rs#L2937) | receiver-type-required |
| `normalize_google` | `Some` | [2884](../../src/normalize.rs#L2884) | external-constructor-callback-or-unresolved |
| `normalize_google` | `value.get("promptFeedback").cloned` | [2886](../../src/normalize.rs#L2886) | receiver-type-required |
| `normalize_google` | `Ok` | [2887](../../src/normalize.rs#L2887) | external-constructor-callback-or-unresolved |
| `normalize_google` | `value         .get("candidates")         .and_then(Value::as_array)         .and_then(&#124;values&#124; values.first())         .ok_or_else` | [2889](../../src/normalize.rs#L2889) | receiver-type-required |
| `normalize_google` | `value         .get("candidates")         .and_then(Value::as_array)         .and_then` | [2889](../../src/normalize.rs#L2889) | receiver-type-required |
| `normalize_google` | `value         .get("candidates")         .and_then` | [2889](../../src/normalize.rs#L2889) | receiver-type-required |
| `normalize_google` | `value         .get` | [2889](../../src/normalize.rs#L2889) | receiver-type-required |
| `normalize_google` | `values.first` | [2892](../../src/normalize.rs#L2892) | receiver-type-required |
| `normalize_google` | `"google response has no candidate".to_owned` | [2893](../../src/normalize.rs#L2893) | receiver-type-required |
| `normalize_google` | `candidate         .pointer("/content/parts")         .and_then(Value::as_array)         .into_iter()         .flatten` | [2896](../../src/normalize.rs#L2896) | receiver-type-required |
| `normalize_google` | `candidate         .pointer("/content/parts")         .and_then(Value::as_array)         .into_iter` | [2896](../../src/normalize.rs#L2896) | receiver-type-required |
| `normalize_google` | `candidate         .pointer("/content/parts")         .and_then` | [2896](../../src/normalize.rs#L2896) | receiver-type-required |
| `normalize_google` | `candidate         .pointer` | [2896](../../src/normalize.rs#L2896) | receiver-type-required |
| `normalize_google` | `part.get("text").and_then` | [2902](../../src/normalize.rs#L2902) | receiver-type-required |
| `normalize_google` | `part.get` | [2902](../../src/normalize.rs#L2902), [2913](../../src/normalize.rs#L2913) | receiver-type-required |
| `normalize_google` | `part                 .get("thought")                 .and_then(Value::as_bool)                 .unwrap_or` | [2903](../../src/normalize.rs#L2903) | receiver-type-required |
| `normalize_google` | `part                 .get("thought")                 .and_then` | [2903](../../src/normalize.rs#L2903) | receiver-type-required |
| `normalize_google` | `part                 .get` | [2903](../../src/normalize.rs#L2903) | receiver-type-required |
| `normalize_google` | `content.push` | [2908](../../src/normalize.rs#L2908), [2910](../../src/normalize.rs#L2910) | receiver-type-required |
| `normalize_google` | `ContentBlock::Reasoning` | [2908](../../src/normalize.rs#L2908) | external-constructor-callback-or-unresolved |
| `normalize_google` | `text.to_owned` | [2908](../../src/normalize.rs#L2908), [2910](../../src/normalize.rs#L2910) | receiver-type-required |
| `normalize_google` | `ContentBlock::Text` | [2910](../../src/normalize.rs#L2910) | external-constructor-callback-or-unresolved |
| `normalize_google` | `google_function_call_id` | [2914](../../src/normalize.rs#L2914) | [provider::normalize::google_function_call_id](../../src/normalize.rs#L2854) |
| `normalize_google` | `calls.len` | [2914](../../src/normalize.rs#L2914) | receiver-type-required |
| `normalize_google` | `calls.push` | [2915](../../src/normalize.rs#L2915) | receiver-type-required |
| `normalize_google` | `required_string` | [2917](../../src/normalize.rs#L2917) | [provider::normalize::required_string](../../src/normalize.rs#L3167) |
| `normalize_google` | `parse_foreign_value` | [2918](../../src/normalize.rs#L2918) | [provider::normalize::parse_foreign_value](../../src/normalize.rs#L3140) |
| `normalize_google` | `serde_json::to_vec(                         call.get("args")                             .unwrap_or(&Value::Object(Default::default())),                     )                     .map_err` | [2919](../../src/normalize.rs#L2919) | receiver-type-required |
| `normalize_google` | `serde_json::to_vec` | [2919](../../src/normalize.rs#L2919) | external-constructor-callback-or-unresolved |
| `normalize_google` | `call.get("args")                             .unwrap_or` | [2920](../../src/normalize.rs#L2920) | receiver-type-required |
| `normalize_google` | `call.get` | [2920](../../src/normalize.rs#L2920) | receiver-type-required |
| `normalize_google` | `Value::Object` | [2921](../../src/normalize.rs#L2921), [2936](../../src/normalize.rs#L2936) | external-constructor-callback-or-unresolved |
| `normalize_google` | `Default::default` | [2921](../../src/normalize.rs#L2921), [2936](../../src/normalize.rs#L2936) | external-constructor-callback-or-unresolved |
| `normalize_google` | `error.to_string` | [2923](../../src/normalize.rs#L2923) | receiver-type-required |
| `normalize_google` | `candidate             .get("content")             .cloned()             .unwrap_or` | [2933](../../src/normalize.rs#L2933) | receiver-type-required |
| `normalize_google` | `candidate             .get("content")             .cloned` | [2933](../../src/normalize.rs#L2933) | receiver-type-required |
| `normalize_google` | `candidate             .get` | [2933](../../src/normalize.rs#L2933) | receiver-type-required |
| `normalize_google` | `candidate.get("finishReason").and_then` | [2939](../../src/normalize.rs#L2939) | receiver-type-required |
| `normalize_google` | `candidate.get` | [2939](../../src/normalize.rs#L2939) | receiver-type-required |
| `terminal` | `std::collections::BTreeSet::new` | [2952](../../src/normalize.rs#L2952) | external-constructor-callback-or-unresolved |
| `terminal` | `tool_calls.iter().any` | [2953](../../src/normalize.rs#L2953) | receiver-type-required |
| `terminal` | `tool_calls.iter` | [2953](../../src/normalize.rs#L2953) | receiver-type-required |
| `terminal` | `call.call_id.is_empty` | [2954](../../src/normalize.rs#L2954) | receiver-type-required |
| `terminal` | `call.name.is_empty` | [2954](../../src/normalize.rs#L2954) | receiver-type-required |
| `terminal` | `ids.insert` | [2954](../../src/normalize.rs#L2954) | receiver-type-required |
| `terminal` | `call.call_id.clone` | [2954](../../src/normalize.rs#L2954) | receiver-type-required |
| `terminal` | `Err` | [2956](../../src/normalize.rs#L2956) | external-constructor-callback-or-unresolved |
| `terminal` | `"missing or duplicate tool call identity".to_owned` | [2956](../../src/normalize.rs#L2956) | receiver-type-required |
| `terminal` | `validate_foreign_value` | [2959](../../src/normalize.rs#L2959) | [provider::normalize::validate_foreign_value](../../src/normalize.rs#L3146) |
| `terminal` | `finish_from_reason` | [2961](../../src/normalize.rs#L2961) | [provider::normalize::finish_from_reason](../../src/normalize.rs#L2437) |
| `terminal` | `tool_calls.is_empty` | [2961](../../src/normalize.rs#L2961) | receiver-type-required |
| `terminal` | `Ok` | [2962](../../src/normalize.rs#L2962) | external-constructor-callback-or-unresolved |
| `terminal` | `id.map` | [2966](../../src/normalize.rs#L2966) | receiver-type-required |
| `terminal` | `usage_from_any` | [2967](../../src/normalize.rs#L2967) | [provider::normalize::usage_from_any](../../src/normalize.rs#L2989) |
| `terminal` | `bytes.to_vec` | [2974](../../src/normalize.rs#L2974) | receiver-type-required |
| `usage_from_legacy` | `value.filter(&#124;value&#124; !value.is_null()).map` | [2979](../../src/normalize.rs#L2979) | receiver-type-required |
| `usage_from_legacy` | `value.filter` | [2979](../../src/normalize.rs#L2979) | receiver-type-required |
| `usage_from_legacy` | `value.is_null` | [2979](../../src/normalize.rs#L2979) | receiver-type-required |
| `usage_from_legacy` | `numeric_string` | [2980](../../src/normalize.rs#L2980), [2981](../../src/normalize.rs#L2981), [2982](../../src/normalize.rs#L2982), [2984](../../src/normalize.rs#L2984), [2985](../../src/normalize.rs#L2985) | [provider::normalize::numeric_string](../../src/normalize.rs#L3113) |
| `usage_from_legacy` | `value.get` | [2980](../../src/normalize.rs#L2980), [2981](../../src/normalize.rs#L2981), [2982](../../src/normalize.rs#L2982), [2984](../../src/normalize.rs#L2984), [2985](../../src/normalize.rs#L2985) | receiver-type-required |
| `usage_from_any` | `value.filter(&#124;value&#124; !value.is_null()).map` | [2990](../../src/normalize.rs#L2990) | receiver-type-required |
| `usage_from_any` | `value.filter` | [2990](../../src/normalize.rs#L2990) | receiver-type-required |
| `usage_from_any` | `value.is_null` | [2990](../../src/normalize.rs#L2990) | receiver-type-required |
| `usage_from_any` | `first_numeric` | [2991](../../src/normalize.rs#L2991), [3001](../../src/normalize.rs#L3001), [3011](../../src/normalize.rs#L3011), [3026](../../src/normalize.rs#L3026) | [provider::normalize::first_numeric](../../src/normalize.rs#L3042) |
| `usage_from_any` | `first_numeric(             value,             &[                 "prompt_cache_hit_tokens",                 "cached_tokens",                 "cache_read_input_tokens",                 "cachedContentTokenCount",                 "total_cached_tokens",             ],         )         .or_else(&#124;&#124; numeric_string(value.pointer("/input_tokens_details/cached_tokens")))         .or_else` | [3011](../../src/normalize.rs#L3011) | receiver-type-required |
| `usage_from_any` | `first_numeric(             value,             &[                 "prompt_cache_hit_tokens",                 "cached_tokens",                 "cache_read_input_tokens",                 "cachedContentTokenCount",                 "total_cached_tokens",             ],         )         .or_else` | [3011](../../src/normalize.rs#L3011) | receiver-type-required |
| `usage_from_any` | `numeric_string` | [3021](../../src/normalize.rs#L3021), [3022](../../src/normalize.rs#L3022), [3023](../../src/normalize.rs#L3023), [3024](../../src/normalize.rs#L3024), [3025](../../src/normalize.rs#L3025), [3036](../../src/normalize.rs#L3036), [3037](../../src/normalize.rs#L3037), [3038](../../src/normalize.rs#L3038) | [provider::normalize::numeric_string](../../src/normalize.rs#L3113) |
| `usage_from_any` | `value.pointer` | [3021](../../src/normalize.rs#L3021), [3022](../../src/normalize.rs#L3022), [3025](../../src/normalize.rs#L3025), [3036](../../src/normalize.rs#L3036), [3037](../../src/normalize.rs#L3037), [3038](../../src/normalize.rs#L3038) | receiver-type-required |
| `usage_from_any` | `value.get` | [3023](../../src/normalize.rs#L3023), [3024](../../src/normalize.rs#L3024) | receiver-type-required |
| `usage_from_any` | `numeric_string(value.get("cache_creation_input_tokens"))             .or_else` | [3024](../../src/normalize.rs#L3024) | receiver-type-required |
| `usage_from_any` | `first_numeric(             value,             &[                 "reasoningTokens",                 "thoughtsTokenCount",                 "totalThoughtTokens",                 "reasoning_tokens",                 "total_thought_tokens",             ],         )         .or_else(&#124;&#124; numeric_string(value.pointer("/output_tokens_details/reasoning_tokens")))         .or_else(&#124;&#124; numeric_string(value.pointer("/output_tokens_details/thinking_tokens")))         .or_else` | [3026](../../src/normalize.rs#L3026) | receiver-type-required |
| `usage_from_any` | `first_numeric(             value,             &[                 "reasoningTokens",                 "thoughtsTokenCount",                 "totalThoughtTokens",                 "reasoning_tokens",                 "total_thought_tokens",             ],         )         .or_else(&#124;&#124; numeric_string(value.pointer("/output_tokens_details/reasoning_tokens")))         .or_else` | [3026](../../src/normalize.rs#L3026) | receiver-type-required |
| `usage_from_any` | `first_numeric(             value,             &[                 "reasoningTokens",                 "thoughtsTokenCount",                 "totalThoughtTokens",                 "reasoning_tokens",                 "total_thought_tokens",             ],         )         .or_else` | [3026](../../src/normalize.rs#L3026) | receiver-type-required |
| `first_numeric` | `keys.iter().find_map` | [3043](../../src/normalize.rs#L3043) | receiver-type-required |
| `first_numeric` | `keys.iter` | [3043](../../src/normalize.rs#L3043) | receiver-type-required |
| `first_numeric` | `numeric_string` | [3043](../../src/normalize.rs#L3043) | [provider::normalize::numeric_string](../../src/normalize.rs#L3113) |
| `first_numeric` | `value.get` | [3043](../../src/normalize.rs#L3043) | receiver-type-required |
| `streaming_usage_follows_content_and_keeps_zero_and_partial_reports` | `ProviderStreamDecoder::new` | [3053](../../src/normalize.rs#L3053) | external-constructor-callback-or-unresolved |
| `streaming_usage_follows_content_and_keeps_zero_and_partial_reports` | `Some` | [3055](../../src/normalize.rs#L3055), [3056](../../src/normalize.rs#L3056) | external-constructor-callback-or-unresolved |
| `streaming_usage_follows_content_and_keeps_zero_and_partial_reports` | `decoder.push(bytes.as_bytes()).unwrap` | [3063](../../src/normalize.rs#L3063) | receiver-type-required |
| `streaming_usage_follows_content_and_keeps_zero_and_partial_reports` | `decoder.push` | [3063](../../src/normalize.rs#L3063) | receiver-type-required |
| `streaming_usage_follows_content_and_keeps_zero_and_partial_reports` | `bytes.as_bytes` | [3063](../../src/normalize.rs#L3063) | receiver-type-required |
| `streaming_usage_follows_content_and_keeps_zero_and_partial_reports` | `frames.last().unwrap` | [3064](../../src/normalize.rs#L3064) | receiver-type-required |
| `streaming_usage_follows_content_and_keeps_zero_and_partial_reports` | `frames.last` | [3064](../../src/normalize.rs#L3064) | receiver-type-required |
| `streaming_usage_follows_content_and_keeps_zero_and_partial_reports` | `text.is_empty` | [3068](../../src/normalize.rs#L3068) | receiver-type-required |
| `reported_reasoning_survives_partial_usage_without_inventing_missing_values` | `usage_from_any` | [3082](../../src/normalize.rs#L3082), [3089](../../src/normalize.rs#L3089) | external-constructor-callback-or-unresolved |
| `reported_reasoning_survives_partial_usage_without_inventing_missing_values` | `Some` | [3082](../../src/normalize.rs#L3082), [3089](../../src/normalize.rs#L3089) | external-constructor-callback-or-unresolved |
| `reported_reasoning_survives_partial_usage_without_inventing_missing_values` | `merge_usage` | [3087](../../src/normalize.rs#L3087) | external-constructor-callback-or-unresolved |
| `reported_reasoning_survives_partial_usage_without_inventing_missing_values` | `usage_from_any(Some(&json!({"output_tokens":12}))).unwrap` | [3089](../../src/normalize.rs#L3089) | receiver-type-required |
| `numeric_string` | `Some` | [3115](../../src/normalize.rs#L3115), [3116](../../src/normalize.rs#L3116) | external-constructor-callback-or-unresolved |
| `numeric_string` | `value.clone` | [3115](../../src/normalize.rs#L3115) | receiver-type-required |
| `numeric_string` | `value.to_string` | [3116](../../src/normalize.rs#L3116) | receiver-type-required |
| `parse_arguments` | `Ok` | [3125](../../src/normalize.rs#L3125) | external-constructor-callback-or-unresolved |
| `parse_arguments` | `parse_foreign_value(value.as_bytes(), "tool arguments")             .unwrap_or_else` | [3125](../../src/normalize.rs#L3125) | receiver-type-required |
| `parse_arguments` | `parse_foreign_value` | [3125](../../src/normalize.rs#L3125), [3127](../../src/normalize.rs#L3127) | [provider::normalize::parse_foreign_value](../../src/normalize.rs#L3140) |
| `parse_arguments` | `value.as_bytes` | [3125](../../src/normalize.rs#L3125) | receiver-type-required |
| `parse_arguments` | `invalid_arguments_sentinel` | [3126](../../src/normalize.rs#L3126) | [provider::normalize::invalid_arguments_sentinel](../../src/normalize.rs#L888) |
| `parse_arguments` | `serde_json::to_vec(value).map_err` | [3128](../../src/normalize.rs#L3128) | receiver-type-required |
| `parse_arguments` | `serde_json::to_vec` | [3128](../../src/normalize.rs#L3128) | external-constructor-callback-or-unresolved |
| `parse_arguments` | `error.to_string` | [3128](../../src/normalize.rs#L3128) | receiver-type-required |
| `parse_arguments` | `Err` | [3131](../../src/normalize.rs#L3131) | external-constructor-callback-or-unresolved |
| `parse_arguments` | `"tool arguments missing".to_owned` | [3131](../../src/normalize.rs#L3131) | receiver-type-required |
| `parse_ijson` | `IJsonValue::parse(bytes).map_err` | [3136](../../src/normalize.rs#L3136) | receiver-type-required |
| `parse_ijson` | `IJsonValue::parse` | [3136](../../src/normalize.rs#L3136) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `parse_ijson` | `error.to_string` | [3136](../../src/normalize.rs#L3136), [3137](../../src/normalize.rs#L3137) | receiver-type-required |
| `parse_ijson` | `serde_json::to_value(value).map_err` | [3137](../../src/normalize.rs#L3137) | receiver-type-required |
| `parse_ijson` | `serde_json::to_value` | [3137](../../src/normalize.rs#L3137) | external-constructor-callback-or-unresolved |
| `parse_foreign_value` | `parse_ijson` | [3141](../../src/normalize.rs#L3141) | [provider::normalize::parse_ijson](../../src/normalize.rs#L3135) |
| `parse_foreign_value` | `validate_foreign_value` | [3142](../../src/normalize.rs#L3142) | [provider::normalize::validate_foreign_value](../../src/normalize.rs#L3146) |
| `parse_foreign_value` | `Ok` | [3143](../../src/normalize.rs#L3143) | external-constructor-callback-or-unresolved |
| `validate_foreign_value` | `value         .as_object()         .is_some_and` | [3147](../../src/normalize.rs#L3147) | receiver-type-required |
| `validate_foreign_value` | `value         .as_object` | [3147](../../src/normalize.rs#L3147) | receiver-type-required |
| `validate_foreign_value` | `object.len` | [3149](../../src/normalize.rs#L3149) | receiver-type-required |
| `validate_foreign_value` | `object.contains_key` | [3149](../../src/normalize.rs#L3149) | receiver-type-required |
| `validate_foreign_value` | `Err` | [3151](../../src/normalize.rs#L3151) | external-constructor-callback-or-unresolved |
| `validate_foreign_value` | `Ok` | [3155](../../src/normalize.rs#L3155) | external-constructor-callback-or-unresolved |
| `delta_string` | `value         .get(key)         .and_then(Value::as_str)         .map(str::to_owned)         .ok_or_else` | [3160](../../src/normalize.rs#L3160) | receiver-type-required |
| `delta_string` | `value         .get(key)         .and_then(Value::as_str)         .map` | [3160](../../src/normalize.rs#L3160) | receiver-type-required |
| `delta_string` | `value         .get(key)         .and_then` | [3160](../../src/normalize.rs#L3160) | receiver-type-required |
| `delta_string` | `value         .get` | [3160](../../src/normalize.rs#L3160) | receiver-type-required |
| `required_string` | `value         .get(key)         .and_then(Value::as_str)         .filter(&#124;value&#124; !value.is_empty())         .map(str::to_owned)         .ok_or_else` | [3168](../../src/normalize.rs#L3168) | receiver-type-required |
| `required_string` | `value         .get(key)         .and_then(Value::as_str)         .filter(&#124;value&#124; !value.is_empty())         .map` | [3168](../../src/normalize.rs#L3168) | receiver-type-required |
| `required_string` | `value         .get(key)         .and_then(Value::as_str)         .filter` | [3168](../../src/normalize.rs#L3168) | receiver-type-required |
| `required_string` | `value         .get(key)         .and_then` | [3168](../../src/normalize.rs#L3168) | receiver-type-required |
| `required_string` | `value         .get` | [3168](../../src/normalize.rs#L3168) | receiver-type-required |
| `required_string` | `value.is_empty` | [3171](../../src/normalize.rs#L3171) | receiver-type-required |
| `string_at` | `path.iter()         .try_fold(value, &#124;value, key&#124; value.get(*key))         .and_then(Value::as_str)         .map` | [3177](../../src/normalize.rs#L3177) | receiver-type-required |
| `string_at` | `path.iter()         .try_fold(value, &#124;value, key&#124; value.get(*key))         .and_then` | [3177](../../src/normalize.rs#L3177) | receiver-type-required |
| `string_at` | `path.iter()         .try_fold` | [3177](../../src/normalize.rs#L3177) | receiver-type-required |
| `string_at` | `path.iter` | [3177](../../src/normalize.rs#L3177) | receiver-type-required |
| `string_at` | `value.get` | [3178](../../src/normalize.rs#L3178) | receiver-type-required |
| `top_level_cache_hits_are_retained_and_take_precedence` | `usage_from_any(Some(&serde_json::json!({                 "prompt_tokens":256,"completion_tokens":8,                 "prompt_cache_hit_tokens":hit,"prompt_cache_miss_tokens":256-hit,                 "prompt_tokens_details":{"cached_tokens":64}             })))             .unwrap` | [3190](../../src/normalize.rs#L3190) | receiver-type-required |
| `top_level_cache_hits_are_retained_and_take_precedence` | `usage_from_any` | [3190](../../src/normalize.rs#L3190) | external-constructor-callback-or-unresolved |
| `top_level_cache_hits_are_retained_and_take_precedence` | `Some` | [3190](../../src/normalize.rs#L3190) | external-constructor-callback-or-unresolved |
| `nested_cache_fallback_does_not_invent_missing_hits` | `usage_from_any(Some(&serde_json::json!({             "input_tokens":256,"input_tokens_details":{"cached_tokens":64}         })))         .unwrap` | [3204](../../src/normalize.rs#L3204) | receiver-type-required |
| `nested_cache_fallback_does_not_invent_missing_hits` | `usage_from_any` | [3204](../../src/normalize.rs#L3204), [3213](../../src/normalize.rs#L3213) | external-constructor-callback-or-unresolved |
| `nested_cache_fallback_does_not_invent_missing_hits` | `Some` | [3204](../../src/normalize.rs#L3204), [3213](../../src/normalize.rs#L3213) | external-constructor-callback-or-unresolved |
| `nested_cache_fallback_does_not_invent_missing_hits` | `usage_from_any(Some(&serde_json::json!({"input_tokens":256}))).unwrap` | [3213](../../src/normalize.rs#L3213) | receiver-type-required |
