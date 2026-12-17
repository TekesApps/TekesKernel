use provider::{
    PrepareInput, ToolChoice, epoch_profile, prepare_with_tool_choice, resolve_profile,
};
use schema::IJsonValue;
use serde_json::{Value, json};

#[test]
#[ignore = "real Google credentials; scripts/run-live-google-schema.py --scenario thinking"]
fn google_thinking_tool_result_preserves_signature() {
    let directory = std::path::PathBuf::from(std::env::var("TEKES_SCHEMA_OUTPUT").unwrap());
    let provider: profile::Provider =
        serde_json::from_slice(&std::fs::read(directory.join("provider.json")).unwrap()).unwrap();
    assert_eq!(provider.dialect, "google_generation_v1");
    let model = provider.models.iter().find(|m| m.enabled).unwrap();
    let resolved = resolve_profile(&provider, model).unwrap();
    let settings = profile::SessionSettings {
        format: 1,
        revision: 1,
        provider: provider.id.clone(),
        model: model.id.clone(),
        reasoning_effort: Some("high".into()),
    };
    let ij = |v: Value| IJsonValue::parse(&serde_json_canonicalizer::to_vec(&v).unwrap()).unwrap();
    let key = std::env::var("TEKES_SCHEMA_KEY").unwrap();
    let capture = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let runtime = provider::HttpRuntime::new()
        .unwrap()
        .with_response_capture(capture.clone());
    let mut items = vec![ij(
        json!({"role":"user","content":[{"type":"text","text":"Use lookup to calculate 21 * 2."}]}),
    )];
    let catalog = ij(
        json!([{"name":"lookup","description":"Look up the exact answer to a question.","strict":true,"parameters":{"type":"object","properties":{"question":{"type":"string"}},"required":["question"],"additionalProperties":false}}]),
    );
    let mut receipt = json!({"status":"running","model":model.id,"rounds":[],"scope":"Production Google high-thinking, required lookup then sealed signature replay and final answer; raw reasoning usage retained."});
    let mut sealed = Value::Null;
    for round in 0..2 {
        let system = if round == 0 {
            "Call lookup exactly once. Do not answer in prose before the tool result."
        } else {
            "Return the lookup result as the final answer. Do not call another tool."
        };
        let request = prepare_with_tool_choice(
            &PrepareInput {
                attempt_id: format!("google-thinking-{round}"),
                target: resolved.target.clone(),
                endpoint: provider.endpoint.clone(),
                epoch_profile: epoch_profile(&resolved, system, Some(&settings)).unwrap(),
                continuation_id: None,
                stream: false,
                rendered_items: items.clone(),
                tool_catalog: if round == 0 {
                    catalog.clone()
                } else {
                    ij(json!([]))
                },
            },
            if round == 0 {
                Some(ToolChoice::Required)
            } else {
                None
            },
        )
        .unwrap();
        std::fs::write(
            directory.join(format!("round-{round}.request.json")),
            &request.body,
        )
        .unwrap();
        let body: Value = serde_json::from_slice(&request.body).unwrap();
        assert_eq!(
            body["generationConfig"]["thinkingConfig"]["includeThoughts"],
            true
        );
        if resolved.thinking_wire() == Some(provider::ThinkingWire::GoogleLevel) {
            assert_eq!(
                body["generationConfig"]["thinkingConfig"]["thinkingLevel"],
                "high"
            );
        } else {
            assert_eq!(
                body["generationConfig"]["thinkingConfig"]["thinkingBudget"],
                4096
            );
        }
        if round == 1 {
            let sealed_parts = sealed["parts"].as_array().unwrap();
            assert!(
                body["contents"].as_array().unwrap().iter().any(|entry| {
                    entry.get("role").and_then(Value::as_str) == Some("model")
                        && entry["parts"].as_array() == Some(sealed_parts)
                }),
                "signature carrier changed during replay"
            );
        }
        capture.lock().unwrap().clear();
        let completion = runtime.send_dialect_with_frames_and_wall_transport(
            provider::DialectId::GoogleGenerationV1,
            &request,
            None,
            &key,
            &std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            None,
            |_| Ok(()),
        );
        let raw = String::from_utf8_lossy(&capture.lock().unwrap()).replace(&key, "[REDACTED]");
        std::fs::write(directory.join(format!("round-{round}.response.json")), &raw).unwrap();
        let terminal = match completion {
            Ok(provider::ProviderCompletion::Terminal(t)) => t,
            other => panic!(
                "provider failed: {}",
                format!("{other:?}").replace(&key, "[REDACTED]")
            ),
        };
        assert!(terminal.http_status.is_none_or(|s| (200..300).contains(&s)));
        let raw_value: Value = serde_json::from_str(&raw).unwrap();
        receipt["rounds"].as_array_mut().unwrap().push(json!({"round":round,"request_digest":request.request_digest,"tool_count":terminal.tool_calls.len(),"final_answer":terminal.is_final_answer(),"usage":raw_value["usageMetadata"]}));
        std::fs::write(
            directory.join("receipt.json"),
            serde_json::to_vec_pretty(&receipt).unwrap(),
        )
        .unwrap();
        if round == 0 {
            assert!(!terminal.is_final_answer());
            assert_eq!(terminal.tool_calls.len(), 1);
            let call = &terminal.tool_calls[0];
            assert_eq!(call.name, "lookup");
            sealed = terminal.sealed_fragments.clone();
            assert!(sealed["parts"].as_array().unwrap().iter().any(|p| {
                p["thoughtSignature"]
                    .as_str()
                    .is_some_and(|s| !s.is_empty())
            }));
            let thought_tokens = raw_value["usageMetadata"]
                .get("thoughtsTokenCount")
                .or_else(|| raw_value["usageMetadata"].get("totalThoughtTokens"));
            assert!(thought_tokens.and_then(Value::as_u64).unwrap_or(0) > 0);
            assert_eq!(
                terminal.usage.as_ref().unwrap().reasoning_tokens.as_deref(),
                thought_tokens.map(ToString::to_string).as_deref()
            );
            items.push(ij(
                json!({"role":"sealed","adapter":"google_generation_v1","fragments":sealed}),
            ));
            items.push(ij(json!({"role":"tool","content":[{"type":"tool_result","call_id":call.call_id,"name":call.name,"result":"42"}]})));
            items.push(ij(json!({"role":"user","content":[{"type":"text","text":"Give the final numeric answer."}]})));
        } else {
            assert!(terminal.tool_calls.is_empty());
            assert!(terminal.is_final_answer());
            assert!(
                terminal
                    .content
                    .iter()
                    .any(|c| matches!(c,provider::ContentBlock::Text(t) if t.contains("42")))
            );
        }
    }
    receipt["status"] = json!("passed");
    std::fs::write(
        directory.join("receipt.json"),
        serde_json::to_vec_pretty(&receipt).unwrap(),
    )
    .unwrap();
}

#[test]
#[ignore = "real Google credentials; scripts/run-live-google-schema.py --scenario generation-features"]
fn google_generation_gemini4_latest_features_live() {
    let directory = std::path::PathBuf::from(std::env::var("TEKES_SCHEMA_OUTPUT").unwrap());
    let provider: profile::Provider =
        serde_json::from_slice(&std::fs::read(directory.join("provider.json")).unwrap()).unwrap();
    assert_eq!(provider.dialect, "google_generation_v1");
    let model = provider.models.iter().find(|m| m.enabled).unwrap();
    let resolved = resolve_profile(&provider, model).unwrap();
    let ij = |v: Value| IJsonValue::parse(&serde_json_canonicalizer::to_vec(&v).unwrap()).unwrap();
    let key = std::env::var("TEKES_SCHEMA_KEY").unwrap();
    let capture = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let runtime = provider::HttpRuntime::new()
        .unwrap()
        .with_response_capture(capture.clone());
    let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let png_1x1 = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8DwHwAFBQIAX8jx0gAAAABJRU5ErkJggg==";

    let highest_effort = if resolved
        .reasoning_efforts()
        .iter()
        .any(|level| level == "xhigh")
    {
        "xhigh"
    } else {
        "high"
    };
    let mut checks = Vec::new();
    let run_req = |name: &str, req: &provider::PreparedRequest| -> provider::ProviderTerminal {
        std::fs::write(directory.join(format!("{name}.request.json")), &req.body).unwrap();
        capture.lock().unwrap().clear();
        let completion = runtime.send_dialect_with_frames_and_wall_transport(
            provider::DialectId::GoogleGenerationV1,
            req,
            None,
            &key,
            &cancel,
            None,
            |_| Ok(()),
        );
        let raw = String::from_utf8_lossy(&capture.lock().unwrap()).replace(&key, "[REDACTED]");
        std::fs::write(directory.join(format!("{name}.response.json")), &raw).unwrap();
        match completion {
            Ok(provider::ProviderCompletion::Terminal(t)) => {
                assert!(
                    t.http_status.is_none_or(|s| (200..300).contains(&s)),
                    "{name} unexpected HTTP status {:?}",
                    t.http_status
                );
                t
            }
            other => panic!(
                "{name} failed: {}",
                format!("{other:?}").replace(&key, "[REDACTED]")
            ),
        }
    };

    // 1. Highest reasoning effort + includeThoughts + maxOutputTokens ceiling.
    let settings = profile::SessionSettings {
        format: 1,
        revision: 1,
        provider: provider.id.clone(),
        model: model.id.clone(),
        reasoning_effort: Some(highest_effort.into()),
    };
    let req1 = provider::prepare(&PrepareInput {
        attempt_id: "gen-live-1-effort".into(),
        target: resolved.target.clone(),
        endpoint: provider.endpoint.clone(),
        epoch_profile: epoch_profile(&resolved, "Reply concisely.", Some(&settings)).unwrap(),
        continuation_id: None,
        stream: false,
        rendered_items: vec![ij(json!({"role":"user","content":[{"type":"text","text":"What is 17 * 19? Reply with the number."}]}))],
        tool_catalog: ij(json!([])),
        }).unwrap();
    let body1: Value = serde_json::from_slice(&req1.body).unwrap();
    assert_eq!(
        body1["generationConfig"]["thinkingConfig"]["includeThoughts"],
        true
    );
    if resolved.thinking_wire() == Some(provider::ThinkingWire::GoogleLevel) {
        assert_eq!(
            body1["generationConfig"]["thinkingConfig"]["thinkingLevel"],
            highest_effort
        );
    }
    let term1 = run_req("gen-1-effort", &req1);
    assert!(term1.is_final_answer());
    checks.push(json!({"case":"highest_effort","effort":highest_effort,"reasoning_tokens":term1.usage.as_ref().and_then(|u| u.reasoning_tokens.clone())}));

    // 2. Omitted reasoning_effort still emits includeThoughts: true.
    let req2 = provider::prepare(&PrepareInput {
        attempt_id: "gen-live-2-omitted".into(),
        target: resolved.target.clone(),
        endpoint: provider.endpoint.clone(),
        epoch_profile: ij(json!({"controls":{},"serializer_revision":resolved.serializer_revision,"system":"Reply concisely.","target":resolved.target})),
        continuation_id: None,
        stream: false,
        rendered_items: vec![ij(json!({"role":"user","content":[{"type":"text","text":"What is 13 + 29?"}]}))],
        tool_catalog: ij(json!([])),
    }).unwrap();
    let body2: Value = serde_json::from_slice(&req2.body).unwrap();
    assert_eq!(
        body2["generationConfig"]["thinkingConfig"],
        json!({"includeThoughts": true})
    );
    let term2 = run_req("gen-2-omitted", &req2);
    assert!(term2.is_final_answer());
    checks.push(json!({"case":"omitted_effort","reasoning_tokens":term2.usage.as_ref().and_then(|u| u.reasoning_tokens.clone())}));

    // 3. Global + per-part media_resolution + response_json_schema.
    let req3 = provider::prepare(&PrepareInput {
        attempt_id: "gen-live-3-media-schema".into(),
        target: resolved.target.clone(),
        endpoint: provider.endpoint.clone(),
        epoch_profile: ij(json!({
            "controls": {
                "media_resolution": "low",
                "reasoning_effort": "low",
                "response_json_schema": {
                    "type": "object",
                    "properties": {"ok": {"type": "boolean"}},
                    "required": ["ok"]
                }
            },
            "serializer_revision": resolved.serializer_revision,
            "system": "Return JSON matching the schema.",
            "target": resolved.target
        })),
        continuation_id: None,
        stream: false,
        rendered_items: vec![ij(json!({"role":"user","content":[{"type":"text","text":"Confirm you see this image with ok=true."},{"type":"file","mime":"image/png","data":png_1x1,"media_resolution":"low"}]}))],
        tool_catalog: ij(json!([])),
    }).unwrap();
    let term3 = run_req("gen-3-media-schema", &req3);
    let text3 = term3
        .content
        .iter()
        .find_map(|b| match b {
            provider::ContentBlock::Text(t) => Some(t.as_str()),
            _ => None,
        })
        .expect("structured json text");
    let parsed3: Value = serde_json::from_str(text3).expect("valid json output");
    assert!(parsed3["ok"].is_boolean());
    checks.push(json!({"case":"media_resolution_and_json_schema","json":parsed3}));

    // 4. Mixed custom functionDeclarations + google_search + ToolChoice::Auto.
    let mixed_catalog = ij(
        json!([{"name":"ping","description":"Ping a target.","strict":true,"parameters":{"type":"object","properties":{"host":{"type":"string"}},"required":["host"],"additionalProperties":false}}]),
    );
    let req4 = prepare_with_tool_choice(
        &PrepareInput {
            attempt_id: "gen-live-4-mixed-tools".into(),
            target: resolved.target.clone(),
            endpoint: provider.endpoint.clone(),
            epoch_profile: ij(json!({"controls":{"google_search":true,"reasoning_effort":"low"},"serializer_revision":resolved.serializer_revision,"system":"Answer directly without calling ping.","target":resolved.target})),
            continuation_id: None,
            stream: false,
            rendered_items: vec![ij(json!({"role":"user","content":[{"type":"text","text":"Reply with just OK."}]}))],
            tool_catalog: mixed_catalog,
        },
        Some(ToolChoice::Auto),
    ).unwrap();
    let body4: Value = serde_json::from_slice(&req4.body).unwrap();
    assert_eq!(
        body4["toolConfig"]["includeServerSideToolInvocations"],
        true
    );
    assert_eq!(body4["toolConfig"]["functionCallingConfig"]["mode"], "AUTO");
    let term4 = run_req("gen-4-mixed-tools", &req4);
    assert!(!term4.content.is_empty() || !term4.tool_calls.is_empty());
    checks.push(json!({"case":"mixed_function_and_google_search","status":"passed"}));

    // 5. Required tool call -> sealed replay -> multimodal functionResponse.parts -> final answer.
    let snap_catalog = ij(
        json!([{"name":"capture_screen","description":"Capture a screenshot.","strict":true,"parameters":{"type":"object","properties":{},"required":[],"additionalProperties":false}}]),
    );
    let req5a = prepare_with_tool_choice(
        &PrepareInput {
            attempt_id: "gen-live-5a-tool".into(),
            target: resolved.target.clone(),
            endpoint: provider.endpoint.clone(),
            epoch_profile: ij(json!({"controls":{"reasoning_effort":"low"},"serializer_revision":resolved.serializer_revision,"system":"Call capture_screen once.","target":resolved.target})),
            continuation_id: None,
            stream: false,
            rendered_items: vec![ij(json!({"role":"user","content":[{"type":"text","text":"Take a screenshot."}]}))],
            tool_catalog: snap_catalog.clone(),
        },
        Some(ToolChoice::Required),
    ).unwrap();
    let term5a = run_req("gen-5a-tool", &req5a);
    let call5 = &term5a.tool_calls[0];
    let req5b = prepare_with_tool_choice(
        &PrepareInput {
            attempt_id: "gen-live-5b-multimodal-result".into(),
            target: resolved.target.clone(),
            endpoint: provider.endpoint.clone(),
            epoch_profile: ij(json!({"controls":{"reasoning_effort":"low"},"serializer_revision":resolved.serializer_revision,"system":"Confirm screenshot received and reply DONE.","target":resolved.target})),
            continuation_id: None,
            stream: false,
            rendered_items: vec![
                ij(json!({"role":"user","content":[{"type":"text","text":"Take a screenshot."}]})),
                ij(json!({"role":"sealed","adapter":"google_generation_v1","fragments":term5a.sealed_fragments})),
                ij(json!({"role":"tool","content":[{"type":"tool_result","call_id":call5.call_id,"name":call5.name,"result":{"status":"captured"},"parts":[{"type":"file","mime":"image/png","data":png_1x1,"media_resolution":"low"}]}]})),
            ],
            tool_catalog: ij(json!([])),
        },
        None,
    ).unwrap();
    let term5b = run_req("gen-5b-multimodal-result", &req5b);
    assert!(term5b.is_final_answer());
    checks.push(json!({"case":"multimodal_function_response_parts","status":"passed"}));

    // 6. Empty system omits systemInstruction.
    let req6 = provider::prepare(&PrepareInput {
        attempt_id: "gen-live-6-empty-system".into(),
        target: resolved.target.clone(),
        endpoint: provider.endpoint.clone(),
        epoch_profile: ij(json!({"controls":{"reasoning_effort":"low"},"serializer_revision":resolved.serializer_revision,"system":"","target":resolved.target})),
        continuation_id: None,
        stream: false,
        rendered_items: vec![ij(json!({"role":"user","content":[{"type":"text","text":"Reply OK."}]}))],
        tool_catalog: ij(json!([])),
    }).unwrap();
    let body6: Value = serde_json::from_slice(&req6.body).unwrap();
    assert!(body6.get("systemInstruction").is_none());
    let term6 = run_req("gen-6-empty-system", &req6);
    assert!(term6.is_final_answer());
    checks.push(json!({"case":"empty_system_omits_system_instruction","status":"passed"}));

    let receipt = json!({"status":"passed","dialect":"google_generation_v1","model":model.id,"checks":checks});
    std::fs::write(
        directory.join("receipt.json"),
        serde_json::to_vec_pretty(&receipt).unwrap(),
    )
    .unwrap();
}

#[test]
#[ignore = "real Google credentials; scripts/run-live-google-schema.py --scenario interactions-features"]
fn google_interactions_gemini4_latest_features_live() {
    let directory = std::path::PathBuf::from(std::env::var("TEKES_SCHEMA_OUTPUT").unwrap());
    let provider: profile::Provider =
        serde_json::from_slice(&std::fs::read(directory.join("provider.json")).unwrap()).unwrap();
    assert_eq!(provider.dialect, "google_interactions_v1");
    let model = provider.models.iter().find(|m| m.enabled).unwrap();
    let resolved = resolve_profile(&provider, model).unwrap();
    let ij = |v: Value| IJsonValue::parse(&serde_json_canonicalizer::to_vec(&v).unwrap()).unwrap();
    let key = std::env::var("TEKES_SCHEMA_KEY").unwrap();
    let capture = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let runtime = provider::HttpRuntime::new()
        .unwrap()
        .with_response_capture(capture.clone());
    let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let png_1x1 = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8DwHwAFBQIAX8jx0gAAAABJRU5ErkJggg==";

    let highest_effort = if resolved
        .reasoning_efforts()
        .iter()
        .any(|level| level == "xhigh")
    {
        "xhigh"
    } else {
        "high"
    };
    let mut checks = Vec::new();
    let run_req = |name: &str,
                   req: &provider::PreparedRequest,
                   capture_frames: bool|
     -> (Vec<provider::ProviderFrame>, provider::ProviderTerminal) {
        std::fs::write(directory.join(format!("{name}.request.json")), &req.body).unwrap();
        capture.lock().unwrap().clear();
        let mut frames = Vec::new();
        let completion = runtime.send_dialect_with_frames_and_wall_transport(
            provider::DialectId::GoogleInteractionsV1,
            req,
            None,
            &key,
            &cancel,
            None,
            |frame| {
                if capture_frames {
                    frames.push(frame);
                }
                Ok(())
            },
        );
        let raw = String::from_utf8_lossy(&capture.lock().unwrap()).replace(&key, "[REDACTED]");
        std::fs::write(directory.join(format!("{name}.response.txt")), &raw).unwrap();
        match completion {
            Ok(provider::ProviderCompletion::Terminal(t)) => {
                assert!(
                    t.http_status.is_none_or(|s| (200..300).contains(&s)),
                    "{name} unexpected HTTP status {:?}",
                    t.http_status
                );
                (frames, t)
            }
            other => panic!(
                "{name} failed: {}",
                format!("{other:?}").replace(&key, "[REDACTED]")
            ),
        }
    };

    // 1. Non-streaming with highest effort -> top-level thought step normalized + text.
    let req1 = provider::prepare(&PrepareInput {
        attempt_id: "int-live-1-nonstream".into(),
        target: resolved.target.clone(),
        endpoint: provider.endpoint.clone(),
        epoch_profile: ij(json!({"controls":{"reasoning_effort":highest_effort},"serializer_revision":resolved.serializer_revision,"system":"Reply concisely.","target":resolved.target})),
        continuation_id: None,
        stream: false,
        rendered_items: vec![ij(json!({"role":"user","content":[{"type":"text","text":"What is 19 * 23? Reply with the number."}]}))],
        tool_catalog: ij(json!([])),
    }).unwrap();
    let (_, term1) = run_req("int-1-nonstream", &req1, false);
    assert!(term1.is_final_answer());
    assert!(
        term1
            .content
            .iter()
            .any(|b| matches!(b, provider::ContentBlock::Reasoning(_)))
    );
    checks.push(json!({"case":"nonstream_thought_step","effort":highest_effort,"reasoning_tokens":term1.usage.as_ref().and_then(|u| u.reasoning_tokens.clone())}));

    // 2. Streaming SSE -> frames + Completed terminal + usage.
    let req2 = provider::prepare(&PrepareInput {
        attempt_id: "int-live-2-stream".into(),
        target: resolved.target.clone(),
        endpoint: provider.endpoint.clone(),
        epoch_profile: ij(json!({"controls":{"reasoning_effort":"low"},"serializer_revision":resolved.serializer_revision,"system":"Reply concisely.","target":resolved.target})),
        continuation_id: None,
        stream: true,
        rendered_items: vec![ij(json!({"role":"user","content":[{"type":"text","text":"Reply with just OK."}]}))],
        tool_catalog: ij(json!([])),
    }).unwrap();
    let (frames2, term2) = run_req("int-2-stream", &req2, true);
    assert!(term2.is_final_answer());
    assert!(
        frames2
            .iter()
            .any(|f| matches!(f, provider::ProviderFrame::TextDelta(_)))
    );
    checks.push(json!({"case":"stream_sse","frame_count":frames2.len()}));

    // 3. Omitted reasoning_effort emits thinking_summaries: "auto" without thinking_level.
    let req3 = provider::prepare(&PrepareInput {
        attempt_id: "int-live-3-omitted".into(),
        target: resolved.target.clone(),
        endpoint: provider.endpoint.clone(),
        epoch_profile: ij(json!({"controls":{},"serializer_revision":resolved.serializer_revision,"system":"Reply concisely.","target":resolved.target})),
        continuation_id: None,
        stream: false,
        rendered_items: vec![ij(json!({"role":"user","content":[{"type":"text","text":"What is 7 * 8?"}]}))],
        tool_catalog: ij(json!([])),
    }).unwrap();
    let body3: Value = serde_json::from_slice(&req3.body).unwrap();
    assert_eq!(body3["generation_config"]["thinking_summaries"], "auto");
    assert!(body3["generation_config"].get("thinking_level").is_none());
    let (_, term3) = run_req("int-3-omitted", &req3, false);
    assert!(term3.is_final_answer());
    checks.push(json!({"case":"omitted_effort_summaries","has_reasoning":term3.content.iter().any(|b| matches!(b, provider::ContentBlock::Reasoning(_)))}));

    // 4. Request-level media_resolution propagated to per-part resolution (no generation_config.media_resolution).
    let req4 = provider::prepare(&PrepareInput {
        attempt_id: "int-live-4-media-res".into(),
        target: resolved.target.clone(),
        endpoint: provider.endpoint.clone(),
        epoch_profile: ij(json!({"controls":{"media_resolution":"low","reasoning_effort":"low"},"serializer_revision":resolved.serializer_revision,"system":"Describe briefly.","target":resolved.target})),
        continuation_id: None,
        stream: false,
        rendered_items: vec![ij(json!({"role":"user","content":[{"type":"text","text":"Confirm you see this image."},{"type":"file","mime":"image/png","data":png_1x1}]}))],
        tool_catalog: ij(json!([])),
    }).unwrap();
    let body4: Value = serde_json::from_slice(&req4.body).unwrap();
    assert!(body4["generation_config"].get("media_resolution").is_none());
    assert_eq!(body4["input"][1]["content"][0]["resolution"], "low");
    let (_, term4) = run_req("int-4-media-res", &req4, false);
    assert!(term4.is_final_answer());
    checks.push(json!({"case":"media_resolution_per_part","status":"passed"}));

    // 5. response_json_schema -> response_format.
    let req5 = provider::prepare(&PrepareInput {
        attempt_id: "int-live-5-json-schema".into(),
        target: resolved.target.clone(),
        endpoint: provider.endpoint.clone(),
        epoch_profile: ij(json!({"controls":{"reasoning_effort":"low","response_json_schema":{"type":"object","properties":{"ok":{"type":"boolean"}},"required":["ok"]}},"serializer_revision":resolved.serializer_revision,"system":"Return JSON.","target":resolved.target})),
        continuation_id: None,
        stream: false,
        rendered_items: vec![ij(json!({"role":"user","content":[{"type":"text","text":"Return ok=true."}]}))],
        tool_catalog: ij(json!([])),
    }).unwrap();
    let (_, term5) = run_req("int-5-json-schema", &req5, false);
    let text5 = term5
        .content
        .iter()
        .find_map(|b| match b {
            provider::ContentBlock::Text(t) => Some(t.as_str()),
            _ => None,
        })
        .expect("structured json text");
    let parsed5: Value = serde_json::from_str(text5).expect("valid json output");
    assert!(parsed5["ok"].is_boolean());
    checks.push(json!({"case":"response_json_schema","json":parsed5}));

    // 6. Mixed function tool + google_search.
    let mixed_catalog = ij(
        json!([{"name":"ping","description":"Ping a target.","strict":true,"parameters":{"type":"object","properties":{"host":{"type":"string"}},"required":["host"],"additionalProperties":false}}]),
    );
    let req6 = provider::prepare(&PrepareInput {
        attempt_id: "int-live-6-mixed-tools".into(),
        target: resolved.target.clone(),
        endpoint: provider.endpoint.clone(),
        epoch_profile: ij(json!({"controls":{"google_search":true,"reasoning_effort":"low"},"serializer_revision":resolved.serializer_revision,"system":"Reply OK without calling ping.","target":resolved.target})),
        continuation_id: None,
        stream: false,
        rendered_items: vec![ij(json!({"role":"user","content":[{"type":"text","text":"Reply OK."}]}))],
        tool_catalog: mixed_catalog,
    }).unwrap();
    let (_, term6) = run_req("int-6-mixed-tools", &req6, false);
    assert!(!term6.content.is_empty() || !term6.tool_calls.is_empty());
    checks.push(json!({"case":"mixed_function_and_google_search","status":"passed"}));

    // 7. Required function_call -> previous_interaction_id + multimodal function_result.
    let snap_catalog = ij(
        json!([{"name":"capture_screen","description":"Capture a screenshot.","strict":true,"parameters":{"type":"object","properties":{},"required":[],"additionalProperties":false}}]),
    );
    let req7a = prepare_with_tool_choice(
        &PrepareInput {
            attempt_id: "int-live-7a-tool".into(),
            target: resolved.target.clone(),
            endpoint: provider.endpoint.clone(),
            epoch_profile: ij(json!({"controls":{"reasoning_effort":"low"},"serializer_revision":resolved.serializer_revision,"system":"Call capture_screen once.","target":resolved.target})),
            continuation_id: None,
            stream: false,
            rendered_items: vec![ij(json!({"role":"user","content":[{"type":"text","text":"Take a screenshot."}]}))],
            tool_catalog: snap_catalog.clone(),
        },
        Some(ToolChoice::Required),
    ).unwrap();
    let (_, term7a) = run_req("int-7a-tool", &req7a, false);
    let call7 = &term7a.tool_calls[0];
    let interaction_id = term7a.response_identity.clone().expect("interaction id");
    let req7b = provider::prepare(&PrepareInput {
        attempt_id: "int-live-7b-multimodal-result".into(),
        target: resolved.target.clone(),
        endpoint: provider.endpoint.clone(),
        epoch_profile: ij(json!({"controls":{"reasoning_effort":"low"},"serializer_revision":resolved.serializer_revision,"system":"Confirm screenshot received and reply DONE.","target":resolved.target})),
        continuation_id: Some(interaction_id),
        stream: false,
        rendered_items: vec![ij(json!({"role":"tool","content":[{"type":"tool_result","call_id":call7.call_id,"name":call7.name,"result":"captured","parts":[{"type":"file","mime":"image/png","data":png_1x1,"media_resolution":"low"}]}]}))],
        tool_catalog: snap_catalog,
    }).unwrap();
    let (_, term7b) = run_req("int-7b-multimodal-result", &req7b, false);
    assert!(term7b.is_final_answer());
    checks.push(json!({"case":"multimodal_function_result","status":"passed"}));

    // 8. background: true -> Paused + response_identity (and poll if direct google).
    let req8 = provider::prepare(&PrepareInput {
        attempt_id: "int-live-8-background".into(),
        target: resolved.target.clone(),
        endpoint: provider.endpoint.clone(),
        epoch_profile: ij(json!({"controls":{"background":true,"reasoning_effort":"low"},"serializer_revision":resolved.serializer_revision,"system":"Reply concisely.","target":resolved.target})),
        continuation_id: None,
        stream: false,
        rendered_items: vec![ij(json!({"role":"user","content":[{"type":"text","text":"Reply OK."}]}))],
        tool_catalog: ij(json!([])),
    }).unwrap();
    let (_, term8) = run_req("int-8-background", &req8, false);
    assert_eq!(term8.finish_reason, provider::FinishReason::Paused);
    let bg_id = term8
        .response_identity
        .clone()
        .expect("background interaction id");
    if provider.endpoint_owner == "google" {
        let poll_req =
            provider::prepare_interaction_poll(&resolved.target, &provider.endpoint, &bg_id)
                .unwrap();
        let mut settled = None;
        for _ in 0..10 {
            std::thread::sleep(std::time::Duration::from_secs(1));
            if let Ok(provider::ProviderCompletion::Terminal(t)) =
                runtime.poll_interaction(&poll_req, &key, &cancel)
                && t.finish_reason != provider::FinishReason::Paused
            {
                settled = Some(t);
                break;
            }
        }
        let settled = settled.expect("background poll should settle");
        assert_eq!(settled.finish_reason, provider::FinishReason::Completed);
    }
    checks.push(json!({"case":"background_pause","interaction_id":bg_id,"polled":provider.endpoint_owner == "google"}));

    let receipt = json!({"status":"passed","dialect":"google_interactions_v1","model":model.id,"checks":checks});
    std::fs::write(
        directory.join("receipt.json"),
        serde_json::to_vec_pretty(&receipt).unwrap(),
    )
    .unwrap();
}

#[test]
#[ignore = "real Google credentials; scripts/run-live-google-schema.py --scenario auto-title"]
fn google_auto_title_eligible_models_live() {
    let directory = std::path::PathBuf::from(std::env::var("TEKES_SCHEMA_OUTPUT").unwrap());
    let provider: profile::Provider =
        serde_json::from_slice(&std::fs::read(directory.join("provider.json")).unwrap()).unwrap();
    assert!(matches!(
        provider.dialect.as_str(),
        "google_generation_v1" | "google_interactions_v1"
    ));
    let ij = |v: Value| IJsonValue::parse(&serde_json_canonicalizer::to_vec(&v).unwrap()).unwrap();
    let key = std::env::var("TEKES_SCHEMA_KEY").unwrap();
    let runtime = provider::HttpRuntime::new().unwrap();
    let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let mut results = Vec::new();
    for model in provider.models.iter().filter(|m| m.enabled) {
        let resolved = resolve_profile(&provider, model).unwrap();
        let eligible = match (provider.dialect.as_str(), model.id.as_str()) {
            ("google_generation_v1", "gemini-2.5-flash" | "gemini-2.5-flash-lite") => true,
            (_, _id) if resolved.reasoning_efforts().iter().any(|l| l == "minimal") => true,
            _ => false,
        };
        let input = PrepareInput {
            attempt_id: format!("title-{}", model.id),
            target: resolved.target.clone(),
            endpoint: provider.endpoint.clone(),
            epoch_profile: ij(json!({
                "controls": {"reasoning_disabled": true, "title_max_output_tokens": 64},
                "serializer_revision": resolved.serializer_revision,
                "system": "Generate a concise 3-5 word title.",
                "target": resolved.target,
            })),
            continuation_id: None,
            stream: false,
            rendered_items: vec![ij(
                json!({"role":"user","content":[{"type":"text","text":"Fix bug in Gemini thinking config"}]}),
            )],
            tool_catalog: ij(json!([])),
        };
        if !eligible {
            assert!(
                provider::prepare(&input).is_err(),
                "{} must fail closed for automatic title",
                model.id
            );
            results.push(json!({"model":model.id,"eligible":false,"prepare":"failed_closed"}));
            continue;
        }
        let req = provider::prepare(&input).expect("eligible title model prepares");
        let completion = runtime.send_dialect_with_frames_and_wall_transport(
            resolved.dialect,
            &req,
            None,
            &key,
            &cancel,
            None,
            |_| Ok(()),
        );
        let term = match completion {
            Ok(provider::ProviderCompletion::Terminal(t)) => t,
            other => panic!(
                "title failed for {}: {}",
                model.id,
                format!("{other:?}").replace(&key, "[REDACTED]")
            ),
        };
        assert!(term.http_status.is_none_or(|s| (200..300).contains(&s)));
        let title_text = term
            .content
            .iter()
            .find_map(|b| match b {
                provider::ContentBlock::Text(t) if !t.trim().is_empty() => Some(t.clone()),
                _ => None,
            })
            .expect("non-empty title");
        results.push(json!({"model":model.id,"eligible":true,"title":title_text}));
    }
    let receipt = json!({"status":"passed","dialect":provider.dialect,"results":results});
    std::fs::write(
        directory.join("receipt.json"),
        serde_json::to_vec_pretty(&receipt).unwrap(),
    )
    .unwrap();
}

#[test]
#[ignore = "real Google credentials; scripts/run-live-google-schema.py"]
fn google_accepts_legacy_nullable_union_tool_schema() {
    let directory = std::path::PathBuf::from(std::env::var("TEKES_SCHEMA_OUTPUT").unwrap());
    let provider: profile::Provider =
        serde_json::from_slice(&std::fs::read(directory.join("provider.json")).unwrap()).unwrap();
    assert_eq!(provider.dialect, "google_generation_v1");
    assert!(
        provider.endpoint_owner == "google"
            || (provider.endpoint_owner == "cloudflare"
                && provider.gateway_translation == "cloudflare-native-google")
    );
    let model = provider.models.iter().find(|model| model.enabled).unwrap();
    let resolved = resolve_profile(&provider, model).unwrap();
    let ij = |v: Value| IJsonValue::parse(&serde_json_canonicalizer::to_vec(&v).unwrap()).unwrap();
    let prepared = prepare_with_tool_choice(&PrepareInput {
        attempt_id: "legacy-google-union".into(), target: resolved.target.clone(),
        endpoint: provider.endpoint.clone(),
        epoch_profile: epoch_profile(&resolved, "Answer directly and concisely.", None).unwrap(),
        continuation_id: None, stream: false,
        rendered_items: vec![ij(json!({"role":"user","content":[{"type":"text","text":"What is 21 * 2? Reply with just the number."}]}))],
        tool_catalog: ij(json!([{"name":"ask_user_questions","description":"Ask the user a preference question, optionally with preset options.","strict":true,
            "parameters":{"type":"object","properties":{"question":{"type":"string"},"options":{"type":["array","null"],"items":{"type":"string"}},"progress":{"type":"string"}},"required":["question","options","progress"],"additionalProperties":false}}])),
    }, Some(ToolChoice::Auto)).unwrap();
    std::fs::write(directory.join("request.json"), &prepared.body).unwrap();
    let body: Value = serde_json::from_slice(&prepared.body).unwrap();
    assert_eq!(
        body["tools"][0]["functionDeclarations"][0]["parametersJsonSchema"]["properties"]["options"]
            ["type"],
        json!(["array", "null"])
    );
    let key = std::env::var("TEKES_SCHEMA_KEY").unwrap();
    let capture = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let runtime = provider::HttpRuntime::new()
        .unwrap()
        .with_response_capture(capture.clone());
    let result = runtime.send_dialect_with_frames_and_wall_transport(
        provider::DialectId::GoogleGenerationV1,
        &prepared,
        None,
        &key,
        &std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
        None,
        |_| Ok(()),
    );
    let bytes = capture.lock().unwrap().clone();
    let raw = String::from_utf8_lossy(&bytes).replace(&key, "[REDACTED]");
    std::fs::write(directory.join("response.json"), raw).unwrap();
    let passed = matches!(&result, Ok(provider::ProviderCompletion::Terminal(t))
        if t.http_status.is_none_or(|status| (200..300).contains(&status))
            && (t.is_final_answer() || !t.tool_calls.is_empty()));
    let summary = match &result {
        Ok(provider::ProviderCompletion::Terminal(t)) => {
            json!({"finish_reason":format!("{:?}",t.finish_reason),"tool_count":t.tool_calls.len(),"final_answer":t.is_final_answer(),"http_status":t.http_status})
        }
        other => json!({"error":format!("{other:?}").replace(&key,"[REDACTED]")}),
    };
    let receipt = json!({"status":if passed {"passed"} else {"failed"},"model":model.id,
        "url":prepared.url,"request_digest":prepared.request_digest,
        "scope":"Legacy nullable union declaration acceptance and nonempty response, through production prepare and HTTP normalization. Kernel uses parametersJsonSchema rather than legacy scalar parameters sanitizer.",
        "result":summary});
    std::fs::write(
        directory.join("receipt.json"),
        serde_json::to_vec_pretty(&receipt).unwrap(),
    )
    .unwrap();
    assert!(passed, "inspect retained receipt and response");
}
