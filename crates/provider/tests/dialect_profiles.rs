use std::collections::BTreeSet;
use std::fs;

use engine::{
    AdapterCapabilities, Continuation, QueryCapability, QueryResult, RecoveryDecision, RunMode,
    SentState, decide_recovery,
};
use profile::{Model, Provider, SessionSettings};
use provider::{
    AdapterId, DialectId, PrepareInput, ProviderTarget, ResolvedDialectProfile, ThinkingWire,
    epoch_profile, normalize_dialect_response, normalize_dialect_sse_stream, prepare,
    repair_tool_arguments, resolve_profile, validate_target,
};
use schema::IJsonValue;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use test_support::FixtureRoot;

fn corpus() -> Value {
    let root = FixtureRoot::discover().expect("fixture root");
    serde_json::from_slice(
        &fs::read(root.join("provider-dialects/profiles.canonical.json"))
            .expect("provider dialect fixture"),
    )
    .expect("provider dialect JSON")
}

fn invalid_corpus() -> Value {
    let root = FixtureRoot::discover().expect("fixture root");
    serde_json::from_slice(
        &fs::read(root.join("provider-dialects/invalid.canonical.json"))
            .expect("provider dialect invalid fixture"),
    )
    .expect("provider dialect invalid JSON")
}

fn forward_compatible_corpus() -> Value {
    let root = FixtureRoot::discover().expect("fixture root");
    let read_canonical = |name: &str| {
        let bytes = fs::read(root.join(format!("provider-dialects/{name}")))
            .expect("provider dialect forward-compatible fixture");
        let value: Value =
            serde_json::from_slice(&bytes).expect("provider dialect forward-compatible JSON");
        let mut canonical =
            serde_json_canonicalizer::to_vec(&value).expect("canonical forward-compatible JSON");
        canonical.push(b'\n');
        assert_eq!(bytes, canonical, "{name} is not RFC 8785 canonical JSON");
        value
    };
    let mut primary = read_canonical("forward-compatible.canonical.json");
    let additional = read_canonical("forward-compatible-additional.canonical.json");
    primary["cases"]
        .as_array_mut()
        .expect("primary cases")
        .extend(
            additional["cases"]
                .as_array()
                .expect("additional cases")
                .iter()
                .cloned(),
        );
    primary
}

fn ijson(value: &Value) -> IJsonValue {
    IJsonValue::parse(&serde_json_canonicalizer::to_vec(value).expect("canonical fixture value"))
        .expect("I-JSON fixture value")
}

fn endpoint(profile: &Value) -> &str {
    profile["endpoint"].as_str().expect("fixture endpoint")
}

fn text(role: &str, value: &str) -> IJsonValue {
    ijson(&json!({"content":[{"text":value,"type":"text"}],"role":role}))
}

fn chat_assistant() -> IJsonValue {
    ijson(&json!({"content":[
        {"text":"world","type":"text"},
        {"text":"reason","type":"reasoning"}
    ],"role":"assistant"}))
}

fn tool_catalog() -> IJsonValue {
    ijson(&json!([{
        "description":"fixture tool","name":"lookup",
        "parameters":{"properties":{"q":{"type":"string"}},"required":["q"],"type":"object"}
    }]))
}

#[test]
fn model_capability_catalog_preserves_deepseek_effort_order() {
    let fixture = corpus();
    let profile = fixture["profiles"]
        .as_array()
        .expect("profiles")
        .iter()
        .find(|profile| {
            profile["target"]["model_profile_id"] == "deepseek_responses_v1:deepseek-v4-flash"
        })
        .expect("DeepSeek V4 Flash profile");
    let target: ProviderTarget =
        serde_json::from_value(profile["target"].clone()).expect("DeepSeek target");
    let resolved = validate_target(&target).expect("configured DeepSeek profile");

    assert_eq!(resolved.reasoning_efforts(), ["low", "high", "max"]);
    assert_eq!(resolved.default_reasoning_effort(), Some("high"));
}

#[test]
fn compactor_tool_choice_preserves_reasoning_and_route_contract() {
    let fixture = corpus();
    for (model, choice) in [
        ("deepseek_responses_v1:deepseek-v4-flash", Some("auto")),
        ("google_interactions_v1:gemini-2.5-flash", None),
        ("openai_responses_v1:gpt-5", Some("required")),
    ] {
        let profile = fixture["profiles"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["target"]["model_profile_id"] == model)
            .unwrap();
        let target: ProviderTarget = serde_json::from_value(profile["target"].clone()).unwrap();
        let resolved = validate_target(&target).unwrap();
        let request = provider::prepare_summary_request(
            profile["endpoint"].as_str().unwrap(),
            &resolved,
            engine::SUMMARY_SYSTEM,
            "seq 2 input {\"text\":\"Keep AZURE-17\"}",
            ijson(
                &json!([{"name":"summary_artifact","description":"Summarize accepted history",
                "parameters":{"type":"object","properties":{"continuation":{"type":"string"},
                    "evidence_refs":{"type":"array","items":{"type":"integer"}}},
                    "required":["continuation","evidence_refs"],"additionalProperties":false}}]),
            ),
            "summary-route-contract".into(),
        )
        .expect("compactor request must prepare on this route");
        let body: Value = serde_json::from_slice(&request.body).unwrap();
        assert_eq!(
            body.get("tool_choice").and_then(Value::as_str),
            choice,
            "{model}"
        );
        if resolved.dialect == DialectId::DeepseekResponsesV1 {
            assert_eq!(body["reasoning"]["effort"], "high");
            assert_eq!(body["stream"], false);
        }
    }
}

#[test]
fn configured_cloudflare_routes_resolve_with_their_dialect_credentials() {
    let cases = [
        (
            Provider {
                id: "cf-openai".to_owned(),
                name: Some("OpenAI".to_owned()),
                adapter: "responses".to_owned(),
                dialect: "openai_responses_v1".to_owned(),
                endpoint_owner: "cloudflare".to_owned(),
                gateway_translation: "router".to_owned(),
                evidence_revision: "legacy-example-v2".to_owned(),
                endpoint: "https://api.cloudflare.com/client/v4/accounts/example/ai/v1".to_owned(),
                credential_key: None,
                models: Vec::new(),
            },
            Model {
                id: "openai/gpt-5.6-luna".to_owned(),
                profile: "openai_responses_v1:openai/gpt-5.6-luna".to_owned(),
                enabled: true,
                context_window_tokens: 200_000,
                compact_trigger_tokens: 180_000,
            },
            "authorization",
            "Bearer ",
        ),
        (
            Provider {
                id: "cf-anthropic".to_owned(),
                name: Some("Anthropic".to_owned()),
                adapter: "anthropic_messages".to_owned(),
                dialect: "anthropic_messages_v1".to_owned(),
                endpoint_owner: "cloudflare".to_owned(),
                gateway_translation: "cloudflare-native-anthropic".to_owned(),
                evidence_revision: "legacy-example-v2".to_owned(),
                endpoint: "https://gateway.ai.cloudflare.com/v1/example/tekesrouter/anthropic"
                    .to_owned(),
                credential_key: None,
                models: Vec::new(),
            },
            Model {
                id: "claude-opus-5".to_owned(),
                profile: "anthropic_messages_v1:claude-opus-5".to_owned(),
                enabled: true,
                context_window_tokens: 200_000,
                compact_trigger_tokens: 180_000,
            },
            "cf-aig-authorization",
            "Bearer ",
        ),
    ];

    for (provider, model, credential_header, credential_prefix) in cases {
        provider::validate_provider(&provider).expect("configured dialect");
        let resolved = resolve_profile(&provider, &model).expect("configured target");
        assert_eq!(resolved.credential_header, credential_header);
        assert_eq!(resolved.credential_prefix, credential_prefix);
    }
}

fn block_item(block: Value, role: &str) -> IJsonValue {
    ijson(&json!({"content":[block],"role":role}))
}

fn prepare_error(
    _profile: &Value,
    target: ProviderTarget,
    endpoint_value: &str,
    epoch: &Value,
    rendered_items: Vec<IJsonValue>,
    tools: IJsonValue,
) -> String {
    prepare(&PrepareInput {
        attempt_id: "negative".to_owned(),
        target,
        endpoint: endpoint_value.to_owned(),
        epoch_profile: ijson(epoch),
        continuation_id: None,
        rendered_items,
        tool_catalog: tools,
        stream: true,
    })
    .expect_err("negative case unexpectedly prepared")
    .to_string()
}

fn terminal_summary(terminal: &provider::ProviderTerminal) -> Value {
    let mut usage = serde_json::Map::new();
    if let Some(reported) = &terminal.usage {
        if let Some(value) = &reported.input_tokens {
            usage.insert("input_tokens".to_owned(), json!(value));
        }
        if let Some(value) = &reported.output_tokens {
            usage.insert("output_tokens".to_owned(), json!(value));
        }
        if let Some(value) = &reported.cache_read {
            usage.insert("cache_read".to_owned(), json!(value));
        }
    }
    json!({
        "content":terminal.content,
        "finish_reason":terminal.finish_reason,
        "usage":usage,
    })
}

fn tool_terminal_summary(terminal: &provider::ProviderTerminal) -> Value {
    let usage = terminal
        .usage
        .as_ref()
        .map(|usage| {
            json!({
                "input_tokens":usage.input_tokens,
                "output_tokens":usage.output_tokens,
            })
        })
        .unwrap_or_else(|| json!({}));
    json!({
        "finish_reason":terminal.finish_reason,
        "tool_calls":terminal.tool_calls,
        "usage":usage,
    })
}

fn assert_reasoning_wire(
    dialect: DialectId,
    thinking_wire: Option<ThinkingWire>,
    effort: &str,
    body: &[u8],
) {
    let body: Value = serde_json::from_slice(body).expect("reasoning request JSON");
    match dialect {
        DialectId::OpenaiResponsesV1 | DialectId::DeepseekResponsesV1 => {
            assert_eq!(body.pointer("/reasoning/effort"), Some(&json!(effort)));
        }
        DialectId::DeepseekChatV1 => {
            assert_eq!(body.get("reasoning_effort"), Some(&json!(effort)));
            assert_eq!(body.pointer("/thinking/type"), Some(&json!("enabled")));
        }
        DialectId::KimiChatV1 => {
            assert_eq!(body.get("reasoning_effort"), Some(&json!(effort)));
            assert!(body.get("thinking").is_none());
        }
        DialectId::GlmChatV1 => {
            assert_eq!(body.get("reasoning_effort"), Some(&json!(effort)));
            assert_eq!(
                body.pointer("/thinking/clear_thinking"),
                Some(&json!(false))
            );
        }
        DialectId::GoogleGenerationV1 => {
            assert_eq!(
                body.pointer("/generationConfig/thinkingConfig/includeThoughts"),
                Some(&json!(true))
            );
            match thinking_wire {
                Some(ThinkingWire::GoogleLevel) => {
                    assert_eq!(
                        body.pointer("/generationConfig/thinkingConfig/thinkingLevel"),
                        Some(&json!(effort))
                    );
                    assert!(
                        body.pointer("/generationConfig/thinkingConfig/thinkingBudget")
                            .is_none()
                    );
                }
                _ => {
                    let budget = match effort {
                        "low" => 1_024,
                        "medium" => 2_048,
                        "high" => 4_096,
                        other => panic!("unproved Google effort {other}"),
                    };
                    assert_eq!(
                        body.pointer("/generationConfig/thinkingConfig/thinkingBudget"),
                        Some(&json!(budget))
                    );
                }
            }
        }
        DialectId::GoogleInteractionsV1 => {
            assert_eq!(
                body.pointer("/generation_config/thinking_level"),
                Some(&json!(effort))
            );
            assert_eq!(
                body.pointer("/generation_config/thinking_summaries"),
                Some(&json!("auto"))
            );
        }
        DialectId::GenericChatV1
        | DialectId::OpenaiChatV1
        | DialectId::OllamaChatV1
        | DialectId::AnthropicMessagesV1
        | DialectId::DeepseekAnthropicV1 => {
            panic!("reasoning control reached an unsupported dialect")
        }
    }
}

fn prepare_fixture(
    profile: &Value,
    target: ProviderTarget,
    epoch_profile: IJsonValue,
    rendered_items: Vec<IJsonValue>,
    tools: IJsonValue,
) -> Result<provider::PreparedRequest, provider::PrepareError> {
    prepare(&PrepareInput {
        attempt_id: "fixture-attempt".to_owned(),
        target,
        endpoint: endpoint(profile).to_owned(),
        epoch_profile,
        continuation_id: None,
        rendered_items,
        tool_catalog: tools,
        stream: true,
    })
}

#[test]
fn deepseek_responses_preserves_images_when_replaying_an_annotation_followup() {
    let fixture = corpus();
    let profile = fixture["profiles"]
        .as_array()
        .expect("profiles")
        .iter()
        .find(|profile| profile["target"]["dialect_id"] == "deepseek_responses_v1")
        .expect("DeepSeek Responses profile");
    let image = block_item(
        json!({"data":"iVBORw0KGgo=","mime":"image/png","type":"file"}),
        "user",
    );
    let annotation = "<user_annotations>\n[1] From your own earlier reply:\nred\nReply to [1]: confirm\n</user_annotations>";
    for followup in [false, true] {
        let mut items = vec![image.clone()];
        if followup {
            items.push(text("user", annotation));
        }
        let prepared = prepare_fixture(
            profile,
            serde_json::from_value(profile["target"].clone()).expect("target"),
            ijson(&profile["control"]["epoch_profile"]),
            items,
            ijson(&json!([])),
        )
        .expect("DeepSeek accepts both a new image and history containing it");
        let body: Value = serde_json::from_slice(&prepared.body).expect("request JSON");
        assert_eq!(
            body["input"][0]["content"][0],
            json!({"type":"input_image","image_url":"data:image/png;base64,iVBORw0KGgo="})
        );
        if followup {
            assert_eq!(body["input"][1]["content"][0]["text"], annotation);
        }
        assert!(body.get("previous_response_id").is_none());
        assert!(
            !DialectId::DeepseekResponsesV1
                .input_blocks()
                .contains(&"file")
        );
    }
}

/// Exercise the native continuation shape here. Stateless Interactions
/// recovery has separate coverage for its quoted tool-history fallback.
fn prepare_fixture_as_sent(
    profile: &Value,
    target: ProviderTarget,
    epoch_profile: IJsonValue,
    rendered_items: Vec<IJsonValue>,
    tools: IJsonValue,
) -> Result<provider::PreparedRequest, provider::PrepareError> {
    let continuation_id = target
        .dialect()
        .ok()
        .filter(|dialect| dialect.server_managed())
        .map(|_| "fixture-continuation".to_owned());
    prepare(&PrepareInput {
        attempt_id: "fixture-attempt".to_owned(),
        target,
        endpoint: endpoint(profile).to_owned(),
        epoch_profile,
        continuation_id,
        rendered_items,
        tool_catalog: tools,
        stream: true,
    })
}

fn prepared(profile: &Value, multiturn: bool) -> provider::PreparedRequest {
    let target: ProviderTarget =
        serde_json::from_value(profile["target"].clone()).expect("fixture target");
    let dialect = target.dialect().expect("known fixture dialect");
    let (continuation_id, rendered_items) = if multiturn && dialect.server_managed() {
        let identity = if dialect == DialectId::GoogleInteractionsV1 {
            "int_1"
        } else {
            "resp_1"
        };
        (Some(identity.to_owned()), vec![text("user", "again")])
    } else if multiturn {
        let assistant = if matches!(
            dialect,
            DialectId::DeepseekChatV1 | DialectId::KimiChatV1 | DialectId::GlmChatV1
        ) {
            chat_assistant()
        } else {
            text("assistant", "world")
        };
        (
            None,
            vec![text("user", "hello"), assistant, text("user", "again")],
        )
    } else {
        (None, vec![text("user", "hello")])
    };
    prepare(&PrepareInput {
        attempt_id: "fixture-attempt".to_owned(),
        target,
        endpoint: endpoint(profile).to_owned(),
        epoch_profile: ijson(&profile["control"]["epoch_profile"]),
        continuation_id,
        rendered_items,
        tool_catalog: ijson(&json!([])),
        stream: true,
    })
    .expect("production projector accepts proved tuple")
}

#[test]
fn interactions_recovery_quotes_sealed_calls_and_results_then_resumes_native_tools() {
    let fixtures = corpus();
    let profile = fixtures["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|profile| {
            serde_json::from_value::<ProviderTarget>(profile["target"].clone())
                .unwrap()
                .dialect()
                .unwrap()
                == DialectId::GoogleInteractionsV1
        })
        .unwrap();
    let call = json!({"type":"function_call","id":"c1","name":"lookup","arguments":{"query":"saved work"}});
    let result = ijson(
        &json!({"role":"tool","content":[{"type":"tool_result","call_id":"c1","name":"lookup","result":{"answer":"already done"}}]}),
    );
    let mut input = PrepareInput {
        attempt_id: "recover".into(),
        target: serde_json::from_value(profile["target"].clone()).unwrap(),
        endpoint: endpoint(profile).into(),
        epoch_profile: ijson(&profile["control"]["epoch_profile"]),
        continuation_id: None,
        rendered_items: vec![
            text("user", "continue my work"),
            ijson(&json!({"role":"sealed","adapter":"google_interactions_v1","fragments":[call]})),
            result.clone(),
        ],
        tool_catalog: tool_catalog(),
        stream: true,
    };
    let recovered: Value = serde_json::from_slice(&prepare(&input).unwrap().body).unwrap();
    assert!(recovered.get("previous_interaction_id").is_none());
    let steps = recovered["input"].as_array().unwrap();
    assert!(steps.iter().all(|step| !matches!(
        step["type"].as_str(),
        Some("function_call" | "function_result")
    )));
    assert!(
        steps[1]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("saved work")
    );
    assert!(
        steps[2]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("already done")
    );
    assert!(steps[1].get("role").is_none());
    // A newly established server chain sends native results, not more quoted history.
    input.continuation_id = Some("new-chain".into());
    input.rendered_items = vec![result];
    let continued: Value = serde_json::from_slice(&prepare(&input).unwrap().body).unwrap();
    assert_eq!(continued["input"][0]["type"], "function_result");
    input.continuation_id = None;
    assert!(
        prepare(&input).is_err(),
        "orphan results must not be presented as completed history"
    );
}

#[test]
fn provider_dialect_gate_93_registry_closure() {
    let value = corpus();
    let required = value["required_proof_arms"]
        .as_array()
        .expect("required arms");
    let profiles = value["profiles"].as_array().expect("profiles");
    assert_eq!(profiles.len(), 14);
    assert_eq!(
        profiles
            .iter()
            .filter(|profile| profile["advertised"] == true)
            .count(),
        13,
        "the generic fixture tuple is test-only"
    );
    let mut identities = BTreeSet::new();
    for profile in profiles {
        let target = &profile["target"];
        let identity = serde_json_canonicalizer::to_string(target).expect("target JCS");
        assert!(identities.insert(identity), "duplicate target identity");
        if profile["advertised"] == true {
            for arm in required {
                assert!(
                    profile.get(arm.as_str().expect("arm string")).is_some(),
                    "advertised profile lacks {arm}"
                );
            }
        }
        if profile["target"]["dialect_id"] == "generic_chat_v1" {
            let target: ProviderTarget =
                serde_json::from_value(target.clone()).expect("generic target");
            let provider = Provider {
                id: "generic".to_owned(),
                name: None,
                adapter: target.protocol_family.clone(),
                dialect: target.dialect_id.clone(),
                endpoint_owner: target.route.endpoint_owner.clone(),
                gateway_translation: target.route.gateway_translation.clone(),
                evidence_revision: target.route.evidence_revision.clone(),
                endpoint: endpoint(profile).to_owned(),
                credential_key: None,
                models: Vec::new(),
            };
            let model = Model {
                id: target.route.exact_sku.clone(),
                profile: target.model_profile_id.clone(),
                enabled: true,
                context_window_tokens: 100_000,
                compact_trigger_tokens: 80_000,
            };
            resolve_profile(&provider, &model).expect("configured generic dialect");
        }
        let mut mismatch: ProviderTarget =
            serde_json::from_value(target.clone()).expect("fixture target");
        mismatch.dialect_id = profile["mismatch"]["other_dialect"]
            .as_str()
            .expect("mismatch dialect")
            .to_owned();
        let rejected = prepare(&PrepareInput {
            attempt_id: "mismatch".to_owned(),
            target: mismatch,
            endpoint: endpoint(profile).to_owned(),
            epoch_profile: ijson(&profile["control"]["epoch_profile"]),
            continuation_id: None,
            rendered_items: vec![text("user", "hello")],
            tool_catalog: ijson(&json!([])),
            stream: true,
        });
        assert!(rejected.is_err(), "route/dialect mismatch must fail closed");

        let exact: ProviderTarget = serde_json::from_value(target.clone()).expect("exact target");
        let mut family_mismatch = exact.clone();
        family_mismatch.protocol_family.push_str("-mismatch");
        assert!(
            validate_target(&family_mismatch).is_err(),
            "protocol family and dialect disagreement must still fail"
        );
        let mutations: [fn(&mut ProviderTarget); 5] = [
            |target: &mut ProviderTarget| target.model_profile_id.push_str("-mismatch"),
            |target: &mut ProviderTarget| target.route.endpoint_owner.push_str("-mismatch"),
            |target: &mut ProviderTarget| target.route.gateway_translation.push_str("-mismatch"),
            |target: &mut ProviderTarget| target.route.exact_sku.push_str("-mismatch"),
            |target: &mut ProviderTarget| target.route.evidence_revision.push_str("-mismatch"),
        ];
        for mutate in mutations {
            let mut candidate = exact.clone();
            mutate(&mut candidate);
            let resolved = validate_target(&candidate).expect("configured target");
            let epoch = epoch_profile(&resolved, "system", None).expect("unverified epoch");
            prepare(&PrepareInput {
                attempt_id: "unverified".to_owned(),
                target: candidate,
                endpoint: endpoint(profile).to_owned(),
                epoch_profile: epoch,
                continuation_id: None,
                rendered_items: vec![text("user", "hello")],
                tool_catalog: ijson(&json!([])),
                stream: true,
            })
            .expect("unverified configured target remains executable");
        }
        let wrong_endpoint = format!("{}/wrong-route", endpoint(profile));
        prepare(&PrepareInput {
            attempt_id: "unverified-endpoint".to_owned(),
            target: exact.clone(),
            endpoint: wrong_endpoint,
            epoch_profile: ijson(&profile["control"]["epoch_profile"]),
            continuation_id: None,
            rendered_items: vec![text("user", "hello")],
            tool_catalog: ijson(&json!([])),
            stream: true,
        })
        .expect("configured endpoint mismatch remains executable but unverified");
        let mut unknown_epoch = profile["control"]["epoch_profile"].clone();
        unknown_epoch["controls"]["unknown"] = json!(true);
        assert!(
            prepare_fixture(
                profile,
                exact.clone(),
                ijson(&unknown_epoch),
                vec![text("user", "hello")],
                ijson(&json!([])),
            )
            .is_err(),
            "unknown control must fail before send"
        );
        assert!(
            prepare_fixture(
                profile,
                exact.clone(),
                ijson(&profile["control"]["epoch_profile"]),
                vec![ijson(
                    &json!({"role":"sealed","adapter":"foreign","fragments":[]})
                )],
                ijson(&json!([])),
            )
            .is_err(),
            "foreign sealed carrier must fail before send"
        );
        assert!(
            prepare_fixture(
                profile,
                exact.clone(),
                ijson(&profile["control"]["epoch_profile"]),
                vec![ijson(
                    &json!({"role":"user","content":[{"type":"unknown"}]})
                )],
                ijson(&json!([])),
            )
            .is_err(),
            "unsupported input must fail before send"
        );
        let weak_schema = ijson(&json!([{
            "description":"weak","name":"lookup","parameters":{"type":"string"}
        }]));
        assert!(
            prepare_fixture(
                profile,
                exact.clone(),
                ijson(&profile["control"]["epoch_profile"]),
                vec![text("user", "hello")],
                weak_schema,
            )
            .is_err(),
            "schema weakening must fail before send"
        );

        for control in [
            "temperature",
            "top_p",
            "tool_choice",
            "response_format",
            "prompt_cache_key",
            "max_tokens",
        ] {
            let mut epoch = profile["control"]["epoch_profile"].clone();
            epoch["controls"][control] = match control {
                "tool_choice" => json!("required"),
                "response_format" => json!({"type":"json_object"}),
                "prompt_cache_key" => json!("session-fixture"),
                "max_tokens" => json!(512),
                _ => json!(0.5),
            };
            let error = prepare_error(
                profile,
                exact.clone(),
                endpoint(profile),
                &epoch,
                vec![text("user", "hello")],
                ijson(&json!([])),
            );
            assert!(!error.is_empty(), "{control} did not fail closed");
        }

        let dialect = exact.dialect().expect("dialect");
        assert_eq!(
            profile["capabilities"]["input_blocks"],
            json!(dialect.input_blocks())
        );
        assert_eq!(profile["capabilities"]["cache"], dialect.cache_policy());
        assert_eq!(
            profile["capabilities"]["sampling"],
            dialect.sampling_policy()
        );
        assert_eq!(profile["capabilities"]["schema"], dialect.schema_policy());
        assert_eq!(
            profile["capabilities"]["tool_choice"]["modes"],
            json!(dialect.tool_choice_modes())
        );
        assert_eq!(
            profile["capabilities"]["tool_choice"]["wire"],
            dialect.tool_choice_wire()
        );
        assert_eq!(profile["capabilities"]["repair"]["id"], dialect.repair_id());

        let image = block_item(
            json!({"data":"AA==","mime":"image/png","type":"file"}),
            "user",
        );
        let image_result = prepare_fixture(
            profile,
            exact.clone(),
            ijson(&profile["control"]["epoch_profile"]),
            vec![image],
            ijson(&json!([])),
        );
        assert_eq!(
            image_result.is_ok(),
            dialect.input_blocks().contains(&"image"),
            "image capability differs from production projection"
        );
        let file = block_item(
            json!({"data":"AA==","mime":"application/pdf","name":"x.pdf","type":"file"}),
            "user",
        );
        let file_result = prepare_fixture(
            profile,
            exact.clone(),
            ijson(&profile["control"]["epoch_profile"]),
            vec![file],
            ijson(&json!([])),
        );
        // A non-image file never fails a turn: a dialect that accepts files
        // receives the bytes, any other dialect receives the deterministic
        // text degradation (spec "File attachments").
        let file_body = String::from_utf8(
            file_result
                .unwrap_or_else(|error| {
                    panic!("{} rejected a file block: {error}", dialect.as_str())
                })
                .body,
        )
        .expect("utf-8 body");
        assert_eq!(
            !file_body.contains("Attached file x.pdf (application/pdf, 1 bytes)"),
            dialect.input_blocks().contains(&"file"),
            "{} file capability differs from production projection: {file_body}",
            dialect.as_str(),
        );
        for (name, item) in [
            ("text", text("user", "hello")),
            (
                "tool_call",
                block_item(
                    json!({"arguments":{"q":"x"},"call_id":"call-1","name":"lookup","type":"tool_call"}),
                    "assistant",
                ),
            ),
            (
                "tool_result",
                block_item(
                    json!({"call_id":"call-1","name":"lookup","result":{"ok":true},"type":"tool_result"}),
                    "tool",
                ),
            ),
        ] {
            assert!(
                prepare_fixture_as_sent(
                    profile,
                    exact.clone(),
                    ijson(&profile["control"]["epoch_profile"]),
                    vec![item],
                    ijson(&json!([])),
                )
                .is_ok(),
                "advertised {name} input is not projectable for {}",
                dialect.as_str()
            );
        }
        let reasoning = block_item(json!({"text":"r","type":"reasoning"}), "assistant");
        assert_eq!(
            prepare_fixture(
                profile,
                exact,
                ijson(&profile["control"]["epoch_profile"]),
                vec![reasoning],
                ijson(&json!([])),
            )
            .is_ok(),
            dialect.supports_reasoning_blocks(),
            "reasoning block capability differs from projection"
        );
    }
}

#[test]
fn provider_dialect_gate_93_invalid_oracle_executes() {
    let registry = corpus();
    let invalid = invalid_corpus();
    let deepseek = registry["profiles"]
        .as_array()
        .expect("profiles")
        .iter()
        .find(|profile| profile["target"]["dialect_id"] == "deepseek_responses_v1")
        .expect("DeepSeek Responses profile");
    let openai = registry["profiles"]
        .as_array()
        .expect("profiles")
        .iter()
        .find(|profile| profile["target"]["dialect_id"] == "openai_responses_v1")
        .expect("OpenAI Responses profile");
    for case in invalid["cases"].as_array().expect("invalid cases") {
        let id = case["id"].as_str().expect("case id");
        let mutation = &case["mutation"];
        match id {
            "missing-route-evidence" => {
                let mut target = deepseek["target"].clone();
                target["route"]
                    .as_object_mut()
                    .expect("route")
                    .remove(mutation["field"].as_str().expect("field"));
                assert!(serde_json::from_value::<ProviderTarget>(target).is_err());
            }
            "unknown-dialect" | "wrong-exact-sku" | "wrong-gateway" => {
                let mut target: ProviderTarget =
                    serde_json::from_value(deepseek["target"].clone()).expect("target");
                match mutation["field"].as_str().expect("field") {
                    "dialect_id" => {
                        target.dialect_id = mutation["value"].as_str().expect("value").to_owned()
                    }
                    "exact_sku" => {
                        target.route.exact_sku =
                            mutation["value"].as_str().expect("value").to_owned()
                    }
                    "gateway_translation" => {
                        target.route.gateway_translation =
                            mutation["value"].as_str().expect("value").to_owned()
                    }
                    other => panic!("unknown target mutation {other}"),
                }
                assert!(
                    prepare_error(
                        deepseek,
                        target,
                        endpoint(deepseek),
                        &deepseek["control"]["epoch_profile"],
                        vec![text("user", "hello")],
                        ijson(&json!([])),
                    )
                    .contains("target")
                );
            }
            "deepseek-responses-previous-response" => {
                let target: ProviderTarget =
                    serde_json::from_value(deepseek["target"].clone()).expect("target");
                let error = prepare(&PrepareInput {
                    attempt_id: "invalid-continuation".to_owned(),
                    target,
                    endpoint: endpoint(deepseek).to_owned(),
                    epoch_profile: ijson(&deepseek["control"]["epoch_profile"]),
                    continuation_id: Some(
                        mutation["value"].as_str().expect("continuation").to_owned(),
                    ),
                    rendered_items: vec![text("user", "hello")],
                    tool_catalog: ijson(&json!([])),
                    stream: true,
                })
                .expect_err("stateless continuation accepted")
                .to_string();
                assert!(error.contains("stateless adapter"));
            }
            "deepseek-responses-store" | "silently-ignored-control" => {
                let mut epoch = deepseek["control"]["epoch_profile"].clone();
                epoch["controls"][mutation["field"].as_str().expect("field")] =
                    mutation["value"].clone();
                let target = serde_json::from_value(deepseek["target"].clone()).expect("target");
                assert!(
                    prepare_error(
                        deepseek,
                        target,
                        endpoint(deepseek),
                        &epoch,
                        vec![text("user", "hello")],
                        ijson(&json!([])),
                    )
                    .contains("unsupported controls")
                );
            }
            "sealed-carrier-cross-dialect" => {
                let target = serde_json::from_value(deepseek["target"].clone()).expect("target");
                assert!(
                    prepare_error(
                        deepseek,
                        target,
                        endpoint(deepseek),
                        &deepseek["control"]["epoch_profile"],
                        vec![ijson(&json!({
                            "adapter":mutation["adapter"],"fragments":[],"role":"sealed"
                        }))],
                        ijson(&json!([])),
                    )
                    .contains("adapter mismatch")
                );
            }
            "missing-terminal" => {
                assert!(
                    normalize_dialect_sse_stream(
                        DialectId::OpenaiResponsesV1,
                        mutation["bytes"].as_str().expect("stream bytes").as_bytes(),
                    )
                    .is_err()
                );
            }
            "deepseek-incomplete-missing-reason" | "deepseek-failed-missing-error" => {
                assert!(
                    normalize_dialect_sse_stream(
                        DialectId::DeepseekResponsesV1,
                        mutation["bytes"].as_str().expect("stream bytes").as_bytes(),
                    )
                    .is_err()
                );
            }
            "controls-stored-not-sent" => {
                let mut mutant: Value =
                    serde_json::from_str(openai["request_bytes"].as_str().expect("request bytes"))
                        .expect("request JSON");
                mutant
                    .as_object_mut()
                    .expect("request object")
                    .remove(mutation["remove"].as_str().expect("remove field"));
                assert_ne!(
                    serde_json_canonicalizer::to_vec(&mutant).expect("mutant bytes"),
                    prepared(openai, false).body,
                    "stored-only control mutant matched the production projector"
                );
            }
            other => panic!("unhandled invalid provider-dialect case {other}"),
        }
    }
}

#[test]
fn provider_dialect_gate_94_exact_dialect_bytes() {
    let value = corpus();
    for profile in value["profiles"].as_array().expect("profiles") {
        let first = prepared(profile, false);
        assert_eq!(
            first.body,
            profile["request_bytes"]
                .as_str()
                .expect("request bytes")
                .as_bytes(),
            "{} production request bytes",
            profile["target"]["dialect_id"]
        );
        assert_eq!(
            first.request_digest,
            profile["control"]["request_digest"]
                .as_str()
                .expect("request digest")
        );
        let next = prepared(profile, true);
        assert_eq!(
            next.body,
            profile["multiturn_request_bytes"]
                .as_str()
                .expect("multiturn bytes")
                .as_bytes(),
            "{} production multiturn bytes",
            profile["target"]["dialect_id"]
        );
        let target: ProviderTarget =
            serde_json::from_value(profile["target"].clone()).expect("target");
        let dialect = target.dialect().expect("known dialect");
        let with_tool = prepare_fixture(
            profile,
            target,
            ijson(&profile["control"]["epoch_profile"]),
            vec![text("user", "hello")],
            tool_catalog(),
        )
        .expect("proved schema/tool projection");
        assert_eq!(
            with_tool.body,
            profile["tool_request_bytes"]
                .as_str()
                .expect("tool request bytes")
                .as_bytes(),
            "{} production tool/schema bytes",
            profile["target"]["dialect_id"]
        );
        let tool_body: Value = serde_json::from_slice(&with_tool.body).expect("tool request JSON");
        assert!(tool_body.get("tool_choice").is_none());
        assert!(tool_body.get("temperature").is_none());
        assert!(tool_body.get("top_p").is_none());
        match dialect.cache_policy() {
            "server_managed" => assert_eq!(tool_body.get("store"), Some(&Value::Bool(true))),
            "implicit_prefix" => {
                let body = std::str::from_utf8(&with_tool.body).expect("request UTF-8");
                assert!(
                    body.find("\"tools\"") < body.find("\"messages\""),
                    "cache-stable tools must precede growing messages"
                );
            }
            "none" => assert!(tool_body.get("store").is_none()),
            "explicit_breakpoint" => {
                assert!(
                    tool_body.get("cache_control").is_none(),
                    "a root-level breakpoint caches the whole body and never reads back"
                );
                let last_tool = tool_body["tools"].as_array().and_then(|tools| tools.last());
                assert_eq!(
                    last_tool.and_then(|tool| tool.get("cache_control")),
                    Some(&json!({"type":"ephemeral"})),
                    "static breakpoint on the last tool"
                );
                let last_block = tool_body["messages"]
                    .as_array()
                    .and_then(|messages| messages.last())
                    .and_then(|message| message["content"].as_array())
                    .and_then(|content| content.last());
                assert_eq!(
                    last_block.and_then(|block| block.get("cache_control")),
                    Some(&json!({"type":"ephemeral"})),
                    "moving breakpoint on the last block of the last message"
                );
            }
            other => panic!("unknown cache policy {other}"),
        }

        for case in profile["capability_cases"]
            .as_array()
            .expect("capability cases")
        {
            let mut epoch = profile["control"]["epoch_profile"].clone();
            for (name, value) in case["controls"].as_object().expect("case controls") {
                epoch["controls"][name] = value.clone();
            }
            let result = prepare_fixture(
                profile,
                serde_json::from_value(profile["target"].clone()).expect("target"),
                ijson(&epoch),
                vec![text("user", "hello")],
                tool_catalog(),
            );
            if let Some(fragment) = case.get("reject_contains").and_then(Value::as_str) {
                let error = result.expect_err("capability rejection case prepared");
                assert!(
                    error.to_string().contains(fragment),
                    "{} {} rejected for the wrong reason: {error}",
                    profile["target"]["dialect_id"],
                    case["id"]
                );
                continue;
            }
            let body: Value = serde_json::from_slice(
                &result
                    .unwrap_or_else(|error| {
                        panic!(
                            "{} {} failed production projection: {error}",
                            profile["target"]["dialect_id"], case["id"]
                        )
                    })
                    .body,
            )
            .expect("capability request JSON");
            if let Some(expected) = case.get("expect").and_then(Value::as_object) {
                for (name, value) in expected {
                    assert_eq!(
                        body.get(name),
                        Some(value),
                        "{} {} field {name}",
                        profile["target"]["dialect_id"],
                        case["id"]
                    );
                }
            }
            if let Some(absent) = case.get("expect_absent").and_then(Value::as_array) {
                for name in absent {
                    assert!(
                        body.get(name.as_str().expect("field name")).is_none(),
                        "{} {} unexpectedly emitted {name}",
                        profile["target"]["dialect_id"],
                        case["id"]
                    );
                }
            }
        }

        let raw = profile["stream_bytes"].as_str().expect("stream bytes");
        assert!(
            !raw.contains("\\n"),
            "SSE oracle contains literal newline escapes"
        );
        let (_, terminal) =
            normalize_dialect_sse_stream(dialect, raw.as_bytes()).unwrap_or_else(|error| {
                panic!(
                    "{} production decoder failed exact stream: {error}",
                    profile["target"]["dialect_id"]
                )
            });
        if profile["terminal"].get("cases").is_none() {
            assert_eq!(
                terminal_summary(&terminal),
                profile["terminal"],
                "{} normalized terminal",
                profile["target"]["dialect_id"]
            );
        }
        if let Some(variants) = profile.get("stream_variants").and_then(Value::as_object) {
            for (name, value) in variants {
                let raw = value.as_str().expect("stream variant bytes");
                assert!(
                    !raw.contains("\\n"),
                    "{name} contains literal newline escapes"
                );
                let (_, terminal) = normalize_dialect_sse_stream(dialect, raw.as_bytes())
                    .unwrap_or_else(|error| panic!("{name} production decode failed: {error}"));
                let expected = profile["terminal"]["cases"]
                    .as_array()
                    .and_then(|cases| {
                        cases
                            .iter()
                            .find(|case| case["event"] == format!("response.{name}"))
                    })
                    .expect("variant terminal expectation");
                assert_eq!(
                    serde_json::to_value(terminal.finish_reason).expect("finish reason"),
                    expected["finish_reason"],
                    "{name} finish reason"
                );
                assert_eq!(
                    terminal.incomplete_reason.as_deref(),
                    expected.get("reason").and_then(Value::as_str),
                    "{name} structured incomplete reason"
                );
                assert_eq!(
                    terminal.provider_error.as_ref(),
                    expected.get("error"),
                    "{name} structured provider error"
                );
            }
        }
        if dialect == DialectId::DeepseekResponsesV1 {
            let raw = profile["content_filter_stream_bytes"]
                .as_str()
                .expect("content-filter stream");
            let (_, terminal) = normalize_dialect_sse_stream(dialect, raw.as_bytes())
                .expect("content-filter production decode");
            let expected = &profile["terminal"]["content_filter"];
            assert_eq!(
                terminal.finish_reason,
                provider::FinishReason::ContentFilter
            );
            assert_eq!(
                terminal.incomplete_reason.as_deref(),
                expected["reason"].as_str()
            );
            assert!(terminal.provider_error.is_none());
        }
        let tool_stream = profile["tool_stream_bytes"]
            .as_str()
            .expect("tool stream bytes");
        let (_, tool_terminal) = normalize_dialect_sse_stream(dialect, tool_stream.as_bytes())
            .unwrap_or_else(|error| {
                panic!(
                    "{} production decoder failed tool stream: {error}",
                    dialect.as_str()
                )
            });
        assert_eq!(
            tool_terminal_summary(&tool_terminal),
            profile["tool_terminal"],
            "{} tool terminal normalization",
            dialect.as_str()
        );
        if dialect == DialectId::DeepseekResponsesV1 {
            let target: ProviderTarget =
                serde_json::from_value(profile["target"].clone()).expect("target");
            let reasoning_sealed = ijson(&json!({
                "adapter":dialect.as_str(),
                "fragments":terminal.sealed_fragments,
                "role":"sealed"
            }));
            let reasoning_roundtrip = prepare_fixture(
                profile,
                target.clone(),
                ijson(&profile["control"]["epoch_profile"]),
                vec![reasoning_sealed, text("user", "again")],
                ijson(&json!([])),
            )
            .expect("DeepSeek reasoning carrier roundtrip");
            assert_eq!(
                reasoning_roundtrip.body,
                profile["sealed_reasoning_request_bytes"]
                    .as_str()
                    .expect("reasoning roundtrip bytes")
                    .as_bytes()
            );

            let tool_sealed = ijson(&json!({
                "adapter":dialect.as_str(),
                "fragments":tool_terminal.sealed_fragments,
                "role":"sealed"
            }));
            let tool_result = block_item(
                json!({"call_id":"call-1","name":"lookup","result":{"ok":true},"type":"tool_result"}),
                "tool",
            );
            let tool_roundtrip = prepare_fixture(
                profile,
                target,
                ijson(&profile["control"]["epoch_profile"]),
                vec![tool_sealed, tool_result, text("user", "again")],
                tool_catalog(),
            )
            .expect("DeepSeek tool carrier roundtrip");
            assert_eq!(
                tool_roundtrip.body,
                profile["sealed_tool_request_bytes"]
                    .as_str()
                    .expect("tool roundtrip bytes")
                    .as_bytes()
            );
        }
        let repair = &profile["capabilities"]["repair"];
        if repair["id"] == "deepseek_v4_arguments_v1" {
            for case in repair["cases"].as_array().expect("repair cases") {
                let result = repair_tool_arguments(
                    dialect,
                    case["input"].as_str().expect("repair input").as_bytes(),
                );
                if case["reject"] == true {
                    assert!(result.is_err(), "repair negative unexpectedly succeeded");
                } else {
                    assert_eq!(result.expect("bounded provider repair"), case["output"]);
                }
            }
            assert!(repair_tool_arguments(dialect, &vec![b'x'; 65_537]).is_err());
        } else {
            assert_eq!(repair["id"], "none");
        }
    }
}

#[test]
fn provider_dialect_gate_95_recovery_and_mismatch() {
    let value = corpus();
    for profile in value["profiles"].as_array().expect("profiles") {
        assert_eq!(profile["mismatch"]["result"], "dialect_mismatch");
        let continuation = profile["target"]["dialect_id"]
            .as_str()
            .is_some_and(|id| matches!(id, "openai_responses_v1" | "google_interactions_v1"));
        let expected = if continuation {
            "close_old_attempt_then_continue"
        } else {
            "close_old_attempt_then_replay"
        };
        assert_eq!(profile["recovery"]["after_dispatch"], expected);
        let target: ProviderTarget =
            serde_json::from_value(profile["target"].clone()).expect("target");
        let dialect = target.dialect().expect("dialect");
        let capabilities = AdapterCapabilities {
            continuation: if dialect.server_managed() {
                Continuation::ServerManaged
            } else {
                Continuation::Stateless
            },
            query_by_identity: QueryCapability::None,
            dispatch_marker_required: true,
        };
        assert_eq!(
            decide_recovery(
                capabilities,
                SentState::NotDispatched,
                QueryResult::Unsupported,
                RunMode::Ordinary,
            ),
            RecoveryDecision::NotDispatched
        );
        assert_eq!(
            decide_recovery(
                capabilities,
                SentState::MaybeSent,
                QueryResult::Outcome,
                RunMode::Ordinary,
            ),
            RecoveryDecision::Adopt
        );
        assert_eq!(
            decide_recovery(
                capabilities,
                SentState::MaybeSent,
                QueryResult::Unsupported,
                RunMode::Ordinary,
            ),
            if dialect.server_managed() {
                RecoveryDecision::RecoveryEpoch
            } else {
                RecoveryDecision::Resend
            }
        );
        assert_eq!(
            decide_recovery(
                capabilities,
                SentState::MaybeSent,
                QueryResult::TransientExhausted,
                RunMode::Reconcile,
            ),
            RecoveryDecision::Unresolved
        );
        if !dialect.server_managed() {
            let attempted = prepare(&PrepareInput {
                attempt_id: "illegal-continuation".to_owned(),
                target,
                endpoint: endpoint(profile).to_owned(),
                epoch_profile: ijson(&profile["control"]["epoch_profile"]),
                continuation_id: Some("foreign".to_owned()),
                rendered_items: vec![text("user", "again")],
                tool_catalog: ijson(&json!([])),
                stream: true,
            });
            assert!(
                attempted.is_err(),
                "stateless dialect accepted continuation identity"
            );
        }
    }
    let deepseek = value["profiles"]
        .as_array()
        .expect("profiles")
        .iter()
        .find(|profile| profile["target"]["dialect_id"] == "deepseek_responses_v1")
        .expect("DeepSeek Responses");
    for field in ["request_bytes", "multiturn_request_bytes"] {
        let body: Value =
            serde_json::from_str(deepseek[field].as_str().expect("body")).expect("request JSON");
        assert!(body.get("previous_response_id").is_none());
        assert!(body.get("conversation").is_none());
        assert!(body.get("store").is_none());
    }

    for stream in [
        "data: {\"response\":{\"id\":\"r\",\"status\":\"completed\"},\"type\":\"response.done\"}\n\n",
        concat!(
            "data: {\"type\":\"response.reasoning_summary_text.done\"}\n\n",
            "data: {\"response\":{\"id\":\"r\",\"status\":\"completed\"},\"type\":\"response.completed\"}\n\n"
        ),
    ] {
        assert!(
            normalize_dialect_sse_stream(DialectId::DeepseekResponsesV1, stream.as_bytes()).is_ok(),
            "DeepSeek decoder rejected a structurally valid Responses stream"
        );
    }
    assert!(
        normalize_dialect_sse_stream(
            DialectId::DeepseekResponsesV1,
            b"data: {\"response\":{\"error\":{\"code\":\"x\"},\"id\":\"r\",\"status\":\"completed\"},\"type\":\"response.failed\"}\n\n",
        )
        .is_err(),
        "DeepSeek decoder accepted an inconsistent terminal status"
    );
    let terminal = normalize_dialect_response(
        DialectId::DeepseekResponsesV1,
        br#"{"id":"r","output":[{"summary":[{"text":"reason","type":"summary_text"}],"type":"reasoning"}],"status":"completed"}"#,
    )
    .expect("well-formed provider-native reasoning item");
    assert_eq!(
        terminal.sealed_fragments,
        json!([{"summary":[{"text":"reason","type":"summary_text"}],"type":"reasoning"}])
    );
    for block_type in ["thinking", "image", "document"] {
        let response = serde_json_canonicalizer::to_vec(&json!({
            "content":[{"text":"unproved","type":block_type}],
            "id":"m","stop_reason":"end_turn"
        }))
        .expect("Anthropic negative response");
        let terminal = normalize_dialect_response(DialectId::AnthropicMessagesV1, &response)
            .expect("well-formed provider-native Anthropic block");
        assert_eq!(
            terminal.sealed_fragments,
            json!([{"text":"unproved","type":block_type}]),
            "Anthropic decoder did not preserve {block_type}"
        );
    }
}

#[test]
fn provider_dialect_forward_compatible_events_preserve_native_replay() {
    let registry = corpus();
    let forward = forward_compatible_corpus();
    for case in forward["cases"]
        .as_array()
        .expect("forward-compatible cases")
    {
        let dialect: DialectId =
            serde_json::from_value(case["dialect"].clone()).expect("known dialect");
        let (_, terminal) = normalize_dialect_sse_stream(
            dialect,
            case["stream"].as_str().expect("stream bytes").as_bytes(),
        )
        .unwrap_or_else(|error| panic!("{} rejected: {error}", case["id"]));
        assert_eq!(
            terminal.sealed_fragments, case["sealed"],
            "{} did not retain its provider-native output",
            case["id"]
        );

        let profile = registry["profiles"]
            .as_array()
            .expect("profiles")
            .iter()
            .find(|profile| profile["target"]["dialect_id"] == case["dialect"])
            .expect("fixture profile");
        let target: ProviderTarget =
            serde_json::from_value(profile["target"].clone()).expect("target");
        let sealed = ijson(&json!({
            "adapter": dialect.as_str(),
            "fragments": terminal.sealed_fragments,
            "role": "sealed"
        }));
        let prepared = prepare_fixture(
            profile,
            target,
            ijson(&profile["control"]["epoch_profile"]),
            vec![sealed, text("user", "again")],
            ijson(&json!([])),
        )
        .unwrap_or_else(|error| panic!("{} replay rejected: {error}", case["id"]));
        let body: Value = serde_json::from_slice(&prepared.body).expect("request JSON");
        match dialect {
            DialectId::DeepseekResponsesV1 | DialectId::GoogleInteractionsV1 => {
                let input = body["input"].as_array().expect("native input array");
                let expected = case["sealed"].as_array().expect("sealed array");
                assert_eq!(&input[..expected.len()], expected.as_slice());
            }
            DialectId::AnthropicMessagesV1 => {
                assert_eq!(body.pointer("/messages/0/content"), Some(&case["sealed"]));
            }
            DialectId::GenericChatV1 => {
                assert!(
                    body["messages"]
                        .as_array()
                        .expect("chat messages")
                        .contains(&case["sealed"]),
                    "chat request did not replay its native assistant message"
                );
            }
            DialectId::GoogleGenerationV1 => {
                assert_eq!(body.pointer("/contents/0"), Some(&case["sealed"]));
            }
            other => panic!("unexpected forward-compatible fixture {other:?}"),
        }
    }
    assert!(
        normalize_dialect_sse_stream(
            DialectId::OpenaiResponsesV1,
            b"data: {\"future\":true}\n\ndata: {\"response\":{\"id\":\"r\",\"status\":\"completed\"},\"type\":\"response.completed\"}\n\n",
        )
        .is_err(),
        "an event without a discriminator is not structurally valid"
    );
    assert!(
        normalize_dialect_response(
            DialectId::DeepseekResponsesV1,
            br#"{"id":"r","output":[{"future":true}],"status":"completed"}"#,
        )
        .is_err(),
        "an output item without a discriminator is not structurally valid"
    );
    assert!(
        normalize_dialect_response(
            DialectId::AnthropicMessagesV1,
            br#"{"content":[{"future":true}],"id":"m","stop_reason":"end_turn"}"#,
        )
        .is_err(),
        "an Anthropic block without a discriminator is not structurally valid"
    );
}

#[test]
fn provider_dialect_gate_96_session_controls_to_wire() {
    let value = corpus();
    for fixture in value["profiles"].as_array().expect("profiles") {
        let target: ProviderTarget =
            serde_json::from_value(fixture["target"].clone()).expect("target");
        let provider = Provider {
            id: "fixture".to_owned(),
            name: None,
            adapter: target.protocol_family.clone(),
            dialect: target.dialect_id.clone(),
            endpoint_owner: target.route.endpoint_owner.clone(),
            gateway_translation: target.route.gateway_translation.clone(),
            evidence_revision: target.route.evidence_revision.clone(),
            endpoint: endpoint(fixture).to_owned(),
            credential_key: None,
            models: Vec::new(),
        };
        let model = Model {
            id: target.route.exact_sku.clone(),
            profile: target.model_profile_id.clone(),
            enabled: true,
            context_window_tokens: 100_000,
            compact_trigger_tokens: 80_000,
        };
        let resolved = resolve_profile(&provider, &model).expect("configured target");
        let dialect = resolved.dialect;
        let requested = fixture["control"]["session"]["reasoning_effort"]
            .as_str()
            .map(str::to_owned);
        let settings = SessionSettings {
            format: 1,
            revision: 1,
            provider: provider.id.clone(),
            model: model.id.clone(),
            reasoning_effort: requested,
        };
        let epoch = epoch_profile(&resolved, "system", Some(&settings))
            .expect("session control validated into epoch");
        assert_eq!(
            epoch.canonical_bytes().expect("epoch bytes"),
            serde_json_canonicalizer::to_vec(&fixture["control"]["epoch_profile"])
                .expect("fixture epoch bytes")
        );
        assert_eq!(
            fixture["control"]["profile_digest"]
                .as_str()
                .expect("profile digest"),
            format!(
                "{:x}",
                Sha256::digest(epoch.canonical_bytes().expect("epoch bytes"))
            )
        );
        let prepared = prepare(&PrepareInput {
            attempt_id: "session-control".to_owned(),
            target,
            endpoint: provider.endpoint.clone(),
            epoch_profile: epoch,
            continuation_id: None,
            rendered_items: vec![text("user", "hello")],
            tool_catalog: ijson(&json!([])),
            stream: true,
        })
        .expect("real provider projector accepts session-derived epoch");
        assert_eq!(
            prepared.request_digest,
            fixture["control"]["request_digest"]
                .as_str()
                .expect("request digest")
        );

        let levels = fixture["capabilities"]["reasoning"]["levels"]
            .as_array()
            .expect("reasoning levels");
        for level in levels {
            let effort = level.as_str().expect("effort string");
            let settings = SessionSettings {
                format: 1,
                revision: 2,
                provider: provider.id.clone(),
                model: model.id.clone(),
                reasoning_effort: Some(effort.to_owned()),
            };
            let epoch = epoch_profile(&resolved, "system", Some(&settings))
                .expect("proved reasoning level enters epoch");
            let request = prepare(&PrepareInput {
                attempt_id: format!("control-{effort}"),
                target: resolved.target.clone(),
                endpoint: provider.endpoint.clone(),
                epoch_profile: epoch,
                continuation_id: None,
                rendered_items: vec![text("user", "hello")],
                tool_catalog: ijson(&json!([])),
                stream: true,
            })
            .expect("proved reasoning level reaches projector");
            assert_reasoning_wire(dialect, resolved.thinking_wire(), effort, &request.body);
        }
        let unsupported = SessionSettings {
            format: 1,
            revision: 3,
            provider: provider.id.clone(),
            model: model.id.clone(),
            reasoning_effort: Some("unproved".to_owned()),
        };
        assert!(
            epoch_profile(&resolved, "system", Some(&unsupported)).is_err(),
            "unproved reasoning level entered an epoch"
        );
    }
}

#[test]
fn explicit_tool_choice_is_dialect_encoded_and_digest_bound() {
    use provider::{AdapterId, ToolChoice, prepare_with_tool_choice};
    for profile in corpus()["profiles"].as_array().unwrap() {
        let target: ProviderTarget = serde_json::from_value(profile["target"].clone()).unwrap();
        let adapter = target.dialect().unwrap().family();
        let mut input = PrepareInput {
            attempt_id: "tool-choice".into(),
            target,
            endpoint: endpoint(profile).into(),
            epoch_profile: ijson(&profile["control"]["epoch_profile"]),
            continuation_id: None,
            rendered_items: vec![text("user", "Use lookup")],
            tool_catalog: tool_catalog(),
            stream: true,
        };
        let ordinary = prepare(&input).unwrap();
        assert_eq!(ordinary, prepare_with_tool_choice(&input, None).unwrap());
        let mut digests = BTreeSet::new();
        for choice in [ToolChoice::Auto, ToolChoice::Required, ToolChoice::None] {
            let result = prepare_with_tool_choice(&input, Some(choice));
            let request = result.unwrap();
            let body: Value = serde_json::from_slice(&request.body).unwrap();
            let label = match choice {
                ToolChoice::Auto => "auto",
                ToolChoice::Required => "required",
                ToolChoice::None => "none",
            };
            match adapter {
                AdapterId::Responses | AdapterId::ChatCompletion => {
                    assert_eq!(body["tool_choice"], label)
                }
                AdapterId::Anthropic => assert_eq!(
                    body["tool_choice"]["type"],
                    if choice == ToolChoice::Required {
                        "any"
                    } else {
                        label
                    }
                ),
                AdapterId::GoogleGeneration => assert_eq!(
                    body["toolConfig"]["functionCallingConfig"]["mode"],
                    if choice == ToolChoice::Required {
                        "ANY".to_owned()
                    } else {
                        label.to_uppercase()
                    }
                ),
                AdapterId::GoogleInteractions => assert_eq!(
                    body["generation_config"]["tool_choice"],
                    if choice == ToolChoice::Required {
                        "any"
                    } else {
                        label
                    }
                ),
            }
            assert_ne!(request.request_digest, ordinary.request_digest);
            digests.insert(request.request_digest);
        }
        assert_eq!(digests.len(), 3);
        input.tool_catalog = ijson(&json!([]));
        assert!(prepare_with_tool_choice(&input, Some(ToolChoice::Required)).is_err());
    }
}

#[test]
fn deepseek_responses_ready_and_terminal_share_argument_repair() {
    for raw in [
        r#"{"failure_policy": continue, "program":"bash", "command":null}"#,
        r#"{"program":"bash","program":"sh"}"#,
    ] {
        let item = json!({"type":"function_call","id":"item-1","call_id":"call-1","name":"shell","arguments":raw});
        let prefix = [
            json!({"type":"response.output_item.added","output_index":0,"item":{"type":"function_call","id":"item-1","call_id":"call-1","name":"shell","arguments":""}}),
            json!({"type":"response.function_call_arguments.done","output_index":0,"arguments":raw}),
        ].into_iter().fold(String::new(), |mut sse, event| { sse.push_str(&format!("data: {event}\n\n")); sse });
        let mut decoder =
            provider::ProviderStreamDecoder::for_dialect(DialectId::DeepseekResponsesV1);
        let frames = decoder.push(prefix.as_bytes()).unwrap();
        let ready = frames
            .into_iter()
            .find_map(|frame| match frame {
                provider::ProviderFrame::ToolCallReady(call) => Some(call),
                _ => None,
            })
            .expect("call must be ready before terminal exists");
        let terminal_event = json!({"type":"response.completed","response":{"id":"r1","status":"completed","output":[item]}});
        decoder
            .push(format!("data: {terminal_event}\n\n").as_bytes())
            .unwrap();
        let (_, terminal) = decoder.finish().unwrap();
        assert_eq!(
            ready, terminal.tool_calls[0],
            "readiness and terminal must use the same dialect repair: {raw}"
        );
        if raw.contains("continue") {
            assert_eq!(ready.arguments["failure_policy"], "continue");
        } else {
            assert!(provider::invalid_arguments_detail(&ready.arguments).is_some());
        }
    }
}

/// A transport loss mid-stream keeps the native items the decoder completed:
/// the closed `reasoning` item (with its encrypted content) and the call whose
/// arguments completed, carrying the same resolved arguments the terminal
/// would, in output order. Nothing is reported before an item completes.
#[test]
fn deepseek_stream_decoder_reports_completed_items_for_a_lost_response() {
    let mut decoder = provider::ProviderStreamDecoder::for_dialect(DialectId::DeepseekResponsesV1);
    let sse = |event: Value| format!("data: {event}\n\n");
    decoder.push(sse(json!({"type":"response.output_item.added","output_index":0,"item":{"type":"reasoning","id":"rs-1","summary":[],"content":[],"status":"in_progress"}})).as_bytes()).unwrap();
    decoder.push(sse(json!({"type":"response.reasoning_text.delta","output_index":0,"content_index":0,"delta":"think"})).as_bytes()).unwrap();
    assert_eq!(
        decoder.completed_fragments(),
        None,
        "an open item is not a completed fragment"
    );
    let reasoning = json!({"type":"reasoning","id":"rs-1","summary":[],"content":[{"type":"reasoning_text","text":"think"}],"encrypted_content":"enc-1","status":"completed"});
    decoder
        .push(
            sse(json!({"type":"response.output_item.done","output_index":0,"item":reasoning}))
                .as_bytes(),
        )
        .unwrap();
    assert_eq!(decoder.completed_fragments(), Some(json!([reasoning])));
    decoder.push(sse(json!({"type":"response.output_item.added","output_index":1,"item":{"type":"function_call","id":"fc-1","call_id":"call-1","name":"shell","arguments":""}})).as_bytes()).unwrap();
    decoder.push(sse(json!({"type":"response.function_call_arguments.delta","output_index":1,"delta":"{\"command\":"})).as_bytes()).unwrap();
    assert_eq!(
        decoder.completed_fragments(),
        Some(json!([reasoning])),
        "a call with open arguments is not replayable"
    );
    decoder.push(sse(json!({"type":"response.function_call_arguments.delta","output_index":1,"delta":"\"ls\"}"})).as_bytes()).unwrap();
    let frames = decoder.push(sse(json!({"type":"response.function_call_arguments.done","output_index":1,"arguments":"{\"command\":\"ls\"}"})).as_bytes()).unwrap();
    let ready = frames
        .into_iter()
        .find_map(|frame| match frame {
            provider::ProviderFrame::ToolCallReady(call) => Some(call),
            _ => None,
        })
        .expect("the call is ready for eager dispatch");
    let partial = decoder.completed_fragments().expect("completed items");
    let items = partial.as_array().unwrap();
    assert_eq!(items[0], reasoning);
    assert_eq!(items[1]["type"], "function_call");
    assert_eq!(items[1]["call_id"], ready.call_id);
    assert_eq!(items[1]["name"], "shell");
    assert_eq!(
        items[1]["arguments"],
        serde_json_canonicalizer::to_string(&ready.arguments).unwrap()
    );
    assert_eq!(items.len(), 2);
}

#[test]
fn glm_exact_output_ceiling_preserves_max_reasoning_and_append_prefix() {
    let fixtures = corpus();
    let mut profile = fixtures["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["target"]["dialect_id"] == "glm_chat_v1")
        .unwrap()
        .clone();
    profile["target"]["model_profile_id"] = json!("glm_chat_v1:glm-5.3");
    profile["target"]["route"]["exact_sku"] = json!("glm-5.3");
    profile["control"]["epoch_profile"]["target"] = profile["target"].clone();
    profile["control"]["epoch_profile"]["controls"]["reasoning_effort"] = json!("max");
    let first: Value = serde_json::from_slice(&prepared(&profile, false).body).unwrap();
    let next: Value = serde_json::from_slice(&prepared(&profile, true).body).unwrap();
    for body in [&first, &next] {
        assert_eq!(body["max_tokens"], 131072);
        assert_eq!(body["reasoning_effort"], "max");
        assert_eq!(body["model"], "glm-5.3");
    }
    let prefix = first["messages"].as_array().unwrap();
    assert!(next["messages"].as_array().unwrap().starts_with(prefix));
}

#[test]
fn sol_pro_local_variant_renders_base_model_and_independent_reasoning_mode() {
    let fixtures = corpus();
    let template = fixtures["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["target"]["dialect_id"] == "openai_responses_v1")
        .unwrap();
    for (sku, pro) in [
        ("openai/gpt-5.6-sol", false),
        ("openai/gpt-5.6-sol@cloudflare-gpt-5.6-sol-pro", true),
    ] {
        for effort in [None, Some("medium"), Some("max")] {
            let mut profile = template.clone();
            profile["target"]["model_profile_id"] = json!("openai_responses_v1:openai/gpt-5.6-sol");
            profile["target"]["route"]["exact_sku"] = json!(sku);
            profile["control"]["epoch_profile"]["target"] = profile["target"].clone();
            let controls = profile["control"]["epoch_profile"]["controls"]
                .as_object_mut()
                .unwrap();
            controls.remove("reasoning_effort");
            if let Some(effort) = effort {
                controls.insert("reasoning_effort".into(), json!(effort));
            }
            for continued in [false, true] {
                let body: Value =
                    serde_json::from_slice(&prepared(&profile, continued).body).unwrap();
                assert_eq!(body["model"], "openai/gpt-5.6-sol");
                assert_eq!(
                    body["reasoning"]["mode"],
                    if pro { json!("pro") } else { Value::Null }
                );
                assert_eq!(body["reasoning"]["effort"], json!(effort));
            }
        }
    }
}

fn non_reasoning_profile(resolved: &ResolvedDialectProfile) -> bool {
    resolved.reasoning_efforts().is_empty()
        && resolved.default_reasoning_effort().is_none()
        && resolved.thinking_wire().is_none()
        && !resolved.pro_reasoning()
        && matches!(
            resolved.dialect.family(),
            AdapterId::Responses | AdapterId::ChatCompletion | AdapterId::Anthropic
        )
}

#[test]
fn reasoning_disabled_has_a_verified_off_switch_or_fails_closed() {
    let mut covered = BTreeSet::new();
    let mut non_reasoning = 0usize;
    for profile in corpus()["profiles"].as_array().expect("profiles") {
        let target: ProviderTarget =
            serde_json::from_value(profile["target"].clone()).expect("target");
        let resolved = validate_target(&target).expect("fixture target");
        let request = |controls: Value| {
            prepare(&PrepareInput {
                attempt_id: "reasoning-disabled".to_owned(),
                target: target.clone(),
                endpoint: endpoint(profile).to_owned(),
                epoch_profile: ijson(&json!({
                    "controls": controls,
                    "serializer_revision": resolved.serializer_revision,
                    "system": "system",
                    "target": resolved.target,
                })),
                continuation_id: None,
                rendered_items: vec![text("user", "hello")],
                tool_catalog: ijson(&json!([])),
                stream: false,
            })
        };
        let disabled = request(json!({"reasoning_disabled": true}));
        assert!(
            request(json!({"reasoning_disabled": true, "reasoning_effort": "high"})).is_err(),
            "disabled reasoning combined with an effort must be rejected"
        );
        assert!(request(json!({"reasoning_disabled": "yes"})).is_err());
        match resolved.dialect {
            DialectId::DeepseekResponsesV1 => {
                let body: Value =
                    serde_json::from_slice(&disabled.expect("prepared").body).unwrap();
                assert_eq!(body["reasoning"], json!({"effort": "none"}));
                covered.insert(resolved.dialect);
            }
            DialectId::DeepseekChatV1 | DialectId::DeepseekAnthropicV1 => {
                let body: Value =
                    serde_json::from_slice(&disabled.expect("prepared").body).unwrap();
                assert_eq!(body["thinking"], json!({"type": "disabled"}));
                assert!(body.get("reasoning_effort").is_none());
                assert!(body.get("output_config").is_none());
                covered.insert(resolved.dialect);
            }
            DialectId::GoogleGenerationV1 => {
                let body: Value =
                    serde_json::from_slice(&disabled.expect("prepared").body).unwrap();
                match resolved.thinking_wire() {
                    Some(ThinkingWire::GoogleBudget) => assert_eq!(
                        body["generationConfig"]["thinkingConfig"],
                        json!({"includeThoughts": false, "thinkingBudget": 0})
                    ),
                    Some(ThinkingWire::GoogleLevel) => assert_eq!(
                        body["generationConfig"]["thinkingConfig"],
                        json!({"includeThoughts": false, "thinkingLevel": "minimal"})
                    ),
                    other => panic!("unexpected Google thinking wire {other:?}"),
                }
            }
            _ if non_reasoning_profile(&resolved) => {
                let body: Value =
                    serde_json::from_slice(&disabled.expect("prepared").body).unwrap();
                assert!(body.get("reasoning").is_none());
                assert!(body.get("thinking").is_none());
                non_reasoning += 1;
            }
            _ => assert!(
                disabled.is_err(),
                "{} has no verified off switch",
                resolved.dialect.as_str()
            ),
        }
    }
    assert_eq!(
        covered.len(),
        3,
        "all three DeepSeek dialects are in the corpus"
    );
    assert!(non_reasoning > 0);
}

#[test]
fn title_output_cap_renders_on_deepseek_and_non_reasoning_profiles_and_fails_closed_elsewhere() {
    let mut covered = BTreeSet::new();
    let mut non_reasoning = 0usize;
    for profile in corpus()["profiles"].as_array().expect("profiles") {
        let target: ProviderTarget =
            serde_json::from_value(profile["target"].clone()).expect("target");
        let resolved = validate_target(&target).expect("fixture target");
        let request = |controls: Value| {
            prepare(&PrepareInput {
                attempt_id: "title-output-cap".to_owned(),
                target: target.clone(),
                endpoint: endpoint(profile).to_owned(),
                epoch_profile: ijson(&json!({
                    "controls": controls,
                    "serializer_revision": resolved.serializer_revision,
                    "system": "system",
                    "target": resolved.target,
                })),
                continuation_id: None,
                rendered_items: vec![text("user", "hello")],
                tool_catalog: ijson(&json!([])),
                stream: false,
            })
        };
        assert!(request(json!({"title_max_output_tokens": 0})).is_err());
        assert!(request(json!({"title_max_output_tokens": "64"})).is_err());
        let capped = request(json!({"title_max_output_tokens": 64, "reasoning_disabled": true}));
        match resolved.dialect {
            DialectId::DeepseekResponsesV1 => {
                let body: Value = serde_json::from_slice(&capped.expect("prepared").body).unwrap();
                assert_eq!(body["max_output_tokens"], json!(64));
                covered.insert(resolved.dialect);
            }
            DialectId::DeepseekChatV1 | DialectId::DeepseekAnthropicV1 => {
                let body: Value = serde_json::from_slice(&capped.expect("prepared").body).unwrap();
                assert_eq!(body["max_tokens"], json!(64));
                covered.insert(resolved.dialect);
            }
            DialectId::GoogleGenerationV1 => {
                let body: Value = serde_json::from_slice(&capped.expect("prepared").body).unwrap();
                assert_eq!(body["generationConfig"]["maxOutputTokens"], json!(64));
            }
            _ if non_reasoning_profile(&resolved) => {
                let body: Value = serde_json::from_slice(&capped.expect("prepared").body).unwrap();
                match resolved.dialect.family() {
                    AdapterId::Responses => assert_eq!(body["max_output_tokens"], json!(64)),
                    AdapterId::ChatCompletion | AdapterId::Anthropic => {
                        assert_eq!(body["max_tokens"], json!(64))
                    }
                    _ => unreachable!("checked by non_reasoning_profile"),
                }
                non_reasoning += 1;
            }
            _ => assert!(
                capped.is_err(),
                "{} accepted an unverified title output cap",
                resolved.dialect.as_str()
            ),
        }
    }
    assert_eq!(
        covered.len(),
        3,
        "all three DeepSeek dialects are in the corpus"
    );
    assert!(non_reasoning > 0);
}

#[test]
fn openai_responses_extended_terminals_refusals_and_cache_writes_normalize() {
    use provider::{
        AdapterId, FinishReason, ProviderStreamDecoder, normalize_response, normalize_sse_stream,
    };

    for (reason, expected_finish) in [
        ("turn_limit", FinishReason::Paused),
        ("pause_turn", FinishReason::Paused),
        ("content_filter", FinishReason::ContentFilter),
        ("max_output_tokens", FinishReason::Length),
        ("context_length_exceeded", FinishReason::ContextOverflow),
        (
            "model_context_window_exceeded",
            FinishReason::ContextOverflow,
        ),
    ] {
        let raw = serde_json_canonicalizer::to_vec(&json!({
            "id": "resp_inc",
            "status": "incomplete",
            "incomplete_details": {"reason": reason},
            "input_transformations": [{"type": "trim"}],
            "usage": {"input_tokens": 10, "output_tokens": 5, "input_tokens_details": {"cache_write_tokens": 7}}
        }))
        .unwrap();
        let terminal = normalize_response(AdapterId::Responses, &raw).unwrap();
        assert_eq!(terminal.finish_reason, expected_finish, "{reason}");
        assert_eq!(terminal.incomplete_reason.as_deref(), Some(reason));
        assert_eq!(
            terminal.input_transformations,
            Some(json!([{"type": "trim"}]))
        );
        assert_eq!(terminal.usage.unwrap().cache_write.as_deref(), Some("7"));

        let sse = format!(
            "data: {}\n\n",
            json!({
                "type": "response.incomplete",
                "response": {
                    "id": "resp_inc",
                    "status": "incomplete",
                    "incomplete_details": {"reason": reason},
                    "input_transformations": [{"type": "trim"}],
                    "usage": {"input_tokens": 10, "output_tokens": 5, "input_tokens_details": {"cache_write_tokens": 7}}
                }
            })
        );
        let (_, stream_terminal) =
            normalize_sse_stream(AdapterId::Responses, sse.as_bytes()).unwrap();
        assert_eq!(stream_terminal.finish_reason, expected_finish);
        assert_eq!(stream_terminal.incomplete_reason.as_deref(), Some(reason));
        assert_eq!(
            stream_terminal.input_transformations,
            Some(json!([{"type": "trim"}]))
        );
        assert_eq!(
            stream_terminal.usage.unwrap().cache_write.as_deref(),
            Some("7")
        );
    }

    let failed_raw = serde_json_canonicalizer::to_vec(&json!({
        "id": "resp_fail",
        "status": "failed",
        "error": {"code": "context_length_exceeded", "message": "too long"}
    }))
    .unwrap();
    let failed = normalize_response(AdapterId::Responses, &failed_raw).unwrap();
    assert_eq!(failed.finish_reason, FinishReason::ContextOverflow);
    assert_eq!(
        failed.provider_error.unwrap()["code"],
        "context_length_exceeded"
    );

    let refusal_raw = serde_json_canonicalizer::to_vec(&json!({
        "id": "resp_ref",
        "status": "completed",
        "output": [{"type": "message", "role": "assistant", "content": [{"type": "refusal", "refusal": "declined"}]}]
    }))
    .unwrap();
    let refusal = normalize_response(AdapterId::Responses, &refusal_raw).unwrap();
    assert_eq!(refusal.finish_reason, FinishReason::ContentFilter);
    assert!(refusal.content.is_empty());
    assert_eq!(
        refusal.stop_details,
        Some(json!({"refusal": "declined", "type": "refusal"}))
    );

    let refusal_sse = concat!(
        "data: {\"type\":\"response.output_item.added\",\"output_index\":0,\"item\":{\"type\":\"message\",\"role\":\"assistant\",\"content\":[]}}\n\n",
        "data: {\"type\":\"response.content_part.added\",\"output_index\":0,\"content_index\":0,\"part\":{\"type\":\"refusal\",\"refusal\":\"\"}}\n\n",
        "data: {\"type\":\"response.refusal.delta\",\"output_index\":0,\"content_index\":0,\"delta\":\"cannot comply\"}\n\n",
        "data: {\"type\":\"response.refusal.done\",\"output_index\":0,\"content_index\":0,\"refusal\":\"cannot comply\"}\n\n",
        "data: {\"type\":\"response.completed\",\"response\":{\"id\":\"resp_ref_s\",\"status\":\"completed\",\"output\":[{\"type\":\"message\",\"role\":\"assistant\",\"content\":[{\"type\":\"refusal\",\"refusal\":\"cannot comply\"}]}]}}\n\n"
    );
    let (_, stream_refusal) =
        normalize_sse_stream(AdapterId::Responses, refusal_sse.as_bytes()).unwrap();
    assert_eq!(stream_refusal.finish_reason, FinishReason::ContentFilter);
    assert!(stream_refusal.content.is_empty());
    assert_eq!(
        stream_refusal.stop_details,
        Some(json!({"refusal": "cannot comply", "type": "refusal"}))
    );

    let err_sse =
        "data: {\"type\":\"error\",\"error\":{\"code\":\"server_error\",\"message\":\"boom\"}}\n\n";
    let mut dec = ProviderStreamDecoder::new(AdapterId::Responses);
    dec.push(err_sse.as_bytes()).unwrap();
    let (_, err_terminal) = dec.finish().unwrap();
    assert_eq!(err_terminal.finish_reason, FinishReason::ProviderError);
    assert_eq!(err_terminal.provider_error.unwrap()["code"], "server_error");
}

#[test]
fn chat_multimodal_and_assistant_block_grouping_and_cf_gateways() {
    for (dialect, owner, translation, sku) in [
        (
            "openai_responses_v1",
            "cloudflare",
            "cloudflare-native-openai",
            "gpt-5",
        ),
        (
            "google_generation_v1",
            "cloudflare",
            "cloudflare-native-google",
            "gemini-4-argon",
        ),
        (
            "google_interactions_v1",
            "cloudflare",
            "cloudflare-native-google",
            "gemini-4-hydrogen",
        ),
    ] {
        let adapter = dialect.parse::<DialectId>().unwrap().family();
        let provider = Provider {
            id: format!("cf-{dialect}"),
            name: None,
            adapter: match adapter {
                provider::AdapterId::ChatCompletion => "chat_completions",
                provider::AdapterId::Anthropic => "anthropic_messages",
                _ => adapter.as_str(),
            }
            .to_owned(),
            dialect: dialect.to_owned(),
            endpoint_owner: owner.to_owned(),
            gateway_translation: translation.to_owned(),
            evidence_revision: "cf-v1".to_owned(),
            endpoint: "https://gateway.ai.cloudflare.test/v1/acct/gw".to_owned(),
            credential_key: Some("cf-key".to_owned()),
            models: vec![Model {
                id: sku.to_owned(),
                profile: format!("{dialect}:{sku}"),
                enabled: true,
                context_window_tokens: 128_000,
                compact_trigger_tokens: 100_000,
            }],
        };
        let resolved = resolve_profile(&provider, &provider.models[0]).unwrap();
        assert_eq!(resolved.credential_header, "cf-aig-authorization");
        assert_eq!(resolved.credential_prefix, "Bearer ");
    }

    let chat_provider = Provider {
        id: "ds-chat".to_owned(),
        name: None,
        adapter: "chat_completions".to_owned(),
        dialect: "deepseek_chat_v1".to_owned(),
        endpoint_owner: "deepseek".to_owned(),
        gateway_translation: "direct".to_owned(),
        evidence_revision: "ds-v1".to_owned(),
        endpoint: "https://api.deepseek.com".to_owned(),
        credential_key: Some("k".to_owned()),
        models: vec![Model {
            id: "deepseek-flash".to_owned(),
            profile: "deepseek_chat_v1:deepseek-flash".to_owned(),
            enabled: true,
            context_window_tokens: 128_000,
            compact_trigger_tokens: 100_000,
        }],
    };
    let resolved = resolve_profile(&chat_provider, &chat_provider.models[0]).unwrap();
    let epoch = epoch_profile(&resolved, "sys", None).unwrap();
    let prepared = prepare(&PrepareInput {
        attempt_id: "chat-group".to_owned(),
        target: resolved.target.clone(),
        endpoint: chat_provider.endpoint.clone(),
        epoch_profile: epoch,
        continuation_id: None,
        rendered_items: vec![
            ijson(&json!({"role":"user","content":[{"type":"text","text":"look:"},{"type":"file","mime":"image/png","data":"AA=="}]})),
            ijson(&json!({"role":"assistant","content":[{"type":"reasoning","text":"think"},{"type":"text","text":"say"},{"type":"tool_call","call_id":"c1","name":"lookup","arguments":{"q":"x"}}]})),
            ijson(&json!({"role":"tool","content":[{"type":"tool_result","call_id":"c1","result":"ok"}]})),
        ],
        tool_catalog: ijson(&json!([{"name":"lookup","description":"d","parameters":{"type":"object","properties":{"q":{"type":"string"}},"required":["q"]}}])),
        stream: false,
    })
    .unwrap();
    let body: Value = serde_json::from_slice(&prepared.body).unwrap();
    assert_eq!(body["messages"][1]["role"], "user");
    assert_eq!(body["messages"][1]["content"][1]["type"], "image_url");
    assert_eq!(body["messages"][2]["role"], "assistant");
    assert_eq!(body["messages"][2]["reasoning_content"], "think");
    assert_eq!(body["messages"][2]["content"], "say");
    assert_eq!(body["messages"][2]["tool_calls"][0]["id"], "c1");
}

#[test]
fn google_generation_and_interactions_wire_and_normalization_extensions() {
    use provider::{
        AdapterId, FinishReason, ProviderStreamDecoder, normalize_response, normalize_sse_stream,
        prepare_summary_request,
    };

    // Google Generation fileData camelCase + user adjacency merge
    let g_provider = Provider {
        id: "google".to_owned(),
        name: None,
        adapter: "google_generation".to_owned(),
        dialect: "google_generation_v1".to_owned(),
        endpoint_owner: "google".to_owned(),
        gateway_translation: "direct".to_owned(),
        evidence_revision: "g-v1".to_owned(),
        endpoint: "https://generativelanguage.googleapis.com/v1beta".to_owned(),
        credential_key: Some("k".to_owned()),
        models: vec![Model {
            id: "gemini-4-hydrogen".to_owned(),
            profile: "google_generation_v1:gemini-4-hydrogen".to_owned(),
            enabled: true,
            context_window_tokens: 1_000_000,
            compact_trigger_tokens: 800_000,
        }],
    };
    let resolved = resolve_profile(&g_provider, &g_provider.models[0]).unwrap();
    let settings = SessionSettings {
        format: 1,
        revision: 1,
        provider: g_provider.id.clone(),
        model: g_provider.models[0].id.clone(),
        reasoning_effort: Some("xhigh".to_owned()),
    };
    let epoch = epoch_profile(&resolved, "sys", Some(&settings)).unwrap();
    let prepared = prepare(&PrepareInput {
        attempt_id: "g4".to_owned(),
        target: resolved.target.clone(),
        endpoint: g_provider.endpoint.clone(),
        epoch_profile: epoch,
        continuation_id: None,
        rendered_items: vec![
            ijson(&json!({"role":"tool","content":[{"type":"tool_result","call_id":"c1","name":"lookup","result":"ok"}]})),
            ijson(&json!({"role":"user","content":[{"type":"file","mime":"image/png","uri":"https://files.example.test/1"},{"type":"text","text":"next"}]})),
        ],
        tool_catalog: ijson(&json!([])),
        stream: false,
    })
    .unwrap();
    let body: Value = serde_json::from_slice(&prepared.body).unwrap();
    assert_eq!(
        body["generationConfig"]["thinkingConfig"],
        json!({"includeThoughts":true,"thinkingLevel":"xhigh"})
    );
    assert_eq!(body["contents"].as_array().unwrap().len(), 1);
    assert!(
        body["contents"][0]["parts"][0]
            .get("functionResponse")
            .is_some()
    );
    assert_eq!(
        body["contents"][0]["parts"][1]["fileData"],
        json!({"fileUri":"https://files.example.test/1","mimeType":"image/png"})
    );
    assert_eq!(body["contents"][0]["parts"][2]["text"], "next");

    // Stream completed_fragments, trailing metadata chunk after finishReason, totalThoughtTokens
    let mut decoder = ProviderStreamDecoder::for_dialect(DialectId::GoogleGenerationV1);
    decoder
        .push(
            b"data: {\"responseId\":\"r1\",\"candidates\":[{\"content\":{\"parts\":[{\"functionCall\":{\"id\":\"c1\",\"name\":\"lookup\",\"args\":{\"q\":\"x\"}},\"thoughtSignature\":\"sig1\"}]}}]}\n\n",
        )
        .unwrap();
    let partial = decoder
        .completed_fragments()
        .expect("google partial fragments");
    assert_eq!(partial["parts"][0]["thoughtSignature"], "sig1");
    decoder.push(concat!(
        "data: {\"candidates\":[{\"finishReason\":\"STOP\"}]}\n\n",
        "data: {\"usageMetadata\":{\"promptTokenCount\":10,\"candidatesTokenCount\":4,\"totalThoughtTokens\":3}}\n\n",
    ).as_bytes()).unwrap();
    let (_, terminal) = decoder.finish().unwrap();
    assert_eq!(terminal.finish_reason, FinishReason::ToolCalls);
    assert_eq!(
        terminal.usage.unwrap().reasoning_tokens.as_deref(),
        Some("3")
    );

    // Gemini 2.5 omits optional functionCall.id in non-stream and SSE on GoogleGenerationV1;
    // explicit empty id and untyped AdapterId::GoogleGeneration parity still fail closed.
    let no_id_raw = serde_json_canonicalizer::to_vec(&json!({
        "candidates": [{
            "finishReason": "STOP",
            "content": {"role": "model", "parts": [{"functionCall": {"name": "lookup", "args": {"q": "21"}}}]}
        }]
    })).unwrap();
    let no_id_term = normalize_dialect_response(DialectId::GoogleGenerationV1, &no_id_raw).unwrap();
    assert_eq!(no_id_term.tool_calls[0].call_id, "gemini_call_0");
    assert_eq!(no_id_term.finish_reason, FinishReason::ToolCalls);

    let no_id_sse = "data: {\"candidates\":[{\"finishReason\":\"STOP\",\"content\":{\"role\":\"model\",\"parts\":[{\"functionCall\":{\"name\":\"lookup\",\"args\":{\"q\":\"21\"}}}]}}]}\n\n";
    let (_, no_id_stream) =
        normalize_dialect_sse_stream(DialectId::GoogleGenerationV1, no_id_sse.as_bytes()).unwrap();
    assert_eq!(no_id_stream.tool_calls[0].call_id, "gemini_call_0");
    assert_eq!(no_id_stream.finish_reason, FinishReason::ToolCalls);

    let empty_id_raw = serde_json_canonicalizer::to_vec(&json!({
        "candidates": [{
            "finishReason": "STOP",
            "content": {"role": "model", "parts": [{"functionCall": {"id": "", "name": "lookup", "args": {"q": "21"}}}]}
        }]
    })).unwrap();
    assert!(normalize_dialect_response(DialectId::GoogleGenerationV1, &empty_id_raw).is_err());

    // PromptFeedback empty candidates -> ContentFilter + stop_details
    let blocked = serde_json_canonicalizer::to_vec(&json!({
        "candidates": [],
        "promptFeedback": {"blockReason": "PROHIBITED_CONTENT"}
    }))
    .unwrap();
    let blocked_term = normalize_response(AdapterId::GoogleGeneration, &blocked).unwrap();
    assert_eq!(blocked_term.finish_reason, FinishReason::ContentFilter);
    assert_eq!(
        blocked_term.stop_details.unwrap()["blockReason"],
        "PROHIBITED_CONTENT"
    );

    // Gemini extended finishReasons
    for (reason, finish) in [
        ("MALFORMED_FUNCTION_CALL", FinishReason::ProviderError),
        ("UNEXPECTED_TOOL_CALL", FinishReason::ProviderError),
        ("TOO_MANY_TOOL_CALLS", FinishReason::ProviderError),
        ("OTHER", FinishReason::ProviderError),
        ("LANGUAGE", FinishReason::ProviderError),
        ("PROHIBITED_CONTENT", FinishReason::ContentFilter),
        ("SPII", FinishReason::ContentFilter),
        ("BLOCKLIST", FinishReason::ContentFilter),
        ("IMAGE_SAFETY", FinishReason::ContentFilter),
        ("MODEL_ARMOR", FinishReason::ContentFilter),
    ] {
        let raw = serde_json_canonicalizer::to_vec(&json!({
            "candidates": [{"finishReason": reason, "content": {"parts": []}}]
        }))
        .unwrap();
        assert_eq!(
            normalize_response(AdapterId::GoogleGeneration, &raw)
                .unwrap()
                .finish_reason,
            finish,
            "{reason}"
        );
    }

    // Interactions media + thought rendering + compaction_summary ToolChoice::Auto
    let gi_provider = Provider {
        id: "gi".to_owned(),
        name: None,
        adapter: "google_interactions".to_owned(),
        dialect: "google_interactions_v1".to_owned(),
        endpoint_owner: "google".to_owned(),
        gateway_translation: "direct".to_owned(),
        evidence_revision: "gi-v1".to_owned(),
        endpoint: "https://generativelanguage.googleapis.com/v1beta".to_owned(),
        credential_key: Some("k".to_owned()),
        models: vec![Model {
            id: "gemini-4-argon".to_owned(),
            profile: "google_interactions_v1:gemini-4-argon".to_owned(),
            enabled: true,
            context_window_tokens: 1_000_000,
            compact_trigger_tokens: 800_000,
        }],
    };
    let gi_resolved = resolve_profile(&gi_provider, &gi_provider.models[0]).unwrap();
    let gi_epoch = epoch_profile(&gi_resolved, "sys", None).unwrap();
    let gi_req = prepare(&PrepareInput {
        attempt_id: "gi4".to_owned(),
        target: gi_resolved.target.clone(),
        endpoint: gi_provider.endpoint.clone(),
        epoch_profile: gi_epoch,
        continuation_id: Some("int_0".to_owned()),
        rendered_items: vec![
            ijson(&json!({"role":"assistant","content":[{"type":"reasoning","text":"hmm"}]})),
            ijson(&json!({"role":"user","content":[{"type":"file","mime":"image/png","data":"AA=="},{"type":"file","mime":"application/pdf","uri":"https://files.example.test/doc.pdf"}]})),
        ],
        tool_catalog: ijson(&json!([])),
        stream: false,
    }).unwrap();
    let gi_body: Value = serde_json::from_slice(&gi_req.body).unwrap();
    assert_eq!(
        gi_body["input"][0],
        json!({"summary":[{"text":"hmm","type":"text"}],"type":"thought"})
    );
    assert_eq!(
        gi_body["input"][1],
        json!({"content":[{"data":"AA==","mime_type":"image/png","type":"image"}],"type":"user_input"})
    );
    assert_eq!(
        gi_body["input"][2],
        json!({"content":[{"mime_type":"application/pdf","type":"document","uri":"https://files.example.test/doc.pdf"}],"type":"user_input"})
    );

    // compaction_summary uses ToolChoice::Auto on Kimi/DeepSeek/GLM
    let ds_provider = Provider {
        id: "ds-ant".to_owned(),
        name: None,
        adapter: "anthropic_messages".to_owned(),
        dialect: "deepseek_anthropic_v1".to_owned(),
        endpoint_owner: "deepseek".to_owned(),
        gateway_translation: "direct".to_owned(),
        evidence_revision: "ds-v1".to_owned(),
        endpoint: "https://api.deepseek.com/anthropic/v1".to_owned(),
        credential_key: Some("k".to_owned()),
        models: vec![Model {
            id: "deepseek-flash".to_owned(),
            profile: "deepseek_anthropic_v1:deepseek-flash".to_owned(),
            enabled: true,
            context_window_tokens: 128_000,
            compact_trigger_tokens: 100_000,
        }],
    };
    let ds_resolved = resolve_profile(&ds_provider, &ds_provider.models[0]).unwrap();
    let summary_req = prepare_summary_request(
        &ds_provider.endpoint,
        &ds_resolved,
        "sys",
        "history",
        ijson(&json!([{"name":"emit","description":"d","parameters":{"type":"object","properties":{},"required":[]}}])),
        "sum-1".to_owned(),
    ).unwrap();
    let summary_body: Value = serde_json::from_slice(&summary_req.body).unwrap();
    assert_eq!(summary_body["tool_choice"], json!({"type":"auto"}));
    let _ = normalize_sse_stream;
}

fn google_provider(dialect: &str, sku: &str) -> (Provider, Model, ResolvedDialectProfile) {
    let adapter = if dialect == "google_interactions_v1" {
        "google_interactions"
    } else {
        "google_generation"
    };
    let provider = Provider {
        id: format!("test-{dialect}"),
        name: None,
        adapter: adapter.to_owned(),
        dialect: dialect.to_owned(),
        endpoint_owner: "google".to_owned(),
        gateway_translation: "direct".to_owned(),
        evidence_revision: "g-test-v1".to_owned(),
        endpoint: "https://generativelanguage.googleapis.com/v1beta".to_owned(),
        credential_key: None,
        models: Vec::new(),
    };
    let model = Model {
        id: sku.to_owned(),
        profile: format!("{dialect}:{sku}"),
        enabled: true,
        context_window_tokens: 1_000_000,
        compact_trigger_tokens: 800_000,
    };
    let resolved = resolve_profile(&provider, &model).expect("google profile");
    (provider, model, resolved)
}

#[test]
fn google_catalog_parity_and_unlisted_sku_fallback_183() {
    for dialect in ["google_generation_v1", "google_interactions_v1"] {
        let (_, _, neon) = google_provider(dialect, "gemini-4-neon");
        assert_eq!(neon.reasoning_efforts(), ["low", "medium", "high", "xhigh"]);
        assert_eq!(neon.default_reasoning_effort(), Some("high"));
        assert_eq!(neon.max_output_tokens(), Some(65536));
        assert_eq!(
            neon.thinking_wire(),
            (dialect == "google_generation_v1").then_some(ThinkingWire::GoogleLevel)
        );

        let (_, _, hydrogen) = google_provider(dialect, "gemini-4-hydrogen");
        assert_eq!(hydrogen.default_reasoning_effort(), Some("high"));
        assert_eq!(hydrogen.max_output_tokens(), Some(65536));

        let (_, _, lite35) = google_provider(dialect, "gemini-3.5-flash-lite");
        assert_eq!(
            lite35.reasoning_efforts(),
            ["minimal", "low", "medium", "high"]
        );
        assert_eq!(lite35.default_reasoning_effort(), Some("low"));

        for parity_sku in [
            "gemini-2.5-pro",
            "gemini-2.5-flash-lite",
            "gemini-2.5-flash",
            "gemini-3.1-pro-preview",
            "gemini-3.6-flash",
            "gemini-4-argon",
        ] {
            let (_, _, resolved) = google_provider(dialect, parity_sku);
            assert!(
                !resolved.reasoning_efforts().is_empty(),
                "{dialect}:{parity_sku} should advertise reasoning"
            );
        }
        if dialect == "google_interactions_v1" {
            let (_, _, lite25) = google_provider(dialect, "gemini-2.5-flash-lite");
            assert_eq!(lite25.reasoning_efforts(), ["high"]);
            assert_eq!(lite25.default_reasoning_effort(), Some("high"));
        }

        // Unlisted gemini-4*/3* safely inherit GoogleLevel (no minimal, no GoogleBudget).
        for unlisted in ["gemini-4-future", "gemini-3.9-pro"] {
            let (provider, _, resolved) = google_provider(dialect, unlisted);
            assert_eq!(resolved.reasoning_efforts(), ["low", "medium", "high"]);
            assert_eq!(resolved.default_reasoning_effort(), Some("medium"));
            assert_eq!(
                resolved.thinking_wire(),
                (dialect == "google_generation_v1").then_some(ThinkingWire::GoogleLevel)
            );
            let epoch = epoch_profile(&resolved, "sys", None).unwrap();
            let req = prepare(&PrepareInput {
                attempt_id: format!("unlisted-{unlisted}"),
                target: resolved.target.clone(),
                endpoint: provider.endpoint.clone(),
                epoch_profile: epoch,
                continuation_id: None,
                rendered_items: vec![text("user", "hello")],
                tool_catalog: ijson(&json!([])),
                stream: false,
            })
            .unwrap();
            let body: Value = serde_json::from_slice(&req.body).unwrap();
            if dialect == "google_generation_v1" {
                assert_eq!(
                    body["generationConfig"]["thinkingConfig"],
                    json!({"includeThoughts": true, "thinkingLevel": "medium"})
                );
            } else {
                assert_eq!(
                    body["generation_config"],
                    json!({"thinking_level": "medium", "thinking_summaries": "auto"})
                );
            }
        }
    }

    // Gemini 4 neon/hydrogen emit 65536 output ceiling on both dialects.
    for dialect in ["google_generation_v1", "google_interactions_v1"] {
        let (provider, _, neon) = google_provider(dialect, "gemini-4-neon");
        let epoch = epoch_profile(&neon, "sys", None).unwrap();
        let req = prepare(&PrepareInput {
            attempt_id: "neon-ceiling".to_owned(),
            target: neon.target.clone(),
            endpoint: provider.endpoint.clone(),
            epoch_profile: epoch,
            continuation_id: None,
            rendered_items: vec![text("user", "hello")],
            tool_catalog: ijson(&json!([])),
            stream: false,
        })
        .unwrap();
        let body: Value = serde_json::from_slice(&req.body).unwrap();
        if dialect == "google_generation_v1" {
            assert_eq!(body["generationConfig"]["maxOutputTokens"], json!(65536));
            assert_eq!(
                body["generationConfig"]["thinkingConfig"]["thinkingLevel"],
                "high"
            );
        } else {
            assert_eq!(body["generation_config"]["max_output_tokens"], json!(65536));
            assert_eq!(body["generation_config"]["thinking_level"], "high");
        }
    }

    // Unlisted gemini-2.5* inherits GoogleBudget on generation.
    let (provider, _, unlisted25) = google_provider("google_generation_v1", "gemini-2.5-custom");
    assert_eq!(unlisted25.thinking_wire(), Some(ThinkingWire::GoogleBudget));
    let epoch = epoch_profile(&unlisted25, "sys", None).unwrap();
    let req = prepare(&PrepareInput {
        attempt_id: "unlisted-25".to_owned(),
        target: unlisted25.target.clone(),
        endpoint: provider.endpoint.clone(),
        epoch_profile: epoch,
        continuation_id: None,
        rendered_items: vec![text("user", "hello")],
        tool_catalog: ijson(&json!([])),
        stream: false,
    })
    .unwrap();
    let body: Value = serde_json::from_slice(&req.body).unwrap();
    assert_eq!(
        body["generationConfig"]["thinkingConfig"],
        json!({"includeThoughts": true, "thinkingBudget": 2048})
    );

    // Unlisted non-2.5/3/4 SKU has thinking_wire == None and fails closed if reasoning_effort is requested.
    let (provider, _, legacy) = google_provider("google_generation_v1", "gemini-1.5-pro");
    assert_eq!(legacy.thinking_wire(), None);
    let bad_epoch = ijson(&json!({
        "controls": {"reasoning_effort": "medium"},
        "serializer_revision": legacy.serializer_revision,
        "system": "sys",
        "target": legacy.target,
    }));
    assert!(
        prepare(&PrepareInput {
            attempt_id: "fail-closed-none-wire".to_owned(),
            target: legacy.target.clone(),
            endpoint: provider.endpoint.clone(),
            epoch_profile: bad_epoch,
            continuation_id: None,
            rendered_items: vec![text("user", "hello")],
            tool_catalog: ijson(&json!([])),
            stream: false,
        })
        .is_err()
    );
}

#[test]
fn google_protocol_and_recovery_fixes_184() {
    use provider::{
        ContentBlock, FinishReason, HttpRuntime, ProviderCompletion, ProviderStreamDecoder,
        normalize_dialect_response, normalize_dialect_sse_stream,
    };
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;

    // 1. Non-streaming normalize_interactions parses top-level thought steps (summary & content)
    // and sealed_from_normalized emits {"summary":[{"text":...,"type":"text"}],"type":"thought"}.
    let raw_interaction = serde_json_canonicalizer::to_vec(&json!({
        "id": "int_thought_1",
        "object": "interaction",
        "status": "completed",
        "steps": [
            {"type": "thought", "summary": [{"type": "text", "text": "plan step"}], "signature": "sig_1"},
            {"type": "thought", "content": [{"type": "text", "text": "deep step"}]},
            {"type": "model_output", "content": [{"type": "text", "text": "done"}]}
        ]
    }))
    .unwrap();
    let term =
        normalize_dialect_response(DialectId::GoogleInteractionsV1, &raw_interaction).unwrap();
    assert_eq!(
        term.content,
        vec![
            ContentBlock::Reasoning("plan step".to_owned()),
            ContentBlock::Reasoning("deep step".to_owned()),
            ContentBlock::Text("done".to_owned()),
        ]
    );
    assert_eq!(term.finish_reason, FinishReason::Completed);

    // Trigger sealed_from_normalized fallback by streaming without terminal steps or delta steps.
    let sse_no_steps = concat!(
        "data: {\"event_type\":\"interaction.start\",\"interaction\":{\"id\":\"int_s\",\"status\":\"in_progress\"}}\n\n",
        "data: {\"event_type\":\"content.start\",\"index\":0,\"content\":{\"type\":\"thought\"}}\n\n",
        "data: {\"event_type\":\"content.delta\",\"index\":0,\"delta\":{\"type\":\"thought_summary\",\"content\":{\"type\":\"text\",\"text\":\"think\"}}}\n\n",
        "data: {\"event_type\":\"content.stop\",\"index\":0}\n\n",
        "data: {\"event_type\":\"content.start\",\"index\":1,\"content\":{\"type\":\"text\"}}\n\n",
        "data: {\"event_type\":\"content.delta\",\"index\":1,\"delta\":{\"type\":\"text\",\"text\":\"answer\"}}\n\n",
        "data: {\"event_type\":\"content.stop\",\"index\":1}\n\n",
        "data: {\"event_type\":\"interaction.complete\",\"interaction\":{\"id\":\"int_s\",\"status\":\"completed\"}}\n\n"
    );
    let (_, alias_term) =
        normalize_dialect_sse_stream(DialectId::GoogleInteractionsV1, sse_no_steps.as_bytes())
            .unwrap();
    assert_eq!(
        alias_term.content,
        vec![
            ContentBlock::Reasoning("think".to_owned()),
            ContentBlock::Text("answer".to_owned()),
        ]
    );
    assert_eq!(alias_term.finish_reason, FinishReason::Completed);
    assert_eq!(
        alias_term.sealed_fragments,
        json!([
            {"summary": [{"text": "think", "type": "text"}], "type": "thought"},
            {"content": [{"text": "answer", "type": "text"}], "type": "model_output"}
        ])
    );

    // Force sealed_from_normalized directly via interaction.complete with empty interaction_steps
    // after status_update + legacy or minimal stream.
    let sse_complete_only = concat!(
        "data: {\"event_type\":\"interaction.start\",\"interaction\":{\"id\":\"int_c\",\"status\":\"in_progress\"}}\n\n",
        "data: {\"event_type\":\"content.delta\",\"index\":0,\"delta\":{\"type\":\"thought_summary\",\"text\":\"sum\"}}\n\n",
        "data: {\"event_type\":\"interaction.complete\",\"interaction\":{\"id\":\"int_c\",\"status\":\"completed\",\"usage\":{\"total_input_tokens\":5,\"total_output_tokens\":2}}}\n\n"
    );
    let (_, complete_only_term) = normalize_dialect_sse_stream(
        DialectId::GoogleInteractionsV1,
        sse_complete_only.as_bytes(),
    )
    .unwrap();
    assert_eq!(
        complete_only_term.content,
        vec![ContentBlock::Reasoning("sum".to_owned())]
    );
    assert_eq!(
        complete_only_term
            .usage
            .as_ref()
            .unwrap()
            .input_tokens
            .as_deref(),
        Some("5")
    );

    // 2. completed_fragments for GoogleInteractions during partial stream.
    let mut decoder = ProviderStreamDecoder::for_dialect(DialectId::GoogleInteractionsV1);
    decoder
        .push(
            concat!(
                "data: {\"event_type\":\"interaction.start\",\"interaction\":{\"id\":\"int_p\",\"status\":\"in_progress\"}}\n\n",
                "data: {\"event_type\":\"content.start\",\"index\":0,\"content\":{\"type\":\"thought\"}}\n\n",
                "data: {\"event_type\":\"content.delta\",\"index\":0,\"delta\":{\"type\":\"thought_summary\",\"content\":{\"type\":\"text\",\"text\":\"hmm\"}}}\n\n"
            )
            .as_bytes(),
        )
        .unwrap();
    assert_eq!(
        decoder.completed_fragments(),
        None,
        "unstopped step must not be returned as partial_fragments"
    );
    decoder
        .push(
            concat!(
                "data: {\"event_type\":\"content.stop\",\"index\":0}\n\n",
                "data: {\"event_type\":\"content.start\",\"index\":1,\"content\":{\"type\":\"function_call\",\"id\":\"call-1\",\"name\":\"lookup\"}}\n\n",
                "data: {\"event_type\":\"content.delta\",\"index\":1,\"delta\":{\"type\":\"arguments_delta\",\"arguments\":\"{\\\"q\\\":\\\"x\\\"}\"}}\n\n",
                "data: {\"event_type\":\"content.stop\",\"index\":1}\n\n",
                "data: {\"event_type\":\"content.start\",\"index\":2,\"content\":{\"type\":\"text\"}}\n\n",
                "data: {\"event_type\":\"content.delta\",\"index\":2,\"delta\":{\"type\":\"text\",\"text\":\"in-flight\"}}\n\n"
            )
            .as_bytes(),
        )
        .unwrap();
    let partial = decoder
        .completed_fragments()
        .expect("completed Interactions steps");
    assert_eq!(
        partial,
        json!([
            {"summary": [{"text": "hmm", "type": "text"}], "type": "thought"},
            {"arguments": {"q": "x"}, "id": "call-1", "name": "lookup", "type": "function_call"}
        ])
    );

    // 3. failed / incomplete extraction in SSE and non-streaming.
    let failed_sse = "data: {\"event_type\":\"interaction.completed\",\"interaction\":{\"id\":\"int_f\",\"status\":\"failed\",\"error\":{\"code\":\"server_error\",\"message\":\"upstream failed\"}}}\n\n";
    let (_, failed_sse_term) =
        normalize_dialect_sse_stream(DialectId::GoogleInteractionsV1, failed_sse.as_bytes())
            .unwrap();
    assert_eq!(failed_sse_term.finish_reason, FinishReason::ProviderError);
    assert_eq!(
        failed_sse_term.provider_error,
        Some(json!({"code": "server_error", "message": "upstream failed"}))
    );

    let incomplete_raw = serde_json_canonicalizer::to_vec(&json!({
        "id": "int_inc",
        "object": "interaction",
        "status": "incomplete",
        "incomplete_details": {"reason": "max_output_tokens"},
        "steps": []
    }))
    .unwrap();
    let incomplete_term =
        normalize_dialect_response(DialectId::GoogleInteractionsV1, &incomplete_raw).unwrap();
    assert_eq!(incomplete_term.finish_reason, FinishReason::Length);
    assert_eq!(
        incomplete_term.incomplete_reason.as_deref(),
        Some("max_output_tokens")
    );

    let incomplete_tok_raw = serde_json_canonicalizer::to_vec(&json!({
        "id": "int_inc_tok",
        "object": "interaction",
        "status": "incomplete",
        "continuation_token": "tok_1",
        "steps": []
    }))
    .unwrap();
    let incomplete_tok_term =
        normalize_dialect_response(DialectId::GoogleInteractionsV1, &incomplete_tok_raw).unwrap();
    assert_eq!(incomplete_tok_term.finish_reason, FinishReason::Length);
    assert_eq!(
        incomplete_tok_term.incomplete_reason.as_deref(),
        Some("max_output_tokens")
    );

    let incomplete_bare_raw = serde_json_canonicalizer::to_vec(&json!({
        "id": "int_inc_bare",
        "object": "interaction",
        "status": "incomplete",
        "steps": []
    }))
    .unwrap();
    let incomplete_bare_term =
        normalize_dialect_response(DialectId::GoogleInteractionsV1, &incomplete_bare_raw).unwrap();
    assert_eq!(
        incomplete_bare_term.finish_reason,
        FinishReason::ProviderError
    );
    assert_eq!(incomplete_bare_term.incomplete_reason, None);

    // 4. Google HTTP 400 INVALID_ARGUMENT / Interactions invalid_request context overflow -> FinishReason::ContextOverflow via HttpRuntime.
    for (dialect, sku, body_json) in [
        (
            "google_generation_v1",
            "gemini-4-neon",
            json!({
                "error": {
                    "code": 400,
                    "message": "The input token count (1200000) exceeds the maximum number of tokens allowed (1048576).",
                    "status": "INVALID_ARGUMENT"
                }
            }),
        ),
        (
            "google_generation_v1",
            "gemini-4-neon",
            json!({
                "error": {
                    "code": 400,
                    "message": "Input token count exceeds limit.",
                    "status": "INVALID_ARGUMENT"
                }
            }),
        ),
        (
            "google_generation_v1",
            "gemini-4-neon",
            json!({
                "error": {
                    "code": 400,
                    "message": "Request exceeds the maximum context window.",
                    "status": "INVALID_ARGUMENT"
                }
            }),
        ),
        (
            "google_generation_v1",
            "gemini-4-neon",
            json!({
                "error": {
                    "code": 400,
                    "message": "Total token count exceeds the limit for this model.",
                    "status": "INVALID_ARGUMENT"
                }
            }),
        ),
        (
            "google_interactions_v1",
            "gemini-4-hydrogen",
            json!({
                "error": {
                    "code": "invalid_request",
                    "message": "The input token count (1200000) exceeds the maximum number of tokens allowed (1048576)."
                }
            }),
        ),
    ] {
        let body = serde_json_canonicalizer::to_vec(&body_json).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut req_buf = [0_u8; 4096];
            let _ = stream.read(&mut req_buf);
            let resp = format!(
                "HTTP/1.1 400 Bad Request\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                body.len()
            );
            stream.write_all(resp.as_bytes()).unwrap();
            stream.write_all(&body).unwrap();
        });
        let (provider, _, resolved) = google_provider(dialect, sku);
        let epoch = epoch_profile(&resolved, "sys", None).unwrap();
        let prepared = prepare(&PrepareInput {
            attempt_id: "overflow-400".to_owned(),
            target: resolved.target.clone(),
            endpoint: provider.endpoint.clone(),
            epoch_profile: epoch,
            continuation_id: None,
            rendered_items: vec![text("user", "too big")],
            tool_catalog: ijson(&json!([])),
            stream: false,
        })
        .unwrap();
        let completion = HttpRuntime::new()
            .unwrap()
            .send_dialect_with_frames_and_wall_transport(
                resolved.dialect,
                &prepared,
                Some(&format!("http://{addr}")),
                "test-key",
                &Arc::new(AtomicBool::new(false)),
                None,
                |_| Ok(()),
            )
            .unwrap();
        handle.join().unwrap();
        match completion {
            ProviderCompletion::Terminal(terminal) => {
                assert_eq!(
                    terminal.finish_reason,
                    FinishReason::ContextOverflow,
                    "{body_json}"
                );
                assert_eq!(terminal.http_status, Some(400));
            }
            other => panic!("expected ContextOverflow terminal, got {other:?}"),
        }
    }

    // 5. includeThoughts: true / thinking_summaries: "auto" emitted even when reasoning_effort is omitted.
    for dialect in ["google_generation_v1", "google_interactions_v1"] {
        let (provider, _, resolved) = google_provider(dialect, "gemini-4-neon");
        let omitted_epoch = ijson(&json!({
            "controls": {},
            "serializer_revision": resolved.serializer_revision,
            "system": "sys",
            "target": resolved.target,
        }));
        let req = prepare(&PrepareInput {
            attempt_id: "omitted-effort".to_owned(),
            target: resolved.target.clone(),
            endpoint: provider.endpoint.clone(),
            epoch_profile: omitted_epoch,
            continuation_id: None,
            rendered_items: vec![text("user", "hi")],
            tool_catalog: ijson(&json!([])),
            stream: false,
        })
        .unwrap();
        let body: Value = serde_json::from_slice(&req.body).unwrap();
        if dialect == "google_generation_v1" {
            assert_eq!(
                body["generationConfig"]["thinkingConfig"],
                json!({"includeThoughts": true})
            );
        } else {
            assert_eq!(
                body["generation_config"]["thinking_summaries"],
                json!("auto")
            );
            assert!(body["generation_config"].get("thinking_level").is_none());
        }
    }
}

#[test]
fn google_latest_features_multimodal_media_resolution_title_polling_and_tools_185() {
    use provider::{
        FinishReason, HttpRuntime, ProviderCompletion, ToolChoice, prepare_interaction_poll,
        prepare_with_tool_choice,
    };
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;

    // 1. Multimodal tool_result + media_resolution + built-in tools + structured output + empty system on Generation.
    let (g_provider, _, g_resolved) = google_provider("google_generation_v1", "gemini-4-neon");
    let g_epoch = ijson(&json!({
        "controls": {
            "code_execution": true,
            "google_search": true,
            "media_resolution": "medium",
            "reasoning_effort": "high",
            "response_json_schema": {
                "type": "object",
                "properties": {"answer": {"type": "string"}},
                "required": ["answer"]
            },
            "url_context": true
        },
        "serializer_revision": g_resolved.serializer_revision,
        "system": "",
        "target": g_resolved.target,
    }));
    let g_req = prepare(&PrepareInput {
        attempt_id: "g-185".to_owned(),
        target: g_resolved.target.clone(),
        endpoint: g_provider.endpoint.clone(),
        epoch_profile: g_epoch,
        continuation_id: None,
        rendered_items: vec![
            ijson(&json!({
                "role": "user",
                "content": [
                    {"type": "file", "mime": "image/png", "data": "AA==", "media_resolution": "high"}
                ]
            })),
            ijson(&json!({
                "role": "tool",
                "content": [
                    {
                        "type": "tool_result",
                        "call_id": "c1",
                        "name": "screenshot",
                        "result": {"ok": true},
                        "parts": [
                            {"type": "file", "mime": "image/png", "data": "BB==", "media_resolution": "low"}
                        ]
                    },
                    {
                        "type": "tool_result",
                        "call_id": "c2",
                        "name": "legacy_text",
                        "result": "plain"
                    }
                ]
            })),
        ],
        tool_catalog: ijson(&json!([])),
        stream: false,
    })
    .unwrap();
    let g_body: Value = serde_json::from_slice(&g_req.body).unwrap();
    assert!(
        g_body.get("systemInstruction").is_none(),
        "empty system omits systemInstruction"
    );
    assert_eq!(
        g_body["generationConfig"]["mediaResolution"],
        "MEDIA_RESOLUTION_MEDIUM"
    );
    assert_eq!(
        g_body["generationConfig"]["responseMimeType"],
        "application/json"
    );
    assert_eq!(
        g_body["generationConfig"]["responseJsonSchema"]["required"],
        json!(["answer"])
    );
    assert_eq!(
        g_body["tools"],
        json!([{"googleSearch": {}}, {"urlContext": {}}, {"codeExecution": {}}])
    );
    assert!(
        g_body.get("toolConfig").is_none(),
        "built-in tools alone omit toolConfig when no ToolChoice or functionDeclarations exist"
    );
    // Mixed functionDeclarations + google_search sets toolConfig.includeServerSideToolInvocations = true
    // and preserves functionCallingConfig when ToolChoice is supplied.
    let mixed_catalog = ijson(&json!([{
        "name": "ping",
        "description": "Ping",
        "strict": true,
        "parameters": {"type": "object", "properties": {}, "required": [], "additionalProperties": false}
    }]));
    let mixed_epoch = ijson(&json!({
        "controls": {"google_search": true, "reasoning_effort": "low"},
        "serializer_revision": g_resolved.serializer_revision,
        "system": "sys",
        "target": g_resolved.target,
    }));
    let mixed_input = PrepareInput {
        attempt_id: "g-185-mixed".to_owned(),
        target: g_resolved.target.clone(),
        endpoint: g_provider.endpoint.clone(),
        epoch_profile: mixed_epoch,
        continuation_id: None,
        rendered_items: vec![text("user", "hi")],
        tool_catalog: mixed_catalog,
        stream: false,
    };
    let mixed_no_choice = prepare(&mixed_input).unwrap();
    let mixed_no_choice_body: Value = serde_json::from_slice(&mixed_no_choice.body).unwrap();
    assert_eq!(
        mixed_no_choice_body["toolConfig"],
        json!({"includeServerSideToolInvocations": true})
    );
    let mixed_auto = prepare_with_tool_choice(&mixed_input, Some(ToolChoice::Auto)).unwrap();
    let mixed_auto_body: Value = serde_json::from_slice(&mixed_auto.body).unwrap();
    assert_eq!(
        mixed_auto_body["toolConfig"],
        json!({
            "functionCallingConfig": {"mode": "AUTO"},
            "includeServerSideToolInvocations": true
        })
    );
    // functionResponse parts are sorted ahead of user parts; check both tool_result parts and user image part.
    let parts = g_body["contents"][0]["parts"].as_array().unwrap();
    assert_eq!(
        parts[0]["functionResponse"],
        json!({
            "id": "c1",
            "name": "screenshot",
            "parts": [{
                "inlineData": {"data": "BB==", "mimeType": "image/png"},
                "mediaResolution": {"level": "MEDIA_RESOLUTION_LOW"}
            }],
            "response": {"ok": true}
        })
    );
    assert_eq!(
        parts[1]["functionResponse"],
        json!({
            "id": "c2",
            "name": "legacy_text",
            "response": {"result": "plain"}
        })
    );
    assert_eq!(
        parts[2],
        json!({
            "inlineData": {"data": "AA==", "mimeType": "image/png"},
            "mediaResolution": {"level": "MEDIA_RESOLUTION_HIGH"}
        })
    );

    // Invalid media_resolution fails closed on both file block and control.
    assert!(
        prepare(&PrepareInput {
            attempt_id: "bad-res-block".to_owned(),
            target: g_resolved.target.clone(),
            endpoint: g_provider.endpoint.clone(),
            epoch_profile: epoch_profile(&g_resolved, "sys", None).unwrap(),
            continuation_id: None,
            rendered_items: vec![block_item(
                json!({"type": "file", "mime": "image/png", "data": "AA==", "media_resolution": "ultra"}),
                "user",
            )],
            tool_catalog: ijson(&json!([])),
            stream: false,
        })
        .is_err()
    );
    assert!(
        prepare(&PrepareInput {
            attempt_id: "bad-res-control".to_owned(),
            target: g_resolved.target.clone(),
            endpoint: g_provider.endpoint.clone(),
            epoch_profile: ijson(&json!({
                "controls": {"media_resolution": "ultra"},
                "serializer_revision": g_resolved.serializer_revision,
                "system": "sys",
                "target": g_resolved.target,
            })),
            continuation_id: None,
            rendered_items: vec![text("user", "hi")],
            tool_catalog: ijson(&json!([])),
            stream: false,
        })
        .is_err()
    );

    // 2. Multimodal tool_result + media_resolution + background + built-in tools + structured output on Interactions.
    let (i_provider, _, i_resolved) = google_provider("google_interactions_v1", "gemini-4-neon");
    let i_epoch = ijson(&json!({
        "controls": {
            "background": true,
            "code_execution": true,
            "google_search": true,
            "media_resolution": "high",
            "reasoning_effort": "high",
            "response_json_schema": {
                "type": "object",
                "properties": {"ok": {"type": "boolean"}},
                "required": ["ok"]
            },
            "url_context": true
        },
        "serializer_revision": i_resolved.serializer_revision,
        "system": "sys",
        "target": i_resolved.target,
    }));
    let i_req = prepare(&PrepareInput {
        attempt_id: "i-185".to_owned(),
        target: i_resolved.target.clone(),
        endpoint: i_provider.endpoint.clone(),
        epoch_profile: i_epoch,
        continuation_id: Some("int_prev".to_owned()),
        rendered_items: vec![
            ijson(&json!({
                "role": "user",
                "content": [
                    {"type": "file", "mime": "application/pdf", "uri": "https://files.example.test/a.pdf", "media_resolution": "low"},
                    {"type": "file", "mime": "image/png", "data": "AA=="}
                ]
            })),
            ijson(&json!({
                "role": "tool",
                "content": [{
                    "type": "tool_result",
                    "call_id": "c1",
                    "name": "inspect",
                    "result": "checked",
                    "files": [
                        {"type": "file", "mime": "image/png", "data": "CC==", "media_resolution": "medium"},
                        {"type": "file", "mime": "image/png", "data": "DD=="}
                    ]
                }]
            })),
        ],
        tool_catalog: ijson(&json!([])),
        stream: false,
    })
    .unwrap();
    let i_body: Value = serde_json::from_slice(&i_req.body).unwrap();
    assert_eq!(i_body["background"], true);
    assert!(
        i_body["generation_config"]
            .get("media_resolution")
            .is_none(),
        "Interactions rejects generation_config.media_resolution; propagates to per-part resolution"
    );
    assert_eq!(
        i_body["response_format"],
        json!({
            "mime_type": "application/json",
            "schema": {"type": "object", "properties": {"ok": {"type": "boolean"}}, "required": ["ok"]},
            "type": "text"
        })
    );
    assert_eq!(
        i_body["tools"],
        json!([{"type": "google_search"}, {"type": "url_context"}, {"type": "code_execution"}])
    );
    assert_eq!(
        i_body["input"][0]["content"][0],
        json!({"mime_type": "application/pdf", "resolution": "low", "type": "document", "uri": "https://files.example.test/a.pdf"})
    );
    assert_eq!(
        i_body["input"][1]["content"][0],
        json!({"data": "AA==", "mime_type": "image/png", "resolution": "high", "type": "image"})
    );
    assert_eq!(
        i_body["input"][2],
        json!({
            "call_id": "c1",
            "name": "inspect",
            "result": [
                {"text": "\"checked\"", "type": "text"},
                {"data": "CC==", "mime_type": "image/png", "resolution": "medium", "type": "image"},
                {"data": "DD==", "mime_type": "image/png", "resolution": "high", "type": "image"}
            ],
            "type": "function_result"
        })
    );

    // 3. Automatic thread title eligibility & fail-closed matrix on Google models.
    for (dialect, sku, expected_thinking, cap_key) in [
        (
            "google_generation_v1",
            "gemini-2.5-flash",
            json!({"includeThoughts": false, "thinkingBudget": 0}),
            "maxOutputTokens",
        ),
        (
            "google_generation_v1",
            "gemini-2.5-flash-lite",
            json!({"includeThoughts": false, "thinkingBudget": 0}),
            "maxOutputTokens",
        ),
        (
            "google_generation_v1",
            "gemini-3.5-flash-lite",
            json!({"includeThoughts": false, "thinkingLevel": "minimal"}),
            "maxOutputTokens",
        ),
        (
            "google_generation_v1",
            "gemini-3.6-flash",
            json!({"includeThoughts": false, "thinkingLevel": "minimal"}),
            "maxOutputTokens",
        ),
        (
            "google_interactions_v1",
            "gemini-3.5-flash-lite",
            json!({"thinking_level": "minimal"}),
            "max_output_tokens",
        ),
        (
            "google_interactions_v1",
            "gemini-3.6-flash",
            json!({"thinking_level": "minimal"}),
            "max_output_tokens",
        ),
    ] {
        let (provider, _, resolved) = google_provider(dialect, sku);
        let epoch = ijson(&json!({
            "controls": {"reasoning_disabled": true, "title_max_output_tokens": 64},
            "serializer_revision": resolved.serializer_revision,
            "system": "title sys",
            "target": resolved.target,
        }));
        let req = prepare(&PrepareInput {
            attempt_id: format!("title-{dialect}-{sku}"),
            target: resolved.target.clone(),
            endpoint: provider.endpoint.clone(),
            epoch_profile: epoch,
            continuation_id: None,
            rendered_items: vec![text("user", "summarize")],
            tool_catalog: ijson(&json!([])),
            stream: false,
        })
        .unwrap();
        let body: Value = serde_json::from_slice(&req.body).unwrap();
        if dialect == "google_generation_v1" {
            assert_eq!(
                body["generationConfig"]["thinkingConfig"],
                expected_thinking
            );
            assert_eq!(body["generationConfig"][cap_key], 64);
        } else {
            assert_eq!(body["generation_config"]["thinking_level"], "minimal");
            assert_eq!(body["generation_config"][cap_key], 64);
        }
    }
    for (dialect, sku) in [
        ("google_generation_v1", "gemini-4-neon"),
        ("google_generation_v1", "gemini-4-hydrogen"),
        ("google_generation_v1", "gemini-3.8-flash"),
        ("google_generation_v1", "gemini-2.5-pro"),
        ("google_interactions_v1", "gemini-4-neon"),
        ("google_interactions_v1", "gemini-3.8-flash"),
        ("google_interactions_v1", "gemini-2.5-pro"),
    ] {
        let (provider, _, resolved) = google_provider(dialect, sku);
        for controls in [
            json!({"reasoning_disabled": true}),
            json!({"title_max_output_tokens": 64}),
        ] {
            let epoch = ijson(&json!({
                "controls": controls,
                "serializer_revision": resolved.serializer_revision,
                "system": "title sys",
                "target": resolved.target,
            }));
            assert!(
                prepare(&PrepareInput {
                    attempt_id: format!("title-reject-{dialect}-{sku}"),
                    target: resolved.target.clone(),
                    endpoint: provider.endpoint.clone(),
                    epoch_profile: epoch,
                    continuation_id: None,
                    rendered_items: vec![text("user", "summarize")],
                    tool_catalog: ijson(&json!([])),
                    stream: false,
                })
                .is_err(),
                "{dialect}:{sku} must fail closed for {controls}"
            );
        }
    }

    // 4. Interaction polling primitive (prepare_interaction_poll + HttpRuntime::poll_interaction_with_transport).
    assert!(prepare_interaction_poll(&g_resolved.target, &g_provider.endpoint, "int_1").is_err());
    assert!(prepare_interaction_poll(&i_resolved.target, &i_provider.endpoint, "../bad").is_err());
    let poll_req =
        prepare_interaction_poll(&i_resolved.target, &i_provider.endpoint, "int_bg_42").unwrap();
    assert_eq!(poll_req.method, "GET");
    assert_eq!(
        poll_req.url,
        "https://generativelanguage.googleapis.com/v1beta/interactions/int_bg_42"
    );
    assert!(poll_req.body.is_empty());

    for (resp_json, expected_finish) in [
        (
            json!({"id": "int_bg_42", "object": "interaction", "status": "in_progress"}),
            FinishReason::Paused,
        ),
        (
            json!({
                "id": "int_bg_42",
                "object": "interaction",
                "status": "completed",
                "steps": [{"type": "model_output", "content": [{"type": "text", "text": "ready"}]}]
            }),
            FinishReason::Completed,
        ),
    ] {
        let body = serde_json_canonicalizer::to_vec(&resp_json).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut req_buf = [0_u8; 4096];
            let n = stream.read(&mut req_buf).unwrap();
            let req_text = String::from_utf8_lossy(&req_buf[..n]).into_owned();
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                body.len()
            );
            stream.write_all(resp.as_bytes()).unwrap();
            stream.write_all(&body).unwrap();
            req_text
        });
        let completion = HttpRuntime::new()
            .unwrap()
            .poll_interaction_with_transport(
                &poll_req,
                Some(&format!("http://{addr}")),
                "secret-goog",
                &Arc::new(AtomicBool::new(false)),
                None,
            )
            .unwrap();
        let raw_http = handle.join().unwrap();
        assert!(raw_http.starts_with("GET /v1beta/interactions/int_bg_42 HTTP/1.1"));
        assert!(
            raw_http
                .to_ascii_lowercase()
                .contains("x-goog-api-key: secret-goog")
        );
        match completion {
            ProviderCompletion::Terminal(terminal) => {
                assert_eq!(terminal.finish_reason, expected_finish);
                assert_eq!(terminal.response_identity.as_deref(), Some("int_bg_42"));
            }
            other => panic!("unexpected poll completion: {other:?}"),
        }
    }
}

#[test]
fn google_ai_studio_audit_helium_errors_and_streaming_regressions() {
    use provider::{
        ContentBlock, FinishReason, HttpRuntime, ProviderCompletion, ProviderFrame,
        ProviderStreamDecoder, normalize_dialect_response, normalize_dialect_sse_stream,
        normalize_response, prepare_interaction_poll,
    };
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;

    // 1. Exact capability profiles for official `gemini-helium` and compatibility alias `gemini-4-helium`
    // across both `google_generation_v1` and `google_interactions_v1`, plus auto-title minimal off-switch.
    for dialect in ["google_generation_v1", "google_interactions_v1"] {
        for sku in ["gemini-helium", "gemini-4-helium"] {
            let (provider, _, resolved) = google_provider(dialect, sku);
            assert_eq!(
                resolved.reasoning_efforts(),
                ["minimal", "low", "medium", "high", "xhigh"]
            );
            assert_eq!(resolved.default_reasoning_effort(), Some("high"));
            assert_eq!(resolved.max_output_tokens(), Some(65536));
            assert_eq!(
                resolved.thinking_wire(),
                (dialect == "google_generation_v1").then_some(ThinkingWire::GoogleLevel)
            );
            for effort in ["minimal", "high", "xhigh"] {
                let settings = SessionSettings {
                    format: 1,
                    revision: 1,
                    provider: provider.id.clone(),
                    model: sku.to_owned(),
                    reasoning_effort: Some(effort.to_owned()),
                };
                let epoch = epoch_profile(&resolved, "sys", Some(&settings)).unwrap();
                let req = prepare(&PrepareInput {
                    attempt_id: format!("helium-{dialect}-{sku}-{effort}"),
                    target: resolved.target.clone(),
                    endpoint: provider.endpoint.clone(),
                    epoch_profile: epoch,
                    continuation_id: None,
                    rendered_items: vec![text("user", "hi")],
                    tool_catalog: ijson(&json!([])),
                    stream: false,
                })
                .unwrap();
                let body: Value = serde_json::from_slice(&req.body).unwrap();
                if dialect == "google_generation_v1" {
                    assert_eq!(body["generationConfig"]["maxOutputTokens"], json!(65536));
                    assert_eq!(
                        body["generationConfig"]["thinkingConfig"],
                        json!({"includeThoughts": true, "thinkingLevel": effort})
                    );
                } else {
                    assert_eq!(body["generation_config"]["max_output_tokens"], json!(65536));
                    assert_eq!(body["generation_config"]["thinking_level"], json!(effort));
                    assert_eq!(
                        body["generation_config"]["thinking_summaries"],
                        json!("auto")
                    );
                }
            }
            // Auto-title off-switch + 64-token ceiling clamps the 65536 catalog ceiling.
            let title_epoch = ijson(&json!({
                "controls": {"reasoning_disabled": true, "title_max_output_tokens": 64},
                "serializer_revision": resolved.serializer_revision,
                "system": "title sys",
                "target": resolved.target,
            }));
            let title_req = prepare(&PrepareInput {
                attempt_id: format!("helium-title-{dialect}-{sku}"),
                target: resolved.target.clone(),
                endpoint: provider.endpoint.clone(),
                epoch_profile: title_epoch,
                continuation_id: None,
                rendered_items: vec![text("user", "summarize")],
                tool_catalog: ijson(&json!([])),
                stream: false,
            })
            .unwrap();
            let title_body: Value = serde_json::from_slice(&title_req.body).unwrap();
            if dialect == "google_generation_v1" {
                assert_eq!(
                    title_body["generationConfig"]["thinkingConfig"],
                    json!({"includeThoughts": false, "thinkingLevel": "minimal"})
                );
                assert_eq!(title_body["generationConfig"]["maxOutputTokens"], json!(64));
            } else {
                assert_eq!(
                    title_body["generation_config"]["thinking_level"],
                    json!("minimal")
                );
                assert_eq!(
                    title_body["generation_config"]["max_output_tokens"],
                    json!(64)
                );
            }
        }
    }

    // 2. Direct Google AI Studio vs Cloudflare native Google auth header boundaries on both dialects.
    for (dialect, adapter) in [
        ("google_generation_v1", "google_generation"),
        ("google_interactions_v1", "google_interactions"),
    ] {
        for (owner, gateway, expected_header, expected_prefix) in [
            ("google", "direct", "x-goog-api-key", ""),
            (
                "cloudflare",
                "cloudflare-native-google",
                "cf-aig-authorization",
                "Bearer ",
            ),
            ("cloudflare", "direct", "x-goog-api-key", ""),
            ("other", "cloudflare-native-google", "x-goog-api-key", ""),
        ] {
            let provider = Provider {
                id: format!("route-{dialect}-{owner}-{gateway}"),
                name: None,
                adapter: adapter.to_owned(),
                dialect: dialect.to_owned(),
                endpoint_owner: owner.to_owned(),
                gateway_translation: gateway.to_owned(),
                evidence_revision: "audit-2026-12-31".to_owned(),
                endpoint: "https://generativelanguage.googleapis.com/v1beta".to_owned(),
                credential_key: Some("k".to_owned()),
                models: Vec::new(),
            };
            let model = Model {
                id: "gemini-helium".to_owned(),
                profile: format!("{dialect}:gemini-helium"),
                enabled: true,
                context_window_tokens: 1_048_576,
                compact_trigger_tokens: 900_000,
            };
            let resolved = resolve_profile(&provider, &model).unwrap();
            assert_eq!(resolved.credential_header, expected_header);
            assert_eq!(resolved.credential_prefix, expected_prefix);
            let epoch = epoch_profile(&resolved, "sys", None).unwrap();
            let req = prepare(&PrepareInput {
                attempt_id: "header-boundary".to_owned(),
                target: resolved.target.clone(),
                endpoint: provider.endpoint.clone(),
                epoch_profile: epoch,
                continuation_id: None,
                rendered_items: vec![text("user", "hi")],
                tool_catalog: ijson(&json!([])),
                stream: true,
            })
            .unwrap();
            assert_eq!(req.credential_header, expected_header);
            assert_eq!(req.credential_prefix, expected_prefix);
            if dialect == "google_interactions_v1" {
                let poll =
                    prepare_interaction_poll(&resolved.target, &provider.endpoint, "int_hdr_1")
                        .unwrap();
                assert_eq!(poll.credential_header, expected_header);
                assert_eq!(poll.credential_prefix, expected_prefix);
            }
        }
    }

    // 3. Google Generation HTTP 400 JSON-array error envelope (`[{"error": ...}]`) via HttpRuntime.
    for (body_json, expected_finish, expect_message) in [
        (
            json!([{
                "error": {
                    "code": 400,
                    "message": "The input token count (1200000) exceeds the maximum number of tokens allowed (1048576).",
                    "status": "INVALID_ARGUMENT"
                }
            }]),
            FinishReason::ContextOverflow,
            "exceeds the maximum number of tokens allowed",
        ),
        (
            json!([{
                "error": {
                    "code": 400,
                    "message": "API key not valid.",
                    "status": "INVALID_ARGUMENT"
                }
            }]),
            FinishReason::ProviderError,
            "API key not valid.",
        ),
    ] {
        let body = serde_json_canonicalizer::to_vec(&body_json).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut req_buf = [0_u8; 4096];
            let _ = stream.read(&mut req_buf);
            let resp = format!(
                "HTTP/1.1 400 Bad Request\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                body.len()
            );
            stream.write_all(resp.as_bytes()).unwrap();
            stream.write_all(&body).unwrap();
        });
        let (provider, _, resolved) = google_provider("google_generation_v1", "gemini-helium");
        let epoch = epoch_profile(&resolved, "sys", None).unwrap();
        let prepared = prepare(&PrepareInput {
            attempt_id: "gen-array-error-400".to_owned(),
            target: resolved.target.clone(),
            endpoint: provider.endpoint.clone(),
            epoch_profile: epoch,
            continuation_id: None,
            rendered_items: vec![text("user", "hi")],
            tool_catalog: ijson(&json!([])),
            stream: true,
        })
        .unwrap();
        let completion = HttpRuntime::new()
            .unwrap()
            .send_dialect_with_frames_and_wall_transport(
                resolved.dialect,
                &prepared,
                Some(&format!("http://{addr}")),
                "test-key",
                &Arc::new(AtomicBool::new(false)),
                None,
                |_| Ok(()),
            )
            .unwrap();
        handle.join().unwrap();
        match completion {
            ProviderCompletion::Terminal(terminal) => {
                assert_eq!(terminal.finish_reason, expected_finish);
                assert_eq!(terminal.http_status, Some(400));
                assert!(
                    terminal
                        .provider_error
                        .as_ref()
                        .and_then(|e| e.get("message"))
                        .and_then(Value::as_str)
                        .is_some_and(|m| m.contains(expect_message))
                );
            }
            other => panic!("expected Terminal for Google array error, got {other:?}"),
        }
    }

    // 4. Streaming `google_generation_v1` zero-arg `functionCall` (omitted `args`) defaults to `{}`.
    let zero_arg_sse = "data: {\"candidates\":[{\"content\":{\"role\":\"model\",\"parts\":[{\"functionCall\":{\"id\":\"c0\",\"name\":\"ping\"},\"thoughtSignature\":\"sig0\"}]},\"finishReason\":\"STOP\"}]}\n\n";
    let (frames, term) =
        normalize_dialect_sse_stream(DialectId::GoogleGenerationV1, zero_arg_sse.as_bytes())
            .unwrap();
    assert_eq!(term.finish_reason, FinishReason::ToolCalls);
    assert_eq!(term.tool_calls.len(), 1);
    assert_eq!(term.tool_calls[0].call_id, "c0");
    assert_eq!(term.tool_calls[0].name, "ping");
    assert_eq!(term.tool_calls[0].arguments, json!({}));
    assert!(frames.iter().any(|frame| matches!(
        frame,
        ProviderFrame::ToolCallReady(call) if call.call_id == "c0" && call.arguments == json!({})
    )));

    let zero_arg_no_id_sse = "data: {\"candidates\":[{\"content\":{\"role\":\"model\",\"parts\":[{\"functionCall\":{\"name\":\"ping\"}}]},\"finishReason\":\"STOP\"}]}\n\n";
    let (_, term_no_id) =
        normalize_dialect_sse_stream(DialectId::GoogleGenerationV1, zero_arg_no_id_sse.as_bytes())
            .unwrap();
    assert_eq!(term_no_id.tool_calls[0].call_id, "gemini_call_0");
    assert_eq!(term_no_id.tool_calls[0].arguments, json!({}));

    // 5. Additional official Gemini FinishReason values map to ProviderError.
    for reason in ["MISSING_THOUGHT_SIGNATURE", "NO_IMAGE", "IMAGE_OTHER"] {
        let raw = serde_json_canonicalizer::to_vec(&json!({
            "candidates": [{"finishReason": reason, "content": {"parts": []}}]
        }))
        .unwrap();
        assert_eq!(
            normalize_response(AdapterId::GoogleGeneration, &raw)
                .unwrap()
                .finish_reason,
            FinishReason::ProviderError,
            "{reason}"
        );
    }

    // 6. Interactions `status: "cancelled"` in non-streaming (no steps) and SSE.
    let cancelled_raw = serde_json_canonicalizer::to_vec(&json!({
        "id": "int_cancel_1",
        "object": "interaction",
        "status": "cancelled"
    }))
    .unwrap();
    let cancelled_term =
        normalize_dialect_response(DialectId::GoogleInteractionsV1, &cancelled_raw).unwrap();
    assert_eq!(cancelled_term.finish_reason, FinishReason::ProviderError);
    assert_eq!(
        cancelled_term.incomplete_reason.as_deref(),
        Some("cancelled")
    );
    let cancelled_sse = "data: {\"event_type\":\"interaction.completed\",\"interaction\":{\"id\":\"int_cancel_2\",\"status\":\"cancelled\"}}\n\n";
    let (_, cancelled_stream) =
        normalize_dialect_sse_stream(DialectId::GoogleInteractionsV1, cancelled_sse.as_bytes())
            .unwrap();
    assert_eq!(cancelled_stream.finish_reason, FinishReason::ProviderError);
    assert_eq!(
        cancelled_stream.incomplete_reason.as_deref(),
        Some("cancelled")
    );

    // 7. Interactions SSE deferred `function_call` identity in `content.delta`, empty `thought_summary`, and `arguments_delta` ToolDelta framing.
    let mut decoder = ProviderStreamDecoder::for_dialect(DialectId::GoogleInteractionsV1);
    let delta_frames = decoder
        .push(
            concat!(
                "data: {\"event_type\":\"interaction.start\",\"interaction\":{\"id\":\"int_delta_1\",\"status\":\"in_progress\"}}\n\n",
                "data: {\"event_type\":\"content.start\",\"index\":0,\"content\":{\"type\":\"thought\"}}\n\n",
                "data: {\"event_type\":\"content.delta\",\"index\":0,\"delta\":{\"type\":\"thought_summary\",\"content\":{\"type\":\"text\",\"text\":\"\"}}}\n\n",
                "data: {\"event_type\":\"content.delta\",\"index\":0,\"delta\":{\"type\":\"thought_summary\",\"content\":{\"type\":\"text\",\"text\":\"plan\"}}}\n\n",
                "data: {\"event_type\":\"content.stop\",\"index\":0}\n\n",
                "data: {\"event_type\":\"content.start\",\"index\":1,\"content\":{\"type\":\"function_call\"}}\n\n",
                "data: {\"event_type\":\"content.delta\",\"index\":1,\"delta\":{\"type\":\"function_call\",\"id\":\"call-d1\",\"name\":\"lookup\",\"arguments\":{\"q\":\"ok\"}}}\n\n",
                "data: {\"event_type\":\"content.stop\",\"index\":1}\n\n",
                "data: {\"event_type\":\"content.start\",\"index\":2,\"content\":{\"type\":\"function_call\",\"id\":\"call-d2\",\"name\":\"lookup\"}}\n\n",
                "data: {\"event_type\":\"content.delta\",\"index\":2,\"delta\":{\"type\":\"arguments_delta\",\"arguments\":\"\"}}\n\n",
                "data: {\"event_type\":\"content.delta\",\"index\":2,\"delta\":{\"type\":\"arguments_delta\",\"arguments\":\"{\\\"q\\\":\\\"stream\\\"}\"}}\n\n",
                "data: {\"event_type\":\"content.stop\",\"index\":2}\n\n"
            )
            .as_bytes(),
        )
        .unwrap();
    assert!(delta_frames.iter().any(|f| matches!(
        f,
        ProviderFrame::ToolCallReady(call) if call.call_id == "call-d1" && call.name == "lookup" && call.arguments == json!({"q": "ok"})
    )));
    assert!(delta_frames.iter().any(|f| matches!(
        f,
        ProviderFrame::ToolDelta { call_id, name, delta }
            if call_id == "call-d2" && name.as_deref() == Some("lookup") && delta == "{\"q\":\"stream\"}"
    )));
    let partial = decoder
        .completed_fragments()
        .expect("partial fragments with deferred id/name");
    assert_eq!(
        partial[1],
        json!({"arguments": {"q": "ok"}, "id": "call-d1", "name": "lookup", "type": "function_call"})
    );
    assert_eq!(
        partial[2],
        json!({"arguments": {"q": "stream"}, "id": "call-d2", "name": "lookup", "type": "function_call"})
    );
    decoder
        .push(
            b"data: {\"event_type\":\"interaction.complete\",\"interaction\":{\"id\":\"int_delta_1\",\"status\":\"requires_action\"}}\n\n",
        )
        .unwrap();
    let (_, delta_term) = decoder.finish().unwrap();
    assert_eq!(delta_term.finish_reason, FinishReason::ToolCalls);
    assert_eq!(
        delta_term.content,
        vec![ContentBlock::Reasoning("plan".to_owned())]
    );
    assert_eq!(delta_term.sealed_fragments[1], partial[1]);
    assert_eq!(delta_term.sealed_fragments[2], partial[2]);

    // 8. `provider::partial_fragment_call_ids` boundary across Google and non-Google dialects.
    use provider::partial_fragment_call_ids;
    use std::collections::BTreeSet;
    let id_set = |ids: &[&str]| ids.iter().map(|s| (*s).to_owned()).collect::<BTreeSet<_>>();

    assert_eq!(
        partial_fragment_call_ids(
            DialectId::GoogleGenerationV1,
            &json!({
                "role": "model",
                "parts": [
                    {"text": "thinking", "thought": true},
                    {"functionCall": {"name": "a"}},
                    {"text": "between"},
                    {"functionCall": {"id": "explicit", "name": "b"}},
                    {"functionCall": {"name": "c"}}
                ]
            })
        ),
        Some(id_set(&["gemini_call_0", "explicit", "gemini_call_2"]))
    );
    assert_eq!(
        partial_fragment_call_ids(
            DialectId::GoogleGenerationV1,
            &json!({
                "role": "model",
                "parts": [{"functionCall": {"id": "", "name": "bad"}}]
            })
        ),
        Some(id_set(&[]))
    );
    assert_eq!(
        partial_fragment_call_ids(DialectId::GoogleGenerationV1, &json!([])),
        None
    );
    let mut gen_partial_decoder = ProviderStreamDecoder::for_dialect(DialectId::GoogleGenerationV1);
    gen_partial_decoder
        .push(
            b"data: {\"candidates\":[{\"content\":{\"role\":\"model\",\"parts\":[{\"functionCall\":{\"name\":\"ping\"},\"thoughtSignature\":\"sig-p\"}]}}]}\n\n",
        )
        .unwrap();
    let gen_partial = gen_partial_decoder
        .completed_fragments()
        .expect("google generation partial with omitted id");
    assert_eq!(
        partial_fragment_call_ids(DialectId::GoogleGenerationV1, &gen_partial),
        Some(id_set(&["gemini_call_0"]))
    );

    assert_eq!(
        partial_fragment_call_ids(
            DialectId::GoogleInteractionsV1,
            &json!([
                {"type": "thought", "summary": [{"type": "text", "text": "hmm"}]},
                {"type": "model_output", "content": [{"type": "text", "text": "hi"}]},
                {"type": "function_result", "call_id": "ignored-result", "name": "x", "result": []},
                {"type": "function_call", "id": "", "name": "empty"},
                {"type": "function_call", "id": "ic-1", "name": "lookup", "arguments": {}}
            ])
        ),
        Some(id_set(&["ic-1"]))
    );
    assert_eq!(
        partial_fragment_call_ids(DialectId::GoogleInteractionsV1, &json!({"parts": []})),
        None
    );

    assert_eq!(
        partial_fragment_call_ids(
            DialectId::AnthropicMessagesV1,
            &json!([
                {"type": "thinking", "thinking": "t"},
                {"type": "text", "text": "hi"},
                {"type": "tool_use", "id": "tu-1", "name": "lookup", "input": {}}
            ])
        ),
        Some(id_set(&["tu-1"]))
    );
    assert_eq!(
        partial_fragment_call_ids(DialectId::AnthropicMessagesV1, &json!({"parts": []})),
        None
    );

    for resp_dialect in [DialectId::OpenaiResponsesV1, DialectId::DeepseekResponsesV1] {
        assert_eq!(
            partial_fragment_call_ids(
                resp_dialect,
                &json!([
                    {"type": "reasoning", "summary": []},
                    {"type": "message", "role": "assistant", "content": []},
                    {"type": "function_call", "call_id": "fc-1", "name": "lookup", "arguments": "{}"},
                    {"type": "tool_search_call", "call_id": "ts-1", "execution": "client"}
                ])
            ),
            Some(id_set(&["fc-1", "ts-1"]))
        );
        assert_eq!(partial_fragment_call_ids(resp_dialect, &json!({})), None);
    }

    // 9. Google Generation in-stream SSE error envelopes (object and single-element array)
    // and rejection of error frames arriving after finishReason.
    for payload in [
        json!({
            "error": {
                "code": 400,
                "message": "The input token count (1200000) exceeds the maximum number of tokens allowed (1048576).",
                "status": "INVALID_ARGUMENT"
            }
        }),
        json!([{
            "error": {
                "code": 400,
                "message": "The input token count (1200000) exceeds the maximum number of tokens allowed (1048576).",
                "status": "INVALID_ARGUMENT"
            }
        }]),
    ] {
        let sse = format!(
            "data: {}\n\n",
            serde_json_canonicalizer::to_string(&payload).unwrap()
        );
        let (_, term) =
            normalize_dialect_sse_stream(DialectId::GoogleGenerationV1, sse.as_bytes()).unwrap();
        assert_eq!(term.finish_reason, FinishReason::ContextOverflow);
        assert_eq!(
            term.provider_error
                .as_ref()
                .and_then(|e| e.get("status"))
                .and_then(Value::as_str),
            Some("INVALID_ARGUMENT")
        );
    }
    for payload in [
        json!({"error": {"code": 500, "message": "internal", "status": "INTERNAL"}}),
        json!([{"error": {"code": 500, "message": "internal", "status": "INTERNAL"}}]),
    ] {
        let sse = format!(
            "data: {}\n\n",
            serde_json_canonicalizer::to_string(&payload).unwrap()
        );
        let (_, term) =
            normalize_dialect_sse_stream(DialectId::GoogleGenerationV1, sse.as_bytes()).unwrap();
        assert_eq!(term.finish_reason, FinishReason::ProviderError);
        assert_eq!(
            term.provider_error
                .as_ref()
                .and_then(|e| e.get("message"))
                .and_then(Value::as_str),
            Some("internal")
        );
    }
    for trailing in [
        "data: {\"candidates\":[{\"finishReason\":\"STOP\",\"content\":{\"parts\":[{\"text\":\"ok\"}]}}]}\n\ndata: {\"error\":{\"code\":500,\"message\":\"late\"}}\n\n",
        "data: {\"candidates\":[{\"finishReason\":\"STOP\",\"content\":{\"parts\":[{\"text\":\"ok\"}]}}]}\n\ndata: [{\"error\":{\"code\":500,\"message\":\"late\"}}]\n\n",
    ] {
        let err = normalize_dialect_sse_stream(DialectId::GoogleGenerationV1, trailing.as_bytes())
            .expect_err("error after finishReason must fail");
        assert!(
            err.contains("provider data follows terminal"),
            "unexpected err: {err}"
        );
    }
}
