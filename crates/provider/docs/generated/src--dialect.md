# provider::dialect

[Package atlas](index.md) · [Source](../../src/dialect.rs)

## Declarations

Visibility is the declaration spelling; trait members and reexports require their enclosing interface. `cfg` is not evaluated.

| Symbol | Kind | Visibility | Test / cfg |
|---|---|---|---|
| [provider::dialect::DialectId](../../src/dialect.rs#L16) | enum_item | `pub` |  |
| [provider::dialect::DialectId::as_str](../../src/dialect.rs#L33) | function_item | `pub` |  |
| [provider::dialect::DialectId::family](../../src/dialect.rs#L51) | function_item | `pub` |  |
| [provider::dialect::DialectId::server_managed](../../src/dialect.rs#L67) | function_item | `pub` |  |
| [provider::dialect::DialectId::input_blocks](../../src/dialect.rs#L72) | function_item | `pub` |  |
| [provider::dialect::DialectId::supports_reasoning_blocks](../../src/dialect.rs#L93) | function_item | `pub` |  |
| [provider::dialect::DialectId::cache_policy](../../src/dialect.rs#L105) | function_item | `pub` |  |
| [provider::dialect::DialectId::sampling_policy](../../src/dialect.rs#L115) | function_item | `pub` |  |
| [provider::dialect::DialectId::schema_policy](../../src/dialect.rs#L120) | function_item | `pub` |  |
| [provider::dialect::DialectId::tool_choice_modes](../../src/dialect.rs#L129) | function_item | `pub` |  |
| [provider::dialect::DialectId::tool_choice_wire](../../src/dialect.rs#L134) | function_item | `pub` |  |
| [provider::dialect::DialectId::repair_id](../../src/dialect.rs#L139) | function_item | `pub` |  |
| [provider::dialect::Err](../../src/dialect.rs#L149) | type_item | `private` |  |
| [provider::dialect::DialectId::from_str](../../src/dialect.rs#L151) | function_item | `private` |  |
| [provider::dialect::RouteEvidence](../../src/dialect.rs#L172) | struct_item | `pub` |  |
| [provider::dialect::ProviderTarget](../../src/dialect.rs#L181) | struct_item | `pub` |  |
| [provider::dialect::ProviderTarget::dialect](../../src/dialect.rs#L189) | function_item | `pub` |  |
| [provider::dialect::ProviderTarget::family](../../src/dialect.rs#L193) | function_item | `pub` |  |
| [provider::dialect::Definition](../../src/dialect.rs#L208) | struct_item | `private` |  |
| [provider::dialect::SupportedDialect](../../src/dialect.rs#L220) | struct_item | `pub` |  |
| [provider::dialect::MODEL_CAPABILITY_CATALOG](../../src/dialect.rs#L225) | const_item | `private` |  |
| [provider::dialect::MODEL_CAPABILITY_CATALOG_SHA256](../../src/dialect.rs#L227) | const_item | `private` |  |
| [provider::dialect::ModelReasoningCapability](../../src/dialect.rs#L232) | struct_item | `private` |  |
| [provider::dialect::ThinkingWire](../../src/dialect.rs#L245) | enum_item | `pub` |  |
| [provider::dialect::NativeDeferredMode](../../src/dialect.rs#L268) | enum_item | `pub` |  |
| [provider::dialect::NativeDeferredMode::dialect](../../src/dialect.rs#L280) | function_item | `pub` |  |
| [provider::dialect::NativeDeferredRoute](../../src/dialect.rs#L290) | struct_item | `private` |  |
| [provider::dialect::NativeDeferredCapability](../../src/dialect.rs#L297) | struct_item | `private` |  |
| [provider::dialect::ModelCapabilityProfile](../../src/dialect.rs#L304) | struct_item | `private` |  |
| [provider::dialect::default_true](../../src/dialect.rs#L331) | function_item | `private` |  |
| [provider::dialect::ModelCapabilityCatalog](../../src/dialect.rs#L337) | struct_item | `private` |  |
| [provider::dialect::MODEL_CAPABILITIES](../../src/dialect.rs#L342) | static_item | `private` |  |
| [provider::dialect::DEFINITIONS](../../src/dialect.rs#L344) | const_item | `private` |  |
| [provider::dialect::ResolvedDialectProfile](../../src/dialect.rs#L432) | struct_item | `pub` |  |
| [provider::dialect::ResolvedDialectProfile::wire_model](../../src/dialect.rs#L450) | function_item | `pub` |  |
| [provider::dialect::ResolvedDialectProfile::pro_reasoning](../../src/dialect.rs#L456) | function_item | `pub` |  |
| [provider::dialect::ResolvedDialectProfile::native_deferred_tools](../../src/dialect.rs#L463) | function_item | `pub` |  |
| [provider::dialect::ResolvedDialectProfile::reasoning_efforts](../../src/dialect.rs#L468) | function_item | `pub` |  |
| [provider::dialect::ResolvedDialectProfile::default_reasoning_effort](../../src/dialect.rs#L473) | function_item | `pub` |  |
| [provider::dialect::ResolvedDialectProfile::thinking_wire](../../src/dialect.rs#L479) | function_item | `pub` |  |
| [provider::dialect::ResolvedDialectProfile::forced_tool_choice](../../src/dialect.rs#L485) | function_item | `pub` |  |
| [provider::dialect::ResolvedDialectProfile::refusal_fallback](../../src/dialect.rs#L491) | function_item | `pub` |  |
| [provider::dialect::ResolvedDialectProfile::max_output_tokens](../../src/dialect.rs#L497) | function_item | `pub` |  |
| [provider::dialect::DialectError](../../src/dialect.rs#L503) | enum_item | `pub` |  |
| [provider::dialect::definition_for](../../src/dialect.rs#L522) | function_item | `private` |  |
| [provider::dialect::target_matches_definition](../../src/dialect.rs#L529) | function_item | `private` |  |
| [provider::dialect::load_model_capabilities](../../src/dialect.rs#L533) | function_item | `private` |  |
| [provider::dialect::model_capability_for](../../src/dialect.rs#L634) | function_item | `private` |  |
| [provider::dialect::dialect_uniform_capability](../../src/dialect.rs#L665) | function_item | `private` |  |
| [provider::dialect::supported_dialects](../../src/dialect.rs#L731) | function_item | `pub` |  |
| [provider::dialect::validate_provider](../../src/dialect.rs#L744) | function_item | `pub` |  |
| [provider::dialect::resolve_profile](../../src/dialect.rs#L753) | function_item | `pub` |  |
| [provider::dialect::validate_target](../../src/dialect.rs#L776) | function_item | `pub` |  |
| [provider::dialect::resolve_configured_target](../../src/dialect.rs#L785) | function_item | `private` |  |
| [provider::dialect::epoch_profile](../../src/dialect.rs#L852) | function_item | `pub` |  |
| [provider::dialect::validate_epoch_target](../../src/dialect.rs#L883) | function_item | `pub` |  |
| [provider::dialect::tests::unlisted_sku_inherits_a_dialect_uniform_reasoning_capability](../../src/dialect.rs#L907) | function_item | `private` | test; #[cfg(test)] |

## Imports / reexports

| Local name | Source path | Visibility |
|---|---|---|
| `BTreeSet` | `std::collections::BTreeSet` | `private` |
| `FromStr` | `std::str::FromStr` | `private` |
| `OnceLock` | `std::sync::OnceLock` | `private` |
| `Model` | `profile::Model` | `private` |
| `Provider` | `profile::Provider` | `private` |
| `SessionSettings` | `profile::SessionSettings` | `private` |
| `IJsonValue` | `schema::IJsonValue` | `private` |
| `Deserialize` | `serde::Deserialize` | `private` |
| `Serialize` | `serde::Serialize` | `private` |
| `Value` | `serde_json::Value` | `private` |
| `json` | `serde_json::json` | `private` |
| `Digest` | `sha2::Digest` | `private` |
| `Sha256` | `sha2::Sha256` | `private` |
| `Error` | `thiserror::Error` | `private` |
| `AdapterId` | `crate::AdapterId` | `private` |

## Module declarations

| Module | Visibility | Attributes |
|---|---|---|
| `provider::dialect::tests` | `private` | #[cfg(test)] |

## Function call graphs

Edges below are syntactically resolved calls only, including private functions. Graphs partition callers into groups of 20; they are not execution order. All unresolved sites are listed below and in the JSON inventory.

<details><summary>Functions 1–20: 1 direct edges</summary>

```mermaid
flowchart TD
  n0["provider::dialect::DialectId::cache_policy"]
  n1["provider::dialect::DialectId::sampling_policy"]
  n2["provider::dialect::DialectId::schema_policy"]
  n3["provider::dialect::DialectId::tool_choice_modes"]
  n4["provider::dialect::DialectId::tool_choice_wire"]
  n5["provider::dialect::DialectId::repair_id"]
  n6["provider::dialect::DialectId::from_str"]
  n7["provider::dialect::ProviderTarget::dialect"]
  n8["provider::dialect::ProviderTarget::family"]
  n9["provider::dialect::NativeDeferredMode::dialect"]
  n10["provider::dialect::default_true"]
  n11["provider::dialect::DialectId::as_str"]
  n12["provider::dialect::ResolvedDialectProfile::wire_model"]
  n13["provider::dialect::ResolvedDialectProfile::pro_reasoning"]
  n14["provider::dialect::ResolvedDialectProfile::native_deferred_tools"]
  n15["provider::dialect::ResolvedDialectProfile::reasoning_efforts"]
  n16["provider::dialect::DialectId::family"]
  n17["provider::dialect::DialectId::server_managed"]
  n18["provider::dialect::DialectId::input_blocks"]
  n19["provider::dialect::DialectId::supports_reasoning_blocks"]
  n8 --> n7
```

</details>

<details><summary>Functions 21–37: 9 direct edges</summary>

```mermaid
flowchart TD
  n0["provider::dialect::ResolvedDialectProfile::default_reasoning_effort"]
  n1["provider::dialect::ResolvedDialectProfile::thinking_wire"]
  n2["provider::dialect::ResolvedDialectProfile::forced_tool_choice"]
  n3["provider::dialect::ResolvedDialectProfile::refusal_fallback"]
  n4["provider::dialect::ResolvedDialectProfile::max_output_tokens"]
  n5["provider::dialect::definition_for"]
  n6["provider::dialect::target_matches_definition"]
  n7["provider::dialect::load_model_capabilities"]
  n8["provider::dialect::model_capability_for"]
  n9["provider::dialect::dialect_uniform_capability"]
  n10["provider::dialect::supported_dialects"]
  n11["provider::dialect::validate_provider"]
  n12["provider::dialect::resolve_profile"]
  n13["provider::dialect::validate_target"]
  n14["provider::dialect::resolve_configured_target"]
  n15["provider::dialect::epoch_profile"]
  n16["provider::dialect::validate_epoch_target"]
  n17["schema::ijson::IJsonValue::parse"]
  n8 --> n9
  n11 --> n5
  n12 --> n5
  n12 --> n14
  n13 --> n5
  n13 --> n6
  n13 --> n14
  n14 --> n8
  n15 --> n17
```

</details>

## Call sites

Includes test functions (marked in declarations). Receiver-type-required sites need type analysis/manual tracing. Calls in closures are attributed to their enclosing function; their occurrence here does not mean the closure executes immediately.

| Caller | Callee expression | Source lines | Target / classification |
|---|---|---|---|
| `from_str` | `Ok` | [153](../../src/dialect.rs#L153), [154](../../src/dialect.rs#L154), [155](../../src/dialect.rs#L155), [156](../../src/dialect.rs#L156), [157](../../src/dialect.rs#L157), [158](../../src/dialect.rs#L158), [159](../../src/dialect.rs#L159), [160](../../src/dialect.rs#L160), [161](../../src/dialect.rs#L161), [162](../../src/dialect.rs#L162), [163](../../src/dialect.rs#L163), [164](../../src/dialect.rs#L164) | external-constructor-callback-or-unresolved |
| `from_str` | `Err` | [165](../../src/dialect.rs#L165) | external-constructor-callback-or-unresolved |
| `from_str` | `DialectError::UnknownDialect` | [165](../../src/dialect.rs#L165) | external-constructor-callback-or-unresolved |
| `from_str` | `other.to_owned` | [165](../../src/dialect.rs#L165) | receiver-type-required |
| `dialect` | `DialectId::from_str` | [190](../../src/dialect.rs#L190) | external-constructor-callback-or-unresolved |
| `family` | `self.dialect` | [194](../../src/dialect.rs#L194) | [provider::dialect::ProviderTarget::dialect](../../src/dialect.rs#L189) |
| `family` | `self.protocol_family.as_str` | [195](../../src/dialect.rs#L195) | receiver-type-required |
| `family` | `AdapterId::from_str(other)                 .map_err` | [198](../../src/dialect.rs#L198) | receiver-type-required |
| `family` | `AdapterId::from_str` | [198](../../src/dialect.rs#L198) | external-constructor-callback-or-unresolved |
| `family` | `DialectError::UnknownFamily` | [199](../../src/dialect.rs#L199) | external-constructor-callback-or-unresolved |
| `family` | `self.protocol_family.clone` | [199](../../src/dialect.rs#L199) | receiver-type-required |
| `family` | `dialect.family` | [201](../../src/dialect.rs#L201) | receiver-type-required |
| `family` | `Err` | [202](../../src/dialect.rs#L202) | external-constructor-callback-or-unresolved |
| `family` | `Ok` | [204](../../src/dialect.rs#L204) | external-constructor-callback-or-unresolved |
| `MODEL_CAPABILITIES` | `OnceLock::new` | [342](../../src/dialect.rs#L342) | external-constructor-callback-or-unresolved |
| `wire_model` | `self.wire_model             .as_deref()             .unwrap_or` | [451](../../src/dialect.rs#L451) | receiver-type-required |
| `wire_model` | `self.wire_model             .as_deref` | [451](../../src/dialect.rs#L451) | receiver-type-required |
| `default_reasoning_effort` | `self.default_reasoning_effort.as_deref` | [474](../../src/dialect.rs#L474) | receiver-type-required |
| `definition_for` | `DEFINITIONS         .iter()         .find(&#124;definition&#124; definition.dialect == dialect)         .ok_or_else` | [523](../../src/dialect.rs#L523) | receiver-type-required |
| `definition_for` | `DEFINITIONS         .iter()         .find` | [523](../../src/dialect.rs#L523) | receiver-type-required |
| `definition_for` | `DEFINITIONS         .iter` | [523](../../src/dialect.rs#L523) | receiver-type-required |
| `definition_for` | `DialectError::UnknownDialect` | [526](../../src/dialect.rs#L526) | external-constructor-callback-or-unresolved |
| `definition_for` | `dialect.as_str().to_owned` | [526](../../src/dialect.rs#L526) | receiver-type-required |
| `definition_for` | `dialect.as_str` | [526](../../src/dialect.rs#L526) | receiver-type-required |
| `load_model_capabilities` | `Err` | [536](../../src/dialect.rs#L536), [543](../../src/dialect.rs#L543), [556](../../src/dialect.rs#L556), [564](../../src/dialect.rs#L564), [572](../../src/dialect.rs#L572), [586](../../src/dialect.rs#L586), [592](../../src/dialect.rs#L592), [604](../../src/dialect.rs#L604), [615](../../src/dialect.rs#L615), [625](../../src/dialect.rs#L625) | external-constructor-callback-or-unresolved |
| `load_model_capabilities` | `serde_json::from_slice(MODEL_CAPABILITY_CATALOG)         .map_err` | [540](../../src/dialect.rs#L540) | receiver-type-required |
| `load_model_capabilities` | `serde_json::from_slice` | [540](../../src/dialect.rs#L540) | external-constructor-callback-or-unresolved |
| `load_model_capabilities` | `BTreeSet::new` | [548](../../src/dialect.rs#L548), [566](../../src/dialect.rs#L566) | external-constructor-callback-or-unresolved |
| `load_model_capabilities` | `profile.dialect_id.as_str` | [551](../../src/dialect.rs#L551) | receiver-type-required |
| `load_model_capabilities` | `profile.model_profile_id.as_str` | [552](../../src/dialect.rs#L552) | receiver-type-required |
| `load_model_capabilities` | `profile.exact_sku.as_str` | [553](../../src/dialect.rs#L553) | receiver-type-required |
| `load_model_capabilities` | `identities.insert` | [555](../../src/dialect.rs#L555) | receiver-type-required |
| `load_model_capabilities` | `DialectId::from_str(&profile.dialect_id)             .map_err` | [561](../../src/dialect.rs#L561) | receiver-type-required |
| `load_model_capabilities` | `DialectId::from_str` | [561](../../src/dialect.rs#L561), [578](../../src/dialect.rs#L578) | external-constructor-callback-or-unresolved |
| `load_model_capabilities` | `profile.model_profile_id.is_empty` | [563](../../src/dialect.rs#L563) | receiver-type-required |
| `load_model_capabilities` | `profile.exact_sku.is_empty` | [563](../../src/dialect.rs#L563) | receiver-type-required |
| `load_model_capabilities` | `"model capability identity must be nonempty".to_owned` | [564](../../src/dialect.rs#L564) | receiver-type-required |
| `load_model_capabilities` | `level.is_empty` | [568](../../src/dialect.rs#L568) | receiver-type-required |
| `load_model_capabilities` | `level.as_bytes().iter().all` | [569](../../src/dialect.rs#L569) | receiver-type-required |
| `load_model_capabilities` | `level.as_bytes().iter` | [569](../../src/dialect.rs#L569) | receiver-type-required |
| `load_model_capabilities` | `level.as_bytes` | [569](../../src/dialect.rs#L569) | receiver-type-required |
| `load_model_capabilities` | `levels.insert` | [570](../../src/dialect.rs#L570) | receiver-type-required |
| `load_model_capabilities` | `level.as_str` | [570](../../src/dialect.rs#L570) | receiver-type-required |
| `load_model_capabilities` | `DialectId::from_str(&profile.dialect_id).expect` | [578](../../src/dialect.rs#L578) | receiver-type-required |
| `load_model_capabilities` | `profile             .wire_model             .as_ref()             .is_some_and` | [579](../../src/dialect.rs#L579) | receiver-type-required |
| `load_model_capabilities` | `profile             .wire_model             .as_ref` | [579](../../src/dialect.rs#L579) | receiver-type-required |
| `load_model_capabilities` | `model.is_empty` | [582](../../src/dialect.rs#L582) | receiver-type-required |
| `load_model_capabilities` | `profile.wire_model.is_none` | [584](../../src/dialect.rs#L584) | receiver-type-required |
| `load_model_capabilities` | `"invalid model wire variant capability".to_owned` | [586](../../src/dialect.rs#L586) | receiver-type-required |
| `load_model_capabilities` | `dialect.family` | [588](../../src/dialect.rs#L588) | receiver-type-required |
| `load_model_capabilities` | `profile.reasoning.levels.is_empty` | [589](../../src/dialect.rs#L589), [598](../../src/dialect.rs#L598) | receiver-type-required |
| `load_model_capabilities` | `profile.reasoning.thinking.is_none` | [590](../../src/dialect.rs#L590) | receiver-type-required |
| `load_model_capabilities` | `profile             .reasoning             .default             .as_ref()             .is_some_and` | [609](../../src/dialect.rs#L609) | receiver-type-required |
| `load_model_capabilities` | `profile             .reasoning             .default             .as_ref` | [609](../../src/dialect.rs#L609) | receiver-type-required |
| `load_model_capabilities` | `levels.contains` | [613](../../src/dialect.rs#L613) | receiver-type-required |
| `load_model_capabilities` | `value.as_str` | [613](../../src/dialect.rs#L613) | receiver-type-required |
| `load_model_capabilities` | `profile             .evidence_url             .as_ref()             .is_some_and` | [620](../../src/dialect.rs#L620) | receiver-type-required |
| `load_model_capabilities` | `profile             .evidence_url             .as_ref` | [620](../../src/dialect.rs#L620) | receiver-type-required |
| `load_model_capabilities` | `url.starts_with` | [623](../../src/dialect.rs#L623) | receiver-type-required |
| `load_model_capabilities` | `Ok` | [631](../../src/dialect.rs#L631) | external-constructor-callback-or-unresolved |
| `model_capability_for` | `MODEL_CAPABILITIES.get_or_init` | [637](../../src/dialect.rs#L637) | receiver-type-required |
| `model_capability_for` | `catalog         .as_ref()         .map_err` | [638](../../src/dialect.rs#L638) | receiver-type-required |
| `model_capability_for` | `catalog         .as_ref` | [638](../../src/dialect.rs#L638) | receiver-type-required |
| `model_capability_for` | `DialectError::CatalogUnavailable` | [640](../../src/dialect.rs#L640) | external-constructor-callback-or-unresolved |
| `model_capability_for` | `error.clone` | [640](../../src/dialect.rs#L640) | receiver-type-required |
| `model_capability_for` | `catalog.iter().find` | [641](../../src/dialect.rs#L641) | receiver-type-required |
| `model_capability_for` | `catalog.iter` | [641](../../src/dialect.rs#L641) | receiver-type-required |
| `model_capability_for` | `Ok` | [646](../../src/dialect.rs#L646), [648](../../src/dialect.rs#L648) | external-constructor-callback-or-unresolved |
| `model_capability_for` | `Some` | [646](../../src/dialect.rs#L646) | external-constructor-callback-or-unresolved |
| `model_capability_for` | `exact.clone` | [646](../../src/dialect.rs#L646) | receiver-type-required |
| `model_capability_for` | `dialect_uniform_capability` | [648](../../src/dialect.rs#L648) | [provider::dialect::dialect_uniform_capability](../../src/dialect.rs#L665) |
| `dialect_uniform_capability` | `exact_sku.starts_with` | [674](../../src/dialect.rs#L674), [675](../../src/dialect.rs#L675), [676](../../src/dialect.rs#L676), [679](../../src/dialect.rs#L679) | receiver-type-required |
| `dialect_uniform_capability` | `Some` | [678](../../src/dialect.rs#L678), [680](../../src/dialect.rs#L680), [685](../../src/dialect.rs#L685), [693](../../src/dialect.rs#L693), [714](../../src/dialect.rs#L714) | external-constructor-callback-or-unresolved |
| `dialect_uniform_capability` | `dialect_id.to_owned` | [686](../../src/dialect.rs#L686), [715](../../src/dialect.rs#L715) | receiver-type-required |
| `dialect_uniform_capability` | `exact_sku.to_owned` | [688](../../src/dialect.rs#L688), [717](../../src/dialect.rs#L717) | receiver-type-required |
| `dialect_uniform_capability` | `"medium".to_owned` | [693](../../src/dialect.rs#L693) | receiver-type-required |
| `dialect_uniform_capability` | `(dialect_id == "google_generation_v1").then_some` | [694](../../src/dialect.rs#L694) | receiver-type-required |
| `dialect_uniform_capability` | `catalog         .iter()         .filter` | [704](../../src/dialect.rs#L704) | receiver-type-required |
| `dialect_uniform_capability` | `catalog         .iter` | [704](../../src/dialect.rs#L704) | receiver-type-required |
| `dialect_uniform_capability` | `family.next` | [707](../../src/dialect.rs#L707) | receiver-type-required |
| `dialect_uniform_capability` | `family.any` | [708](../../src/dialect.rs#L708) | receiver-type-required |
| `dialect_uniform_capability` | `first.reasoning.clone` | [720](../../src/dialect.rs#L720) | receiver-type-required |
| `supported_dialects` | `DEFINITIONS         .iter()         .map(&#124;definition&#124; SupportedDialect {             dialect_id: definition.dialect.as_str().to_owned(),             protocol_family: definition.family.to_owned(),         })         .collect` | [732](../../src/dialect.rs#L732) | receiver-type-required |
| `supported_dialects` | `DEFINITIONS         .iter()         .map` | [732](../../src/dialect.rs#L732) | receiver-type-required |
| `supported_dialects` | `DEFINITIONS         .iter` | [732](../../src/dialect.rs#L732) | receiver-type-required |
| `supported_dialects` | `definition.dialect.as_str().to_owned` | [735](../../src/dialect.rs#L735) | receiver-type-required |
| `supported_dialects` | `definition.dialect.as_str` | [735](../../src/dialect.rs#L735) | receiver-type-required |
| `supported_dialects` | `definition.family.to_owned` | [736](../../src/dialect.rs#L736) | receiver-type-required |
| `validate_provider` | `DialectId::from_str` | [745](../../src/dialect.rs#L745) | external-constructor-callback-or-unresolved |
| `validate_provider` | `definition_for` | [746](../../src/dialect.rs#L746) | [provider::dialect::definition_for](../../src/dialect.rs#L522) |
| `validate_provider` | `Err` | [748](../../src/dialect.rs#L748) | external-constructor-callback-or-unresolved |
| `validate_provider` | `Ok` | [750](../../src/dialect.rs#L750) | external-constructor-callback-or-unresolved |
| `resolve_profile` | `DialectId::from_str` | [757](../../src/dialect.rs#L757) | external-constructor-callback-or-unresolved |
| `resolve_profile` | `definition_for` | [758](../../src/dialect.rs#L758) | [provider::dialect::definition_for](../../src/dialect.rs#L522) |
| `resolve_profile` | `Err` | [760](../../src/dialect.rs#L760) | external-constructor-callback-or-unresolved |
| `resolve_profile` | `provider.adapter.clone` | [763](../../src/dialect.rs#L763) | receiver-type-required |
| `resolve_profile` | `provider.dialect.clone` | [764](../../src/dialect.rs#L764) | receiver-type-required |
| `resolve_profile` | `model.profile.clone` | [765](../../src/dialect.rs#L765) | receiver-type-required |
| `resolve_profile` | `provider.endpoint_owner.clone` | [767](../../src/dialect.rs#L767) | receiver-type-required |
| `resolve_profile` | `provider.gateway_translation.clone` | [768](../../src/dialect.rs#L768) | receiver-type-required |
| `resolve_profile` | `model.id.clone` | [769](../../src/dialect.rs#L769) | receiver-type-required |
| `resolve_profile` | `provider.evidence_revision.clone` | [770](../../src/dialect.rs#L770) | receiver-type-required |
| `resolve_profile` | `resolve_configured_target` | [773](../../src/dialect.rs#L773) | [provider::dialect::resolve_configured_target](../../src/dialect.rs#L785) |
| `validate_target` | `target.dialect` | [777](../../src/dialect.rs#L777) | receiver-type-required |
| `validate_target` | `definition_for` | [778](../../src/dialect.rs#L778) | [provider::dialect::definition_for](../../src/dialect.rs#L522) |
| `validate_target` | `target_matches_definition` | [779](../../src/dialect.rs#L779) | [provider::dialect::target_matches_definition](../../src/dialect.rs#L529) |
| `validate_target` | `Err` | [780](../../src/dialect.rs#L780) | external-constructor-callback-or-unresolved |
| `validate_target` | `resolve_configured_target` | [782](../../src/dialect.rs#L782) | [provider::dialect::resolve_configured_target](../../src/dialect.rs#L785) |
| `validate_target` | `target.clone` | [782](../../src/dialect.rs#L782) | receiver-type-required |
| `resolve_configured_target` | `definition.credential_header.to_owned` | [790](../../src/dialect.rs#L790) | receiver-type-required |
| `resolve_configured_target` | `definition.credential_prefix.to_owned` | [791](../../src/dialect.rs#L791) | receiver-type-required |
| `resolve_configured_target` | `"cf-aig-authorization".to_owned` | [804](../../src/dialect.rs#L804) | receiver-type-required |
| `resolve_configured_target` | `"Bearer ".to_owned` | [805](../../src/dialect.rs#L805) | receiver-type-required |
| `resolve_configured_target` | `model_capability_for` | [807](../../src/dialect.rs#L807) | [provider::dialect::model_capability_for](../../src/dialect.rs#L634) |
| `resolve_configured_target` | `capability         .as_ref()         .and_then(&#124;value&#124; value.native_deferred_tools.as_ref())         .filter(&#124;native&#124; {             native.mode.dialect() == dialect                 && native.routes.iter().any(&#124;route&#124; {                     route.endpoint_owner == target.route.endpoint_owner                         && route.gateway_translation == target.route.gateway_translation                 })         })         .map` | [808](../../src/dialect.rs#L808) | receiver-type-required |
| `resolve_configured_target` | `capability         .as_ref()         .and_then(&#124;value&#124; value.native_deferred_tools.as_ref())         .filter` | [808](../../src/dialect.rs#L808) | receiver-type-required |
| `resolve_configured_target` | `capability         .as_ref()         .and_then` | [808](../../src/dialect.rs#L808) | receiver-type-required |
| `resolve_configured_target` | `capability         .as_ref` | [808](../../src/dialect.rs#L808) | receiver-type-required |
| `resolve_configured_target` | `value.native_deferred_tools.as_ref` | [810](../../src/dialect.rs#L810) | receiver-type-required |
| `resolve_configured_target` | `native.mode.dialect` | [812](../../src/dialect.rs#L812) | receiver-type-required |
| `resolve_configured_target` | `native.routes.iter().any` | [813](../../src/dialect.rs#L813) | receiver-type-required |
| `resolve_configured_target` | `native.routes.iter` | [813](../../src/dialect.rs#L813) | receiver-type-required |
| `resolve_configured_target` | `Ok` | [819](../../src/dialect.rs#L819) | external-constructor-callback-or-unresolved |
| `resolve_configured_target` | `capability             .as_ref()             .map(&#124;value&#124; value.reasoning.levels.clone())             .unwrap_or_default` | [825](../../src/dialect.rs#L825) | receiver-type-required |
| `resolve_configured_target` | `capability             .as_ref()             .map` | [825](../../src/dialect.rs#L825) | receiver-type-required |
| `resolve_configured_target` | `capability             .as_ref` | [825](../../src/dialect.rs#L825), [829](../../src/dialect.rs#L829), [832](../../src/dialect.rs#L832), [835](../../src/dialect.rs#L835), [838](../../src/dialect.rs#L838), [841](../../src/dialect.rs#L841), [844](../../src/dialect.rs#L844) | receiver-type-required |
| `resolve_configured_target` | `value.reasoning.levels.clone` | [827](../../src/dialect.rs#L827) | receiver-type-required |
| `resolve_configured_target` | `capability             .as_ref()             .and_then` | [829](../../src/dialect.rs#L829), [832](../../src/dialect.rs#L832), [841](../../src/dialect.rs#L841), [844](../../src/dialect.rs#L844) | receiver-type-required |
| `resolve_configured_target` | `value.reasoning.default.clone` | [831](../../src/dialect.rs#L831) | receiver-type-required |
| `resolve_configured_target` | `capability             .as_ref()             .is_none_or` | [835](../../src/dialect.rs#L835) | receiver-type-required |
| `resolve_configured_target` | `capability             .as_ref()             .is_some_and` | [838](../../src/dialect.rs#L838) | receiver-type-required |
| `resolve_configured_target` | `value.wire_model.clone` | [846](../../src/dialect.rs#L846) | receiver-type-required |
| `resolve_configured_target` | `capability.as_ref().is_some_and` | [847](../../src/dialect.rs#L847) | receiver-type-required |
| `resolve_configured_target` | `capability.as_ref` | [847](../../src/dialect.rs#L847) | receiver-type-required |
| `epoch_profile` | `settings.and_then` | [857](../../src/dialect.rs#L857) | receiver-type-required |
| `epoch_profile` | `settings.reasoning_effort.as_deref` | [857](../../src/dialect.rs#L857) | receiver-type-required |
| `epoch_profile` | `requested.or_else` | [858](../../src/dialect.rs#L858) | receiver-type-required |
| `epoch_profile` | `profile.default_reasoning_effort` | [858](../../src/dialect.rs#L858) | receiver-type-required |
| `epoch_profile` | `effort.is_some_and` | [859](../../src/dialect.rs#L859) | receiver-type-required |
| `epoch_profile` | `profile.reasoning_efforts().iter().any` | [859](../../src/dialect.rs#L859) | receiver-type-required |
| `epoch_profile` | `profile.reasoning_efforts().iter` | [859](../../src/dialect.rs#L859) | receiver-type-required |
| `epoch_profile` | `profile.reasoning_efforts` | [859](../../src/dialect.rs#L859) | receiver-type-required |
| `epoch_profile` | `Err` | [860](../../src/dialect.rs#L860) | external-constructor-callback-or-unresolved |
| `epoch_profile` | `DialectError::UnsupportedControl` | [860](../../src/dialect.rs#L860) | external-constructor-callback-or-unresolved |
| `epoch_profile` | `"reasoning_effort".to_owned` | [861](../../src/dialect.rs#L861), [867](../../src/dialect.rs#L867) | receiver-type-required |
| `epoch_profile` | `serde_json::Map::new` | [864](../../src/dialect.rs#L864) | external-constructor-callback-or-unresolved |
| `epoch_profile` | `controls.insert` | [866](../../src/dialect.rs#L866) | receiver-type-required |
| `epoch_profile` | `Value::String` | [868](../../src/dialect.rs#L868) | external-constructor-callback-or-unresolved |
| `epoch_profile` | `value.to_owned` | [868](../../src/dialect.rs#L868) | receiver-type-required |
| `epoch_profile` | `IJsonValue::parse(         &serde_json_canonicalizer::to_vec(&json!({             "controls": controls,             "serializer_revision": profile.serializer_revision,             "system": system,             "target": profile.target,         }))         .map_err(&#124;error&#124; DialectError::InvalidEpoch(error.to_string()))?,     )     .map_err` | [871](../../src/dialect.rs#L871) | receiver-type-required |
| `epoch_profile` | `IJsonValue::parse` | [871](../../src/dialect.rs#L871) | [schema::ijson::IJsonValue::parse](../../../schema/src/ijson.rs#L16) |
| `epoch_profile` | `serde_json_canonicalizer::to_vec(&json!({             "controls": controls,             "serializer_revision": profile.serializer_revision,             "system": system,             "target": profile.target,         }))         .map_err` | [872](../../src/dialect.rs#L872) | receiver-type-required |
| `epoch_profile` | `serde_json_canonicalizer::to_vec` | [872](../../src/dialect.rs#L872) | external-constructor-callback-or-unresolved |
| `epoch_profile` | `DialectError::InvalidEpoch` | [878](../../src/dialect.rs#L878), [880](../../src/dialect.rs#L880) | external-constructor-callback-or-unresolved |
| `epoch_profile` | `error.to_string` | [878](../../src/dialect.rs#L878), [880](../../src/dialect.rs#L880) | receiver-type-required |
| `validate_epoch_target` | `serde_json::to_value(epoch)         .map_err` | [887](../../src/dialect.rs#L887) | receiver-type-required |
| `validate_epoch_target` | `serde_json::to_value` | [887](../../src/dialect.rs#L887), [892](../../src/dialect.rs#L892) | external-constructor-callback-or-unresolved |
| `validate_epoch_target` | `DialectError::InvalidEpoch` | [888](../../src/dialect.rs#L888), [893](../../src/dialect.rs#L893) | external-constructor-callback-or-unresolved |
| `validate_epoch_target` | `error.to_string` | [888](../../src/dialect.rs#L888), [893](../../src/dialect.rs#L893) | receiver-type-required |
| `validate_epoch_target` | `value         .get("target")         .ok_or` | [889](../../src/dialect.rs#L889) | receiver-type-required |
| `validate_epoch_target` | `value         .get` | [889](../../src/dialect.rs#L889) | receiver-type-required |
| `validate_epoch_target` | `serde_json::to_value(&profile.target)         .map_err` | [892](../../src/dialect.rs#L892) | receiver-type-required |
| `validate_epoch_target` | `Err` | [895](../../src/dialect.rs#L895), [899](../../src/dialect.rs#L899) | external-constructor-callback-or-unresolved |
| `validate_epoch_target` | `value.get("serializer_revision").and_then` | [897](../../src/dialect.rs#L897) | receiver-type-required |
| `validate_epoch_target` | `value.get` | [897](../../src/dialect.rs#L897) | receiver-type-required |
| `validate_epoch_target` | `Some` | [897](../../src/dialect.rs#L897) | external-constructor-callback-or-unresolved |
| `validate_epoch_target` | `Ok` | [901](../../src/dialect.rs#L901) | external-constructor-callback-or-unresolved |
| `unlisted_sku_inherits_a_dialect_uniform_reasoning_capability` | `super::MODEL_CAPABILITIES             .get_or_init(super::load_model_capabilities)             .as_ref()             .expect` | [908](../../src/dialect.rs#L908) | receiver-type-required |
| `unlisted_sku_inherits_a_dialect_uniform_reasoning_capability` | `super::MODEL_CAPABILITIES             .get_or_init(super::load_model_capabilities)             .as_ref` | [908](../../src/dialect.rs#L908) | receiver-type-required |
| `unlisted_sku_inherits_a_dialect_uniform_reasoning_capability` | `super::MODEL_CAPABILITIES             .get_or_init` | [908](../../src/dialect.rs#L908) | receiver-type-required |
| `unlisted_sku_inherits_a_dialect_uniform_reasoning_capability` | `super::dialect_uniform_capability(catalog, "deepseek_chat_v1", "deepseek-flash")                 .expect` | [913](../../src/dialect.rs#L913) | receiver-type-required |
| `unlisted_sku_inherits_a_dialect_uniform_reasoning_capability` | `super::dialect_uniform_capability` | [913](../../src/dialect.rs#L913), [924](../../src/dialect.rs#L924), [933](../../src/dialect.rs#L933), [942](../../src/dialect.rs#L942), [949](../../src/dialect.rs#L949) | [provider::dialect::dialect_uniform_capability](../../src/dialect.rs#L665) |
| `unlisted_sku_inherits_a_dialect_uniform_reasoning_capability` | `super::dialect_uniform_capability(catalog, "deepseek_responses_v1", "unlisted")                 .expect` | [924](../../src/dialect.rs#L924) | receiver-type-required |
| `unlisted_sku_inherits_a_dialect_uniform_reasoning_capability` | `super::dialect_uniform_capability(catalog, "google_generation_v1", sku)                     .expect` | [933](../../src/dialect.rs#L933) | receiver-type-required |
| `unlisted_sku_inherits_a_dialect_uniform_reasoning_capability` | `super::dialect_uniform_capability(catalog, "google_interactions_v1", sku)                 .expect` | [942](../../src/dialect.rs#L942) | receiver-type-required |
| `unlisted_sku_inherits_a_dialect_uniform_reasoning_capability` | `super::dialect_uniform_capability(catalog, "google_generation_v1", "gemini-2.5-custom")                 .expect` | [949](../../src/dialect.rs#L949) | receiver-type-required |
