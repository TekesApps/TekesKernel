use schema::validate_ledger;
use serde_json::{Value, json};

const TS: &str = "2026-09-06T00:00:00.000Z";
const THREAD: &str = "018f0000-0000-7000-8000-000000000009";

fn canonical_ledger(rows: &[Value]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for event in rows {
        bytes.extend(serde_json_canonicalizer::to_vec(event).expect("canonical"));
        bytes.push(b'\n');
    }
    bytes
}

fn base_rows() -> Vec<Value> {
    vec![
        json!({
            "v": 1,
            "seq": 1,
            "kind": "genesis",
            "ts": TS,
            "format": 1,
            "thread": THREAD,
            "workspace": "ws",
            "config": {"digest": "cfg"},
            "resume": "never",
            "min_reader": 1,
            "min_writer": 1,
            "origin_key": "create",
            "origin_tuple": {
                "principal": "p",
                "client": "cli",
                "target": THREAD,
                "op": "create",
                "key": "create"
            }
        }),
        json!({
            "v": 1,
            "seq": 2,
            "kind": "input",
            "ts": TS,
            "content": [{"type": "text", "text": "run check"}],
            "origin_key": "i1",
            "origin_tuple": {
                "principal": "p",
                "client": "cli",
                "target": THREAD,
                "op": "submit",
                "key": "i1"
            }
        }),
        json!({"v": 1, "seq": 3, "kind": "turn_open", "ts": TS, "turn": 1, "trigger": {"inputs": [2]}}),
    ]
}

#[test]
fn ledger_fold_accepts_machine_tokens_and_progress_while_preserving_legacy_replay() {
    let mut rows = base_rows();
    rows.extend([
        json!({
            "v": 1,
            "seq": 4,
            "turn": 1,
            "kind": "tool_call",
            "ts": TS,
            "attempt": "a1",
            "call": "c1",
            "name": "read",
            "args": {"path": "README.md"},
            "source": "provider",
            "category": "filesystem"
        }),
        json!({
            "v": 1,
            "seq": 5,
            "turn": 1,
            "kind": "tool_result",
            "ts": TS,
            "call": "c1",
            "outcome": "ok",
            "content": [{"type": "text", "text": "ok"}],
            "meta": {"cached": true},
            "category": "filesystem",
            "progress": {
                "completed": 3,
                "total": 3,
                "phase": "completed",
                "unit": "files"
            }
        }),
        json!({
            "v": 1,
            "seq": 6,
            "turn": 1,
            "kind": "tool_call",
            "ts": TS,
            "attempt": "a1",
            "call": "c2",
            "name": "shell",
            "args": {"cmd": "ls"},
            "source": "provider"
        }),
        json!({
            "v": 1,
            "seq": 7,
            "turn": 1,
            "kind": "tool_result",
            "ts": TS,
            "call": "c2",
            "outcome": "ok"
        }),
        json!({
            "v": 1,
            "seq": 8,
            "turn": 1,
            "kind": "error",
            "ts": TS,
            "recoverable": true,
            "classification": "rate_limit",
            "code": "http_429",
            "remediation": "retry_with_backoff",
            "detail": "429"
        }),
        json!({
            "v": 1,
            "seq": 9,
            "turn": 1,
            "kind": "error",
            "ts": TS,
            "recoverable": false,
            "classification": "internal"
        }),
        json!({"v": 1, "seq": 10, "turn": 1, "kind": "settle", "ts": TS, "outcome": "completed"}),
    ]);
    let projection = validate_ledger(&canonical_ledger(&rows), schema::READER_VERSION)
        .expect("ledger with machine tokens and legacy events validates");
    assert_eq!(projection.last_seq, 10);
}

#[test]
fn machine_tokens_and_progress_reject_localized_prose_and_invalid_ranges() {
    for invalid_event in [
        json!({
            "v": 1,
            "seq": 4,
            "turn": 1,
            "kind": "error",
            "ts": TS,
            "recoverable": true,
            "classification": "rate_limit",
            "code": "Rate limit exceeded"
        }),
        json!({
            "v": 1,
            "seq": 4,
            "turn": 1,
            "kind": "error",
            "ts": TS,
            "recoverable": true,
            "classification": "rate_limit",
            "remediation": "请稍后重试"
        }),
        json!({
            "v": 1,
            "seq": 4,
            "turn": 1,
            "kind": "error",
            "ts": TS,
            "recoverable": true,
            "classification": "rate_limit",
            "code": ""
        }),
        json!({
            "v": 1,
            "seq": 4,
            "turn": 1,
            "kind": "tool_call",
            "ts": TS,
            "attempt": "a1",
            "call": "c1",
            "name": "read",
            "args": {},
            "source": "provider",
            "category": "File System"
        }),
    ] {
        let mut rows = base_rows();
        rows.push(invalid_event);
        assert!(validate_ledger(&canonical_ledger(&rows), schema::READER_VERSION).is_err());
    }

    for invalid_result in [
        json!({
            "v": 1,
            "seq": 5,
            "turn": 1,
            "kind": "tool_result",
            "ts": TS,
            "call": "c1",
            "outcome": "ok",
            "category": "Bad Category"
        }),
        json!({
            "v": 1,
            "seq": 5,
            "turn": 1,
            "kind": "tool_result",
            "ts": TS,
            "call": "c1",
            "outcome": "ok",
            "progress": {"completed": 5, "total": 3}
        }),
        json!({
            "v": 1,
            "seq": 5,
            "turn": 1,
            "kind": "tool_result",
            "ts": TS,
            "call": "c1",
            "outcome": "ok",
            "progress": {"completed": 1, "total": 2, "phase": "In Progress"}
        }),
        json!({
            "v": 1,
            "seq": 5,
            "turn": 1,
            "kind": "tool_result",
            "ts": TS,
            "call": "c1",
            "outcome": "ok",
            "progress": {"completed": 1, "total": 2, "unit": "字节"}
        }),
    ] {
        let mut rows = base_rows();
        rows.push(json!({
            "v": 1,
            "seq": 4,
            "turn": 1,
            "kind": "tool_call",
            "ts": TS,
            "attempt": "a1",
            "call": "c1",
            "name": "read",
            "args": {},
            "source": "provider"
        }));
        rows.push(invalid_result);
        assert!(validate_ledger(&canonical_ledger(&rows), schema::READER_VERSION).is_err());
    }
}
