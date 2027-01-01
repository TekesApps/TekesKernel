use super::*;

/// Immutable identity of the deferred catalog this turn declares natively.
pub(crate) fn dynamic_catalog_revision(deferred: &[CatalogEntry]) -> String {
    let mut digest = Sha256::new();
    digest.update(b"tekes-native-deferred-catalog-v1\0");
    for entry in deferred {
        digest.update(entry.name.as_bytes());
        digest.update([0]);
        digest.update(entry.schema_digest.as_bytes());
        digest.update([0]);
    }
    format!("sha256-{:x}", digest.finalize())
}

/// This turn's durable successful `tool_search` offers, as native references.
/// Only names in the declared deferred catalog with the exact offered schema
/// digest are carried; unbound names and stale digests are dropped, never
/// promoted.
pub(crate) fn native_search_references(
    ledger: &LockedLedger,
    turn: u64,
    before_seq: u64,
    dialect: DialectId,
    deferred: &[CatalogEntry],
    catalog_revision: &str,
) -> Result<Vec<provider::DeferredToolReference>, Box<dyn std::error::Error>> {
    let projection = ledger.projection().ok_or("ledger projection missing")?;
    let mut epoch_adapters = std::collections::BTreeMap::<String, String>::new();
    let mut attempt_epoch = std::collections::BTreeMap::<String, String>::new();
    for event in &projection.events {
        if event.seq() >= before_seq {
            continue;
        }
        match event.kind() {
            EventKind::Epoch => {
                if let (Some(id), Some(adapter)) =
                    (event.string_field("id"), event.string_field("adapter"))
                {
                    epoch_adapters.insert(id.to_owned(), adapter.to_owned());
                }
            }
            EventKind::Attempt => {
                if let (Some(attempt), Some(epoch)) =
                    (event.string_field("attempt"), event.string_field("epoch"))
                {
                    attempt_epoch.insert(attempt.to_owned(), epoch.to_owned());
                }
            }
            _ => {}
        }
    }
    let searches = projection
        .events
        .iter()
        .filter(|event| {
            event.seq() < before_seq
                && event.turn() == Some(turn)
                && *event.kind() == EventKind::ToolCall
                && event.string_field("name") == Some("tool_search")
                && event
                    .string_field("attempt")
                    .and_then(|attempt| attempt_epoch.get(attempt))
                    .and_then(|epoch| epoch_adapters.get(epoch))
                    .is_some_and(|adapter| adapter == dialect.as_str())
        })
        .filter_map(|event| event.string_field("call").map(str::to_owned))
        .collect::<Vec<_>>();
    let mut references = Vec::new();
    let mut seen = BTreeSet::new();
    for call in &searches {
        let Some(result) = projection.events.iter().find(|event| {
            event.seq() < before_seq
                && *event.kind() == EventKind::ToolResult
                && event.string_field("call") == Some(call.as_str())
        }) else {
            continue;
        };
        let raw = serde_json::to_value(result.raw())?;
        if raw.get("outcome").and_then(Value::as_str) != Some("ok") {
            continue;
        }
        let Some(content) = raw.get("content") else {
            continue;
        };
        let content = materialize_json(ledger, content)?;
        for block in content.as_array().into_iter().flatten() {
            let Some(text) = block.get("text").and_then(Value::as_str) else {
                continue;
            };
            let Ok(offer) = serde_json::from_str::<Value>(text) else {
                continue;
            };
            for item in offer
                .get("items")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let (Some(name), Some(digest)) = (
                    item.get("name").and_then(Value::as_str),
                    item.get("schema_digest").and_then(Value::as_str),
                ) else {
                    continue;
                };
                let bound = deferred
                    .iter()
                    .any(|entry| entry.name == name && entry.schema_digest == digest);
                if bound && seen.insert((call.clone(), name.to_owned())) {
                    references.push(provider::DeferredToolReference {
                        tool_name: name.to_owned(),
                        schema_digest: digest.to_owned(),
                        catalog_revision: catalog_revision.to_owned(),
                        source_search_call_id: call.clone(),
                    });
                }
            }
        }
    }
    Ok(references)
}

#[cfg(test)]
pub(crate) fn project_provider_context(
    ledger: &LockedLedger,
    epoch_id: &str,
    dialect: DialectId,
    turn: u64,
) -> Result<ProviderContext, Box<dyn std::error::Error>> {
    project_provider_context_mode(ledger, epoch_id, dialect, turn, false)
}

/// `stateless` forces full-prefix replay without a server continuation id.
pub(crate) fn project_provider_context_mode(
    ledger: &LockedLedger,
    epoch_id: &str,
    dialect: DialectId,
    turn: u64,
    stateless: bool,
) -> Result<ProviderContext, Box<dyn std::error::Error>> {
    let projection = ledger.projection().ok_or("ledger projection missing")?;
    let mut epoch_adapters = std::collections::BTreeMap::<String, (u64, String)>::new();
    let mut attempt_epoch = std::collections::BTreeMap::<String, String>::new();
    let mut attempt_admits = std::collections::BTreeMap::<String, Vec<u64>>::new();
    let mut attempt_tool_calls = std::collections::BTreeMap::<String, Vec<usize>>::new();
    let mut settled_outputs = std::collections::BTreeSet::<String>::new();
    // Attempts whose response was lost in transport after eager dispatch and
    // whose recoverable `error` seals the completed native items: the carrier
    // stands in for the output as the model-visible assistant turn.
    let mut partial_carriers = std::collections::BTreeSet::<String>::new();
    // Where an attempt's assistant carrier (output or partial) renders; a
    // result of a call dispatched before that carrier renders right after it.
    let mut output_positions = std::collections::BTreeMap::<String, u64>::new();
    let mut call_attempts = std::collections::BTreeMap::<String, String>::new();
    let mut superseded = std::collections::BTreeSet::<u64>::new();
    let mut compacted = std::collections::BTreeSet::<u64>::new();
    let mut input_turn = std::collections::BTreeMap::<u64, u64>::new();
    let mut input_position = std::collections::BTreeMap::<u64, u64>::new();
    let mut call_turn = std::collections::BTreeMap::<String, u64>::new();
    let mut call_name = std::collections::BTreeMap::<String, String>::new();
    let mut steer_seqs = Vec::<u64>::new();
    let mut call_seqs = std::collections::BTreeMap::<String, u64>::new();
    let mut spawned_calls = std::collections::BTreeSet::<String>::new();
    let mut open_turn = None;
    let mut continuation_id = None;
    let mut epoch_seq = None;
    let mut epoch_pending = std::collections::BTreeSet::<u64>::new();

    for (index, event) in projection.events.iter().enumerate() {
        let raw = serde_json::to_value(event.raw())?;
        let object = raw.as_object().ok_or("event is not an object")?;
        for seq in seqs_from_ranges(object.get("supersedes"))? {
            superseded.insert(seq);
        }
        if *event.kind() == EventKind::Compact {
            for seq in seqs_from_ranges(object.get("covers"))? {
                compacted.insert(seq);
            }
        }
        match event.kind() {
            EventKind::Epoch => {
                let id = event.string_field("id").ok_or("epoch lacks id")?.to_owned();
                let adapter = event
                    .string_field("adapter")
                    .ok_or("epoch lacks adapter")?
                    .to_owned();
                let is_active = id == epoch_id;
                epoch_adapters.insert(id, (event.seq(), adapter));
                if is_active {
                    epoch_seq = Some(event.seq());
                    for seq in object
                        .get("pending")
                        .and_then(Value::as_object)
                        .into_iter()
                        .flat_map(|pending| [pending.get("eligible"), pending.get("withheld")])
                        .flatten()
                        .flat_map(|value| value.as_array().into_iter().flatten())
                        .filter_map(Value::as_u64)
                    {
                        epoch_pending.insert(seq);
                    }
                }
            }
            EventKind::TurnOpen => {
                let event_turn = event.turn().ok_or("turn_open lacks turn")?;
                open_turn = Some(event_turn);
                for seq in object
                    .get("trigger")
                    .and_then(|trigger| trigger.get("inputs"))
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_u64)
                {
                    input_turn.insert(seq, event_turn);
                    input_position.insert(seq, event.seq());
                }
            }
            EventKind::Settle if open_turn == event.turn() => {
                open_turn = None;
            }
            EventKind::Input if object.get("steer").and_then(Value::as_bool) == Some(true) => {
                steer_seqs.push(event.seq());
                if let Some(target) = open_turn {
                    input_turn.insert(event.seq(), target);
                }
            }
            EventKind::Attempt => {
                let id = event
                    .string_field("attempt")
                    .ok_or("attempt lacks id")?
                    .to_owned();
                attempt_epoch.insert(
                    id.clone(),
                    event
                        .string_field("epoch")
                        .ok_or("attempt lacks epoch")?
                        .to_owned(),
                );
                attempt_admits.insert(id, seqs_from_ranges(object.get("admits"))?);
            }
            EventKind::Output => {
                let attempt = event
                    .string_field("attempt")
                    .ok_or("output lacks attempt")?;
                settled_outputs.insert(attempt.to_owned());
                output_positions
                    .entry(attempt.to_owned())
                    .or_insert(event.seq());
                if attempt_epoch.get(attempt).is_some_and(|id| id == epoch_id) {
                    continuation_id = object
                        .get("continuation")
                        .and_then(|continuation| continuation.get("id"))
                        .and_then(Value::as_str)
                        .map(str::to_owned)
                        .or(continuation_id);
                }
            }
            EventKind::Error if object.contains_key("sealed") => {
                let attempt = event
                    .string_field("attempt")
                    .ok_or("sealed error lacks attempt")?;
                partial_carriers.insert(attempt.to_owned());
                output_positions
                    .entry(attempt.to_owned())
                    .or_insert(event.seq());
            }
            EventKind::ToolCall => {
                let call = event.string_field("call").ok_or("tool_call lacks call")?;
                if let Some(attempt) = event.string_field("attempt") {
                    call_attempts.insert(call.to_owned(), attempt.to_owned());
                    attempt_tool_calls
                        .entry(attempt.to_owned())
                        .or_default()
                        .push(index);
                }
                call_turn.insert(call.to_owned(), event.turn().ok_or("tool_call lacks turn")?);
                call_seqs.insert(call.to_owned(), event.seq());
                call_name.insert(
                    call.to_owned(),
                    event
                        .string_field("name")
                        .ok_or("tool_call lacks name")?
                        .to_owned(),
                );
            }
            EventKind::Spawn => {
                spawned_calls.insert(
                    event
                        .string_field("call")
                        .ok_or("spawn lacks call")?
                        .to_owned(),
                );
            }
            _ => {}
        }
    }

    let admitted_all = attempt_admits
        .iter()
        .filter(|(attempt, _)| settled_outputs.contains(*attempt))
        .flat_map(|(_, seqs)| seqs.iter().copied())
        .collect::<std::collections::BTreeSet<_>>();
    let admitted = attempt_admits
        .iter()
        .filter(|(attempt, _)| {
            settled_outputs.contains(*attempt)
                && attempt_epoch.get(*attempt).is_some_and(|id| id == epoch_id)
        })
        .flat_map(|(_, seqs)| seqs.iter().copied())
        .collect::<std::collections::BTreeSet<_>>();
    let server_managed = dialect.server_managed();
    let incremental_continuation = server_managed && continuation_id.is_some() && !stateless;
    let epoch_seq = epoch_seq.ok_or("active epoch is missing")?;
    if epoch_adapters
        .get(epoch_id)
        .map(|(_, adapter)| adapter.as_str())
        != Some(dialect.as_str())
    {
        return Err("active epoch adapter does not match active dialect".into());
    }
    let mut items = Vec::new();
    if !incremental_continuation {
        items.extend(seed_provider_items(ledger)?);
    }
    for event in &projection.events {
        if incremental_continuation
            || *event.kind() != EventKind::Compact
            || superseded.contains(&event.seq())
            || compacted.contains(&event.seq())
        {
            continue;
        }
        let raw = serde_json::to_value(event.raw())?;
        let object = raw.as_object().ok_or("compact is not an object")?;
        let summary = materialize_string(
            ledger,
            object.get("summary").ok_or("compact lacks summary")?,
        )?;
        items.push(ijson(json!({
            "role":"user",
            "content":[{"type":"text","text":summary}]
        }))?);
    }
    // Freeze resurrected semantic anchors at the epoch boundary. Re-selecting
    // "latest" after each response could retract an older, already-admitted
    // result that a legacy compact marker covered.
    let boundary = projection
        .events
        .partition_point(|event| event.seq() <= epoch_seq);
    let semantic_anchors = compaction_anchor_sequences(&projection.events[..boundary])?;
    let mut admits = Vec::new();
    // Queued inputs are persisted while the preceding turn is still running.
    // Replay them at admission into their own turn, never between an earlier
    // assistant tool call and the corresponding result. Steers retain chronology.
    // An eagerly dispatched call's result is durable before its response's
    // output. The model must still see the assistant call (sealed in that
    // output) before the result: such results render right after the output.
    // A trimmed result renders where the result it retracts rendered, not at
    // its own seq: it answers the same assistant call, and a provider rejects
    // a call whose output has drifted away from it. `supersedes` points
    // strictly backward (event constraint 7), so the walk terminates.
    let mut replaced_result = std::collections::BTreeMap::<u64, u64>::new();
    for event in &projection.events {
        if *event.kind() != EventKind::ToolResult {
            continue;
        }
        let raw = serde_json::to_value(event.raw())?;
        let object = raw.as_object().ok_or("event is not an object")?;
        if let Some(previous) = seqs_from_ranges(object.get("supersedes"))?
            .into_iter()
            .max()
        {
            replaced_result.insert(event.seq(), previous);
        }
    }
    let render_anchor = |seq: u64| -> u64 {
        let mut anchor = seq;
        while let Some(previous) = replaced_result.get(&anchor) {
            anchor = *previous;
        }
        anchor
    };
    let deferred_result_position = |event: &Event| -> Option<u64> {
        if !matches!(event.kind(), EventKind::ToolResult | EventKind::ChildResult) {
            return None;
        }
        let anchor = render_anchor(event.seq());
        let output = output_positions.get(call_attempts.get(event.string_field("call")?)?)?;
        (*output > anchor).then_some(*output)
    };
    let base_key = |event: &Event| -> (u64, u8, u64) {
        let anchor = render_anchor(event.seq());
        if let Some(position) = input_position.get(&anchor) {
            (*position, 0_u8, anchor)
        } else if let Some(position) = deferred_result_position(event) {
            (position, 1, anchor)
        } else {
            (anchor, 0, anchor)
        }
    };
    // A steer retains chronology, so one delivered while a call's result is
    // still pending (a subagent or task child running) would render between
    // that call and its output; providers reject that ("No tool output found
    // for tool call"). Re-anchor it after the last result of the open batch.
    // The ledger is unchanged, so a thread already in this shape heals when
    // the context is rebuilt.
    let mut steer_anchor = std::collections::BTreeMap::<u64, u64>::new();
    let steers = steer_seqs
        .iter()
        .copied()
        .filter(|seq| !superseded.contains(seq) && !input_position.contains_key(seq))
        .collect::<Vec<_>>();
    if !steers.is_empty() {
        // (call position, result render position) of every rendered result.
        let spans = projection
            .events
            .iter()
            .filter(|event| {
                !superseded.contains(&event.seq())
                    && match event.kind() {
                        EventKind::ChildResult => true,
                        EventKind::ToolResult => event
                            .string_field("call")
                            .is_some_and(|call| !spawned_calls.contains(call)),
                        _ => false,
                    }
            })
            .filter_map(|event| {
                let call = event.string_field("call")?;
                // An attempt's sealed output carries its calls; before one
                // exists the call renders at its own event.
                let call_position = call_attempts
                    .get(call)
                    .and_then(|attempt| output_positions.get(attempt))
                    .or_else(|| call_seqs.get(call))?;
                Some((*call_position, base_key(event).0))
            })
            .collect::<Vec<_>>();
        for steer in steers {
            let last_result = spans
                .iter()
                .filter(|(call, result)| *call < steer && steer < *result)
                .map(|(_, result)| *result)
                .max();
            if let Some(position) = last_result {
                steer_anchor.insert(steer, position);
            }
        }
    }
    let mut ordered_events = projection.events.iter().collect::<Vec<_>>();
    ordered_events.sort_by_key(|event| match steer_anchor.get(&event.seq()) {
        Some(position) => (*position, 2_u8, event.seq()),
        None => base_key(event),
    });
    let mut event_items = Vec::<(RenderedItemOrigin, Value)>::new();
    for event in ordered_events {
        let raw = serde_json::to_value(event.raw())?;
        let object = raw.as_object().ok_or("event is not an object")?;
        let anchored = semantic_anchors.contains(&event.seq());
        if superseded.contains(&event.seq()) || (compacted.contains(&event.seq()) && !anchored) {
            continue;
        }
        // The error stays runtime-visible; only its sealed partial carrier
        // is projected, as the assistant items the lost response produced.
        let partial_carrier = *event.kind() == EventKind::Error
            && object.contains_key("sealed")
            && event
                .string_field("attempt")
                .is_some_and(|attempt| partial_carriers.contains(attempt));
        if !partial_carrier
            && !matches!(
                event.effective_visibility(),
                Visibility::Model | Visibility::DialectDependent
            )
        {
            continue;
        }
        if event.kind() == &EventKind::ToolResult
            && event
                .string_field("call")
                .is_some_and(|call| spawned_calls.contains(call))
        {
            // Spawned calls retain their generic tool_result for the
            // tool_call/tool_result lifecycle fold, but child_result is the
            // sole provider-visible result for that call.
            continue;
        }
        if event.kind() == &EventKind::State && event.string_field("subkind") == Some("delegation")
        {
            // The delegation record is the child's assignment: the child reads
            // it from its seed snapshot (`seed_provider_items`). In the parent
            // it sits between the assistant's spawning call and that call's
            // child_result, so rendering it would put a user message between
            // the call and its output, which providers reject ("No tool output
            // found for tool call"). The ledger is unchanged, so a thread
            // already stuck on this shape recovers when the context is rebuilt.
            continue;
        }
        let host_born = matches!(
            event.kind(),
            EventKind::Input | EventKind::ToolResult | EventKind::ChildResult | EventKind::State
        );
        let eligible = match event.kind() {
            EventKind::Input => input_turn.get(&event.seq()).is_some_and(|target| {
                if object.get("steer").and_then(Value::as_bool) == Some(true) {
                    *target == turn || admitted_all.contains(&event.seq())
                } else {
                    *target <= turn
                }
            }),
            EventKind::ToolResult | EventKind::ChildResult => object
                .get("call")
                .and_then(Value::as_str)
                .and_then(|call| call_turn.get(call))
                .is_some_and(|target| *target <= turn),
            EventKind::State => event.turn().is_none_or(|target| target <= turn),
            _ => true,
        };
        let admit_eligible = match event.kind() {
            EventKind::Input => input_turn
                .get(&event.seq())
                .is_some_and(|target| *target == turn),
            EventKind::ToolResult | EventKind::ChildResult => object
                .get("call")
                .and_then(Value::as_str)
                .and_then(|call| call_turn.get(call))
                .is_some_and(|target| *target == turn),
            EventKind::State => event.turn() == Some(turn),
            _ => false,
        };
        let eligible_at_epoch = event.seq() >= epoch_seq
            || epoch_pending.contains(&event.seq())
            || (admit_eligible && matches!(event.kind(), EventKind::Input));
        if !eligible
            || (incremental_continuation
                && (!host_born || admitted.contains(&event.seq()) || !eligible_at_epoch))
        {
            continue;
        }
        if !incremental_continuation
            && matches!(event.kind(), EventKind::Reasoning | EventKind::ToolCall)
            && event.string_field("attempt").is_some_and(|attempt| {
                settled_outputs.contains(attempt) || partial_carriers.contains(attempt)
            })
        {
            continue;
        }
        let live_attempt_calls = |attempt: &str| {
            attempt_tool_calls
                .get(attempt)
                .into_iter()
                .flatten()
                .map(|&idx| &projection.events[idx])
                .filter(|tc| {
                    !superseded.contains(&tc.seq())
                        && (!compacted.contains(&tc.seq()) || semantic_anchors.contains(&tc.seq()))
                        && matches!(
                            tc.effective_visibility(),
                            Visibility::Model | Visibility::DialectDependent
                        )
                })
                .collect::<Vec<_>>()
        };
        let plan = match event.kind() {
            EventKind::Output | EventKind::Error
                if *event.kind() == EventKind::Output || partial_carrier =>
            {
                let kind = event.kind().as_str();
                let attempt = event
                    .string_field("attempt")
                    .ok_or_else(|| format!("{kind} lacks attempt"))?;
                match resolve_attempt_provenance(
                    attempt,
                    epoch_seq,
                    dialect,
                    &attempt_epoch,
                    &epoch_adapters,
                )? {
                    AttemptProvenance::SameDialect => EventRender::Default,
                    AttemptProvenance::CrossProtocol(source_dialect) => {
                        let attempt_calls = live_attempt_calls(attempt);
                        match render_portable_attempt_assistant(
                            ledger,
                            event,
                            object,
                            &attempt_calls,
                            source_dialect,
                            kind,
                        )? {
                            Some(item) => {
                                EventRender::Portable(RenderedItemOrigin::PortableAssistant, item)
                            }
                            None => EventRender::Skip,
                        }
                    }
                }
            }
            EventKind::Reasoning => {
                let attempt = event
                    .string_field("attempt")
                    .ok_or("reasoning lacks attempt")?;
                match resolve_attempt_provenance(
                    attempt,
                    epoch_seq,
                    dialect,
                    &attempt_epoch,
                    &epoch_adapters,
                )? {
                    AttemptProvenance::SameDialect => EventRender::Default,
                    AttemptProvenance::CrossProtocol(_) => EventRender::Skip,
                }
            }
            EventKind::ToolCall => {
                let attempt = event
                    .string_field("attempt")
                    .ok_or("tool_call lacks attempt")?;
                match resolve_attempt_provenance(
                    attempt,
                    epoch_seq,
                    dialect,
                    &attempt_epoch,
                    &epoch_adapters,
                )? {
                    AttemptProvenance::SameDialect => EventRender::Default,
                    AttemptProvenance::CrossProtocol(_) => EventRender::Portable(
                        RenderedItemOrigin::PortableAssistant,
                        json!({
                            "role": "assistant",
                            "content": [tool_call_block(ledger, event, object, false)?]
                        }),
                    ),
                }
            }
            EventKind::ToolResult | EventKind::ChildResult => {
                let call = event.string_field("call").ok_or("tool result lacks call")?;
                let attempt = call_attempts
                    .get(call)
                    .ok_or("tool result call lacks attempt")?;
                match resolve_attempt_provenance(
                    attempt,
                    epoch_seq,
                    dialect,
                    &attempt_epoch,
                    &epoch_adapters,
                )? {
                    AttemptProvenance::SameDialect => EventRender::Default,
                    AttemptProvenance::CrossProtocol(_) => EventRender::Portable(
                        RenderedItemOrigin::Other,
                        render_tool_outcome_item(ledger, event, object, &call_name, false)?,
                    ),
                }
            }
            _ => EventRender::Default,
        };
        let rendered = match plan {
            EventRender::Skip => None,
            EventRender::Portable(origin, item) => Some((origin, item)),
            EventRender::Default => Some((
                RenderedItemOrigin::Other,
                render_event_item(ledger, event, object, &call_name, dialect)?.ok_or_else(
                    || {
                        format!(
                            "model-visible {} has no provider projection",
                            event.kind().as_str()
                        )
                    },
                )?,
            )),
        };
        if host_born && admit_eligible && !admitted.contains(&event.seq()) {
            admits.push(event.seq());
        }
        if let Some((origin, item)) = rendered {
            push_rendered_item(&mut event_items, origin, item);
        }
    }
    for (_, item) in event_items {
        items.push(ijson(item)?);
    }
    admits.sort_unstable();
    admits.dedup();
    Ok(ProviderContext {
        items,
        admits,
        continuation_id: incremental_continuation
            .then_some(continuation_id)
            .flatten(),
    })
}

pub(crate) fn seed_provider_items(
    ledger: &LockedLedger,
) -> Result<Vec<IJsonValue>, Box<dyn std::error::Error>> {
    let projection = ledger.projection().ok_or("ledger projection missing")?;
    let Some(genesis) = projection.events.first() else {
        return Ok(Vec::new());
    };
    let raw = serde_json::to_value(genesis.raw())?;
    let Some(asset) = raw.pointer("/seed/snapshot/asset").and_then(Value::as_str) else {
        return Ok(Vec::new());
    };
    let folder = ledger.path().parent().ok_or("ledger has no folder")?;
    let bytes = store::AssetStore::new(folder.join("assets"))?.read_verified(asset)?;
    let mut items = Vec::new();
    for line in bytes.split_inclusive(|byte| *byte == b'\n') {
        let canonical = line.strip_suffix(b"\n").ok_or("seed line lacks LF")?;
        if canonical.is_empty() {
            return Err("seed snapshot has an empty line".into());
        }
        let event = Event::decode_canonical(canonical)?;
        if !matches!(
            event.effective_visibility(),
            Visibility::Model | Visibility::DialectDependent
        ) {
            continue;
        }
        let raw = serde_json::to_value(event.raw())?;
        let object = raw.as_object().ok_or("seed event is not an object")?;
        let item = match event.kind() {
            EventKind::Input => json!({
                "role":"user",
                "content":render_blocks(ledger, object.get("content").ok_or("seed input lacks content")?)?
            }),
            EventKind::Output => json!({
                "role":"assistant",
                "content":render_blocks(ledger, object.get("content").ok_or("seed output lacks content")?)?
            }),
            EventKind::Reasoning => json!({
                "role":"assistant",
                "content":[{"type":"reasoning","text":materialize_string(ledger, object.get("content").ok_or("seed reasoning lacks content")?)?}]
            }),
            EventKind::ToolResult => {
                let call = event
                    .string_field("call")
                    .ok_or("seed tool_result lacks call")?;
                let outcome = object
                    .get("outcome")
                    .ok_or("seed tool_result lacks outcome")?;
                json!({
                    "role":"tool",
                    "content":[{
                        "type":"tool_result","call_id":provider_wire_call_id(ledger, call),"name":"tool",
                        "result":object.get("content").map(|value| materialize_json(ledger, value)).transpose()?.unwrap_or_else(|| json!({"outcome":outcome})),
                        "error":outcome != "ok"
                    }]
                })
            }
            EventKind::ChildResult => json!({
                "role":"tool",
                "content":[{
                    "type":"tool_result",
                    "call_id":event.string_field("call").ok_or("seed child_result lacks call")?,
                    "name":"subagent","result":object,
                    "error":object.get("outcome").and_then(Value::as_str) != Some("completed")
                }]
            }),
            EventKind::State if event.string_field("subkind") == Some("delegation") => {
                let payload = object
                    .get("payload")
                    .and_then(Value::as_object)
                    .ok_or("seed delegation state lacks payload")?;
                json!({
                    "role":"user",
                    "content":[{
                        "type":"text",
                        "text":"You are the worker assigned the following delegation. Execute its goal and instructions and produce the specified output. This is your assignment, not a request to call the delegation tool with the same arguments. Use the available tools to do the work; delegate only distinct subtasks when needed. When resolved_inputs binds an input source name, read its path (not the task name); for inline outputs use its summary. These bindings identify completed upstream tasks, not filesystem paths inferred from task names."
                    }, {
                        "type":"text",
                        "text":serde_json_canonicalizer::to_string(&json!({
                            "delegation":payload.get("name").and_then(Value::as_str).ok_or("seed delegation state lacks name")?,
                            "arguments":payload.get("invocation").ok_or("seed delegation state lacks invocation")?,
                            "resolved_inputs":payload.get("resolved_inputs").cloned().unwrap_or_else(|| json!([]))
                        }))?
                    }]
                })
            }
            EventKind::State => json!({
                "role":"user",
                "content":[{"type":"text","text":serde_json_canonicalizer::to_string(object)?}]
            }),
            other => {
                return Err(format!(
                    "model-visible seed kind {} has no provider projection",
                    other.as_str()
                )
                .into());
            }
        };
        items.push(ijson(item)?);
    }
    Ok(items)
}

fn provider_wire_call_id<'a>(ledger: &'a LockedLedger, call: &'a str) -> &'a str {
    ledger
        .projection()
        .and_then(|projection| {
            projection.events.iter().find(|event| {
                *event.kind() == EventKind::ToolCall && event.string_field("call") == Some(call)
            })
        })
        .and_then(|event| event.string_field("provider_call"))
        .unwrap_or(call)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AttemptProvenance {
    SameDialect,
    CrossProtocol(DialectId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RenderedItemOrigin {
    PortableAssistant,
    Other,
}

enum EventRender {
    Skip,
    Portable(RenderedItemOrigin, Value),
    Default,
}

fn resolve_attempt_provenance(
    attempt: &str,
    active_epoch_seq: u64,
    active_dialect: DialectId,
    attempt_epoch: &std::collections::BTreeMap<String, String>,
    epoch_adapters: &std::collections::BTreeMap<String, (u64, String)>,
) -> Result<AttemptProvenance, Box<dyn std::error::Error>> {
    let source_epoch_id = attempt_epoch
        .get(attempt)
        .ok_or("attempt lacks epoch provenance")?;
    let (source_epoch_seq, source_adapter) = epoch_adapters
        .get(source_epoch_id)
        .ok_or("attempt epoch is missing")?;
    if source_adapter == active_dialect.as_str() {
        return Ok(AttemptProvenance::SameDialect);
    }
    if *source_epoch_seq >= active_epoch_seq {
        return Err("sealed carrier adapter disagrees with the active epoch".into());
    }
    let source_dialect =
        DialectId::from_str(source_adapter).map_err(|_| "prior epoch adapter is unrecognized")?;
    Ok(AttemptProvenance::CrossProtocol(source_dialect))
}

fn verify_sealed_carrier(
    ledger: &LockedLedger,
    object: &Map<String, Value>,
    expected_dialect: DialectId,
    kind: &str,
    mismatch_message: &str,
) -> Result<Value, Box<dyn std::error::Error>> {
    let sealed = object
        .get("sealed")
        .and_then(Value::as_object)
        .ok_or_else(|| format!("{kind} lacks sealed carrier"))?;
    if sealed.get("version").and_then(Value::as_u64) != Some(1)
        || sealed.get("adapter").and_then(Value::as_str) != Some(expected_dialect.as_str())
    {
        return Err(mismatch_message.to_owned().into());
    }
    let fragments = materialize_string(
        ledger,
        sealed
            .get("fragments")
            .ok_or("sealed carrier lacks fragments")?,
    )?;
    let fragments = serde_json::to_value(IJsonValue::parse(fragments.as_bytes())?)?;
    Ok(fragments)
}

/// The provider-native assistant items an `output` (or a transport-lost
/// attempt's `error`) sealed, replayed verbatim through the active adapter.
fn render_sealed_carrier(
    ledger: &LockedLedger,
    object: &Map<String, Value>,
    dialect: DialectId,
    kind: &str,
) -> Result<Value, Box<dyn std::error::Error>> {
    let mismatch = format!("{kind} sealed carrier is incompatible with the active adapter");
    let fragments = verify_sealed_carrier(ledger, object, dialect, kind, &mismatch)?;
    Ok(json!({"role":"sealed","adapter":dialect.as_str(),"fragments":fragments}))
}

fn tool_call_block(
    ledger: &LockedLedger,
    event: &Event,
    object: &Map<String, Value>,
    use_wire_call_id: bool,
) -> Result<Value, Box<dyn std::error::Error>> {
    let call_id = if use_wire_call_id {
        event
            .string_field("provider_call")
            .or_else(|| event.string_field("call"))
    } else {
        event.string_field("call")
    }
    .ok_or("tool_call lacks call")?;
    Ok(json!({
        "type": "tool_call",
        "call_id": call_id,
        "name": event.string_field("name").ok_or("tool_call lacks name")?,
        "arguments": materialize_json(ledger, object.get("args").ok_or("tool_call lacks args")?)?
    }))
}

fn render_portable_attempt_assistant(
    ledger: &LockedLedger,
    event: &Event,
    object: &Map<String, Value>,
    attempt_call_events: &[&Event],
    source_dialect: DialectId,
    kind: &str,
) -> Result<Option<Value>, Box<dyn std::error::Error>> {
    let mismatch = format!("{kind} sealed carrier is incompatible with its source epoch adapter");
    // Validate carrier version, adapter provenance, asset/spill digest, and I-JSON
    // integrity before discarding the foreign native payload.
    let _ = verify_sealed_carrier(ledger, object, source_dialect, kind, &mismatch)?;
    let mut seen_calls = attempt_call_events
        .iter()
        .filter_map(|tc| tc.string_field("call"))
        .map(str::to_owned)
        .collect::<BTreeSet<_>>();
    let mut blocks = Vec::new();
    if *event.kind() == EventKind::Output {
        for block in render_blocks(ledger, object.get("content").ok_or("output lacks content")?)? {
            match block.get("type").and_then(Value::as_str) {
                Some("text") => {
                    let text = block
                        .get("text")
                        .and_then(Value::as_str)
                        .ok_or("text block lacks text")?;
                    if !text.is_empty() {
                        blocks.push(block);
                    }
                }
                // Never carry foreign private reasoning across protocols.
                Some("reasoning") => {}
                Some("tool_call") => {
                    let call_id = block
                        .get("call_id")
                        .and_then(Value::as_str)
                        .ok_or("nested call lacks id")?;
                    if seen_calls.insert(call_id.to_owned()) {
                        blocks.push(block);
                    }
                }
                Some("tool_result" | "file") => blocks.push(block),
                _ => return Err("unknown block kind".into()),
            }
        }
    }
    for tc in attempt_call_events {
        let tc_raw = serde_json::to_value(tc.raw())?;
        let tc_object = tc_raw.as_object().ok_or("tool_call is not an object")?;
        blocks.push(tool_call_block(ledger, tc, tc_object, false)?);
    }
    if blocks.is_empty() {
        return Ok(None);
    }
    Ok(Some(json!({"role": "assistant", "content": blocks})))
}

fn render_tool_result_blocks(
    ledger: &LockedLedger,
    content: &Value,
    name: &str,
    ok: bool,
) -> Result<Vec<Value>, Box<dyn std::error::Error>> {
    let mut blocks = render_blocks(ledger, content)?;
    // The ledger body stays canonical JSON; the model reads the
    // fixed tool's plain-text projection of it.
    if let [block] = blocks.as_mut_slice()
        && let Some(text) = block
            .get("text")
            .and_then(Value::as_str)
            .filter(|_| block.get("type").and_then(Value::as_str) == Some("text"))
            .and_then(|text| result_presentation::present(name, text, ok))
    {
        *block = json!({"type": "text", "text": text});
    }
    Ok(blocks)
}

fn render_tool_outcome_item(
    ledger: &LockedLedger,
    event: &Event,
    object: &Map<String, Value>,
    call_names: &std::collections::BTreeMap<String, String>,
    use_wire_call_id: bool,
) -> Result<Value, Box<dyn std::error::Error>> {
    let call = event.string_field("call").ok_or("tool result lacks call")?;
    let call_id = if use_wire_call_id {
        provider_wire_call_id(ledger, call)
    } else {
        call
    };
    if *event.kind() == EventKind::ChildResult {
        let result = if use_wire_call_id {
            Value::Object(object.clone())
        } else {
            let mut payload = Map::new();
            for field in ["child", "spawn_id", "outcome", "summary", "artifacts"] {
                if let Some(value) = object.get(field) {
                    payload.insert(field.to_owned(), value.clone());
                }
            }
            Value::Object(payload)
        };
        return Ok(json!({
            "role": "tool",
            "content": [{
                "type": "tool_result",
                "call_id": call_id,
                "name": call_names.get(call).map(String::as_str).unwrap_or("subagent"),
                "result": result,
                "error": object.get("outcome").and_then(Value::as_str) != Some("completed")
            }]
        }));
    }
    let outcome = object.get("outcome").ok_or("tool_result lacks outcome")?;
    let name = call_names.get(call).map(String::as_str).unwrap_or("tool");
    let result = if let Some(content) = object.get("content") {
        Value::Array(render_tool_result_blocks(
            ledger,
            content,
            name,
            outcome == "ok",
        )?)
    } else {
        json!({"outcome": outcome})
    };
    Ok(json!({
        "role": "tool",
        "content": [{
            "type": "tool_result",
            "call_id": call_id,
            "name": name,
            "result": result,
            "error": outcome != "ok"
        }]
    }))
}

fn push_rendered_item(
    items: &mut Vec<(RenderedItemOrigin, Value)>,
    origin: RenderedItemOrigin,
    mut item: Value,
) {
    if origin == RenderedItemOrigin::PortableAssistant
        && let Some((_, previous)) = items
            .last_mut()
            .filter(|(previous_origin, _)| *previous_origin == origin)
        && let (Some(previous_content), Some(incoming_content)) = (
            previous.get_mut("content").and_then(Value::as_array_mut),
            item.get_mut("content").and_then(Value::as_array_mut),
        )
    {
        previous_content.append(incoming_content);
        return;
    }
    items.push((origin, item));
}

pub(crate) fn render_event_item(
    ledger: &LockedLedger,
    event: &Event,
    object: &Map<String, Value>,
    call_names: &std::collections::BTreeMap<String, String>,
    dialect: DialectId,
) -> Result<Option<Value>, Box<dyn std::error::Error>> {
    let item = match event.kind() {
        EventKind::Input => json!({
            "role":"user",
            "content":render_blocks(ledger, object.get("content").ok_or("input lacks content")?)?
        }),
        EventKind::Output => render_sealed_carrier(ledger, object, dialect, "output")?,
        // An error projects only through its sealed partial carrier.
        EventKind::Error if object.contains_key("sealed") => {
            render_sealed_carrier(ledger, object, dialect, "error")?
        }
        EventKind::Reasoning => json!({
            "role":"assistant",
            "content":[{"type":"reasoning","text":materialize_string(ledger, object.get("content").ok_or("reasoning lacks content")?)?}]
        }),
        EventKind::ToolCall => json!({
            "role":"assistant",
            "content":[tool_call_block(ledger, event, object, true)?]
        }),
        EventKind::ToolResult | EventKind::ChildResult => {
            render_tool_outcome_item(ledger, event, object, call_names, true)?
        }
        EventKind::State => json!({
            "role":"user",
            "content":[{"type":"text","text":serde_json_canonicalizer::to_string(object)?}]
        }),
        _ => return Ok(None),
    };
    Ok(Some(item))
}

pub(crate) fn render_blocks(
    ledger: &LockedLedger,
    value: &Value,
) -> Result<Vec<Value>, Box<dyn std::error::Error>> {
    let value = materialize_json(ledger, value)?;
    let blocks = value.as_array().ok_or("content is not a block array")?;
    blocks
        .iter()
        .map(|block| {
            let object = block.as_object().ok_or("block is not an object")?;
            Ok(match object.get("type").and_then(Value::as_str) {
                Some("text") => json!({"type":"text","text":object.get("text").and_then(Value::as_str).ok_or("text block lacks text")?}),
                Some("reasoning") => json!({"type":"reasoning","text":object.get("text").and_then(Value::as_str).ok_or("reasoning block lacks text")?}),
                Some("image") => {
                    let asset = object.get("asset").and_then(Value::as_str).ok_or("image block lacks asset")?;
                    let folder = ledger.path().parent().ok_or("ledger has no folder")?;
                    let bytes = store::AssetStore::new(folder.join("assets"))?.read_verified(asset)?;
                    json!({
                        "type":"file","name":asset,
                        "data":base64::engine::general_purpose::STANDARD.encode(bytes),
                        "mime":object.get("mime").and_then(Value::as_str).ok_or("image block lacks mime")?
                    })
                },
                Some("file") => {
                    let asset = object.get("asset").and_then(Value::as_str).ok_or("file block lacks asset")?;
                    let folder = ledger.path().parent().ok_or("ledger has no folder")?;
                    let bytes = store::AssetStore::new(folder.join("assets"))?.read_verified(asset)?;
                    json!({
                        "type":"file",
                        "name":object.get("name").and_then(Value::as_str).ok_or("file block lacks name")?,
                        "mime":object.get("mime").and_then(Value::as_str).ok_or("file block lacks mime")?,
                        "bytes":bytes.len(),
                        "data":base64::engine::general_purpose::STANDARD.encode(bytes)
                    })
                },
                Some("tool-call") => json!({
                    "type":"tool_call","call_id":object.get("call").and_then(Value::as_str).ok_or("nested call lacks id")?,
                    "name":object.get("name").and_then(Value::as_str).ok_or("nested call lacks name")?,
                    "arguments":object.get("args").cloned().ok_or("nested call lacks args")?
                }),
                Some("tool-result") => json!({
                    "type":"tool_result","call_id":object.get("call").and_then(Value::as_str).ok_or("nested result lacks call")?,
                    "name":"tool","result":object.get("content").cloned().ok_or("nested result lacks content")?,
                    "error":object.get("error").and_then(Value::as_bool).unwrap_or(false)
                }),
                _ => return Err("unknown block kind".into()),
            })
        })
        .collect()
}

pub(crate) fn materialize_json(
    ledger: &LockedLedger,
    value: &Value,
) -> Result<Value, Box<dyn std::error::Error>> {
    materialize_json_at(ledger.path(), value)
}

pub(crate) fn materialize_json_at(
    ledger_path: &std::path::Path,
    value: &Value,
) -> Result<Value, Box<dyn std::error::Error>> {
    let Some(spill) = value
        .as_object()
        .filter(|object| object.len() == 1)
        .and_then(|object| object.get("$spill"))
        .and_then(Value::as_object)
    else {
        return Ok(value.clone());
    };
    let asset = spill
        .get("asset")
        .and_then(Value::as_str)
        .ok_or("spill lacks asset")?;
    let folder = ledger_path.parent().ok_or("ledger has no folder")?;
    let bytes = store::AssetStore::new(folder.join("assets"))?.read_verified(asset)?;
    Ok(serde_json::to_value(IJsonValue::parse(&bytes)?)?)
}

pub(crate) fn materialize_string(
    ledger: &LockedLedger,
    value: &Value,
) -> Result<String, Box<dyn std::error::Error>> {
    let value = materialize_json(ledger, value)?;
    value
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| "spilled value is not a string".into())
}

fn seqs_from_ranges(value: Option<&Value>) -> Result<Vec<u64>, Box<dyn std::error::Error>> {
    let mut seqs = Vec::new();
    for range in value.and_then(Value::as_array).into_iter().flatten() {
        let from = range
            .get("from")
            .and_then(Value::as_u64)
            .ok_or("range lacks from")?;
        let to = range
            .get("to")
            .and_then(Value::as_u64)
            .ok_or("range lacks to")?;
        seqs.extend(from..=to);
    }
    Ok(seqs)
}

pub(crate) fn effective_system(instruction: &InstructionSnapshot) -> String {
    instruction
        .effective
        .agents
        .iter()
        .filter_map(|index| instruction.sources.get(*index as usize))
        .filter(|source| source.kind == InstructionKind::Agents)
        .map(|source| source.content.as_str())
        .collect::<Vec<_>>()
        .join("\n\n")
}

pub(crate) struct EpochAppend<'a> {
    pub(crate) options: &'a Options,
    pub(crate) dialect: DialectId,
    pub(crate) model: &'a str,
    pub(crate) profile: &'a IJsonValue,
    pub(crate) tools: &'a IJsonValue,
    pub(crate) reason: &'a str,
    pub(crate) pending: &'a [u64],
}

/// Why a new epoch opens when no compatible one exists (context §Epochs):
/// recovery and compaction first, then a renderer upgrade, then — with a
/// previous epoch to compare against — the part of the frozen head that
/// moved: the declared tool catalog, the system profile, or the target
/// model. Only the very first epoch of a file is `initial`.
pub(crate) fn epoch_open_reason(
    previous: Option<&Event>,
    compacted_after: bool,
    reset_epoch: bool,
    dialect: DialectId,
    tools_digest: &str,
    profile_digest: &str,
) -> &'static str {
    if reset_epoch {
        return "recovery";
    }
    if compacted_after {
        return "compaction";
    }
    let Some(previous) = previous else {
        return "initial";
    };
    if previous.string_field("adapter") != Some(dialect.as_str()) {
        return "adapter_change";
    }
    if previous.integer_field("renderer") != Some(CONTEXT_RENDERER_VERSION) {
        return "renderer_change";
    }
    let head = serde_json::to_value(previous.raw()).ok();
    let field = |pointer: &str| {
        head.as_ref().and_then(|raw| {
            raw.pointer(pointer)
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
    };
    if field("/tools/digest").as_deref() != Some(tools_digest) {
        return "tool_profile_change";
    }
    if field("/system/digest").as_deref() != Some(profile_digest) {
        return "system_change";
    }
    "model_change"
}

/// Replace one oversized `tool_result` with a bounded head and tail. The
/// replacement retracts the original by `supersedes`, so the call still pairs
/// with exactly one live result, the render skips the original, and the whole
/// output stays on disk for audit, fork and re-compaction.
pub(crate) fn append_tool_result_trim(
    ledger: &mut LockedLedger,
    options: &Options,
    turn: u64,
    trim: &engine::ToolResultTrim,
) -> Result<(), Box<dyn std::error::Error>> {
    let projection = ledger.projection().ok_or("ledger projection missing")?;
    let original = projection
        .events
        .iter()
        .find(|event| event.seq() == trim.seq)
        .ok_or("trim target is not in the ledger")?;
    let raw = serde_json::to_value(original.raw())?;
    let object = raw.as_object().ok_or("tool_result is not an object")?;
    // The replacement is stamped with the turn that writes it, not the turn
    // of the record it retracts: every turn-bound event carries the latest
    // opened turn (event constraint 8). The pairing to the original is the
    // `call`, and eligibility still follows that call's own turn.
    let content = materialize_json(
        ledger,
        object.get("content").ok_or("tool_result lacks content")?,
    )?;
    let trimmed = engine::trimmed_tool_result_content(&content, trim.seq);
    let mut replacement = json!({
        "v":1, "seq": ledger.next_seq(), "turn": turn, "kind": "tool_result",
        "ts": options.event_timestamp(), "call": trim.call,
        "outcome": object.get("outcome").cloned().unwrap_or_else(|| json!("ok")),
        "content": trimmed,
        "supersedes": [{"from": trim.seq, "to": trim.seq}]
    });
    if let Some(meta) = object.get("meta") {
        replacement
            .as_object_mut()
            .expect("replacement object")
            .insert("meta".to_owned(), meta.clone());
    }
    ledger.append_contract(make_event(replacement)?, BarrierContext::default())?;
    Ok(())
}

pub(crate) fn append_provider_epoch(
    ledger: &mut LockedLedger,
    append: EpochAppend<'_>,
) -> Result<String, Box<dyn std::error::Error>> {
    let EpochAppend {
        options,
        dialect,
        model,
        profile,
        tools,
        reason,
        pending,
    } = append;
    let id = format!("{}-epoch-{}", options.run_id, ledger.next_seq());
    let folder = ledger.path().parent().ok_or("ledger has no folder")?;
    let assets = store::AssetStore::new(folder.join("assets"))?;
    let system_bytes = profile.canonical_bytes()?;
    let system_asset = assets.publish(&system_bytes)?;
    // Content-addressed, so an unchanged catalog costs one blob across every
    // epoch of the thread.
    let tools_bytes = tools.canonical_bytes()?;
    let tools_asset = assets.publish(&tools_bytes)?;
    let withheld = ledger
        .projection()
        .map(|projection| {
            let mut seqs = projection
                .lifecycle
                .live_inputs
                .iter()
                .copied()
                .filter(|seq| !pending.contains(seq))
                .collect::<Vec<_>>();
            seqs.sort_unstable();
            seqs.dedup();
            seqs
        })
        .unwrap_or_default();
    let event = make_event(json!({
        "v": 1,
        "seq": ledger.next_seq(),
        "kind": "epoch",
        "ts": options.event_timestamp(),
        "id": id,
        "reason": reason,
        "adapter": dialect.as_str(),
        "model": model,
        "system": {
            "asset": system_asset.asset,
            "digest": format!("{:x}", Sha256::digest(&system_bytes))
        },
        "tools": {
            "asset": tools_asset.asset,
            "digest": format!("{:x}", Sha256::digest(&tools_bytes))
        },
        "renderer": CONTEXT_RENDERER_VERSION,
        "pending": {"eligible": pending, "withheld": withheld}
    }))?;
    ledger.append_contract(event, BarrierContext::default())?;
    Ok(id)
}

pub(crate) fn latest_compatible_epoch(
    ledger: &LockedLedger,
    dialect: DialectId,
    model: &str,
    system_digest: &str,
    tools_digest: &str,
    renderer: u64,
) -> Option<String> {
    // A compatible historical epoch is not a continuation of the current
    // chain. Reusing it after a catalog/profile change can pair later tool
    // results with an older response that never contained those calls.
    let event = ledger
        .projection()?
        .events
        .iter()
        .rev()
        .find(|event| *event.kind() == EventKind::Epoch)?;
    if ledger
        .projection()?
        .events
        .iter()
        .any(|later| later.seq() > event.seq() && *later.kind() == EventKind::Compact)
    {
        return None;
    }
    let raw = serde_json::to_value(event.raw()).ok()?;
    (event.string_field("adapter") == Some(dialect.as_str())
        && event.string_field("model") == Some(model)
        && raw.pointer("/system/digest").and_then(Value::as_str) == Some(system_digest)
        && raw.pointer("/tools/digest").and_then(Value::as_str) == Some(tools_digest)
        && event.integer_field("renderer") == Some(renderer))
    .then(|| event.string_field("id").map(str::to_owned))
    .flatten()
}

pub(crate) fn ranges(seqs: &[u64]) -> Vec<Value> {
    let mut ranges = Vec::new();
    for seq in seqs {
        match ranges.last_mut().and_then(Value::as_object_mut) {
            Some(range)
                if range.get("to").and_then(Value::as_u64) == Some(seq.saturating_sub(1)) =>
            {
                range.insert("to".to_owned(), Value::from(*seq));
            }
            _ => ranges.push(json!({"from": seq, "to": seq})),
        }
    }
    ranges
}
