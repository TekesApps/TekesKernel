# schema::event

[Package atlas](index.md) · [Source](../../src/event.rs)

## Declarations

Visibility is the declaration spelling; trait members and reexports require their enclosing interface. `cfg` is not evaluated.

| Symbol | Kind | Visibility | Test / cfg |
|---|---|---|---|
| [schema::event::MAX_SAFE_INTEGER](../../src/event.rs#L8) | const_item | `private` |  |
| [schema::event::SPILL_THRESHOLD](../../src/event.rs#L9) | const_item | `private` |  |
| [schema::event::EventKind](../../src/event.rs#L12) | enum_item | `pub` |  |
| [schema::event::EventKind::parse](../../src/event.rs#L44) | function_item | `pub` |  |
| [schema::event::EventKind::as_str](../../src/event.rs#L77) | function_item | `pub` |  |
| [schema::event::EventKind::is_turn_bound](../../src/event.rs#L110) | function_item | `pub` |  |
| [schema::event::Visibility](../../src/event.rs#L144) | enum_item | `pub` |  |
| [schema::event::Event](../../src/event.rs#L152) | struct_item | `pub` |  |
| [schema::event::Event::decode](../../src/event.rs#L166) | function_item | `pub` |  |
| [schema::event::Event::decode_canonical](../../src/event.rs#L171) | function_item | `pub` |  |
| [schema::event::Event::from_value](../../src/event.rs#L182) | function_item | `pub` |  |
| [schema::event::Event::decode_historical_canonical](../../src/event.rs#L186) | function_item | `pub(crate)` |  |
| [schema::event::Event::from_value_mode](../../src/event.rs#L200) | function_item | `private` |  |
| [schema::event::Event::is_historical_only](../../src/event.rs#L280) | function_item | `pub` |  |
| [schema::event::Event::seq](../../src/event.rs#L285) | function_item | `pub` |  |
| [schema::event::Event::turn](../../src/event.rs#L290) | function_item | `pub` |  |
| [schema::event::Event::kind](../../src/event.rs#L295) | function_item | `pub` |  |
| [schema::event::Event::min_reader](../../src/event.rs#L300) | function_item | `pub` |  |
| [schema::event::Event::origin_key](../../src/event.rs#L305) | function_item | `pub` |  |
| [schema::event::Event::effective_visibility](../../src/event.rs#L310) | function_item | `pub` |  |
| [schema::event::Event::default_visibility](../../src/event.rs#L321) | function_item | `pub` |  |
| [schema::event::Event::canonical_bytes](../../src/event.rs#L341) | function_item | `pub` |  |
| [schema::event::Event::raw](../../src/event.rs#L346) | function_item | `pub` |  |
| [schema::event::Event::string_field](../../src/event.rs#L351) | function_item | `pub` |  |
| [schema::event::Event::integer_field](../../src/event.rs#L356) | function_item | `pub` |  |
| [schema::event::Event::has_field](../../src/event.rs#L361) | function_item | `pub` |  |
| [schema::event::Event::is_ephemeral_genesis](../../src/event.rs#L367) | function_item | `pub` |  |
| [schema::event::Event::usage](../../src/event.rs#L374) | function_item | `pub` |  |
| [schema::event::Event::origin_tuple](../../src/event.rs#L378) | function_item | `pub` |  |
| [schema::event::Event::supersedes](../../src/event.rs#L389) | function_item | `pub` |  |
| [schema::event::Event::object](../../src/event.rs#L401) | function_item | `pub(crate)` |  |
| [schema::event::validate_payload](../../src/event.rs#L409) | function_item | `private` |  |
| [schema::event::validate_lower_sha256](../../src/event.rs#L492) | function_item | `private` |  |
| [schema::event::validate_genesis](../../src/event.rs#L507) | function_item | `private` |  |
| [schema::event::validate_epoch](../../src/event.rs#L674) | function_item | `private` |  |
| [schema::event::validate_legacy_epoch](../../src/event.rs#L704) | function_item | `private` |  |
| [schema::event::validate_legacy_usage](../../src/event.rs#L742) | function_item | `private` |  |
| [schema::event::validate_legacy_output](../../src/event.rs#L767) | function_item | `private` |  |
| [schema::event::validate_output_before_inline_usage](../../src/event.rs#L777) | function_item | `private` |  |
| [schema::event::validate_legacy_error](../../src/event.rs#L794) | function_item | `private` |  |
| [schema::event::validate_input](../../src/event.rs#L822) | function_item | `private` |  |
| [schema::event::validate_turn_open](../../src/event.rs#L845) | function_item | `private` |  |
| [schema::event::validate_output](../../src/event.rs#L872) | function_item | `private` |  |
| [schema::event::validate_tool_call](../../src/event.rs#L887) | function_item | `private` |  |
| [schema::event::validate_tool_result](../../src/event.rs#L901) | function_item | `private` |  |
| [schema::event::validate_tool_progress](../../src/event.rs#L928) | function_item | `private` |  |
| [schema::event::validate_spawn](../../src/event.rs#L942) | function_item | `private` |  |
| [schema::event::validate_child_result](../../src/event.rs#L959) | function_item | `private` |  |
| [schema::event::validate_attempt](../../src/event.rs#L982) | function_item | `private` |  |
| [schema::event::validate_attempt_recovery](../../src/event.rs#L1007) | function_item | `private` |  |
| [schema::event::validate_usage](../../src/event.rs#L1044) | function_item | `private` |  |
| [schema::event::validate_error](../../src/event.rs#L1068) | function_item | `private` |  |
| [schema::event::validate_settle](../../src/event.rs#L1115) | function_item | `private` |  |
| [schema::event::validate_checkpoint](../../src/event.rs#L1194) | function_item | `private` |  |
| [schema::event::validate_compact](../../src/event.rs#L1200) | function_item | `private` |  |
| [schema::event::validate_session_scope](../../src/event.rs#L1222) | function_item | `private` |  |
| [schema::event::validate_meta](../../src/event.rs#L1239) | function_item | `private` |  |
| [schema::event::validate_session_notice](../../src/event.rs#L1311) | function_item | `private` |  |
| [schema::event::validate_blocks](../../src/event.rs#L1330) | function_item | `private` |  |
| [schema::event::validate_blocks_or_spill](../../src/event.rs#L1397) | function_item | `private` |  |
| [schema::event::validate_string_or_spill](../../src/event.rs#L1409) | function_item | `private` |  |
| [schema::event::validate_json_or_spill](../../src/event.rs#L1423) | function_item | `private` |  |
| [schema::event::validate_inline_size](../../src/event.rs#L1431) | function_item | `private` |  |
| [schema::event::is_spill](../../src/event.rs#L1443) | function_item | `private` |  |
| [schema::event::validate_spill](../../src/event.rs#L1449) | function_item | `private` |  |
| [schema::event::validate_resume](../../src/event.rs#L1466) | function_item | `private` |  |
| [schema::event::validate_origin_equality](../../src/event.rs#L1480) | function_item | `private` |  |
| [schema::event::validate_origin_tuple](../../src/event.rs#L1502) | function_item | `private` |  |
| [schema::event::validate_timestamp](../../src/event.rs#L1514) | function_item | `private` |  |
| [schema::event::parse_decimal](../../src/event.rs#L1546) | function_item | `private` |  |
| [schema::event::days_in_month](../../src/event.rs#L1553) | function_item | `private` |  |
| [schema::event::is_leap_year](../../src/event.rs#L1563) | function_item | `private` |  |
| [schema::event::divisible_by](../../src/event.rs#L1567) | function_item | `private` |  |
| [schema::event::required](../../src/event.rs#L1571) | function_item | `private` |  |
| [schema::event::required_str](../../src/event.rs#L1584) | function_item | `private` |  |
| [schema::event::required_id](../../src/event.rs#L1596) | function_item | `private` |  |
| [schema::event::optional_str](../../src/event.rs#L1611) | function_item | `private` |  |
| [schema::event::optional_machine_token](../../src/event.rs#L1626) | function_item | `private` |  |
| [schema::event::required_u64](../../src/event.rs#L1649) | function_item | `private` |  |
| [schema::event::optional_u64](../../src/event.rs#L1665) | function_item | `private` |  |
| [schema::event::required_bool](../../src/event.rs#L1686) | function_item | `private` |  |
| [schema::event::optional_bool](../../src/event.rs#L1693) | function_item | `private` |  |
| [schema::event::required_object](../../src/event.rs#L1708) | function_item | `private` |  |
| [schema::event::optional_object](../../src/event.rs#L1718) | function_item | `private` |  |
| [schema::event::required_array](../../src/event.rs#L1733) | function_item | `private` |  |
| [schema::event::optional_array](../../src/event.rs#L1744) | function_item | `private` |  |
| [schema::event::required_enum](../../src/event.rs#L1760) | function_item | `private` |  |
| [schema::event::optional_json_value](../../src/event.rs#L1776) | function_item | `private` |  |
| [schema::event::optional_visibility](../../src/event.rs#L1784) | function_item | `private` |  |
| [schema::event::ranges](../../src/event.rs#L1800) | function_item | `pub(crate)` |  |
| [schema::event::validate_ranges_optional](../../src/event.rs#L1825) | function_item | `private` |  |
| [schema::event::validate_ranges_required_from_envelope](../../src/event.rs#L1836) | function_item | `private` |  |
| [schema::event::validate_ranges_required_from_payload](../../src/event.rs#L1844) | function_item | `private` |  |
| [schema::event::validate_u64_array](../../src/event.rs#L1852) | function_item | `private` |  |
| [schema::event::validate_strictly_increasing_u64](../../src/event.rs#L1868) | function_item | `private` |  |

## Imports / reexports

| Local name | Source path | Visibility |
|---|---|---|
| `BTreeSet` | `std::collections::BTreeSet` | `private` |
| `Map` | `serde_json::Map` | `private` |
| `Value` | `serde_json::Value` | `private` |
| `Uuid` | `uuid::Uuid` | `private` |
| `IJsonValue` | `crate::IJsonValue` | `private` |
| `OriginTuple` | `crate::OriginTuple` | `private` |
| `SchemaError` | `crate::SchemaError` | `private` |
| `SeqRange` | `crate::SeqRange` | `private` |

## Module declarations

| Module | Visibility | Attributes |
|---|---|---|

## Function call graphs

Edges below are syntactically resolved calls only, including private functions. Graphs partition callers into groups of 20; they are not execution order. All unresolved sites are listed below and in the JSON inventory.

<details><summary>Functions 1–20: 29 direct edges</summary>

```mermaid
flowchart TD
  n0["schema::event::EventKind::is_turn_bound"]
  n1["schema::event::validate_origin_equality"]
  n2["schema::event::validate_timestamp"]
  n3["schema::event::required_str"]
  n4["schema::event::required_id"]
  n5["schema::event::optional_str"]
  n6["schema::event::required_u64"]
  n7["schema::event::optional_u64"]
  n8["schema::event::Event::decode"]
  n9["schema::event::optional_bool"]
  n10["schema::event::Event::decode_canonical"]
  n11["schema::event::optional_visibility"]
  n12["schema::event::validate_ranges_optional"]
  n13["schema::event::Event::from_value"]
  n14["schema::event::validate_ranges_required_from_payload"]
  n15["schema::event::Event::decode_historical_canonical"]
  n16["schema::event::Event::from_value_mode"]
  n17["schema::event::Event::is_historical_only"]
  n18["schema::event::Event::seq"]
  n19["schema::event::Event::turn"]
  n20["schema::event::Event::kind"]
  n21["schema::event::Event::min_reader"]
  n22["schema::event::Event::origin_key"]
  n23["schema::event::Event::effective_visibility"]
  n24["schema::event::Event::default_visibility"]
  n25["schema::event::Event::canonical_bytes"]
  n26["schema::event::Event::raw"]
  n27["schema::event::Event::string_field"]
  n28["schema::event::Event::integer_field"]
  n29["schema::event::Event::object"]
  n30["schema::event::validate_payload"]
  n31["schema::event::EventKind::parse"]
  n32["schema::event::validate_legacy_epoch"]
  n33["schema::event::validate_legacy_usage"]
  n34["schema::event::validate_legacy_output"]
  n35["schema::event::EventKind::as_str"]
  n36["schema::event::validate_legacy_error"]
  n37["schema::event::validate_attempt"]
  n38["schema::ijson::IJsonValue::parse"]
  n39["schema::SchemaError::event"]
  n40["schema::metrics::note_ledger_decode"]
  n8 --> n13
  n8 --> n38
  n10 --> n8
  n10 --> n40
  n13 --> n16
  n15 --> n16
  n15 --> n38
  n16 --> n1
  n16 --> n2
  n16 --> n3
  n16 --> n4
  n16 --> n5
  n16 --> n6
  n16 --> n7
  n16 --> n9
  n16 --> n11
  n16 --> n12
  n16 --> n14
  n16 --> n30
  n16 --> n31
  n16 --> n32
  n16 --> n33
  n16 --> n34
  n16 --> n36
  n16 --> n37
  n16 --> n39
  n23 --> n24
  n27 --> n29
  n28 --> n29
```

</details>

<details><summary>Functions 21–40: 128 direct edges</summary>

```mermaid
flowchart TD
  n0["schema::event::validate_attempt_recovery"]
  n1["schema::event::validate_usage"]
  n2["schema::event::validate_error"]
  n3["schema::event::validate_settle"]
  n4["schema::event::validate_checkpoint"]
  n5["schema::event::validate_compact"]
  n6["schema::event::validate_session_scope"]
  n7["schema::event::validate_meta"]
  n8["schema::event::validate_blocks"]
  n9["schema::event::validate_blocks_or_spill"]
  n10["schema::event::validate_string_or_spill"]
  n11["schema::event::validate_json_or_spill"]
  n12["schema::event::validate_resume"]
  n13["schema::event::validate_origin_tuple"]
  n14["schema::event::required"]
  n15["schema::event::required_str"]
  n16["schema::event::required_id"]
  n17["schema::event::optional_str"]
  n18["schema::event::optional_machine_token"]
  n19["schema::event::required_u64"]
  n20["schema::event::required_bool"]
  n21["schema::event::optional_bool"]
  n22["schema::event::required_object"]
  n23["schema::event::optional_object"]
  n24["schema::event::required_array"]
  n25["schema::event::optional_array"]
  n26["schema::event::required_enum"]
  n27["schema::event::optional_json_value"]
  n28["schema::event::ranges"]
  n29["schema::event::validate_ranges_required_from_envelope"]
  n30["schema::event::validate_u64_array"]
  n31["schema::event::validate_strictly_increasing_u64"]
  n32["schema::event::Event::has_field"]
  n33["schema::event::Event::is_ephemeral_genesis"]
  n34["schema::event::Event::usage"]
  n35["schema::event::Event::origin_tuple"]
  n36["schema::event::Event::supersedes"]
  n37["schema::event::Event::object"]
  n38["schema::event::validate_payload"]
  n39["schema::event::validate_lower_sha256"]
  n40["schema::event::validate_genesis"]
  n41["schema::event::validate_epoch"]
  n42["schema::event::validate_legacy_epoch"]
  n43["schema::event::validate_legacy_usage"]
  n44["schema::event::validate_legacy_output"]
  n45["schema::event::validate_output_before_inline_usage"]
  n46["schema::event::validate_legacy_error"]
  n47["schema::event::validate_input"]
  n48["schema::event::validate_turn_open"]
  n49["schema::event::validate_output"]
  n50["schema::event::validate_tool_call"]
  n51["schema::event::validate_tool_result"]
  n52["schema::event::validate_tool_progress"]
  n53["schema::event::validate_spawn"]
  n54["schema::event::validate_child_result"]
  n55["schema::event::validate_attempt"]
  n56["schema::SchemaError::event"]
  n32 --> n37
  n33 --> n37
  n34 --> n37
  n35 --> n37
  n36 --> n28
  n36 --> n37
  n38 --> n0
  n38 --> n2
  n38 --> n3
  n38 --> n4
  n38 --> n5
  n38 --> n7
  n38 --> n10
  n38 --> n11
  n38 --> n13
  n38 --> n14
  n38 --> n15
  n38 --> n16
  n38 --> n17
  n38 --> n19
  n38 --> n20
  n38 --> n22
  n38 --> n26
  n38 --> n27
  n38 --> n29
  n38 --> n39
  n38 --> n40
  n38 --> n41
  n38 --> n47
  n38 --> n48
  n38 --> n49
  n38 --> n50
  n38 --> n51
  n38 --> n53
  n38 --> n54
  n38 --> n55
  n38 --> n56
  n39 --> n56
  n40 --> n6
  n40 --> n12
  n40 --> n13
  n40 --> n14
  n40 --> n15
  n40 --> n16
  n40 --> n19
  n40 --> n21
  n40 --> n22
  n40 --> n23
  n40 --> n24
  n40 --> n25
  n40 --> n56
  n41 --> n15
  n41 --> n16
  n41 --> n19
  n41 --> n22
  n41 --> n23
  n41 --> n24
  n41 --> n30
  n42 --> n15
  n42 --> n16
  n42 --> n19
  n42 --> n22
  n42 --> n23
  n42 --> n24
  n42 --> n30
  n42 --> n39
  n42 --> n56
  n43 --> n16
  n43 --> n17
  n43 --> n26
  n43 --> n56
  n44 --> n45
  n44 --> n56
  n45 --> n8
  n45 --> n10
  n45 --> n14
  n45 --> n15
  n45 --> n16
  n45 --> n19
  n45 --> n21
  n45 --> n22
  n45 --> n23
  n45 --> n24
  n46 --> n17
  n46 --> n18
  n46 --> n20
  n46 --> n26
  n46 --> n56
  n47 --> n8
  n47 --> n13
  n47 --> n15
  n47 --> n21
  n47 --> n22
  n47 --> n24
  n47 --> n56
  n48 --> n14
  n48 --> n16
  n48 --> n24
  n48 --> n31
  n48 --> n56
  n49 --> n1
  n49 --> n8
  n49 --> n10
  n49 --> n14
  n49 --> n15
  n49 --> n16
  n49 --> n19
  n49 --> n21
  n49 --> n22
  n49 --> n23
  n49 --> n24
  n50 --> n11
  n50 --> n14
  n50 --> n15
  n50 --> n16
  n50 --> n18
  n50 --> n21
  n50 --> n26
  n51 --> n9
  n51 --> n14
  n51 --> n15
  n51 --> n16
  n51 --> n18
  n51 --> n23
  n51 --> n26
  n51 --> n27
  n51 --> n52
  n51 --> n56
```

</details>

<details><summary>Functions 41–60: 102 direct edges</summary>

```mermaid
flowchart TD
  n0["schema::event::validate_attempt_recovery"]
  n1["schema::event::validate_usage"]
  n2["schema::event::validate_error"]
  n3["schema::event::validate_settle"]
  n4["schema::event::validate_checkpoint"]
  n5["schema::event::validate_compact"]
  n6["schema::event::validate_session_scope"]
  n7["schema::event::validate_meta"]
  n8["schema::event::validate_session_notice"]
  n9["schema::event::validate_blocks"]
  n10["schema::event::validate_blocks_or_spill"]
  n11["schema::event::validate_string_or_spill"]
  n12["schema::event::validate_json_or_spill"]
  n13["schema::event::validate_inline_size"]
  n14["schema::event::is_spill"]
  n15["schema::event::validate_spill"]
  n16["schema::event::validate_resume"]
  n17["schema::event::validate_origin_tuple"]
  n18["schema::event::required"]
  n19["schema::event::required_str"]
  n20["schema::event::required_id"]
  n21["schema::event::optional_str"]
  n22["schema::event::optional_machine_token"]
  n23["schema::event::required_u64"]
  n24["schema::event::optional_u64"]
  n25["schema::event::required_bool"]
  n26["schema::event::optional_bool"]
  n27["schema::event::required_object"]
  n28["schema::event::optional_object"]
  n29["schema::event::required_array"]
  n30["schema::event::optional_array"]
  n31["schema::event::required_enum"]
  n32["schema::event::validate_ranges_required_from_payload"]
  n33["schema::event::validate_tool_progress"]
  n34["schema::event::validate_spawn"]
  n35["schema::event::validate_child_result"]
  n36["schema::event::validate_attempt"]
  n37["schema::SchemaError::event"]
  n0 --> n19
  n0 --> n20
  n0 --> n27
  n0 --> n29
  n0 --> n31
  n0 --> n37
  n1 --> n21
  n1 --> n31
  n1 --> n37
  n2 --> n1
  n2 --> n11
  n2 --> n18
  n2 --> n19
  n2 --> n21
  n2 --> n22
  n2 --> n23
  n2 --> n25
  n2 --> n27
  n2 --> n28
  n2 --> n31
  n2 --> n37
  n3 --> n23
  n3 --> n24
  n3 --> n28
  n3 --> n31
  n3 --> n37
  n4 --> n11
  n4 --> n18
  n4 --> n23
  n5 --> n11
  n5 --> n17
  n5 --> n18
  n5 --> n19
  n5 --> n25
  n5 --> n27
  n5 --> n28
  n5 --> n32
  n5 --> n37
  n6 --> n27
  n6 --> n37
  n7 --> n6
  n7 --> n8
  n7 --> n17
  n7 --> n19
  n7 --> n20
  n7 --> n21
  n7 --> n23
  n7 --> n24
  n7 --> n28
  n7 --> n29
  n7 --> n30
  n7 --> n37
  n8 --> n19
  n8 --> n37
  n9 --> n9
  n9 --> n18
  n9 --> n19
  n9 --> n20
  n9 --> n21
  n9 --> n23
  n9 --> n26
  n9 --> n29
  n9 --> n31
  n9 --> n37
  n10 --> n9
  n10 --> n13
  n10 --> n14
  n10 --> n15
  n10 --> n37
  n11 --> n13
  n11 --> n14
  n11 --> n15
  n11 --> n37
  n12 --> n13
  n12 --> n14
  n12 --> n15
  n13 --> n37
  n15 --> n19
  n15 --> n23
  n15 --> n37
  n33 --> n22
  n33 --> n23
  n33 --> n37
  n34 --> n16
  n34 --> n18
  n34 --> n19
  n34 --> n20
  n34 --> n27
  n34 --> n29
  n34 --> n37
  n35 --> n19
  n35 --> n20
  n35 --> n21
  n35 --> n30
  n35 --> n31
  n35 --> n37
  n36 --> n19
  n36 --> n20
  n36 --> n23
  n36 --> n27
  n36 --> n32
  n36 --> n37
```

</details>

<details><summary>Functions 61–80: 28 direct edges</summary>

```mermaid
flowchart TD
  n0["schema::event::validate_resume"]
  n1["schema::event::validate_origin_equality"]
  n2["schema::event::validate_origin_tuple"]
  n3["schema::event::validate_timestamp"]
  n4["schema::event::parse_decimal"]
  n5["schema::event::days_in_month"]
  n6["schema::event::is_leap_year"]
  n7["schema::event::divisible_by"]
  n8["schema::event::required"]
  n9["schema::event::required_str"]
  n10["schema::event::required_id"]
  n11["schema::event::optional_str"]
  n12["schema::event::optional_machine_token"]
  n13["schema::event::required_u64"]
  n14["schema::event::optional_u64"]
  n15["schema::event::required_bool"]
  n16["schema::event::optional_bool"]
  n17["schema::event::required_object"]
  n18["schema::event::optional_object"]
  n19["schema::event::required_array"]
  n20["schema::SchemaError::event"]
  n21["schema::SchemaError::constraint"]
  n0 --> n13
  n0 --> n20
  n1 --> n9
  n1 --> n20
  n1 --> n21
  n2 --> n9
  n2 --> n20
  n3 --> n4
  n3 --> n5
  n3 --> n20
  n5 --> n6
  n6 --> n7
  n8 --> n20
  n9 --> n20
  n10 --> n9
  n10 --> n20
  n11 --> n20
  n12 --> n11
  n12 --> n20
  n13 --> n20
  n14 --> n20
  n15 --> n20
  n16 --> n20
  n17 --> n8
  n17 --> n20
  n18 --> n20
  n19 --> n8
  n19 --> n20
```

</details>

<details><summary>Functions 81–90: 13 direct edges</summary>

```mermaid
flowchart TD
  n0["schema::event::required_str"]
  n1["schema::event::optional_str"]
  n2["schema::event::required_u64"]
  n3["schema::event::required_array"]
  n4["schema::event::optional_array"]
  n5["schema::event::required_enum"]
  n6["schema::event::optional_json_value"]
  n7["schema::event::optional_visibility"]
  n8["schema::event::ranges"]
  n9["schema::event::validate_ranges_optional"]
  n10["schema::event::validate_ranges_required_from_envelope"]
  n11["schema::event::validate_ranges_required_from_payload"]
  n12["schema::event::validate_u64_array"]
  n13["schema::event::validate_strictly_increasing_u64"]
  n14["schema::SchemaError::event"]
  n4 --> n14
  n5 --> n0
  n5 --> n14
  n7 --> n1
  n7 --> n14
  n8 --> n2
  n8 --> n3
  n8 --> n14
  n9 --> n8
  n10 --> n8
  n11 --> n8
  n12 --> n14
  n13 --> n14
```

</details>

## Call sites

Includes test functions (marked in declarations). Receiver-type-required sites need type analysis/manual tracing. Calls in closures are attributed to their enclosing function; their occurrence here does not mean the closure executes immediately.

| Caller | Callee expression | Source lines | Target / classification |
|---|---|---|---|
| `parse` | `Self::Extension` | [72](../../src/event.rs#L72) | external-constructor-callback-or-unresolved |
| `parse` | `other.to_owned` | [72](../../src/event.rs#L72) | receiver-type-required |
| `is_turn_bound` | `Some` | [128](../../src/event.rs#L128), [137](../../src/event.rs#L137) | external-constructor-callback-or-unresolved |
| `decode` | `IJsonValue::parse` | [167](../../src/event.rs#L167) | [schema::ijson::IJsonValue::parse](../../src/ijson.rs#L16) |
| `decode` | `Self::from_value` | [168](../../src/event.rs#L168) | [schema::event::Event::from_value](../../src/event.rs#L182) |
| `decode_canonical` | `crate::metrics::note_ledger_decode` | [172](../../src/event.rs#L172) | [schema::metrics::note_ledger_decode](../../src/metrics.rs#L50) |
| `decode_canonical` | `bytes.len` | [172](../../src/event.rs#L172) | receiver-type-required |
| `decode_canonical` | `Self::decode` | [173](../../src/event.rs#L173) | [schema::event::Event::decode](../../src/event.rs#L166) |
| `decode_canonical` | `event.canonical_bytes` | [174](../../src/event.rs#L174) | receiver-type-required |
| `decode_canonical` | `Err` | [175](../../src/event.rs#L175) | external-constructor-callback-or-unresolved |
| `decode_canonical` | `SchemaError::Canonical` | [175](../../src/event.rs#L175) | external-constructor-callback-or-unresolved |
| `decode_canonical` | `"event bytes are not RFC 8785 canonical".to_owned` | [176](../../src/event.rs#L176) | receiver-type-required |
| `decode_canonical` | `Ok` | [179](../../src/event.rs#L179) | external-constructor-callback-or-unresolved |
| `from_value` | `Self::from_value_mode` | [183](../../src/event.rs#L183) | [schema::event::Event::from_value_mode](../../src/event.rs#L200) |
| `decode_historical_canonical` | `IJsonValue::parse` | [190](../../src/event.rs#L190) | [schema::ijson::IJsonValue::parse](../../src/ijson.rs#L16) |
| `decode_historical_canonical` | `Self::from_value_mode` | [191](../../src/event.rs#L191) | [schema::event::Event::from_value_mode](../../src/event.rs#L200) |
| `decode_historical_canonical` | `event.canonical_bytes` | [192](../../src/event.rs#L192) | receiver-type-required |
| `decode_historical_canonical` | `Err` | [193](../../src/event.rs#L193) | external-constructor-callback-or-unresolved |
| `decode_historical_canonical` | `SchemaError::Canonical` | [193](../../src/event.rs#L193) | external-constructor-callback-or-unresolved |
| `decode_historical_canonical` | `"event bytes are not RFC 8785 canonical".to_owned` | [194](../../src/event.rs#L194) | receiver-type-required |
| `decode_historical_canonical` | `Ok` | [197](../../src/event.rs#L197) | external-constructor-callback-or-unresolved |
| `from_value_mode` | `raw             .value()             .as_object()             .ok_or_else` | [205](../../src/event.rs#L205) | receiver-type-required |
| `from_value_mode` | `raw             .value()             .as_object` | [205](../../src/event.rs#L205) | receiver-type-required |
| `from_value_mode` | `raw             .value` | [205](../../src/event.rs#L205) | receiver-type-required |
| `from_value_mode` | `SchemaError::event` | [208](../../src/event.rs#L208), [212](../../src/event.rs#L212), [216](../../src/event.rs#L216), [222](../../src/event.rs#L222), [226](../../src/event.rs#L226), [232](../../src/event.rs#L232) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `from_value_mode` | `required_u64` | [209](../../src/event.rs#L209), [210](../../src/event.rs#L210) | [schema::event::required_u64](../../src/event.rs#L1649) |
| `from_value_mode` | `Some` | [210](../../src/event.rs#L210), [212](../../src/event.rs#L212), [214](../../src/event.rs#L214), [216](../../src/event.rs#L216), [219](../../src/event.rs#L219), [222](../../src/event.rs#L222), [227](../../src/event.rs#L227), [233](../../src/event.rs#L233), [254](../../src/event.rs#L254) | external-constructor-callback-or-unresolved |
| `from_value_mode` | `Err` | [212](../../src/event.rs#L212), [216](../../src/event.rs#L216), [222](../../src/event.rs#L222), [226](../../src/event.rs#L226), [232](../../src/event.rs#L232) | external-constructor-callback-or-unresolved |
| `from_value_mode` | `required_str` | [214](../../src/event.rs#L214), [219](../../src/event.rs#L219), [254](../../src/event.rs#L254) | [schema::event::required_str](../../src/event.rs#L1584) |
| `from_value_mode` | `kind_text.is_empty` | [215](../../src/event.rs#L215) | receiver-type-required |
| `from_value_mode` | `EventKind::parse` | [218](../../src/event.rs#L218) | [schema::event::EventKind::parse](../../src/event.rs#L44) |
| `from_value_mode` | `validate_timestamp` | [219](../../src/event.rs#L219) | [schema::event::validate_timestamp](../../src/event.rs#L1514) |
| `from_value_mode` | `optional_u64` | [220](../../src/event.rs#L220), [239](../../src/event.rs#L239) | [schema::event::optional_u64](../../src/event.rs#L1665) |
| `from_value_mode` | `kind.as_str` | [221](../../src/event.rs#L221), [257](../../src/event.rs#L257) | receiver-type-required |
| `from_value_mode` | `turn.is_none` | [221](../../src/event.rs#L221), [225](../../src/event.rs#L225) | receiver-type-required |
| `from_value_mode` | `kind.is_turn_bound` | [224](../../src/event.rs#L224) | receiver-type-required |
| `from_value_mode` | `turn.is_some` | [231](../../src/event.rs#L231) | receiver-type-required |
| `from_value_mode` | `optional_visibility` | [240](../../src/event.rs#L240) | [schema::event::optional_visibility](../../src/event.rs#L1784) |
| `from_value_mode` | `optional_bool` | [241](../../src/event.rs#L241) | [schema::event::optional_bool](../../src/event.rs#L1693) |
| `from_value_mode` | `validate_ranges_optional` | [242](../../src/event.rs#L242) | [schema::event::validate_ranges_optional](../../src/event.rs#L1825) |
| `from_value_mode` | `optional_str(object, "origin_key", seq)?.map` | [243](../../src/event.rs#L243) | receiver-type-required |
| `from_value_mode` | `optional_str` | [243](../../src/event.rs#L243) | [schema::event::optional_str](../../src/event.rs#L1611) |
| `from_value_mode` | `validate_legacy_epoch` | [245](../../src/event.rs#L245) | [schema::event::validate_legacy_epoch](../../src/event.rs#L704) |
| `from_value_mode` | `object.contains_key` | [249](../../src/event.rs#L249) | receiver-type-required |
| `from_value_mode` | `validate_attempt` | [250](../../src/event.rs#L250) | [schema::event::validate_attempt](../../src/event.rs#L982) |
| `from_value_mode` | `required_id` | [252](../../src/event.rs#L252), [253](../../src/event.rs#L253) | [schema::event::required_id](../../src/event.rs#L1596) |
| `from_value_mode` | `validate_ranges_required_from_payload` | [255](../../src/event.rs#L255) | [schema::event::validate_ranges_required_from_payload](../../src/event.rs#L1844) |
| `from_value_mode` | `validate_legacy_usage` | [258](../../src/event.rs#L258) | [schema::event::validate_legacy_usage](../../src/event.rs#L742) |
| `from_value_mode` | `validate_legacy_output` | [260](../../src/event.rs#L260) | [schema::event::validate_legacy_output](../../src/event.rs#L767) |
| `from_value_mode` | `validate_legacy_error` | [262](../../src/event.rs#L262) | [schema::event::validate_legacy_error](../../src/event.rs#L794) |
| `from_value_mode` | `validate_payload` | [264](../../src/event.rs#L264) | [schema::event::validate_payload](../../src/event.rs#L409) |
| `from_value_mode` | `validate_origin_equality` | [266](../../src/event.rs#L266) | [schema::event::validate_origin_equality](../../src/event.rs#L1480) |
| `from_value_mode` | `origin_key.as_deref` | [266](../../src/event.rs#L266) | receiver-type-required |
| `from_value_mode` | `Ok` | [267](../../src/event.rs#L267) | external-constructor-callback-or-unresolved |
| `origin_key` | `self.origin_key.as_deref` | [306](../../src/event.rs#L306) | receiver-type-required |
| `effective_visibility` | `self.default_visibility` | [312](../../src/event.rs#L312), [317](../../src/event.rs#L317) | [schema::event::Event::default_visibility](../../src/event.rs#L321) |
| `canonical_bytes` | `self.raw.canonical_bytes` | [342](../../src/event.rs#L342) | receiver-type-required |
| `string_field` | `self.object().get(field).and_then` | [352](../../src/event.rs#L352) | receiver-type-required |
| `string_field` | `self.object().get` | [352](../../src/event.rs#L352) | receiver-type-required |
| `string_field` | `self.object` | [352](../../src/event.rs#L352) | [schema::event::Event::object](../../src/event.rs#L401) |
| `integer_field` | `self.object().get(field).and_then` | [357](../../src/event.rs#L357) | receiver-type-required |
| `integer_field` | `self.object().get` | [357](../../src/event.rs#L357) | receiver-type-required |
| `integer_field` | `self.object` | [357](../../src/event.rs#L357) | [schema::event::Event::object](../../src/event.rs#L401) |
| `has_field` | `self.object().contains_key` | [362](../../src/event.rs#L362) | receiver-type-required |
| `has_field` | `self.object` | [362](../../src/event.rs#L362) | [schema::event::Event::object](../../src/event.rs#L401) |
| `is_ephemeral_genesis` | `self.object().get("ephemeral").and_then` | [369](../../src/event.rs#L369) | receiver-type-required |
| `is_ephemeral_genesis` | `self.object().get` | [369](../../src/event.rs#L369) | receiver-type-required |
| `is_ephemeral_genesis` | `self.object` | [369](../../src/event.rs#L369) | [schema::event::Event::object](../../src/event.rs#L401) |
| `is_ephemeral_genesis` | `Some` | [369](../../src/event.rs#L369) | external-constructor-callback-or-unresolved |
| `usage` | `self.object().get("usage").and_then` | [375](../../src/event.rs#L375) | receiver-type-required |
| `usage` | `self.object().get` | [375](../../src/event.rs#L375) | receiver-type-required |
| `usage` | `self.object` | [375](../../src/event.rs#L375) | [schema::event::Event::object](../../src/event.rs#L401) |
| `origin_tuple` | `self.object()             .get("origin_tuple")             .cloned()             .map(serde_json::from_value)             .transpose()             .map_err` | [379](../../src/event.rs#L379) | receiver-type-required |
| `origin_tuple` | `self.object()             .get("origin_tuple")             .cloned()             .map(serde_json::from_value)             .transpose` | [379](../../src/event.rs#L379) | receiver-type-required |
| `origin_tuple` | `self.object()             .get("origin_tuple")             .cloned()             .map` | [379](../../src/event.rs#L379) | receiver-type-required |
| `origin_tuple` | `self.object()             .get("origin_tuple")             .cloned` | [379](../../src/event.rs#L379) | receiver-type-required |
| `origin_tuple` | `self.object()             .get` | [379](../../src/event.rs#L379) | receiver-type-required |
| `origin_tuple` | `self.object` | [379](../../src/event.rs#L379) | [schema::event::Event::object](../../src/event.rs#L401) |
| `supersedes` | `self.object().contains_key` | [390](../../src/event.rs#L390) | receiver-type-required |
| `supersedes` | `self.object` | [390](../../src/event.rs#L390), [393](../../src/event.rs#L393) | [schema::event::Event::object](../../src/event.rs#L401) |
| `supersedes` | `Ok` | [391](../../src/event.rs#L391) | external-constructor-callback-or-unresolved |
| `supersedes` | `Vec::new` | [391](../../src/event.rs#L391) | external-constructor-callback-or-unresolved |
| `supersedes` | `ranges(self.object(), "supersedes", self.seq).map` | [393](../../src/event.rs#L393) | receiver-type-required |
| `supersedes` | `ranges` | [393](../../src/event.rs#L393) | [schema::event::ranges](../../src/event.rs#L1800) |
| `supersedes` | `values                 .into_iter()                 .map(&#124;(from, to)&#124; SeqRange { from, to })                 .collect` | [394](../../src/event.rs#L394) | receiver-type-required |
| `supersedes` | `values                 .into_iter()                 .map` | [394](../../src/event.rs#L394) | receiver-type-required |
| `supersedes` | `values                 .into_iter` | [394](../../src/event.rs#L394) | receiver-type-required |
| `object` | `self.raw             .value()             .as_object()             .expect` | [402](../../src/event.rs#L402) | receiver-type-required |
| `object` | `self.raw             .value()             .as_object` | [402](../../src/event.rs#L402) | receiver-type-required |
| `object` | `self.raw             .value` | [402](../../src/event.rs#L402) | receiver-type-required |
| `validate_payload` | `validate_genesis` | [415](../../src/event.rs#L415) | [schema::event::validate_genesis](../../src/event.rs#L507) |
| `validate_payload` | `required_id` | [417](../../src/event.rs#L417), [446](../../src/event.rs#L446), [450](../../src/event.rs#L450), [452](../../src/event.rs#L452), [457](../../src/event.rs#L457), [463](../../src/event.rs#L463), [472](../../src/event.rs#L472) | [schema::event::required_id](../../src/event.rs#L1596) |
| `validate_payload` | `required_enum` | [418](../../src/event.rs#L418) | [schema::event::required_enum](../../src/event.rs#L1760) |
| `validate_payload` | `required_u64` | [419](../../src/event.rs#L419), [479](../../src/event.rs#L479) | [schema::event::required_u64](../../src/event.rs#L1649) |
| `validate_payload` | `Some` | [419](../../src/event.rs#L419), [420](../../src/event.rs#L420), [421](../../src/event.rs#L421), [422](../../src/event.rs#L422), [426](../../src/event.rs#L426), [438](../../src/event.rs#L438), [458](../../src/event.rs#L458), [479](../../src/event.rs#L479), [484](../../src/event.rs#L484) | external-constructor-callback-or-unresolved |
| `validate_payload` | `required_str` | [420](../../src/event.rs#L420), [421](../../src/event.rs#L421), [422](../../src/event.rs#L422), [426](../../src/event.rs#L426), [458](../../src/event.rs#L458), [484](../../src/event.rs#L484) | [schema::event::required_str](../../src/event.rs#L1584) |
| `validate_payload` | `optional_str` | [423](../../src/event.rs#L423), [465](../../src/event.rs#L465) | [schema::event::optional_str](../../src/event.rs#L1611) |
| `validate_payload` | `validate_lower_sha256` | [424](../../src/event.rs#L424) | [schema::event::validate_lower_sha256](../../src/event.rs#L492) |
| `validate_payload` | `Ok` | [427](../../src/event.rs#L427), [442](../../src/event.rs#L442), [460](../../src/event.rs#L460), [486](../../src/event.rs#L486), [488](../../src/event.rs#L488) | external-constructor-callback-or-unresolved |
| `validate_payload` | `validate_epoch` | [429](../../src/event.rs#L429) | [schema::event::validate_epoch](../../src/event.rs#L674) |
| `validate_payload` | `validate_input` | [430](../../src/event.rs#L430) | [schema::event::validate_input](../../src/event.rs#L822) |
| `validate_payload` | `validate_turn_open` | [431](../../src/event.rs#L431) | [schema::event::validate_turn_open](../../src/event.rs#L845) |
| `validate_payload` | `required_object(object, "origin_tuple", seq)                 .and_then` | [433](../../src/event.rs#L433) | receiver-type-required |
| `validate_payload` | `required_object` | [433](../../src/event.rs#L433), [467](../../src/event.rs#L467), [480](../../src/event.rs#L480) | [schema::event::required_object](../../src/event.rs#L1708) |
| `validate_payload` | `validate_origin_tuple` | [434](../../src/event.rs#L434), [467](../../src/event.rs#L467), [480](../../src/event.rs#L480) | [schema::event::validate_origin_tuple](../../src/event.rs#L1502) |
| `validate_payload` | `validate_ranges_required_from_envelope` | [435](../../src/event.rs#L435) | [schema::event::validate_ranges_required_from_envelope](../../src/event.rs#L1836) |
| `validate_payload` | `ranges.is_empty` | [436](../../src/event.rs#L436) | receiver-type-required |
| `validate_payload` | `Err` | [437](../../src/event.rs#L437) | external-constructor-callback-or-unresolved |
| `validate_payload` | `SchemaError::event` | [437](../../src/event.rs#L437) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_payload` | `validate_output` | [444](../../src/event.rs#L444) | [schema::event::validate_output](../../src/event.rs#L872) |
| `validate_payload` | `validate_string_or_spill` | [447](../../src/event.rs#L447) | [schema::event::validate_string_or_spill](../../src/event.rs#L1409) |
| `validate_payload` | `required` | [447](../../src/event.rs#L447), [453](../../src/event.rs#L453), [485](../../src/event.rs#L485) | [schema::event::required](../../src/event.rs#L1571) |
| `validate_payload` | `validate_tool_call` | [449](../../src/event.rs#L449) | [schema::event::validate_tool_call](../../src/event.rs#L887) |
| `validate_payload` | `required_id(object, "call", seq).map` | [450](../../src/event.rs#L450) | receiver-type-required |
| `validate_payload` | `validate_json_or_spill` | [453](../../src/event.rs#L453) | [schema::event::validate_json_or_spill](../../src/event.rs#L1423) |
| `validate_payload` | `validate_tool_result` | [455](../../src/event.rs#L455) | [schema::event::validate_tool_result](../../src/event.rs#L901) |
| `validate_payload` | `optional_json_value` | [459](../../src/event.rs#L459), [466](../../src/event.rs#L466) | [schema::event::optional_json_value](../../src/event.rs#L1776) |
| `validate_payload` | `required_bool` | [464](../../src/event.rs#L464) | [schema::event::required_bool](../../src/event.rs#L1686) |
| `validate_payload` | `validate_spawn` | [469](../../src/event.rs#L469) | [schema::event::validate_spawn](../../src/event.rs#L942) |
| `validate_payload` | `validate_child_result` | [470](../../src/event.rs#L470) | [schema::event::validate_child_result](../../src/event.rs#L959) |
| `validate_payload` | `validate_attempt` | [471](../../src/event.rs#L471) | [schema::event::validate_attempt](../../src/event.rs#L982) |
| `validate_payload` | `required_id(object, "attempt", seq).map` | [472](../../src/event.rs#L472) | receiver-type-required |
| `validate_payload` | `validate_attempt_recovery` | [473](../../src/event.rs#L473) | [schema::event::validate_attempt_recovery](../../src/event.rs#L1007) |
| `validate_payload` | `validate_error` | [474](../../src/event.rs#L474) | [schema::event::validate_error](../../src/event.rs#L1068) |
| `validate_payload` | `validate_settle` | [475](../../src/event.rs#L475) | [schema::event::validate_settle](../../src/event.rs#L1115) |
| `validate_payload` | `validate_checkpoint` | [476](../../src/event.rs#L476) | [schema::event::validate_checkpoint](../../src/event.rs#L1194) |
| `validate_payload` | `validate_compact` | [477](../../src/event.rs#L477) | [schema::event::validate_compact](../../src/event.rs#L1200) |
| `validate_payload` | `validate_meta` | [482](../../src/event.rs#L482) | [schema::event::validate_meta](../../src/event.rs#L1239) |
| `validate_lower_sha256` | `value.len` | [493](../../src/event.rs#L493) | receiver-type-required |
| `validate_lower_sha256` | `value             .bytes()             .all` | [494](../../src/event.rs#L494) | receiver-type-required |
| `validate_lower_sha256` | `value             .bytes` | [494](../../src/event.rs#L494) | receiver-type-required |
| `validate_lower_sha256` | `byte.is_ascii_hexdigit` | [496](../../src/event.rs#L496) | receiver-type-required |
| `validate_lower_sha256` | `byte.is_ascii_uppercase` | [496](../../src/event.rs#L496) | receiver-type-required |
| `validate_lower_sha256` | `Ok` | [498](../../src/event.rs#L498) | external-constructor-callback-or-unresolved |
| `validate_lower_sha256` | `Err` | [500](../../src/event.rs#L500) | external-constructor-callback-or-unresolved |
| `validate_lower_sha256` | `SchemaError::event` | [500](../../src/event.rs#L500) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_lower_sha256` | `Some` | [501](../../src/event.rs#L501) | external-constructor-callback-or-unresolved |
| `validate_genesis` | `Err` | [509](../../src/event.rs#L509), [518](../../src/event.rs#L518), [544](../../src/event.rs#L544), [553](../../src/event.rs#L553), [563](../../src/event.rs#L563), [587](../../src/event.rs#L587), [591](../../src/event.rs#L591), [594](../../src/event.rs#L594), [603](../../src/event.rs#L603), [610](../../src/event.rs#L610), [616](../../src/event.rs#L616), [622](../../src/event.rs#L622), [628](../../src/event.rs#L628), [655](../../src/event.rs#L655) | external-constructor-callback-or-unresolved |
| `validate_genesis` | `SchemaError::event` | [509](../../src/event.rs#L509), [516](../../src/event.rs#L516), [518](../../src/event.rs#L518), [528](../../src/event.rs#L528), [531](../../src/event.rs#L531), [544](../../src/event.rs#L544), [553](../../src/event.rs#L553), [563](../../src/event.rs#L563), [585](../../src/event.rs#L585), [587](../../src/event.rs#L587), [591](../../src/event.rs#L591), [594](../../src/event.rs#L594), [603](../../src/event.rs#L603), [610](../../src/event.rs#L610), [616](../../src/event.rs#L616), [622](../../src/event.rs#L622), [628](../../src/event.rs#L628), [653](../../src/event.rs#L653), [655](../../src/event.rs#L655) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_genesis` | `Some` | [509](../../src/event.rs#L509), [511](../../src/event.rs#L511), [512](../../src/event.rs#L512), [513](../../src/event.rs#L513), [514](../../src/event.rs#L514), [516](../../src/event.rs#L516), [519](../../src/event.rs#L519), [524](../../src/event.rs#L524), [528](../../src/event.rs#L528), [531](../../src/event.rs#L531), [532](../../src/event.rs#L532), [542](../../src/event.rs#L542), [545](../../src/event.rs#L545), [552](../../src/event.rs#L552), [554](../../src/event.rs#L554), [561](../../src/event.rs#L561), [564](../../src/event.rs#L564), [570](../../src/event.rs#L570), [585](../../src/event.rs#L585), [587](../../src/event.rs#L587), [591](../../src/event.rs#L591), [595](../../src/event.rs#L595), [603](../../src/event.rs#L603), [611](../../src/event.rs#L611), [615](../../src/event.rs#L615), [617](../../src/event.rs#L617), [621](../../src/event.rs#L621), [622](../../src/event.rs#L622), [628](../../src/event.rs#L628), [631](../../src/event.rs#L631), [637](../../src/event.rs#L637), [641](../../src/event.rs#L641), [642](../../src/event.rs#L642), [646](../../src/event.rs#L646), [653](../../src/event.rs#L653), [656](../../src/event.rs#L656), [660](../../src/event.rs#L660), [663](../../src/event.rs#L663), [664](../../src/event.rs#L664), [667](../../src/event.rs#L667), [669](../../src/event.rs#L669) | external-constructor-callback-or-unresolved |
| `validate_genesis` | `required_u64` | [511](../../src/event.rs#L511), [512](../../src/event.rs#L512), [513](../../src/event.rs#L513), [532](../../src/event.rs#L532), [552](../../src/event.rs#L552), [615](../../src/event.rs#L615), [621](../../src/event.rs#L621), [642](../../src/event.rs#L642) | [schema::event::required_u64](../../src/event.rs#L1649) |
| `validate_genesis` | `required_str` | [514](../../src/event.rs#L514), [524](../../src/event.rs#L524), [561](../../src/event.rs#L561), [631](../../src/event.rs#L631), [637](../../src/event.rs#L637), [641](../../src/event.rs#L641), [646](../../src/event.rs#L646), [663](../../src/event.rs#L663), [664](../../src/event.rs#L664), [667](../../src/event.rs#L667), [669](../../src/event.rs#L669) | [schema::event::required_str](../../src/event.rs#L1584) |
| `validate_genesis` | `Uuid::parse_str(thread)         .map_err` | [515](../../src/event.rs#L515) | receiver-type-required |
| `validate_genesis` | `Uuid::parse_str` | [515](../../src/event.rs#L515) | external-constructor-callback-or-unresolved |
| `validate_genesis` | `parsed.hyphenated().to_string` | [517](../../src/event.rs#L517) | receiver-type-required |
| `validate_genesis` | `parsed.hyphenated` | [517](../../src/event.rs#L517) | receiver-type-required |
| `validate_genesis` | `thread.to_ascii_lowercase` | [517](../../src/event.rs#L517) | receiver-type-required |
| `validate_genesis` | `object.contains_key` | [523](../../src/event.rs#L523), [541](../../src/event.rs#L541), [550](../../src/event.rs#L550), [560](../../src/event.rs#L560), [569](../../src/event.rs#L569), [576](../../src/event.rs#L576), [609](../../src/event.rs#L609) | receiver-type-required |
| `validate_genesis` | `object.get` | [526](../../src/event.rs#L526), [542](../../src/event.rs#L542), [600](../../src/event.rs#L600) | receiver-type-required |
| `validate_genesis` | `serde_json::from_value(value.clone())             .map_err` | [527](../../src/event.rs#L527) | receiver-type-required |
| `validate_genesis` | `serde_json::from_value` | [527](../../src/event.rs#L527) | external-constructor-callback-or-unresolved |
| `validate_genesis` | `value.clone` | [527](../../src/event.rs#L527) | receiver-type-required |
| `validate_genesis` | `error.to_string` | [528](../../src/event.rs#L528) | receiver-type-required |
| `validate_genesis` | `execution             .validate()             .map_err` | [529](../../src/event.rs#L529) | receiver-type-required |
| `validate_genesis` | `execution             .validate` | [529](../../src/event.rs#L529) | receiver-type-required |
| `validate_genesis` | `[                 "session_scope",                 "environment",                 "folders",                 "workspace",                 "folder_binding",             ]             .iter()             .any` | [533](../../src/event.rs#L533) | receiver-type-required |
| `validate_genesis` | `[                 "session_scope",                 "environment",                 "folders",                 "workspace",                 "folder_binding",             ]             .iter` | [533](../../src/event.rs#L533) | receiver-type-required |
| `validate_genesis` | `object.get("cwd").and_then` | [542](../../src/event.rs#L542) | receiver-type-required |
| `validate_genesis` | `execution.cwd.as_str` | [542](../../src/event.rs#L542) | receiver-type-required |
| `validate_genesis` | `validate_session_scope` | [551](../../src/event.rs#L551) | [schema::event::validate_session_scope](../../src/event.rs#L1222) |
| `validate_genesis` | `std::path::Path::new(cwd).is_absolute` | [562](../../src/event.rs#L562) | receiver-type-required |
| `validate_genesis` | `std::path::Path::new` | [562](../../src/event.rs#L562) | external-constructor-callback-or-unresolved |
| `validate_genesis` | `cwd.contains` | [562](../../src/event.rs#L562) | receiver-type-required |
| `validate_genesis` | `required_id` | [570](../../src/event.rs#L570), [577](../../src/event.rs#L577), [643](../../src/event.rs#L643) | [schema::event::required_id](../../src/event.rs#L1596) |
| `validate_genesis` | `optional_array` | [579](../../src/event.rs#L579) | [schema::event::optional_array](../../src/event.rs#L1744) |
| `validate_genesis` | `std::collections::BTreeSet::new` | [580](../../src/event.rs#L580) | external-constructor-callback-or-unresolved |
| `validate_genesis` | `folder                 .as_str()                 .filter(&#124;id&#124; !id.is_empty())                 .ok_or_else` | [582](../../src/event.rs#L582) | receiver-type-required |
| `validate_genesis` | `folder                 .as_str()                 .filter` | [582](../../src/event.rs#L582) | receiver-type-required |
| `validate_genesis` | `folder                 .as_str` | [582](../../src/event.rs#L582) | receiver-type-required |
| `validate_genesis` | `id.is_empty` | [584](../../src/event.rs#L584) | receiver-type-required |
| `validate_genesis` | `ids.insert` | [586](../../src/event.rs#L586) | receiver-type-required |
| `validate_genesis` | `ids.is_empty` | [590](../../src/event.rs#L590) | receiver-type-required |
| `validate_genesis` | `folder_binding.is_some_and` | [593](../../src/event.rs#L593) | receiver-type-required |
| `validate_genesis` | `ids.contains` | [593](../../src/event.rs#L593) | receiver-type-required |
| `validate_genesis` | `optional_object` | [608](../../src/event.rs#L608), [640](../../src/event.rs#L640), [645](../../src/event.rs#L645), [668](../../src/event.rs#L668) | [schema::event::optional_object](../../src/event.rs#L1718) |
| `validate_genesis` | `required_array` | [630](../../src/event.rs#L630), [647](../../src/event.rs#L647) | [schema::event::required_array](../../src/event.rs#L1733) |
| `validate_genesis` | `optional_bool` | [636](../../src/event.rs#L636) | [schema::event::optional_bool](../../src/event.rs#L1693) |
| `validate_genesis` | `validate_origin_tuple` | [638](../../src/event.rs#L638) | [schema::event::validate_origin_tuple](../../src/event.rs#L1502) |
| `validate_genesis` | `required_object` | [638](../../src/event.rs#L638), [662](../../src/event.rs#L662), [666](../../src/event.rs#L666) | [schema::event::required_object](../../src/event.rs#L1708) |
| `validate_genesis` | `validate_resume` | [639](../../src/event.rs#L639) | [schema::event::validate_resume](../../src/event.rs#L1466) |
| `validate_genesis` | `required` | [639](../../src/event.rs#L639) | [schema::event::required](../../src/event.rs#L1571) |
| `validate_genesis` | `BTreeSet::new` | [649](../../src/event.rs#L649) | external-constructor-callback-or-unresolved |
| `validate_genesis` | `value                 .as_str()                 .ok_or_else` | [651](../../src/event.rs#L651) | receiver-type-required |
| `validate_genesis` | `value                 .as_str` | [651](../../src/event.rs#L651) | receiver-type-required |
| `validate_genesis` | `previous.is_some_and` | [654](../../src/event.rs#L654) | receiver-type-required |
| `validate_genesis` | `seen.insert` | [654](../../src/event.rs#L654) | receiver-type-required |
| `validate_genesis` | `Ok` | [671](../../src/event.rs#L671) | external-constructor-callback-or-unresolved |
| `validate_epoch` | `required_id` | [675](../../src/event.rs#L675) | [schema::event::required_id](../../src/event.rs#L1596) |
| `validate_epoch` | `required_str` | [676](../../src/event.rs#L676), [677](../../src/event.rs#L677), [678](../../src/event.rs#L678), [680](../../src/event.rs#L680), [681](../../src/event.rs#L681), [686](../../src/event.rs#L686), [687](../../src/event.rs#L687) | [schema::event::required_str](../../src/event.rs#L1584) |
| `validate_epoch` | `Some` | [676](../../src/event.rs#L676), [677](../../src/event.rs#L677), [678](../../src/event.rs#L678), [680](../../src/event.rs#L680), [681](../../src/event.rs#L681), [686](../../src/event.rs#L686), [687](../../src/event.rs#L687), [688](../../src/event.rs#L688) | external-constructor-callback-or-unresolved |
| `validate_epoch` | `required_object` | [679](../../src/event.rs#L679), [685](../../src/event.rs#L685) | [schema::event::required_object](../../src/event.rs#L1708) |
| `validate_epoch` | `required_u64` | [688](../../src/event.rs#L688) | [schema::event::required_u64](../../src/event.rs#L1649) |
| `validate_epoch` | `optional_object` | [689](../../src/event.rs#L689) | [schema::event::optional_object](../../src/event.rs#L1718) |
| `validate_epoch` | `validate_u64_array` | [690](../../src/event.rs#L690), [695](../../src/event.rs#L695) | [schema::event::validate_u64_array](../../src/event.rs#L1852) |
| `validate_epoch` | `required_array` | [691](../../src/event.rs#L691), [696](../../src/event.rs#L696) | [schema::event::required_array](../../src/event.rs#L1733) |
| `validate_epoch` | `Ok` | [701](../../src/event.rs#L701) | external-constructor-callback-or-unresolved |
| `validate_legacy_epoch` | `required_id` | [705](../../src/event.rs#L705) | [schema::event::required_id](../../src/event.rs#L1596) |
| `validate_legacy_epoch` | `required_str` | [706](../../src/event.rs#L706), [707](../../src/event.rs#L707), [708](../../src/event.rs#L708), [710](../../src/event.rs#L710), [711](../../src/event.rs#L711), [712](../../src/event.rs#L712) | [schema::event::required_str](../../src/event.rs#L1584) |
| `validate_legacy_epoch` | `Some` | [706](../../src/event.rs#L706), [707](../../src/event.rs#L707), [708](../../src/event.rs#L708), [710](../../src/event.rs#L710), [711](../../src/event.rs#L711), [712](../../src/event.rs#L712), [715](../../src/event.rs#L715), [722](../../src/event.rs#L722), [726](../../src/event.rs#L726) | external-constructor-callback-or-unresolved |
| `validate_legacy_epoch` | `required_object` | [709](../../src/event.rs#L709) | [schema::event::required_object](../../src/event.rs#L1708) |
| `validate_legacy_epoch` | `tools_digest.strip_prefix("sha256-").ok_or_else` | [713](../../src/event.rs#L713) | receiver-type-required |
| `validate_legacy_epoch` | `tools_digest.strip_prefix` | [713](../../src/event.rs#L713) | receiver-type-required |
| `validate_legacy_epoch` | `SchemaError::event` | [714](../../src/event.rs#L714), [721](../../src/event.rs#L721) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_legacy_epoch` | `validate_lower_sha256` | [719](../../src/event.rs#L719) | [schema::event::validate_lower_sha256](../../src/event.rs#L492) |
| `validate_legacy_epoch` | `object.contains_key` | [720](../../src/event.rs#L720) | receiver-type-required |
| `validate_legacy_epoch` | `Err` | [721](../../src/event.rs#L721) | external-constructor-callback-or-unresolved |
| `validate_legacy_epoch` | `required_u64` | [726](../../src/event.rs#L726) | [schema::event::required_u64](../../src/event.rs#L1649) |
| `validate_legacy_epoch` | `optional_object` | [727](../../src/event.rs#L727) | [schema::event::optional_object](../../src/event.rs#L1718) |
| `validate_legacy_epoch` | `validate_u64_array` | [728](../../src/event.rs#L728), [733](../../src/event.rs#L733) | [schema::event::validate_u64_array](../../src/event.rs#L1852) |
| `validate_legacy_epoch` | `required_array` | [729](../../src/event.rs#L729), [734](../../src/event.rs#L734) | [schema::event::required_array](../../src/event.rs#L1733) |
| `validate_legacy_epoch` | `Ok` | [739](../../src/event.rs#L739) | external-constructor-callback-or-unresolved |
| `validate_legacy_usage` | `required_id` | [743](../../src/event.rs#L743) | [schema::event::required_id](../../src/event.rs#L1596) |
| `validate_legacy_usage` | `required_enum` | [744](../../src/event.rs#L744) | [schema::event::required_enum](../../src/event.rs#L1760) |
| `validate_legacy_usage` | `optional_str` | [756](../../src/event.rs#L756) | [schema::event::optional_str](../../src/event.rs#L1611) |
| `validate_legacy_usage` | `figures.into_iter().any` | [758](../../src/event.rs#L758) | receiver-type-required |
| `validate_legacy_usage` | `figures.into_iter` | [758](../../src/event.rs#L758) | receiver-type-required |
| `validate_legacy_usage` | `object.contains_key` | [758](../../src/event.rs#L758) | receiver-type-required |
| `validate_legacy_usage` | `Err` | [759](../../src/event.rs#L759) | external-constructor-callback-or-unresolved |
| `validate_legacy_usage` | `SchemaError::event` | [759](../../src/event.rs#L759) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_legacy_usage` | `Some` | [760](../../src/event.rs#L760) | external-constructor-callback-or-unresolved |
| `validate_legacy_usage` | `Ok` | [764](../../src/event.rs#L764) | external-constructor-callback-or-unresolved |
| `validate_legacy_output` | `object.contains_key` | [768](../../src/event.rs#L768) | receiver-type-required |
| `validate_legacy_output` | `Err` | [769](../../src/event.rs#L769) | external-constructor-callback-or-unresolved |
| `validate_legacy_output` | `SchemaError::event` | [769](../../src/event.rs#L769) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_legacy_output` | `Some` | [770](../../src/event.rs#L770) | external-constructor-callback-or-unresolved |
| `validate_legacy_output` | `validate_output_before_inline_usage` | [774](../../src/event.rs#L774) | [schema::event::validate_output_before_inline_usage](../../src/event.rs#L777) |
| `validate_output_before_inline_usage` | `required_id` | [781](../../src/event.rs#L781), [789](../../src/event.rs#L789) | [schema::event::required_id](../../src/event.rs#L1596) |
| `validate_output_before_inline_usage` | `optional_bool` | [782](../../src/event.rs#L782) | [schema::event::optional_bool](../../src/event.rs#L1693) |
| `validate_output_before_inline_usage` | `validate_blocks` | [783](../../src/event.rs#L783) | [schema::event::validate_blocks](../../src/event.rs#L1330) |
| `validate_output_before_inline_usage` | `required_array` | [783](../../src/event.rs#L783) | [schema::event::required_array](../../src/event.rs#L1733) |
| `validate_output_before_inline_usage` | `required_object` | [784](../../src/event.rs#L784) | [schema::event::required_object](../../src/event.rs#L1708) |
| `validate_output_before_inline_usage` | `required_u64` | [785](../../src/event.rs#L785) | [schema::event::required_u64](../../src/event.rs#L1649) |
| `validate_output_before_inline_usage` | `Some` | [785](../../src/event.rs#L785), [786](../../src/event.rs#L786) | external-constructor-callback-or-unresolved |
| `validate_output_before_inline_usage` | `required_str` | [786](../../src/event.rs#L786) | [schema::event::required_str](../../src/event.rs#L1584) |
| `validate_output_before_inline_usage` | `validate_string_or_spill` | [787](../../src/event.rs#L787) | [schema::event::validate_string_or_spill](../../src/event.rs#L1409) |
| `validate_output_before_inline_usage` | `required` | [787](../../src/event.rs#L787) | [schema::event::required](../../src/event.rs#L1571) |
| `validate_output_before_inline_usage` | `optional_object` | [788](../../src/event.rs#L788) | [schema::event::optional_object](../../src/event.rs#L1718) |
| `validate_output_before_inline_usage` | `Ok` | [791](../../src/event.rs#L791) | external-constructor-callback-or-unresolved |
| `validate_legacy_error` | `object.contains_key` | [795](../../src/event.rs#L795) | receiver-type-required |
| `validate_legacy_error` | `Err` | [796](../../src/event.rs#L796) | external-constructor-callback-or-unresolved |
| `validate_legacy_error` | `SchemaError::event` | [796](../../src/event.rs#L796) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_legacy_error` | `Some` | [797](../../src/event.rs#L797) | external-constructor-callback-or-unresolved |
| `validate_legacy_error` | `required_bool` | [801](../../src/event.rs#L801) | [schema::event::required_bool](../../src/event.rs#L1686) |
| `validate_legacy_error` | `required_enum` | [802](../../src/event.rs#L802) | [schema::event::required_enum](../../src/event.rs#L1760) |
| `validate_legacy_error` | `optional_str` | [815](../../src/event.rs#L815), [816](../../src/event.rs#L816) | [schema::event::optional_str](../../src/event.rs#L1611) |
| `validate_legacy_error` | `optional_machine_token` | [817](../../src/event.rs#L817), [818](../../src/event.rs#L818) | [schema::event::optional_machine_token](../../src/event.rs#L1626) |
| `validate_legacy_error` | `Ok` | [819](../../src/event.rs#L819) | external-constructor-callback-or-unresolved |
| `validate_input` | `required_array` | [823](../../src/event.rs#L823) | [schema::event::required_array](../../src/event.rs#L1733) |
| `validate_input` | `content.is_empty` | [824](../../src/event.rs#L824) | receiver-type-required |
| `validate_input` | `Err` | [825](../../src/event.rs#L825), [839](../../src/event.rs#L839) | external-constructor-callback-or-unresolved |
| `validate_input` | `SchemaError::event` | [825](../../src/event.rs#L825), [839](../../src/event.rs#L839) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_input` | `Some` | [826](../../src/event.rs#L826), [837](../../src/event.rs#L837), [839](../../src/event.rs#L839) | external-constructor-callback-or-unresolved |
| `validate_input` | `validate_blocks` | [830](../../src/event.rs#L830) | [schema::event::validate_blocks](../../src/event.rs#L1330) |
| `validate_input` | `optional_bool` | [831](../../src/event.rs#L831) | [schema::event::optional_bool](../../src/event.rs#L1693) |
| `validate_input` | `validate_origin_tuple` | [832](../../src/event.rs#L832) | [schema::event::validate_origin_tuple](../../src/event.rs#L1502) |
| `validate_input` | `required_object` | [832](../../src/event.rs#L832) | [schema::event::required_object](../../src/event.rs#L1708) |
| `validate_input` | `object.get` | [833](../../src/event.rs#L833) | receiver-type-required |
| `validate_input` | `required_str` | [837](../../src/event.rs#L837) | [schema::event::required_str](../../src/event.rs#L1584) |
| `validate_input` | `Ok` | [842](../../src/event.rs#L842) | external-constructor-callback-or-unresolved |
| `validate_turn_open` | `required` | [846](../../src/event.rs#L846) | [schema::event::required](../../src/event.rs#L1571) |
| `validate_turn_open` | `Ok` | [847](../../src/event.rs#L847), [857](../../src/event.rs#L857) | external-constructor-callback-or-unresolved |
| `validate_turn_open` | `value.contains_key` | [849](../../src/event.rs#L849) | receiver-type-required |
| `validate_turn_open` | `value.len` | [850](../../src/event.rs#L850) | receiver-type-required |
| `validate_turn_open` | `Err` | [851](../../src/event.rs#L851), [861](../../src/event.rs#L861), [868](../../src/event.rs#L868) | external-constructor-callback-or-unresolved |
| `validate_turn_open` | `SchemaError::event` | [851](../../src/event.rs#L851), [861](../../src/event.rs#L861), [868](../../src/event.rs#L868) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_turn_open` | `Some` | [852](../../src/event.rs#L852), [862](../../src/event.rs#L862), [868](../../src/event.rs#L868) | external-constructor-callback-or-unresolved |
| `validate_turn_open` | `required_id` | [856](../../src/event.rs#L856) | [schema::event::required_id](../../src/event.rs#L1596) |
| `validate_turn_open` | `required_array` | [859](../../src/event.rs#L859) | [schema::event::required_array](../../src/event.rs#L1733) |
| `validate_turn_open` | `inputs.is_empty` | [860](../../src/event.rs#L860) | receiver-type-required |
| `validate_turn_open` | `validate_strictly_increasing_u64` | [866](../../src/event.rs#L866) | [schema::event::validate_strictly_increasing_u64](../../src/event.rs#L1868) |
| `validate_output` | `required_id` | [873](../../src/event.rs#L873), [882](../../src/event.rs#L882) | [schema::event::required_id](../../src/event.rs#L1596) |
| `validate_output` | `validate_usage` | [874](../../src/event.rs#L874) | [schema::event::validate_usage](../../src/event.rs#L1044) |
| `validate_output` | `required_object` | [874](../../src/event.rs#L874), [877](../../src/event.rs#L877) | [schema::event::required_object](../../src/event.rs#L1708) |
| `validate_output` | `optional_bool` | [875](../../src/event.rs#L875) | [schema::event::optional_bool](../../src/event.rs#L1693) |
| `validate_output` | `validate_blocks` | [876](../../src/event.rs#L876) | [schema::event::validate_blocks](../../src/event.rs#L1330) |
| `validate_output` | `required_array` | [876](../../src/event.rs#L876) | [schema::event::required_array](../../src/event.rs#L1733) |
| `validate_output` | `required_u64` | [878](../../src/event.rs#L878) | [schema::event::required_u64](../../src/event.rs#L1649) |
| `validate_output` | `Some` | [878](../../src/event.rs#L878), [879](../../src/event.rs#L879) | external-constructor-callback-or-unresolved |
| `validate_output` | `required_str` | [879](../../src/event.rs#L879) | [schema::event::required_str](../../src/event.rs#L1584) |
| `validate_output` | `validate_string_or_spill` | [880](../../src/event.rs#L880) | [schema::event::validate_string_or_spill](../../src/event.rs#L1409) |
| `validate_output` | `required` | [880](../../src/event.rs#L880) | [schema::event::required](../../src/event.rs#L1571) |
| `validate_output` | `optional_object` | [881](../../src/event.rs#L881) | [schema::event::optional_object](../../src/event.rs#L1718) |
| `validate_output` | `Ok` | [884](../../src/event.rs#L884) | external-constructor-callback-or-unresolved |
| `validate_tool_call` | `optional_bool` | [888](../../src/event.rs#L888) | [schema::event::optional_bool](../../src/event.rs#L1693) |
| `validate_tool_call` | `object.contains_key` | [889](../../src/event.rs#L889) | receiver-type-required |
| `validate_tool_call` | `required_id` | [890](../../src/event.rs#L890), [892](../../src/event.rs#L892), [896](../../src/event.rs#L896) | [schema::event::required_id](../../src/event.rs#L1596) |
| `validate_tool_call` | `required_str` | [893](../../src/event.rs#L893) | [schema::event::required_str](../../src/event.rs#L1584) |
| `validate_tool_call` | `Some` | [893](../../src/event.rs#L893) | external-constructor-callback-or-unresolved |
| `validate_tool_call` | `validate_json_or_spill` | [894](../../src/event.rs#L894) | [schema::event::validate_json_or_spill](../../src/event.rs#L1423) |
| `validate_tool_call` | `required` | [894](../../src/event.rs#L894) | [schema::event::required](../../src/event.rs#L1571) |
| `validate_tool_call` | `required_enum` | [895](../../src/event.rs#L895) | [schema::event::required_enum](../../src/event.rs#L1760) |
| `validate_tool_call` | `optional_machine_token` | [897](../../src/event.rs#L897) | [schema::event::optional_machine_token](../../src/event.rs#L1626) |
| `validate_tool_call` | `Ok` | [898](../../src/event.rs#L898) | external-constructor-callback-or-unresolved |
| `validate_tool_result` | `required_id` | [902](../../src/event.rs#L902) | [schema::event::required_id](../../src/event.rs#L1596) |
| `validate_tool_result` | `required` | [903](../../src/event.rs#L903) | [schema::event::required](../../src/event.rs#L1571) |
| `validate_tool_result` | `value.len` | [906](../../src/event.rs#L906), [909](../../src/event.rs#L909), [912](../../src/event.rs#L912) | receiver-type-required |
| `validate_tool_result` | `value.contains_key` | [906](../../src/event.rs#L906), [909](../../src/event.rs#L909), [912](../../src/event.rs#L912) | receiver-type-required |
| `validate_tool_result` | `required_enum` | [907](../../src/event.rs#L907), [913](../../src/event.rs#L913) | [schema::event::required_enum](../../src/event.rs#L1760) |
| `validate_tool_result` | `required_str` | [910](../../src/event.rs#L910) | [schema::event::required_str](../../src/event.rs#L1584) |
| `validate_tool_result` | `Some` | [910](../../src/event.rs#L910), [915](../../src/event.rs#L915) | external-constructor-callback-or-unresolved |
| `validate_tool_result` | `Err` | [915](../../src/event.rs#L915) | external-constructor-callback-or-unresolved |
| `validate_tool_result` | `SchemaError::event` | [915](../../src/event.rs#L915) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_tool_result` | `object.get` | [917](../../src/event.rs#L917) | receiver-type-required |
| `validate_tool_result` | `validate_blocks_or_spill` | [918](../../src/event.rs#L918) | [schema::event::validate_blocks_or_spill](../../src/event.rs#L1397) |
| `validate_tool_result` | `optional_json_value` | [920](../../src/event.rs#L920) | [schema::event::optional_json_value](../../src/event.rs#L1776) |
| `validate_tool_result` | `optional_machine_token` | [921](../../src/event.rs#L921) | [schema::event::optional_machine_token](../../src/event.rs#L1626) |
| `validate_tool_result` | `optional_object` | [922](../../src/event.rs#L922) | [schema::event::optional_object](../../src/event.rs#L1718) |
| `validate_tool_result` | `validate_tool_progress` | [923](../../src/event.rs#L923) | [schema::event::validate_tool_progress](../../src/event.rs#L928) |
| `validate_tool_result` | `Ok` | [925](../../src/event.rs#L925) | external-constructor-callback-or-unresolved |
| `validate_tool_progress` | `required_u64` | [929](../../src/event.rs#L929), [930](../../src/event.rs#L930) | [schema::event::required_u64](../../src/event.rs#L1649) |
| `validate_tool_progress` | `Some` | [929](../../src/event.rs#L929), [930](../../src/event.rs#L930), [933](../../src/event.rs#L933) | external-constructor-callback-or-unresolved |
| `validate_tool_progress` | `Err` | [932](../../src/event.rs#L932) | external-constructor-callback-or-unresolved |
| `validate_tool_progress` | `SchemaError::event` | [932](../../src/event.rs#L932) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_tool_progress` | `optional_machine_token` | [937](../../src/event.rs#L937), [938](../../src/event.rs#L938) | [schema::event::optional_machine_token](../../src/event.rs#L1626) |
| `validate_tool_progress` | `Ok` | [939](../../src/event.rs#L939) | external-constructor-callback-or-unresolved |
| `validate_spawn` | `required_str` | [943](../../src/event.rs#L943) | [schema::event::required_str](../../src/event.rs#L1584) |
| `validate_spawn` | `Some` | [943](../../src/event.rs#L943), [951](../../src/event.rs#L951) | external-constructor-callback-or-unresolved |
| `validate_spawn` | `required_id` | [944](../../src/event.rs#L944), [945](../../src/event.rs#L945) | [schema::event::required_id](../../src/event.rs#L1596) |
| `validate_spawn` | `validate_resume` | [946](../../src/event.rs#L946) | [schema::event::validate_resume](../../src/event.rs#L1466) |
| `validate_spawn` | `required` | [946](../../src/event.rs#L946) | [schema::event::required](../../src/event.rs#L1571) |
| `validate_spawn` | `required_object` | [947](../../src/event.rs#L947) | [schema::event::required_object](../../src/event.rs#L1708) |
| `validate_spawn` | `required_array` | [948](../../src/event.rs#L948) | [schema::event::required_array](../../src/event.rs#L1733) |
| `validate_spawn` | `kind.as_str().is_none` | [949](../../src/event.rs#L949) | receiver-type-required |
| `validate_spawn` | `kind.as_str` | [949](../../src/event.rs#L949) | receiver-type-required |
| `validate_spawn` | `Err` | [950](../../src/event.rs#L950) | external-constructor-callback-or-unresolved |
| `validate_spawn` | `SchemaError::event` | [950](../../src/event.rs#L950) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_spawn` | `Ok` | [956](../../src/event.rs#L956) | external-constructor-callback-or-unresolved |
| `validate_child_result` | `required_str` | [960](../../src/event.rs#L960), [975](../../src/event.rs#L975), [976](../../src/event.rs#L976) | [schema::event::required_str](../../src/event.rs#L1584) |
| `validate_child_result` | `Some` | [960](../../src/event.rs#L960), [973](../../src/event.rs#L973), [975](../../src/event.rs#L975), [976](../../src/event.rs#L976) | external-constructor-callback-or-unresolved |
| `validate_child_result` | `required_id` | [961](../../src/event.rs#L961), [962](../../src/event.rs#L962) | [schema::event::required_id](../../src/event.rs#L1596) |
| `validate_child_result` | `required_enum` | [963](../../src/event.rs#L963) | [schema::event::required_enum](../../src/event.rs#L1760) |
| `validate_child_result` | `optional_str` | [969](../../src/event.rs#L969) | [schema::event::optional_str](../../src/event.rs#L1611) |
| `validate_child_result` | `optional_array` | [970](../../src/event.rs#L970) | [schema::event::optional_array](../../src/event.rs#L1744) |
| `validate_child_result` | `artifact.as_object().ok_or_else` | [972](../../src/event.rs#L972) | receiver-type-required |
| `validate_child_result` | `artifact.as_object` | [972](../../src/event.rs#L972) | receiver-type-required |
| `validate_child_result` | `SchemaError::event` | [973](../../src/event.rs#L973) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_child_result` | `Ok` | [979](../../src/event.rs#L979) | external-constructor-callback-or-unresolved |
| `validate_attempt` | `required_id` | [983](../../src/event.rs#L983), [984](../../src/event.rs#L984) | [schema::event::required_id](../../src/event.rs#L1596) |
| `validate_attempt` | `required_str` | [985](../../src/event.rs#L985), [996](../../src/event.rs#L996) | [schema::event::required_str](../../src/event.rs#L1584) |
| `validate_attempt` | `Some` | [985](../../src/event.rs#L985), [992](../../src/event.rs#L992), [996](../../src/event.rs#L996), [997](../../src/event.rs#L997), [999](../../src/event.rs#L999) | external-constructor-callback-or-unresolved |
| `validate_attempt` | `required_object` | [989](../../src/event.rs#L989) | [schema::event::required_object](../../src/event.rs#L1708) |
| `validate_attempt` | `request.len` | [990](../../src/event.rs#L990) | receiver-type-required |
| `validate_attempt` | `Err` | [991](../../src/event.rs#L991), [998](../../src/event.rs#L998) | external-constructor-callback-or-unresolved |
| `validate_attempt` | `SchemaError::event` | [991](../../src/event.rs#L991), [998](../../src/event.rs#L998) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_attempt` | `required_u64` | [997](../../src/event.rs#L997) | [schema::event::required_u64](../../src/event.rs#L1649) |
| `validate_attempt` | `validate_ranges_required_from_payload` | [1003](../../src/event.rs#L1003) | [schema::event::validate_ranges_required_from_payload](../../src/event.rs#L1844) |
| `validate_attempt` | `Ok` | [1004](../../src/event.rs#L1004) | external-constructor-callback-or-unresolved |
| `validate_attempt_recovery` | `required_id` | [1008](../../src/event.rs#L1008) | [schema::event::required_id](../../src/event.rs#L1596) |
| `validate_attempt_recovery` | `required_enum` | [1009](../../src/event.rs#L1009) | [schema::event::required_enum](../../src/event.rs#L1760) |
| `validate_attempt_recovery` | `required_array` | [1022](../../src/event.rs#L1022) | [schema::event::required_array](../../src/event.rs#L1733) |
| `validate_attempt_recovery` | `call.as_str().is_none` | [1024](../../src/event.rs#L1024) | receiver-type-required |
| `validate_attempt_recovery` | `call.as_str` | [1024](../../src/event.rs#L1024) | receiver-type-required |
| `validate_attempt_recovery` | `Err` | [1025](../../src/event.rs#L1025), [1034](../../src/event.rs#L1034) | external-constructor-callback-or-unresolved |
| `validate_attempt_recovery` | `SchemaError::event` | [1025](../../src/event.rs#L1025), [1034](../../src/event.rs#L1034) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_attempt_recovery` | `Some` | [1026](../../src/event.rs#L1026), [1032](../../src/event.rs#L1032), [1035](../../src/event.rs#L1035) | external-constructor-callback-or-unresolved |
| `validate_attempt_recovery` | `required_object` | [1031](../../src/event.rs#L1031) | [schema::event::required_object](../../src/event.rs#L1708) |
| `validate_attempt_recovery` | `required_str` | [1032](../../src/event.rs#L1032) | [schema::event::required_str](../../src/event.rs#L1584) |
| `validate_attempt_recovery` | `object.contains_key` | [1033](../../src/event.rs#L1033) | receiver-type-required |
| `validate_attempt_recovery` | `Ok` | [1039](../../src/event.rs#L1039) | external-constructor-callback-or-unresolved |
| `validate_usage` | `required_enum` | [1045](../../src/event.rs#L1045) | [schema::event::required_enum](../../src/event.rs#L1760) |
| `validate_usage` | `optional_str` | [1057](../../src/event.rs#L1057) | [schema::event::optional_str](../../src/event.rs#L1611) |
| `validate_usage` | `figures.into_iter().any` | [1059](../../src/event.rs#L1059) | receiver-type-required |
| `validate_usage` | `figures.into_iter` | [1059](../../src/event.rs#L1059) | receiver-type-required |
| `validate_usage` | `object.contains_key` | [1059](../../src/event.rs#L1059) | receiver-type-required |
| `validate_usage` | `Err` | [1060](../../src/event.rs#L1060) | external-constructor-callback-or-unresolved |
| `validate_usage` | `SchemaError::event` | [1060](../../src/event.rs#L1060) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_usage` | `Some` | [1061](../../src/event.rs#L1061) | external-constructor-callback-or-unresolved |
| `validate_usage` | `Ok` | [1065](../../src/event.rs#L1065) | external-constructor-callback-or-unresolved |
| `validate_error` | `required_bool` | [1069](../../src/event.rs#L1069) | [schema::event::required_bool](../../src/event.rs#L1686) |
| `validate_error` | `required_enum` | [1070](../../src/event.rs#L1070) | [schema::event::required_enum](../../src/event.rs#L1760) |
| `validate_error` | `optional_str` | [1083](../../src/event.rs#L1083), [1092](../../src/event.rs#L1092) | [schema::event::optional_str](../../src/event.rs#L1611) |
| `validate_error` | `object.contains_key` | [1084](../../src/event.rs#L1084), [1086](../../src/event.rs#L1086), [1099](../../src/event.rs#L1099) | receiver-type-required |
| `validate_error` | `validate_usage` | [1085](../../src/event.rs#L1085) | [schema::event::validate_usage](../../src/event.rs#L1044) |
| `validate_error` | `required_object` | [1085](../../src/event.rs#L1085) | [schema::event::required_object](../../src/event.rs#L1708) |
| `validate_error` | `Err` | [1087](../../src/event.rs#L1087), [1103](../../src/event.rs#L1103) | external-constructor-callback-or-unresolved |
| `validate_error` | `SchemaError::event` | [1087](../../src/event.rs#L1087), [1103](../../src/event.rs#L1103) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_error` | `Some` | [1088](../../src/event.rs#L1088), [1100](../../src/event.rs#L1100), [1101](../../src/event.rs#L1101), [1104](../../src/event.rs#L1104), [1108](../../src/event.rs#L1108), [1109](../../src/event.rs#L1109) | external-constructor-callback-or-unresolved |
| `validate_error` | `optional_machine_token` | [1093](../../src/event.rs#L1093), [1094](../../src/event.rs#L1094) | [schema::event::optional_machine_token](../../src/event.rs#L1626) |
| `validate_error` | `optional_object` | [1098](../../src/event.rs#L1098) | [schema::event::optional_object](../../src/event.rs#L1718) |
| `validate_error` | `object.get` | [1100](../../src/event.rs#L1100), [1101](../../src/event.rs#L1101) | receiver-type-required |
| `validate_error` | `Value::Bool` | [1100](../../src/event.rs#L1100) | external-constructor-callback-or-unresolved |
| `validate_error` | `object.get("classification").and_then` | [1101](../../src/event.rs#L1101) | receiver-type-required |
| `validate_error` | `required_u64` | [1108](../../src/event.rs#L1108) | [schema::event::required_u64](../../src/event.rs#L1649) |
| `validate_error` | `required_str` | [1109](../../src/event.rs#L1109) | [schema::event::required_str](../../src/event.rs#L1584) |
| `validate_error` | `validate_string_or_spill` | [1110](../../src/event.rs#L1110) | [schema::event::validate_string_or_spill](../../src/event.rs#L1409) |
| `validate_error` | `required` | [1110](../../src/event.rs#L1110) | [schema::event::required](../../src/event.rs#L1571) |
| `validate_error` | `Ok` | [1112](../../src/event.rs#L1112) | external-constructor-callback-or-unresolved |
| `validate_settle` | `optional_u64` | [1116](../../src/event.rs#L1116) | [schema::event::optional_u64](../../src/event.rs#L1665) |
| `validate_settle` | `object.get("outcome").and_then` | [1117](../../src/event.rs#L1117), [1128](../../src/event.rs#L1128) | receiver-type-required |
| `validate_settle` | `object.get` | [1117](../../src/event.rs#L1117), [1128](../../src/event.rs#L1128) | receiver-type-required |
| `validate_settle` | `Some` | [1117](../../src/event.rs#L1117), [1123](../../src/event.rs#L1123), [1128](../../src/event.rs#L1128), [1130](../../src/event.rs#L1130), [1140](../../src/event.rs#L1140), [1141](../../src/event.rs#L1141), [1142](../../src/event.rs#L1142), [1145](../../src/event.rs#L1145), [1159](../../src/event.rs#L1159), [1173](../../src/event.rs#L1173), [1186](../../src/event.rs#L1186) | external-constructor-callback-or-unresolved |
| `validate_settle` | `object.contains_key` | [1118](../../src/event.rs#L1118), [1157](../../src/event.rs#L1157), [1171](../../src/event.rs#L1171), [1185](../../src/event.rs#L1185) | receiver-type-required |
| `validate_settle` | `Err` | [1122](../../src/event.rs#L1122), [1129](../../src/event.rs#L1129), [1144](../../src/event.rs#L1144), [1158](../../src/event.rs#L1158), [1172](../../src/event.rs#L1172), [1186](../../src/event.rs#L1186) | external-constructor-callback-or-unresolved |
| `validate_settle` | `SchemaError::event` | [1122](../../src/event.rs#L1122), [1129](../../src/event.rs#L1129), [1144](../../src/event.rs#L1144), [1158](../../src/event.rs#L1158), [1172](../../src/event.rs#L1172), [1186](../../src/event.rs#L1186) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_settle` | `optional_object` | [1127](../../src/event.rs#L1127) | [schema::event::optional_object](../../src/event.rs#L1718) |
| `validate_settle` | `required_enum` | [1134](../../src/event.rs#L1134), [1150](../../src/event.rs#L1150), [1165](../../src/event.rs#L1165), [1179](../../src/event.rs#L1179) | [schema::event::required_enum](../../src/event.rs#L1760) |
| `validate_settle` | `required_u64` | [1140](../../src/event.rs#L1140), [1141](../../src/event.rs#L1141), [1142](../../src/event.rs#L1142) | [schema::event::required_u64](../../src/event.rs#L1649) |
| `validate_settle` | `Ok` | [1191](../../src/event.rs#L1191) | external-constructor-callback-or-unresolved |
| `validate_checkpoint` | `required_u64` | [1195](../../src/event.rs#L1195) | [schema::event::required_u64](../../src/event.rs#L1649) |
| `validate_checkpoint` | `Some` | [1195](../../src/event.rs#L1195) | external-constructor-callback-or-unresolved |
| `validate_checkpoint` | `validate_string_or_spill` | [1196](../../src/event.rs#L1196) | [schema::event::validate_string_or_spill](../../src/event.rs#L1409) |
| `validate_checkpoint` | `required` | [1196](../../src/event.rs#L1196) | [schema::event::required](../../src/event.rs#L1571) |
| `validate_checkpoint` | `Ok` | [1197](../../src/event.rs#L1197) | external-constructor-callback-or-unresolved |
| `validate_compact` | `validate_ranges_required_from_payload` | [1201](../../src/event.rs#L1201), [1210](../../src/event.rs#L1210) | [schema::event::validate_ranges_required_from_payload](../../src/event.rs#L1844) |
| `validate_compact` | `validate_string_or_spill` | [1202](../../src/event.rs#L1202) | [schema::event::validate_string_or_spill](../../src/event.rs#L1409) |
| `validate_compact` | `required` | [1202](../../src/event.rs#L1202) | [schema::event::required](../../src/event.rs#L1571) |
| `validate_compact` | `optional_object` | [1203](../../src/event.rs#L1203), [1206](../../src/event.rs#L1206) | [schema::event::optional_object](../../src/event.rs#L1718) |
| `validate_compact` | `validate_origin_tuple` | [1204](../../src/event.rs#L1204) | [schema::event::validate_origin_tuple](../../src/event.rs#L1502) |
| `validate_compact` | `required_object` | [1209](../../src/event.rs#L1209) | [schema::event::required_object](../../src/event.rs#L1708) |
| `validate_compact` | `required_str(bundle, "sha256", Some(seq))?.is_empty` | [1211](../../src/event.rs#L1211) | receiver-type-required |
| `validate_compact` | `required_str` | [1211](../../src/event.rs#L1211) | [schema::event::required_str](../../src/event.rs#L1584) |
| `validate_compact` | `Some` | [1211](../../src/event.rs#L1211), [1213](../../src/event.rs#L1213) | external-constructor-callback-or-unresolved |
| `validate_compact` | `Err` | [1212](../../src/event.rs#L1212) | external-constructor-callback-or-unresolved |
| `validate_compact` | `SchemaError::event` | [1212](../../src/event.rs#L1212) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_compact` | `required_bool` | [1217](../../src/event.rs#L1217) | [schema::event::required_bool](../../src/event.rs#L1686) |
| `validate_compact` | `Ok` | [1219](../../src/event.rs#L1219) | external-constructor-callback-or-unresolved |
| `validate_session_scope` | `required_object` | [1223](../../src/event.rs#L1223), [1224](../../src/event.rs#L1224), [1225](../../src/event.rs#L1225) | [schema::event::required_object](../../src/event.rs#L1708) |
| `validate_session_scope` | `refs.is_empty` | [1226](../../src/event.rs#L1226) | receiver-type-required |
| `validate_session_scope` | `refs             .values()             .any` | [1227](../../src/event.rs#L1227) | receiver-type-required |
| `validate_session_scope` | `refs             .values` | [1227](../../src/event.rs#L1227) | receiver-type-required |
| `validate_session_scope` | `value.as_str().is_none_or` | [1229](../../src/event.rs#L1229) | receiver-type-required |
| `validate_session_scope` | `value.as_str` | [1229](../../src/event.rs#L1229) | receiver-type-required |
| `validate_session_scope` | `Err` | [1231](../../src/event.rs#L1231) | external-constructor-callback-or-unresolved |
| `validate_session_scope` | `SchemaError::event` | [1231](../../src/event.rs#L1231) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_session_scope` | `Some` | [1232](../../src/event.rs#L1232) | external-constructor-callback-or-unresolved |
| `validate_session_scope` | `Ok` | [1236](../../src/event.rs#L1236) | external-constructor-callback-or-unresolved |
| `validate_meta` | `optional_str` | [1240](../../src/event.rs#L1240) | [schema::event::optional_str](../../src/event.rs#L1611) |
| `validate_meta` | `optional_object` | [1241](../../src/event.rs#L1241), [1279](../../src/event.rs#L1279), [1283](../../src/event.rs#L1283), [1292](../../src/event.rs#L1292) | [schema::event::optional_object](../../src/event.rs#L1718) |
| `validate_meta` | `validate_session_scope` | [1242](../../src/event.rs#L1242) | [schema::event::validate_session_scope](../../src/event.rs#L1222) |
| `validate_meta` | `required_id` | [1243](../../src/event.rs#L1243), [1244](../../src/event.rs#L1244) | [schema::event::required_id](../../src/event.rs#L1596) |
| `validate_meta` | `required_array` | [1245](../../src/event.rs#L1245) | [schema::event::required_array](../../src/event.rs#L1733) |
| `validate_meta` | `folders             .iter()             .filter_map(Value::as_str)             .collect::<std::collections::BTreeSet<_>>` | [1246](../../src/event.rs#L1246) | receiver-type-required |
| `validate_meta` | `folders             .iter()             .filter_map` | [1246](../../src/event.rs#L1246) | receiver-type-required |
| `validate_meta` | `folders             .iter` | [1246](../../src/event.rs#L1246) | receiver-type-required |
| `validate_meta` | `ids.len` | [1250](../../src/event.rs#L1250) | receiver-type-required |
| `validate_meta` | `folders.len` | [1250](../../src/event.rs#L1250) | receiver-type-required |
| `validate_meta` | `ids.contains` | [1250](../../src/event.rs#L1250) | receiver-type-required |
| `validate_meta` | `Err` | [1251](../../src/event.rs#L1251), [1258](../../src/event.rs#L1258), [1264](../../src/event.rs#L1264), [1274](../../src/event.rs#L1274), [1286](../../src/event.rs#L1286), [1301](../../src/event.rs#L1301) | external-constructor-callback-or-unresolved |
| `validate_meta` | `SchemaError::event` | [1251](../../src/event.rs#L1251), [1258](../../src/event.rs#L1258), [1264](../../src/event.rs#L1264), [1274](../../src/event.rs#L1274), [1286](../../src/event.rs#L1286), [1301](../../src/event.rs#L1301) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_meta` | `Some` | [1252](../../src/event.rs#L1252), [1256](../../src/event.rs#L1256), [1259](../../src/event.rs#L1259), [1263](../../src/event.rs#L1263), [1265](../../src/event.rs#L1265), [1274](../../src/event.rs#L1274), [1280](../../src/event.rs#L1280), [1281](../../src/event.rs#L1281), [1287](../../src/event.rs#L1287), [1301](../../src/event.rs#L1301) | external-constructor-callback-or-unresolved |
| `validate_meta` | `required_str` | [1256](../../src/event.rs#L1256) | [schema::event::required_str](../../src/event.rs#L1584) |
| `validate_meta` | `std::path::Path::new(cwd).is_absolute` | [1257](../../src/event.rs#L1257) | receiver-type-required |
| `validate_meta` | `std::path::Path::new` | [1257](../../src/event.rs#L1257) | external-constructor-callback-or-unresolved |
| `validate_meta` | `cwd.contains` | [1257](../../src/event.rs#L1257) | receiver-type-required |
| `validate_meta` | `required_u64` | [1263](../../src/event.rs#L1263), [1280](../../src/event.rs#L1280), [1281](../../src/event.rs#L1281) | [schema::event::required_u64](../../src/event.rs#L1649) |
| `validate_meta` | `optional_array` | [1271](../../src/event.rs#L1271) | [schema::event::optional_array](../../src/event.rs#L1744) |
| `validate_meta` | `label.as_str().is_none` | [1273](../../src/event.rs#L1273) | receiver-type-required |
| `validate_meta` | `label.as_str` | [1273](../../src/event.rs#L1273) | receiver-type-required |
| `validate_meta` | `optional_u64` | [1278](../../src/event.rs#L1278) | [schema::event::optional_u64](../../src/event.rs#L1665) |
| `validate_meta` | `validate_origin_tuple` | [1284](../../src/event.rs#L1284) | [schema::event::validate_origin_tuple](../../src/event.rs#L1502) |
| `validate_meta` | `object.contains_key` | [1285](../../src/event.rs#L1285) | receiver-type-required |
| `validate_meta` | `validate_session_notice` | [1293](../../src/event.rs#L1293) | [schema::event::validate_session_notice](../../src/event.rs#L1311) |
| `validate_meta` | `object.keys().any` | [1295](../../src/event.rs#L1295) | receiver-type-required |
| `validate_meta` | `object.keys` | [1295](../../src/event.rs#L1295) | receiver-type-required |
| `validate_meta` | `Ok` | [1303](../../src/event.rs#L1303) | external-constructor-callback-or-unresolved |
| `validate_session_notice` | `required_str` | [1312](../../src/event.rs#L1312), [1320](../../src/event.rs#L1320) | [schema::event::required_str](../../src/event.rs#L1584) |
| `validate_session_notice` | `Some` | [1312](../../src/event.rs#L1312), [1315](../../src/event.rs#L1315), [1320](../../src/event.rs#L1320), [1322](../../src/event.rs#L1322) | external-constructor-callback-or-unresolved |
| `validate_session_notice` | `Err` | [1314](../../src/event.rs#L1314), [1321](../../src/event.rs#L1321) | external-constructor-callback-or-unresolved |
| `validate_session_notice` | `SchemaError::event` | [1314](../../src/event.rs#L1314), [1321](../../src/event.rs#L1321) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_session_notice` | `required_str(notice, field, Some(seq))?.is_empty` | [1320](../../src/event.rs#L1320) | receiver-type-required |
| `validate_session_notice` | `Ok` | [1327](../../src/event.rs#L1327) | external-constructor-callback-or-unresolved |
| `validate_blocks` | `value             .as_object()             .ok_or_else` | [1332](../../src/event.rs#L1332) | receiver-type-required |
| `validate_blocks` | `value             .as_object` | [1332](../../src/event.rs#L1332) | receiver-type-required |
| `validate_blocks` | `SchemaError::event` | [1334](../../src/event.rs#L1334), [1357](../../src/event.rs#L1357), [1372](../../src/event.rs#L1372), [1378](../../src/event.rs#L1378) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_blocks` | `Some` | [1334](../../src/event.rs#L1334), [1349](../../src/event.rs#L1349), [1352](../../src/event.rs#L1352), [1353](../../src/event.rs#L1353), [1358](../../src/event.rs#L1358), [1364](../../src/event.rs#L1364), [1365](../../src/event.rs#L1365), [1366](../../src/event.rs#L1366), [1373](../../src/event.rs#L1373), [1377](../../src/event.rs#L1377), [1378](../../src/event.rs#L1378), [1383](../../src/event.rs#L1383) | external-constructor-callback-or-unresolved |
| `validate_blocks` | `required_enum` | [1335](../../src/event.rs#L1335) | [schema::event::required_enum](../../src/event.rs#L1760) |
| `validate_blocks` | `required_str` | [1349](../../src/event.rs#L1349), [1352](../../src/event.rs#L1352), [1353](../../src/event.rs#L1353), [1364](../../src/event.rs#L1364), [1365](../../src/event.rs#L1365), [1366](../../src/event.rs#L1366), [1383](../../src/event.rs#L1383) | [schema::event::required_str](../../src/event.rs#L1584) |
| `validate_blocks` | `optional_str` | [1354](../../src/event.rs#L1354) | [schema::event::optional_str](../../src/event.rs#L1611) |
| `validate_blocks` | `name.is_empty` | [1355](../../src/event.rs#L1355), [1367](../../src/event.rs#L1367) | receiver-type-required |
| `validate_blocks` | `name.len` | [1355](../../src/event.rs#L1355), [1368](../../src/event.rs#L1368) | receiver-type-required |
| `validate_blocks` | `name.chars().any` | [1355](../../src/event.rs#L1355), [1369](../../src/event.rs#L1369) | receiver-type-required |
| `validate_blocks` | `name.chars` | [1355](../../src/event.rs#L1355), [1369](../../src/event.rs#L1369) | receiver-type-required |
| `validate_blocks` | `Err` | [1357](../../src/event.rs#L1357), [1372](../../src/event.rs#L1372), [1378](../../src/event.rs#L1378) | external-constructor-callback-or-unresolved |
| `validate_blocks` | `name.contains` | [1370](../../src/event.rs#L1370) | receiver-type-required |
| `validate_blocks` | `required_u64` | [1377](../../src/event.rs#L1377) | [schema::event::required_u64](../../src/event.rs#L1649) |
| `validate_blocks` | `required_id` | [1382](../../src/event.rs#L1382), [1387](../../src/event.rs#L1387) | [schema::event::required_id](../../src/event.rs#L1596) |
| `validate_blocks` | `required` | [1384](../../src/event.rs#L1384) | [schema::event::required](../../src/event.rs#L1571) |
| `validate_blocks` | `validate_blocks` | [1388](../../src/event.rs#L1388) | [schema::event::validate_blocks](../../src/event.rs#L1330) |
| `validate_blocks` | `required_array` | [1388](../../src/event.rs#L1388) | [schema::event::required_array](../../src/event.rs#L1733) |
| `validate_blocks` | `optional_bool` | [1389](../../src/event.rs#L1389) | [schema::event::optional_bool](../../src/event.rs#L1693) |
| `validate_blocks` | `Ok` | [1394](../../src/event.rs#L1394) | external-constructor-callback-or-unresolved |
| `validate_blocks_or_spill` | `is_spill` | [1398](../../src/event.rs#L1398) | [schema::event::is_spill](../../src/event.rs#L1443) |
| `validate_blocks_or_spill` | `validate_spill` | [1399](../../src/event.rs#L1399) | [schema::event::validate_spill](../../src/event.rs#L1449) |
| `validate_blocks_or_spill` | `value             .as_array()             .ok_or_else` | [1401](../../src/event.rs#L1401) | receiver-type-required |
| `validate_blocks_or_spill` | `value             .as_array` | [1401](../../src/event.rs#L1401) | receiver-type-required |
| `validate_blocks_or_spill` | `SchemaError::event` | [1403](../../src/event.rs#L1403) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_blocks_or_spill` | `Some` | [1403](../../src/event.rs#L1403) | external-constructor-callback-or-unresolved |
| `validate_blocks_or_spill` | `validate_inline_size` | [1404](../../src/event.rs#L1404) | [schema::event::validate_inline_size](../../src/event.rs#L1431) |
| `validate_blocks_or_spill` | `validate_blocks` | [1405](../../src/event.rs#L1405) | [schema::event::validate_blocks](../../src/event.rs#L1330) |
| `validate_string_or_spill` | `is_spill` | [1410](../../src/event.rs#L1410) | [schema::event::is_spill](../../src/event.rs#L1443) |
| `validate_string_or_spill` | `validate_spill` | [1411](../../src/event.rs#L1411) | [schema::event::validate_spill](../../src/event.rs#L1449) |
| `validate_string_or_spill` | `value.as_str().is_none` | [1413](../../src/event.rs#L1413) | receiver-type-required |
| `validate_string_or_spill` | `value.as_str` | [1413](../../src/event.rs#L1413) | receiver-type-required |
| `validate_string_or_spill` | `Err` | [1414](../../src/event.rs#L1414) | external-constructor-callback-or-unresolved |
| `validate_string_or_spill` | `SchemaError::event` | [1414](../../src/event.rs#L1414) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_string_or_spill` | `Some` | [1415](../../src/event.rs#L1415) | external-constructor-callback-or-unresolved |
| `validate_string_or_spill` | `validate_inline_size` | [1419](../../src/event.rs#L1419) | [schema::event::validate_inline_size](../../src/event.rs#L1431) |
| `validate_json_or_spill` | `is_spill` | [1424](../../src/event.rs#L1424) | [schema::event::is_spill](../../src/event.rs#L1443) |
| `validate_json_or_spill` | `validate_spill` | [1425](../../src/event.rs#L1425) | [schema::event::validate_spill](../../src/event.rs#L1449) |
| `validate_json_or_spill` | `validate_inline_size` | [1427](../../src/event.rs#L1427) | [schema::event::validate_inline_size](../../src/event.rs#L1431) |
| `validate_inline_size` | `serde_json_canonicalizer::to_vec(value)         .map_err` | [1432](../../src/event.rs#L1432) | receiver-type-required |
| `validate_inline_size` | `serde_json_canonicalizer::to_vec` | [1432](../../src/event.rs#L1432) | external-constructor-callback-or-unresolved |
| `validate_inline_size` | `SchemaError::event` | [1433](../../src/event.rs#L1433), [1435](../../src/event.rs#L1435) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_inline_size` | `Some` | [1433](../../src/event.rs#L1433), [1436](../../src/event.rs#L1436) | external-constructor-callback-or-unresolved |
| `validate_inline_size` | `error.to_string` | [1433](../../src/event.rs#L1433) | receiver-type-required |
| `validate_inline_size` | `bytes.len` | [1434](../../src/event.rs#L1434) | receiver-type-required |
| `validate_inline_size` | `Err` | [1435](../../src/event.rs#L1435) | external-constructor-callback-or-unresolved |
| `validate_inline_size` | `Ok` | [1440](../../src/event.rs#L1440) | external-constructor-callback-or-unresolved |
| `is_spill` | `value         .as_object()         .is_some_and` | [1444](../../src/event.rs#L1444) | receiver-type-required |
| `is_spill` | `value         .as_object` | [1444](../../src/event.rs#L1444) | receiver-type-required |
| `is_spill` | `object.len` | [1446](../../src/event.rs#L1446) | receiver-type-required |
| `is_spill` | `object.contains_key` | [1446](../../src/event.rs#L1446) | receiver-type-required |
| `validate_spill` | `value         .as_object()         .and_then(&#124;object&#124; object.get("$spill"))         .and_then(Value::as_object)         .ok_or_else` | [1450](../../src/event.rs#L1450) | receiver-type-required |
| `validate_spill` | `value         .as_object()         .and_then(&#124;object&#124; object.get("$spill"))         .and_then` | [1450](../../src/event.rs#L1450) | receiver-type-required |
| `validate_spill` | `value         .as_object()         .and_then` | [1450](../../src/event.rs#L1450) | receiver-type-required |
| `validate_spill` | `value         .as_object` | [1450](../../src/event.rs#L1450) | receiver-type-required |
| `validate_spill` | `object.get` | [1452](../../src/event.rs#L1452) | receiver-type-required |
| `validate_spill` | `SchemaError::event` | [1454](../../src/event.rs#L1454), [1458](../../src/event.rs#L1458) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_spill` | `Some` | [1454](../../src/event.rs#L1454), [1455](../../src/event.rs#L1455), [1456](../../src/event.rs#L1456), [1459](../../src/event.rs#L1459) | external-constructor-callback-or-unresolved |
| `validate_spill` | `required_str` | [1455](../../src/event.rs#L1455) | [schema::event::required_str](../../src/event.rs#L1584) |
| `validate_spill` | `required_u64` | [1456](../../src/event.rs#L1456) | [schema::event::required_u64](../../src/event.rs#L1649) |
| `validate_spill` | `Err` | [1458](../../src/event.rs#L1458) | external-constructor-callback-or-unresolved |
| `validate_spill` | `Ok` | [1463](../../src/event.rs#L1463) | external-constructor-callback-or-unresolved |
| `validate_resume` | `Ok` | [1468](../../src/event.rs#L1468), [1471](../../src/event.rs#L1471) | external-constructor-callback-or-unresolved |
| `validate_resume` | `value.len` | [1469](../../src/event.rs#L1469) | receiver-type-required |
| `validate_resume` | `required_u64` | [1470](../../src/event.rs#L1470) | [schema::event::required_u64](../../src/event.rs#L1649) |
| `validate_resume` | `Some` | [1470](../../src/event.rs#L1470), [1474](../../src/event.rs#L1474) | external-constructor-callback-or-unresolved |
| `validate_resume` | `Err` | [1473](../../src/event.rs#L1473) | external-constructor-callback-or-unresolved |
| `validate_resume` | `SchemaError::event` | [1473](../../src/event.rs#L1473) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_origin_equality` | `object.get` | [1485](../../src/event.rs#L1485) | receiver-type-required |
| `validate_origin_equality` | `Ok` | [1486](../../src/event.rs#L1486), [1499](../../src/event.rs#L1499) | external-constructor-callback-or-unresolved |
| `validate_origin_equality` | `origin         .as_object()         .ok_or_else` | [1488](../../src/event.rs#L1488) | receiver-type-required |
| `validate_origin_equality` | `origin         .as_object` | [1488](../../src/event.rs#L1488) | receiver-type-required |
| `validate_origin_equality` | `SchemaError::event` | [1490](../../src/event.rs#L1490) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_origin_equality` | `Some` | [1490](../../src/event.rs#L1490), [1491](../../src/event.rs#L1491), [1492](../../src/event.rs#L1492) | external-constructor-callback-or-unresolved |
| `validate_origin_equality` | `required_str` | [1491](../../src/event.rs#L1491) | [schema::event::required_str](../../src/event.rs#L1584) |
| `validate_origin_equality` | `Err` | [1493](../../src/event.rs#L1493) | external-constructor-callback-or-unresolved |
| `validate_origin_equality` | `SchemaError::constraint` | [1493](../../src/event.rs#L1493) | [schema::SchemaError::constraint](../../src/lib.rs#L138) |
| `validate_origin_tuple` | `required_str(value, field, Some(seq))?.is_empty` | [1504](../../src/event.rs#L1504) | receiver-type-required |
| `validate_origin_tuple` | `required_str` | [1504](../../src/event.rs#L1504) | [schema::event::required_str](../../src/event.rs#L1584) |
| `validate_origin_tuple` | `Some` | [1504](../../src/event.rs#L1504), [1506](../../src/event.rs#L1506) | external-constructor-callback-or-unresolved |
| `validate_origin_tuple` | `Err` | [1505](../../src/event.rs#L1505) | external-constructor-callback-or-unresolved |
| `validate_origin_tuple` | `SchemaError::event` | [1505](../../src/event.rs#L1505) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_origin_tuple` | `Ok` | [1511](../../src/event.rs#L1511) | external-constructor-callback-or-unresolved |
| `validate_timestamp` | `value.as_bytes` | [1515](../../src/event.rs#L1515) | receiver-type-required |
| `validate_timestamp` | `bytes.len` | [1516](../../src/event.rs#L1516) | receiver-type-required |
| `validate_timestamp` | `bytes.iter().enumerate().all` | [1524](../../src/event.rs#L1524) | receiver-type-required |
| `validate_timestamp` | `bytes.iter().enumerate` | [1524](../../src/event.rs#L1524) | receiver-type-required |
| `validate_timestamp` | `bytes.iter` | [1524](../../src/event.rs#L1524) | receiver-type-required |
| `validate_timestamp` | `byte.is_ascii_digit` | [1525](../../src/event.rs#L1525) | receiver-type-required |
| `validate_timestamp` | `parse_decimal(&bytes[5..7]).is_some_and` | [1528](../../src/event.rs#L1528) | receiver-type-required |
| `validate_timestamp` | `parse_decimal` | [1528](../../src/event.rs#L1528), [1529](../../src/event.rs#L1529), [1530](../../src/event.rs#L1530), [1531](../../src/event.rs#L1531), [1534](../../src/event.rs#L1534), [1535](../../src/event.rs#L1535), [1536](../../src/event.rs#L1536) | [schema::event::parse_decimal](../../src/event.rs#L1546) |
| `validate_timestamp` | `(1..=12).contains` | [1528](../../src/event.rs#L1528) | receiver-type-required |
| `validate_timestamp` | `parse_decimal(&bytes[8..10]).is_some_and` | [1529](../../src/event.rs#L1529) | receiver-type-required |
| `validate_timestamp` | `parse_decimal(&bytes[0..4]).expect` | [1530](../../src/event.rs#L1530) | receiver-type-required |
| `validate_timestamp` | `parse_decimal(&bytes[5..7]).expect` | [1531](../../src/event.rs#L1531) | receiver-type-required |
| `validate_timestamp` | `(1..=days_in_month(year, month)).contains` | [1532](../../src/event.rs#L1532) | receiver-type-required |
| `validate_timestamp` | `days_in_month` | [1532](../../src/event.rs#L1532) | [schema::event::days_in_month](../../src/event.rs#L1553) |
| `validate_timestamp` | `parse_decimal(&bytes[11..13]).is_some_and` | [1534](../../src/event.rs#L1534) | receiver-type-required |
| `validate_timestamp` | `parse_decimal(&bytes[14..16]).is_some_and` | [1535](../../src/event.rs#L1535) | receiver-type-required |
| `validate_timestamp` | `parse_decimal(&bytes[17..19]).is_some_and` | [1536](../../src/event.rs#L1536) | receiver-type-required |
| `validate_timestamp` | `Err` | [1538](../../src/event.rs#L1538) | external-constructor-callback-or-unresolved |
| `validate_timestamp` | `SchemaError::event` | [1538](../../src/event.rs#L1538) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_timestamp` | `Some` | [1539](../../src/event.rs#L1539) | external-constructor-callback-or-unresolved |
| `validate_timestamp` | `Ok` | [1543](../../src/event.rs#L1543) | external-constructor-callback-or-unresolved |
| `parse_decimal` | `bytes.iter().try_fold` | [1547](../../src/event.rs#L1547) | receiver-type-required |
| `parse_decimal` | `bytes.iter` | [1547](../../src/event.rs#L1547) | receiver-type-required |
| `parse_decimal` | `byte.is_ascii_digit()             .then_some` | [1548](../../src/event.rs#L1548) | receiver-type-required |
| `parse_decimal` | `byte.is_ascii_digit` | [1548](../../src/event.rs#L1548) | receiver-type-required |
| `parse_decimal` | `u32::from` | [1549](../../src/event.rs#L1549) | external-constructor-callback-or-unresolved |
| `days_in_month` | `is_leap_year` | [1557](../../src/event.rs#L1557) | [schema::event::is_leap_year](../../src/event.rs#L1563) |
| `is_leap_year` | `divisible_by` | [1564](../../src/event.rs#L1564) | [schema::event::divisible_by](../../src/event.rs#L1567) |
| `required` | `object         .get(field)         .filter(&#124;value&#124; !value.is_null())         .ok_or_else` | [1576](../../src/event.rs#L1576) | receiver-type-required |
| `required` | `object         .get(field)         .filter` | [1576](../../src/event.rs#L1576) | receiver-type-required |
| `required` | `object         .get` | [1576](../../src/event.rs#L1576) | receiver-type-required |
| `required` | `value.is_null` | [1578](../../src/event.rs#L1578) | receiver-type-required |
| `required` | `SchemaError::event` | [1580](../../src/event.rs#L1580) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `required` | `Some` | [1580](../../src/event.rs#L1580) | external-constructor-callback-or-unresolved |
| `required_str` | `object         .get(field)         .filter(&#124;value&#124; !value.is_null())         .and_then(Value::as_str)         .ok_or_else` | [1589](../../src/event.rs#L1589) | receiver-type-required |
| `required_str` | `object         .get(field)         .filter(&#124;value&#124; !value.is_null())         .and_then` | [1589](../../src/event.rs#L1589) | receiver-type-required |
| `required_str` | `object         .get(field)         .filter` | [1589](../../src/event.rs#L1589) | receiver-type-required |
| `required_str` | `object         .get` | [1589](../../src/event.rs#L1589) | receiver-type-required |
| `required_str` | `value.is_null` | [1591](../../src/event.rs#L1591) | receiver-type-required |
| `required_str` | `SchemaError::event` | [1593](../../src/event.rs#L1593) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `required_id` | `required_str` | [1601](../../src/event.rs#L1601) | [schema::event::required_str](../../src/event.rs#L1584) |
| `required_id` | `Some` | [1601](../../src/event.rs#L1601), [1604](../../src/event.rs#L1604) | external-constructor-callback-or-unresolved |
| `required_id` | `value.is_empty` | [1602](../../src/event.rs#L1602) | receiver-type-required |
| `required_id` | `Err` | [1603](../../src/event.rs#L1603) | external-constructor-callback-or-unresolved |
| `required_id` | `SchemaError::event` | [1603](../../src/event.rs#L1603) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `required_id` | `Ok` | [1608](../../src/event.rs#L1608) | external-constructor-callback-or-unresolved |
| `optional_str` | `object         .get(field)         .map(&#124;value&#124; {             value                 .as_str()                 .ok_or_else(&#124;&#124; SchemaError::event(Some(seq), format!("{field} must be a string")))         })         .transpose` | [1616](../../src/event.rs#L1616) | receiver-type-required |
| `optional_str` | `object         .get(field)         .map` | [1616](../../src/event.rs#L1616) | receiver-type-required |
| `optional_str` | `object         .get` | [1616](../../src/event.rs#L1616) | receiver-type-required |
| `optional_str` | `value                 .as_str()                 .ok_or_else` | [1619](../../src/event.rs#L1619) | receiver-type-required |
| `optional_str` | `value                 .as_str` | [1619](../../src/event.rs#L1619) | receiver-type-required |
| `optional_str` | `SchemaError::event` | [1621](../../src/event.rs#L1621) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `optional_str` | `Some` | [1621](../../src/event.rs#L1621) | external-constructor-callback-or-unresolved |
| `optional_machine_token` | `optional_str` | [1631](../../src/event.rs#L1631) | [schema::event::optional_str](../../src/event.rs#L1611) |
| `optional_machine_token` | `Ok` | [1632](../../src/event.rs#L1632), [1646](../../src/event.rs#L1646) | external-constructor-callback-or-unresolved |
| `optional_machine_token` | `value.is_empty` | [1634](../../src/event.rs#L1634) | receiver-type-required |
| `optional_machine_token` | `value.len` | [1635](../../src/event.rs#L1635) | receiver-type-required |
| `optional_machine_token` | `value.bytes().next().is_some_and` | [1636](../../src/event.rs#L1636) | receiver-type-required |
| `optional_machine_token` | `value.bytes().next` | [1636](../../src/event.rs#L1636) | receiver-type-required |
| `optional_machine_token` | `value.bytes` | [1636](../../src/event.rs#L1636) | receiver-type-required |
| `optional_machine_token` | `b.is_ascii_lowercase` | [1636](../../src/event.rs#L1636), [1639](../../src/event.rs#L1639) | receiver-type-required |
| `optional_machine_token` | `value             .bytes()             .all` | [1637](../../src/event.rs#L1637) | receiver-type-required |
| `optional_machine_token` | `value             .bytes` | [1637](../../src/event.rs#L1637) | receiver-type-required |
| `optional_machine_token` | `b.is_ascii_digit` | [1639](../../src/event.rs#L1639) | receiver-type-required |
| `optional_machine_token` | `Err` | [1641](../../src/event.rs#L1641) | external-constructor-callback-or-unresolved |
| `optional_machine_token` | `SchemaError::event` | [1641](../../src/event.rs#L1641) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `optional_machine_token` | `Some` | [1642](../../src/event.rs#L1642), [1646](../../src/event.rs#L1646) | external-constructor-callback-or-unresolved |
| `required_u64` | `object         .get(field)         .filter(&#124;value&#124; !value.is_null())         .and_then(Value::as_u64)         .filter(&#124;value&#124; *value <= MAX_SAFE_INTEGER)         .ok_or_else` | [1654](../../src/event.rs#L1654) | receiver-type-required |
| `required_u64` | `object         .get(field)         .filter(&#124;value&#124; !value.is_null())         .and_then(Value::as_u64)         .filter` | [1654](../../src/event.rs#L1654) | receiver-type-required |
| `required_u64` | `object         .get(field)         .filter(&#124;value&#124; !value.is_null())         .and_then` | [1654](../../src/event.rs#L1654) | receiver-type-required |
| `required_u64` | `object         .get(field)         .filter` | [1654](../../src/event.rs#L1654) | receiver-type-required |
| `required_u64` | `object         .get` | [1654](../../src/event.rs#L1654) | receiver-type-required |
| `required_u64` | `value.is_null` | [1656](../../src/event.rs#L1656) | receiver-type-required |
| `required_u64` | `SchemaError::event` | [1660](../../src/event.rs#L1660) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `required_u64` | `Ok` | [1662](../../src/event.rs#L1662) | external-constructor-callback-or-unresolved |
| `optional_u64` | `object         .get(field)         .map(&#124;value&#124; {             value                 .as_u64()                 .filter(&#124;value&#124; *value <= MAX_SAFE_INTEGER)                 .ok_or_else(&#124;&#124; {                     SchemaError::event(                         Some(seq),                         format!("{field} must be a nonnegative safe integer"),                     )                 })         })         .transpose` | [1670](../../src/event.rs#L1670) | receiver-type-required |
| `optional_u64` | `object         .get(field)         .map` | [1670](../../src/event.rs#L1670) | receiver-type-required |
| `optional_u64` | `object         .get` | [1670](../../src/event.rs#L1670) | receiver-type-required |
| `optional_u64` | `value                 .as_u64()                 .filter(&#124;value&#124; *value <= MAX_SAFE_INTEGER)                 .ok_or_else` | [1673](../../src/event.rs#L1673) | receiver-type-required |
| `optional_u64` | `value                 .as_u64()                 .filter` | [1673](../../src/event.rs#L1673) | receiver-type-required |
| `optional_u64` | `value                 .as_u64` | [1673](../../src/event.rs#L1673) | receiver-type-required |
| `optional_u64` | `SchemaError::event` | [1677](../../src/event.rs#L1677) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `optional_u64` | `Some` | [1678](../../src/event.rs#L1678) | external-constructor-callback-or-unresolved |
| `required_bool` | `object         .get(field)         .and_then(Value::as_bool)         .ok_or_else` | [1687](../../src/event.rs#L1687) | receiver-type-required |
| `required_bool` | `object         .get(field)         .and_then` | [1687](../../src/event.rs#L1687) | receiver-type-required |
| `required_bool` | `object         .get` | [1687](../../src/event.rs#L1687) | receiver-type-required |
| `required_bool` | `SchemaError::event` | [1690](../../src/event.rs#L1690) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `required_bool` | `Some` | [1690](../../src/event.rs#L1690) | external-constructor-callback-or-unresolved |
| `optional_bool` | `object         .get(field)         .map(&#124;value&#124; {             value                 .as_bool()                 .ok_or_else(&#124;&#124; SchemaError::event(Some(seq), format!("{field} must be boolean")))         })         .transpose` | [1698](../../src/event.rs#L1698) | receiver-type-required |
| `optional_bool` | `object         .get(field)         .map` | [1698](../../src/event.rs#L1698) | receiver-type-required |
| `optional_bool` | `object         .get` | [1698](../../src/event.rs#L1698) | receiver-type-required |
| `optional_bool` | `value                 .as_bool()                 .ok_or_else` | [1701](../../src/event.rs#L1701) | receiver-type-required |
| `optional_bool` | `value                 .as_bool` | [1701](../../src/event.rs#L1701) | receiver-type-required |
| `optional_bool` | `SchemaError::event` | [1703](../../src/event.rs#L1703) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `optional_bool` | `Some` | [1703](../../src/event.rs#L1703) | external-constructor-callback-or-unresolved |
| `required_object` | `required(object, field, seq)?         .as_object()         .ok_or_else` | [1713](../../src/event.rs#L1713) | receiver-type-required |
| `required_object` | `required(object, field, seq)?         .as_object` | [1713](../../src/event.rs#L1713) | receiver-type-required |
| `required_object` | `required` | [1713](../../src/event.rs#L1713) | [schema::event::required](../../src/event.rs#L1571) |
| `required_object` | `SchemaError::event` | [1715](../../src/event.rs#L1715) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `required_object` | `Some` | [1715](../../src/event.rs#L1715) | external-constructor-callback-or-unresolved |
| `optional_object` | `object         .get(field)         .map(&#124;value&#124; {             value                 .as_object()                 .ok_or_else(&#124;&#124; SchemaError::event(Some(seq), format!("{field} must be an object")))         })         .transpose` | [1723](../../src/event.rs#L1723) | receiver-type-required |
| `optional_object` | `object         .get(field)         .map` | [1723](../../src/event.rs#L1723) | receiver-type-required |
| `optional_object` | `object         .get` | [1723](../../src/event.rs#L1723) | receiver-type-required |
| `optional_object` | `value                 .as_object()                 .ok_or_else` | [1726](../../src/event.rs#L1726) | receiver-type-required |
| `optional_object` | `value                 .as_object` | [1726](../../src/event.rs#L1726) | receiver-type-required |
| `optional_object` | `SchemaError::event` | [1728](../../src/event.rs#L1728) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `optional_object` | `Some` | [1728](../../src/event.rs#L1728) | external-constructor-callback-or-unresolved |
| `required_array` | `required(object, field, seq)?         .as_array()         .map(Vec::as_slice)         .ok_or_else` | [1738](../../src/event.rs#L1738) | receiver-type-required |
| `required_array` | `required(object, field, seq)?         .as_array()         .map` | [1738](../../src/event.rs#L1738) | receiver-type-required |
| `required_array` | `required(object, field, seq)?         .as_array` | [1738](../../src/event.rs#L1738) | receiver-type-required |
| `required_array` | `required` | [1738](../../src/event.rs#L1738) | [schema::event::required](../../src/event.rs#L1571) |
| `required_array` | `SchemaError::event` | [1741](../../src/event.rs#L1741) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `required_array` | `Some` | [1741](../../src/event.rs#L1741) | external-constructor-callback-or-unresolved |
| `optional_array` | `object         .get(field)         .map(&#124;value&#124; {             value                 .as_array()                 .map(Vec::as_slice)                 .ok_or_else(&#124;&#124; SchemaError::event(Some(seq), format!("{field} must be an array")))         })         .transpose` | [1749](../../src/event.rs#L1749) | receiver-type-required |
| `optional_array` | `object         .get(field)         .map` | [1749](../../src/event.rs#L1749) | receiver-type-required |
| `optional_array` | `object         .get` | [1749](../../src/event.rs#L1749) | receiver-type-required |
| `optional_array` | `value                 .as_array()                 .map(Vec::as_slice)                 .ok_or_else` | [1752](../../src/event.rs#L1752) | receiver-type-required |
| `optional_array` | `value                 .as_array()                 .map` | [1752](../../src/event.rs#L1752) | receiver-type-required |
| `optional_array` | `value                 .as_array` | [1752](../../src/event.rs#L1752) | receiver-type-required |
| `optional_array` | `SchemaError::event` | [1755](../../src/event.rs#L1755) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `optional_array` | `Some` | [1755](../../src/event.rs#L1755) | external-constructor-callback-or-unresolved |
| `required_enum` | `required_str` | [1766](../../src/event.rs#L1766) | [schema::event::required_str](../../src/event.rs#L1584) |
| `required_enum` | `Some` | [1766](../../src/event.rs#L1766), [1769](../../src/event.rs#L1769) | external-constructor-callback-or-unresolved |
| `required_enum` | `allowed.contains` | [1767](../../src/event.rs#L1767) | receiver-type-required |
| `required_enum` | `Err` | [1768](../../src/event.rs#L1768) | external-constructor-callback-or-unresolved |
| `required_enum` | `SchemaError::event` | [1768](../../src/event.rs#L1768) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `required_enum` | `Ok` | [1773](../../src/event.rs#L1773) | external-constructor-callback-or-unresolved |
| `optional_json_value` | `object.get` | [1777](../../src/event.rs#L1777) | receiver-type-required |
| `optional_json_value` | `serde_json_canonicalizer::to_vec(value)             .map_err` | [1778](../../src/event.rs#L1778) | receiver-type-required |
| `optional_json_value` | `serde_json_canonicalizer::to_vec` | [1778](../../src/event.rs#L1778) | external-constructor-callback-or-unresolved |
| `optional_json_value` | `SchemaError::Canonical` | [1779](../../src/event.rs#L1779) | external-constructor-callback-or-unresolved |
| `optional_json_value` | `error.to_string` | [1779](../../src/event.rs#L1779) | receiver-type-required |
| `optional_json_value` | `Ok` | [1781](../../src/event.rs#L1781) | external-constructor-callback-or-unresolved |
| `optional_visibility` | `optional_str(object, "visibility", seq)?         .map(&#124;value&#124; match value {             "model" => Ok(Visibility::Model),             "runtime" => Ok(Visibility::Runtime),             _ => Err(SchemaError::event(                 Some(seq),                 "visibility must be model or runtime",             )),         })         .transpose` | [1788](../../src/event.rs#L1788) | receiver-type-required |
| `optional_visibility` | `optional_str(object, "visibility", seq)?         .map` | [1788](../../src/event.rs#L1788) | receiver-type-required |
| `optional_visibility` | `optional_str` | [1788](../../src/event.rs#L1788) | [schema::event::optional_str](../../src/event.rs#L1611) |
| `optional_visibility` | `Ok` | [1790](../../src/event.rs#L1790), [1791](../../src/event.rs#L1791) | external-constructor-callback-or-unresolved |
| `optional_visibility` | `Err` | [1792](../../src/event.rs#L1792) | external-constructor-callback-or-unresolved |
| `optional_visibility` | `SchemaError::event` | [1792](../../src/event.rs#L1792) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `optional_visibility` | `Some` | [1793](../../src/event.rs#L1793) | external-constructor-callback-or-unresolved |
| `ranges` | `required_array` | [1805](../../src/event.rs#L1805) | [schema::event::required_array](../../src/event.rs#L1733) |
| `ranges` | `values         .iter()         .map(&#124;value&#124; {             let value = value.as_object().ok_or_else(&#124;&#124; {                 SchemaError::event(Some(seq), format!("{field} range must be object"))             })?;             let from = required_u64(value, "from", Some(seq))?;             let to = required_u64(value, "to", Some(seq))?;             if from > to {                 return Err(SchemaError::event(                     Some(seq),                     format!("{field} range is reversed"),                 ));             }             Ok((from, to))         })         .collect` | [1806](../../src/event.rs#L1806) | receiver-type-required |
| `ranges` | `values         .iter()         .map` | [1806](../../src/event.rs#L1806) | receiver-type-required |
| `ranges` | `values         .iter` | [1806](../../src/event.rs#L1806) | receiver-type-required |
| `ranges` | `value.as_object().ok_or_else` | [1809](../../src/event.rs#L1809) | receiver-type-required |
| `ranges` | `value.as_object` | [1809](../../src/event.rs#L1809) | receiver-type-required |
| `ranges` | `SchemaError::event` | [1810](../../src/event.rs#L1810), [1815](../../src/event.rs#L1815) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `ranges` | `Some` | [1810](../../src/event.rs#L1810), [1812](../../src/event.rs#L1812), [1813](../../src/event.rs#L1813), [1816](../../src/event.rs#L1816) | external-constructor-callback-or-unresolved |
| `ranges` | `required_u64` | [1812](../../src/event.rs#L1812), [1813](../../src/event.rs#L1813) | [schema::event::required_u64](../../src/event.rs#L1649) |
| `ranges` | `Err` | [1815](../../src/event.rs#L1815) | external-constructor-callback-or-unresolved |
| `ranges` | `Ok` | [1820](../../src/event.rs#L1820) | external-constructor-callback-or-unresolved |
| `validate_ranges_optional` | `object.contains_key` | [1830](../../src/event.rs#L1830) | receiver-type-required |
| `validate_ranges_optional` | `ranges` | [1831](../../src/event.rs#L1831) | [schema::event::ranges](../../src/event.rs#L1800) |
| `validate_ranges_optional` | `Ok` | [1833](../../src/event.rs#L1833) | external-constructor-callback-or-unresolved |
| `validate_ranges_required_from_envelope` | `ranges` | [1841](../../src/event.rs#L1841) | [schema::event::ranges](../../src/event.rs#L1800) |
| `validate_ranges_required_from_payload` | `ranges` | [1849](../../src/event.rs#L1849) | [schema::event::ranges](../../src/event.rs#L1800) |
| `validate_u64_array` | `value             .as_u64()             .filter(&#124;value&#124; *value <= MAX_SAFE_INTEGER)             .is_none` | [1854](../../src/event.rs#L1854) | receiver-type-required |
| `validate_u64_array` | `value             .as_u64()             .filter` | [1854](../../src/event.rs#L1854) | receiver-type-required |
| `validate_u64_array` | `value             .as_u64` | [1854](../../src/event.rs#L1854) | receiver-type-required |
| `validate_u64_array` | `Err` | [1859](../../src/event.rs#L1859) | external-constructor-callback-or-unresolved |
| `validate_u64_array` | `SchemaError::event` | [1859](../../src/event.rs#L1859) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_u64_array` | `Some` | [1860](../../src/event.rs#L1860) | external-constructor-callback-or-unresolved |
| `validate_u64_array` | `Ok` | [1865](../../src/event.rs#L1865) | external-constructor-callback-or-unresolved |
| `validate_strictly_increasing_u64` | `value             .as_u64()             .filter(&#124;value&#124; *value <= MAX_SAFE_INTEGER)             .ok_or_else` | [1875](../../src/event.rs#L1875) | receiver-type-required |
| `validate_strictly_increasing_u64` | `value             .as_u64()             .filter` | [1875](../../src/event.rs#L1875) | receiver-type-required |
| `validate_strictly_increasing_u64` | `value             .as_u64` | [1875](../../src/event.rs#L1875) | receiver-type-required |
| `validate_strictly_increasing_u64` | `SchemaError::event` | [1879](../../src/event.rs#L1879), [1882](../../src/event.rs#L1882) | [schema::SchemaError::event](../../src/lib.rs#L131) |
| `validate_strictly_increasing_u64` | `Some` | [1879](../../src/event.rs#L1879), [1883](../../src/event.rs#L1883), [1887](../../src/event.rs#L1887) | external-constructor-callback-or-unresolved |
| `validate_strictly_increasing_u64` | `previous.is_some_and` | [1881](../../src/event.rs#L1881) | receiver-type-required |
| `validate_strictly_increasing_u64` | `Err` | [1882](../../src/event.rs#L1882) | external-constructor-callback-or-unresolved |
| `validate_strictly_increasing_u64` | `Ok` | [1889](../../src/event.rs#L1889) | external-constructor-callback-or-unresolved |
