use std::fs;
use std::path::Path;
use std::sync::Mutex;
use std::time::Instant;

use endpoint::{JOURNAL_FILE, NativeEndpoint};
use schema::{Event, IJsonValue, OriginTuple, ResumePolicy, metrics};
use serde_json::json;

static SERIAL: Mutex<()> = Mutex::new(());

fn origin(session: &str, op: &str, key: &str) -> OriginTuple {
    OriginTuple {
        principal: "p".to_owned(),
        client: "c".to_owned(),
        target: session.to_owned(),
        op: op.to_owned(),
        key: key.to_owned(),
    }
}

fn append_turn_events(
    ledger_path: &Path,
    start_seq: u64,
    turn: u64,
    include_run_start: bool,
    session: &str,
) -> u64 {
    let mut ledger =
        store::LockedLedger::open(ledger_path, schema::READER_VERSION).expect("ledger");
    let mut seq = start_seq;
    let mut push = |raw: serde_json::Value| {
        let event = Event::decode(&serde_json::to_vec(&raw).expect("json")).expect("decode");
        ledger
            .append_contract(event, store::BarrierContext::default())
            .expect("append");
    };

    let input_seq = seq;
    push(json!({
        "v": 1,
        "seq": input_seq,
        "ts": "2026-08-26T09:00:01.000Z",
        "kind": "input",
        "content": [{"type": "text", "text": format!("turn-{turn} prompt")}],
        "origin_key": format!("in-{input_seq}"),
        "origin_tuple": origin(session, "session.prompt", &format!("in-{input_seq}")),
    }));
    seq += 1;

    if include_run_start {
        push(json!({
            "v": 1,
            "seq": seq,
            "ts": "2026-08-26T09:00:02.000Z",
            "kind": "run_start",
            "run": "r1",
            "mode": "ordinary",
            "binary": "w",
            "config_digest": "cfg",
            "instruction_digest": "ins",
            "policy": "p",
            "recovery_ordinal": 0
        }));
        seq += 1;
    }

    push(json!({
        "v": 1,
        "seq": seq,
        "ts": "2026-08-26T09:00:02.000Z",
        "turn": turn,
        "kind": "turn_open",
        "trigger": {"inputs": [input_seq]}
    }));
    seq += 1;

    let epoch_id = format!("e-{turn}");
    push(json!({
        "v": 1,
        "seq": seq,
        "ts": "2026-08-26T09:00:02.000Z",
        "kind": "epoch",
        "id": epoch_id,
        "adapter": "fake",
        "model": "m",
        "reason": "initial",
        "renderer": 1,
        "system": {"asset": "sha256-aa", "digest": "d"},
        "tools": {"asset": "sha256-td", "digest": "td"}
    }));
    seq += 1;

    let attempt_id = format!("a-{turn}");
    push(json!({
        "v": 1,
        "seq": seq,
        "ts": "2026-08-26T09:00:02.000Z",
        "turn": turn,
        "kind": "attempt",
        "attempt": attempt_id,
        "epoch": epoch_id,
        "request": {
            "asset": "sha256-abababababababababababababababababababababababababababababababab",
            "bytes": 64
        },
        "wire_digest": format!("wd-{turn}"),
        "admits": [{"from": input_seq, "to": input_seq}]
    }));
    seq += 1;

    push(json!({
        "v": 1,
        "seq": seq,
        "ts": "2026-08-26T09:00:03.000Z",
        "turn": turn,
        "kind": "reasoning",
        "attempt": attempt_id,
        "content": format!("reasoning-{turn}")
    }));
    seq += 1;

    let call_id = format!("call-{turn}");
    push(json!({
        "v": 1,
        "seq": seq,
        "ts": "2026-08-26T09:00:03.000Z",
        "turn": turn,
        "kind": "tool_call",
        "attempt": attempt_id,
        "call": call_id,
        "name": "read",
        "args": {"path": "x"},
        "source": "provider"
    }));
    seq += 1;

    push(json!({
        "v": 1,
        "seq": seq,
        "ts": "2026-08-26T09:00:03.000Z",
        "turn": turn,
        "kind": "tool_result",
        "call": call_id,
        "outcome": "ok",
        "content": [{"type": "text", "text": "done"}]
    }));
    seq += 1;

    let attempt2_id = format!("a-{turn}-2");
    push(json!({
        "v": 1,
        "seq": seq,
        "ts": "2026-08-26T09:00:04.000Z",
        "turn": turn,
        "kind": "attempt",
        "attempt": attempt2_id,
        "epoch": epoch_id,
        "request": {
            "asset": "sha256-abababababababababababababababababababababababababababababababab",
            "bytes": 64
        },
        "wire_digest": format!("wd-{turn}-2"),
        "admits": []
    }));
    seq += 1;

    let out_seq = seq;
    push(json!({
        "v": 1,
        "seq": out_seq,
        "ts": "2026-08-26T09:00:05.000Z",
        "turn": turn,
        "kind": "output",
        "attempt": attempt2_id,
        "content": [{"type": "text", "text": format!("answer-{turn}")}],
        "final_answer": true,
        "usage": {"availability": "reported", "input_tokens": "1", "output_tokens": "1"},
        "sealed": {"version": 1, "adapter": "fake", "fragments": "[]"}
    }));
    seq += 1;

    push(json!({
        "v": 1,
        "seq": seq,
        "ts": "2026-08-26T09:00:05.000Z",
        "turn": turn,
        "kind": "settle",
        "outcome": "completed",
        "promoted_output_seq": out_seq
    }));
    seq += 1;
    seq
}

fn setup_session(root: &Path, session: &str, turns: u64) -> u64 {
    let endpoint = NativeEndpoint::open(root).expect("endpoint");
    endpoint
        .create_session(
            session,
            &test_support::execution_fixture(),
            "cfg",
            ResumePolicy::Never,
            "2026-08-26T09:00:00.000Z",
            &origin(session, "session.create", "create-1"),
        )
        .expect("create");
    let ledger_path = root.join("threads").join(session).join("main.jsonl");
    let mut seq = 2_u64;
    for turn in 1..=turns {
        seq = append_turn_events(&ledger_path, seq, turn, turn == 1, session);
    }
    seq
}

#[test]
fn repeated_history_hits_cache_without_reading_ledgers() {
    let _serial = SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = tempfile::tempdir().expect("root");
    let session = "018f0000-0000-7000-8000-000000000201";
    setup_session(root.path(), session, 15);

    let endpoint = NativeEndpoint::open(root.path()).expect("endpoint");
    let before_cold = metrics::snapshot();
    let cold_started = Instant::now();
    let cold_page = endpoint
        .history(session, None, Some(200))
        .expect("cold history");
    let cold_elapsed = cold_started.elapsed();
    let cold_work = metrics::snapshot().since(before_cold);

    assert!(cold_work.ledger_decodes > 0);
    assert!(cold_work.ledger_decode_bytes > 0);

    let before_warm = metrics::snapshot();
    let warm_started = Instant::now();
    let warm_page = endpoint
        .history(session, None, Some(200))
        .expect("warm history");
    let warm_seq = endpoint
        .reconcile_projection(session)
        .expect("warm reconcile_projection");
    let warm_elapsed = warm_started.elapsed();
    let warm_work = metrics::snapshot().since(before_warm);

    assert_eq!(warm_page, cold_page);
    assert_eq!(
        warm_seq,
        i64::try_from(warm_page.events.last().expect("events").event.seq).expect("seq")
    );
    assert_eq!(
        warm_work.ledger_decodes, 0,
        "cached history must not decode main.jsonl"
    );
    assert_eq!(
        warm_work.ledger_decode_bytes, 0,
        "cached history must not read main.jsonl bytes"
    );
    assert_eq!(
        warm_work.journal_parses, 0,
        "cached history must not re-parse endpoint.jsonl"
    );
    assert_eq!(
        warm_work.journal_parse_bytes, 0,
        "cached history must not re-read endpoint.jsonl bytes"
    );

    eprintln!(
        "[endpoint_cache::repeated_history] cold_decode_bytes={} warm_decode_bytes={} cold_journal_bytes={} warm_journal_bytes={} cold_us={} warm_us={}",
        cold_work.ledger_decode_bytes,
        warm_work.ledger_decode_bytes,
        cold_work.journal_parse_bytes,
        warm_work.journal_parse_bytes,
        cold_elapsed.as_micros(),
        warm_elapsed.as_micros(),
    );
}

#[test]
fn tail_appended_events_catch_up_incrementally_and_match_uncached_byte_for_byte() {
    let _serial = SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = tempfile::tempdir().expect("root");
    let session = "018f0000-0000-7000-8000-000000000202";
    let next_seq = setup_session(root.path(), session, 12);

    let endpoint = NativeEndpoint::open(root.path()).expect("endpoint");
    let initial_page = endpoint
        .history(session, None, Some(200))
        .expect("initial history");
    assert!(!initial_page.events.is_empty());

    let folder = root.path().join("threads").join(session);
    let main_path = folder.join("main.jsonl");
    let before_append_len = fs::metadata(&main_path).expect("meta").len();

    let next_seq = append_turn_events(&main_path, next_seq, 13, false, session);
    endpoint
        .rename_session_for_endpoint(
            session,
            "2026-08-26T09:01:00.000Z",
            &origin(session, "session.rename", "rename-13"),
            "Incremental Title",
        )
        .expect("rename");
    let _ = next_seq;
    let after_append_len = fs::metadata(&main_path).expect("meta").len();
    let tail_added_bytes = after_append_len - before_append_len;

    let before_inc = metrics::snapshot();
    let inc_started = Instant::now();
    let inc_page = endpoint
        .history(session, None, Some(300))
        .expect("incremental history");
    let inc_elapsed = inc_started.elapsed();
    let inc_work = metrics::snapshot().since(before_inc);

    // Incremental catch-up must decode only the 11 newly appended events, not the entire ledger,
    // and must not re-parse endpoint.jsonl.
    assert_eq!(inc_work.ledger_decodes, 11);
    assert!(
        inc_work.ledger_decode_bytes <= tail_added_bytes,
        "decoded {} bytes vs appended {} bytes (full ledger {} bytes)",
        inc_work.ledger_decode_bytes,
        tail_added_bytes,
        after_append_len
    );
    assert!(
        inc_work.ledger_decode_bytes * 4 < after_append_len,
        "incremental decode {} should be much smaller than full ledger {}",
        inc_work.ledger_decode_bytes,
        after_append_len
    );
    assert_eq!(inc_work.journal_parses, 0);
    assert_eq!(inc_work.journal_parse_bytes, 0);

    // Compare against a fresh uncached NativeEndpoint reconciling the exact same main.jsonl.
    let oracle_root = tempfile::tempdir().expect("oracle");
    let oracle_folder = oracle_root.path().join("threads").join(session);
    fs::create_dir_all(&oracle_folder).expect("oracle folder");
    fs::create_dir_all(oracle_root.path().join("archive")).expect("oracle archive");
    fs::copy(&main_path, oracle_folder.join("main.jsonl")).expect("copy ledger");

    let oracle = NativeEndpoint::open(oracle_root.path()).expect("oracle endpoint");
    let before_full = metrics::snapshot();
    let full_started = Instant::now();
    let full_page = oracle
        .history(session, None, Some(300))
        .expect("oracle history");
    let full_elapsed = full_started.elapsed();
    let full_work = metrics::snapshot().since(before_full);

    assert_eq!(inc_page, full_page);
    assert_eq!(
        fs::read(folder.join(JOURNAL_FILE)).expect("inc journal"),
        fs::read(oracle_folder.join(JOURNAL_FILE)).expect("oracle journal"),
        "incremental catch-up must match uncached projection byte-for-byte"
    );

    eprintln!(
        "[endpoint_cache::tail_append] full_decode_bytes={} inc_decode_bytes={} full_journal_parse_bytes={} inc_journal_parse_bytes={} full_us={} inc_us={}",
        full_work.ledger_decode_bytes,
        inc_work.ledger_decode_bytes,
        full_work.journal_parse_bytes,
        inc_work.journal_parse_bytes,
        full_elapsed.as_micros(),
        inc_elapsed.as_micros(),
    );
}

#[test]
fn truncation_file_swap_and_outdated_journal_version_invalidate_and_rebuild() {
    let _serial = SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let root = tempfile::tempdir().expect("root");
    let session = "018f0000-0000-7000-8000-000000000203";
    setup_session(root.path(), session, 4);

    let endpoint = NativeEndpoint::open(root.path()).expect("endpoint");
    let full_4 = endpoint.history(session, None, Some(200)).expect("full 4");
    let folder = root.path().join("threads").join(session);
    let main_path = folder.join("main.jsonl");
    let journal_path = folder.join(JOURNAL_FILE);

    // 1. Truncate main.jsonl back to first 11 lines (genesis + turn 1): cache must invalidate
    //    and re-decode from byte 0 rather than hitting cache or failing.
    let full_bytes = fs::read(&main_path).expect("read main");
    let lines: Vec<&[u8]> = full_bytes
        .split(|b| *b == b'\n')
        .filter(|line| !line.is_empty())
        .collect();
    let mut truncated_bytes = Vec::new();
    for line in &lines[..11] {
        truncated_bytes.extend_from_slice(line);
        truncated_bytes.push(b'\n');
    }
    fs::write(&main_path, &truncated_bytes).expect("truncate main");

    let before_trunc = metrics::snapshot();
    let truncated_page = endpoint
        .history(session, None, Some(200))
        .expect("after truncation");
    let trunc_work = metrics::snapshot().since(before_trunc);
    assert_eq!(trunc_work.ledger_decodes, 11);
    assert!(!truncated_page.events.is_empty());
    assert_eq!(truncated_page, full_4);

    // 2. Replace main.jsonl via atomic file swap (new inode) with a fresh 2-line ledger and
    //    remove endpoint.jsonl to verify clean rebuild under new inode.
    let swap_root = tempfile::tempdir().expect("swap");
    setup_session(swap_root.path(), session, 1);
    let swap_main = swap_root
        .path()
        .join("threads")
        .join(session)
        .join("main.jsonl");
    let staged = folder.join("main.swap.tmp");
    fs::copy(&swap_main, &staged).expect("copy swap");
    fs::rename(&staged, &main_path).expect("atomic swap");
    let _ = fs::remove_file(&journal_path);

    let after_swap = endpoint
        .history(session, None, Some(200))
        .expect("after swap");
    let uncached = NativeEndpoint::open(swap_root.path())
        .expect("uncached")
        .history(session, None, Some(200))
        .expect("uncached history");
    assert_eq!(after_swap, uncached);

    // 3. Overwrite endpoint.jsonl with an outdated journal version (v: 2) while main.jsonl is
    //    unchanged: cache must detect the external change, retire v: 2, and rebuild byte-for-byte.
    fs::write(
        &journal_path,
        b"{\"event\":{\"data\":{},\"eventType\":\"turn/start\",\"seq\":0,\"time\":1.0},\"kernel_seqs\":[1],\"slot\":\"turn-start\",\"v\":2}\n",
    )
    .expect("write outdated journal");

    let rebuilt_page = endpoint
        .history(session, None, Some(200))
        .expect("rebuilt after outdated journal");
    assert_eq!(rebuilt_page, uncached);
    assert_eq!(
        fs::read(&journal_path).expect("rebuilt bytes"),
        fs::read(
            swap_root
                .path()
                .join("threads")
                .join(session)
                .join(JOURNAL_FILE)
        )
        .expect("oracle bytes"),
    );

    // 4. Re-append another turn after rebuild to verify cache remains valid for future catch-up.
    let ledger = store::LockedLedger::open(&main_path, schema::READER_VERSION).expect("ledger");
    let next_seq = ledger.projection().map_or(1, |p| p.last_seq + 1);
    drop(ledger);
    append_turn_events(&main_path, next_seq, 2, false, session);
    let after_reappend = endpoint
        .history(session, None, Some(200))
        .expect("after reappend");
    assert!(after_reappend.events.len() > rebuilt_page.events.len());

    // 5. External alteration of endpoint.jsonl invalidates cache:
    //    (a) Torn trailing bytes (no LF) are repaired by EndpointJournal::open and rebuild cleanly.
    let mut torn = fs::read(&journal_path).expect("read journal");
    torn.extend_from_slice(b"{\"torn\":");
    fs::write(&journal_path, &torn).expect("torn journal tail");
    let repaired = endpoint
        .history(session, None, Some(200))
        .expect("repaired history");
    assert_eq!(repaired, after_reappend);

    //    (b) Complete corrupt LF-terminated line fails closed instead of serving stale cache.
    let mut bad = fs::read(&journal_path).expect("read journal");
    bad.extend_from_slice(b"{\"corrupt\":true}\n");
    fs::write(&journal_path, &bad).expect("corrupt journal line");
    assert!(endpoint.history(session, None, Some(200)).is_err());
    let _ = IJsonValue::parse_str("[]");
}
