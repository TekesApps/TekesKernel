use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::{Arc, Mutex, Weak};

use schema::{Event, EventKind, IJsonValue, OriginTuple, ResumePolicy, SeqRange};
use serde_json::{Value, json};
use store::{AppendOutcome, ConditionalAppendOutcome, SyncPolicy, ThreadStore, scan_valid_prefix};
use thiserror::Error;

use crate::journal::FileFingerprint;
use crate::projection::timestamp_millis;
use crate::{
    EndpointJournal, HistoryPage, JOURNAL_FILE, JournalRecord, Projector, history_page,
    validate_session_id,
};

pub const AUTOMATIC_TITLE_SEED_OPERATION: &str = "automatic-title.seed";
pub const AUTOMATIC_TITLE_REFINE_OPERATION: &str = "automatic-title.refine";
pub const SESSION_NOTICE_OPERATION: &str = "session-notice.record";

/// A host-authored, turn-independent fact about the session's runtime that the
/// transcript must show: a launch that ran degraded (`warning`) or an input that
/// will not run at all (`error`). It is a `meta` record so it needs no open
/// turn, and it is keyed so a repeated identical notice folds into one line.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SessionNotice {
    pub severity: SessionNoticeSeverity,
    pub classification: String,
    pub operation: String,
    pub message: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SessionNoticeSeverity {
    Warning,
    Error,
}

impl SessionNoticeSeverity {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MutationReceipt {
    pub seq: u64,
    pub deduplicated: bool,
}

impl From<AppendOutcome> for MutationReceipt {
    fn from(value: AppendOutcome) -> Self {
        Self {
            seq: value.seq,
            deduplicated: value.deduplicated,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArchiveResult {
    pub archived_session_ids: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnarchiveResult {
    pub session_id: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SessionInventoryItem {
    pub session_id: String,
    pub cwd: String,
    pub title: Option<String>,
    pub updated_at: u64,
    pub archived: bool,
    /// Lock evidence: a live line holder or a worker the caller registered.
    /// Combined with `lifecycle` by the carrier into the classified tail state.
    pub running: bool,
    pub blank: bool,
    pub as_of_seq: u64,
    pub lifecycle: schema::LifecycleFacts,
    /// The session's durable permission mode (`threads/<id>/permission-mode.json`);
    /// the default mode when the record is absent or unreadable.
    pub permission_mode: String,
    pub identity_profile: Option<String>,
    /// Summary of the session's genesis preset, when it has one.
    pub preset: Option<Value>,
    /// Genesis `ephemeral: true`: a scratch ledger that never joins a
    /// workspace, cannot be archived, and disappears on discard or restart.
    pub ephemeral: bool,
}

/// File name of the durable per-session permission mode record (owned by the
/// engine crate; mirrored here so inventory needs no engine dependency).
const PERMISSION_MODE_FILE: &str = "permission-mode.json";
const DEFAULT_PERMISSION_MODE: &str = "workspace-write";

/// The Session's immutable recorded cwd; inventory reads no configuration assets.
#[must_use]
pub fn genesis_cwd(_folder: &Path, genesis: &schema::Event) -> String {
    genesis.string_field("cwd").unwrap_or_default().to_owned()
}

/// The mode a session folder declares, or the default when the record is
/// absent or malformed (the worker applies the same fallback).
/// Inventory summary of a genesis preset (`{base, layers, digest}`); `None`
/// for an identity-profile session or an unreadable preset.
#[must_use]
pub fn genesis_preset_summary(genesis: &schema::Event) -> Option<Value> {
    let raw = serde_json::to_value(genesis.raw()).ok()?;
    let preset = tools::ResolvedPreset::from_genesis(raw.get("preset")?).ok()?;
    Some(preset.summary())
}

pub fn permission_mode_of(folder: &Path) -> String {
    let Ok(bytes) = fs::read(folder.join(PERMISSION_MODE_FILE)) else {
        return DEFAULT_PERMISSION_MODE.to_owned();
    };
    serde_json::from_slice::<serde_json::Value>(&bytes)
        .ok()
        .and_then(|value| value.get("mode")?.as_str().map(str::to_owned))
        .filter(|mode| {
            matches!(
                mode.as_str(),
                "read-only" | "workspace-write" | "danger-full-access"
            )
        })
        .unwrap_or_else(|| DEFAULT_PERMISSION_MODE.to_owned())
}

/// The row of a thread whose card classifies Fresh; `None` for any other state.
fn card_item(
    folder: &Path,
    session_id: &str,
    archived: bool,
    running: bool,
) -> Option<SessionInventoryItem> {
    let card = store::card::read_card(folder)?;
    let classified = store::card::classify(folder, &card).ok()?;
    if classified.freshness() != store::card::Freshness::Fresh {
        return None;
    }
    let main = card.lines.first()?;
    if main.file != "main.jsonl" {
        return None;
    }
    Some(SessionInventoryItem {
        session_id: session_id.to_owned(),
        cwd: card.summary.cwd.clone().unwrap_or_else(|| {
            store::read_genesis(folder.join("main.jsonl"))
                .ok()
                .flatten()
                .map(|g| genesis_cwd(folder, &g))
                .unwrap_or_default()
        }),
        title: card.summary.title.clone(),
        updated_at: card.summary.updated_ms,
        archived,
        running,
        blank: card.summary.blank,
        as_of_seq: main.last_seq,
        lifecycle: main.facts.clone(),
        permission_mode: permission_mode_of(folder),
        identity_profile: card.summary.identity_profile.clone(),
        preset: card.summary.preset.clone(),
        ephemeral: card.summary.ephemeral,
    })
}

/// The `updatedAt` of a thread: the timestamp of its last record, in epoch milliseconds.
pub fn card_updated_ms(projection: &schema::LedgerProjection) -> Result<u64, NativeEndpointError> {
    Ok(projection
        .events
        .last()
        .and_then(|event| event.string_field("ts"))
        .ok_or(NativeEndpointError::InventoryTimestamp)
        .and_then(|value| timestamp_millis(value).map_err(NativeEndpointError::from))?
        as u64)
}

/// The timestamp (epoch milliseconds) of the last complete record of a ledger file, read from
/// its last 64 KiB only. A placeholder List row uses it for `updatedAt`, the same value a
/// verified row has, so the row does not move when its upsert arrives (O-final m6). `None` when
/// the tail window holds no complete record with a valid `ts`.
#[must_use]
pub fn last_record_updated_ms(path: &Path) -> Option<u64> {
    use std::io::{Read, Seek, SeekFrom};
    const WINDOW: u64 = 64 * 1024;
    let mut file = fs::File::open(path).ok()?;
    let length = file.metadata().ok()?.len();
    let start = length.saturating_sub(WINDOW);
    file.seek(SeekFrom::Start(start)).ok()?;
    let mut bytes = Vec::new();
    file.take(WINDOW).read_to_end(&mut bytes).ok()?;
    // complete records end at the last LF; the one before the final LF is the last record
    let end = bytes.iter().rposition(|byte| *byte == b'\n')?;
    let line_start = bytes[..end]
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map(|index| index + 1)
        .or((start == 0).then_some(0))?;
    let record: Value = serde_json::from_slice(&bytes[line_start..end]).ok()?;
    let millis = timestamp_millis(record.get("ts")?.as_str()?).ok()?;
    Some(millis as u64)
}

/// The List-row facts of a thread, derived from its folded ledger. `list_sessions` and the
/// thread card both use this single derivation so a card can never disagree with a scan.
pub fn card_summary(
    projection: &schema::LedgerProjection,
) -> Result<store::card::CardSummary, NativeEndpointError> {
    let genesis = projection.events.first().ok_or_else(|| {
        NativeEndpointError::Store(store::StoreError::Corruption(
            "ledger has no genesis".to_owned(),
        ))
    })?;
    let title = projection
        .events
        .iter()
        .rev()
        .find_map(|event| event.string_field("title"))
        .map(str::to_owned);
    let updated_ms = card_updated_ms(projection)?;
    let preset = genesis_preset_summary(genesis);
    let identity_profile = match genesis.string_field("identity_profile") {
        None if preset.is_some() => None,
        None => Some("coding".to_owned()),
        Some("coding" | "general") => genesis.string_field("identity_profile").map(str::to_owned),
        _ => projection.events.iter().find_map(|event| {
            if event.kind() != &EventKind::State
                || event.string_field("subkind") != Some("identity.selected")
            {
                return None;
            }
            serde_json::to_value(event.raw())
                .ok()?
                .get("payload")?
                .get("profile")?
                .as_str()
                .map(str::to_owned)
        }),
    };
    let scope =
        schema::effective_session_genesis(&projection.events)?.expect("genesis checked above");
    Ok(store::card::CardSummary {
        cwd: scope.get("cwd").and_then(Value::as_str).map(str::to_owned),
        created: genesis.string_field("ts").unwrap_or_default().to_owned(),
        updated_ms,
        title,
        identity_profile,
        preset,
        ephemeral: genesis.is_ephemeral_genesis(),
        blank: projection.lifecycle.latest_turn.is_none(),
    })
}

const MAX_PROJECTION_CACHE_SESSIONS: usize = 64;

struct SessionProjectionEntry {
    main_fp: FileFingerprint,
    valid_byte_offset: u64,
    validator: schema::LedgerValidator,
    projector: Projector,
    endpoint_fp: FileFingerprint,
    records: Arc<Vec<JournalRecord>>,
    last_used: u64,
}

#[derive(Default)]
struct SessionProjectionCache {
    entries: HashMap<String, SessionProjectionEntry>,
    in_flight: HashMap<String, Weak<Mutex<()>>>,
    next_tick: u64,
}

impl SessionProjectionCache {
    fn touch_get(
        &mut self,
        session_id: &str,
        main_fp: &FileFingerprint,
        endpoint_fp: Option<&FileFingerprint>,
    ) -> Option<Arc<Vec<JournalRecord>>> {
        let endpoint_fp = endpoint_fp?;
        let entry = self.entries.get_mut(session_id)?;
        if &entry.main_fp == main_fp && &entry.endpoint_fp == endpoint_fp {
            self.next_tick = self.next_tick.saturating_add(1);
            entry.last_used = self.next_tick;
            Some(entry.records.clone())
        } else {
            None
        }
    }

    fn insert(&mut self, session_id: String, mut entry: SessionProjectionEntry) {
        if !self.entries.contains_key(&session_id)
            && self.entries.len() >= MAX_PROJECTION_CACHE_SESSIONS
            && let Some(oldest_key) = self
                .entries
                .iter()
                .min_by_key(|(_, candidate)| candidate.last_used)
                .map(|(key, _)| key.clone())
        {
            self.entries.remove(&oldest_key);
        }
        self.next_tick = self.next_tick.saturating_add(1);
        entry.last_used = self.next_tick;
        self.entries.insert(session_id, entry);
    }

    fn session_lock(&mut self, session_id: &str) -> Arc<Mutex<()>> {
        self.in_flight.retain(|_, weak| weak.strong_count() > 0);
        if let Some(existing) = self.in_flight.get(session_id).and_then(Weak::upgrade) {
            return existing;
        }
        let lock = Arc::new(Mutex::new(()));
        self.in_flight
            .insert(session_id.to_owned(), Arc::downgrade(&lock));
        lock
    }
}

pub struct NativeEndpoint {
    store: ThreadStore,
    projection_cache: Mutex<SessionProjectionCache>,
}

impl NativeEndpoint {
    pub fn open(root: impl AsRef<Path>) -> Result<Self, NativeEndpointError> {
        Ok(Self {
            store: ThreadStore::open(root)?,
            projection_cache: Mutex::new(SessionProjectionCache::default()),
        })
    }

    pub fn open_with_sync(
        root: impl AsRef<Path>,
        sync: Arc<dyn SyncPolicy>,
    ) -> Result<Self, NativeEndpointError> {
        Ok(Self {
            store: ThreadStore::open_with_sync(root, sync)?,
            projection_cache: Mutex::new(SessionProjectionCache::default()),
        })
    }

    #[must_use]
    pub fn capabilities() -> BTreeSet<&'static str> {
        [
            "session.models",
            "session.create",
            "session.prompt",
            "session.updateQueue",
            "session.cancel",
            "session.rename",
            "session.fork",
            "session.discard",
            "workspace.archiveSession",
            "workspace.unarchiveSession",
        ]
        .into_iter()
        .collect()
    }

    /// The List by scanning every ledger: the oracle the card-derived rows are tested against,
    /// and the fallback when a thread has no trusted card.
    pub fn list_sessions(
        &self,
        running: &HashSet<String>,
    ) -> Result<Vec<SessionInventoryItem>, NativeEndpointError> {
        self.list_sessions_with(running, false)
    }

    /// The List preferring thread cards: a thread whose card classifies Fresh is described by
    /// the card (no ledger is decoded); any other thread is scanned exactly as `list_sessions`
    /// does. Rows are identical either way.
    pub fn list_sessions_cached(
        &self,
        running: &HashSet<String>,
    ) -> Result<Vec<SessionInventoryItem>, NativeEndpointError> {
        self.list_sessions_with(running, true)
    }

    fn list_sessions_with(
        &self,
        running: &HashSet<String>,
        prefer_cards: bool,
    ) -> Result<Vec<SessionInventoryItem>, NativeEndpointError> {
        let mut items = Vec::new();
        for (area, archived) in [("threads", false), ("archive", true)] {
            for entry in fs::read_dir(self.store.root().join(area))? {
                let entry = entry?;
                if !entry.file_type()?.is_dir() {
                    continue;
                }
                let session_id = entry.file_name().to_string_lossy().into_owned();
                validate_session_id(&session_id)?;
                let is_running = !archived
                    && (running.contains(&session_id)
                        || self.store.session_has_live_line_holder(&session_id)?);
                if prefer_cards
                    && let Some(item) = card_item(&entry.path(), &session_id, archived, is_running)
                {
                    items.push(item);
                    continue;
                }
                let bytes = fs::read(entry.path().join("main.jsonl"))?;
                let scan = scan_valid_prefix(&bytes, schema::READER_VERSION);
                let projection = scan.projection.ok_or_else(|| {
                    NativeEndpointError::Store(store::StoreError::Corruption(format!(
                        "session {session_id} has no valid genesis prefix"
                    )))
                })?;
                let summary = card_summary(&projection).map_err(|error| match error {
                    NativeEndpointError::Store(store::StoreError::Corruption(_)) => {
                        NativeEndpointError::Store(store::StoreError::Corruption(format!(
                            "session {session_id} has no genesis"
                        )))
                    }
                    other => other,
                })?;
                items.push(SessionInventoryItem {
                    permission_mode: permission_mode_of(&entry.path()),
                    identity_profile: summary.identity_profile,
                    preset: summary.preset,
                    ephemeral: summary.ephemeral,
                    cwd: summary.cwd.unwrap_or_else(|| {
                        genesis_cwd(
                            &entry.path(),
                            projection.events.first().expect("validated genesis"),
                        )
                    }),
                    title: summary.title,
                    updated_at: summary.updated_ms,
                    running: is_running,
                    blank: summary.blank,
                    as_of_seq: projection.last_seq,
                    lifecycle: projection.lifecycle,
                    session_id,
                    archived,
                });
            }
        }
        items.sort_by(|left, right| left.session_id.as_bytes().cmp(right.session_id.as_bytes()));
        Ok(items)
    }

    pub fn models(
        snapshot: &profile::ConfigSnapshot,
        failures: IJsonValue,
    ) -> Result<IJsonValue, NativeEndpointError> {
        let selected_provider = snapshot
            .session_settings
            .as_ref()
            .map(|settings| &settings.provider)
            .or(snapshot.settings.default_provider.as_ref());
        let selected_model = snapshot
            .session_settings
            .as_ref()
            .map(|settings| &settings.model)
            .or(snapshot.settings.default_model.as_ref());
        let groups = snapshot
            .providers
            .providers
            .iter()
            .map(|provider| {
                json!({
                    "id": provider.id,
                    "name": provider.id,
                    "models": provider.models.iter().filter(|model| model.enabled).map(|model| {
                        json!({"id": model.id, "name": model.id,
                            "contextWindow": model.context_window_tokens})
                    }).collect::<Vec<_>>()
                })
            })
            .collect::<Vec<_>>();
        let routable = selected_provider
            .zip(selected_model)
            .is_some_and(|(provider, model)| {
                snapshot.providers.providers.iter().any(|candidate| {
                    candidate.id == *provider
                        && candidate
                            .models
                            .iter()
                            .any(|candidate| candidate.id == *model && candidate.enabled)
                })
            });
        let mut current = json!({
            "provider": selected_provider.cloned().unwrap_or_default(),
            "model": selected_model.cloned().unwrap_or_default(),
        });
        if let Some(effort) = snapshot
            .session_settings
            .as_ref()
            .and_then(|settings| settings.reasoning_effort.as_ref())
        {
            current["reasoningEffort"] = Value::String(effort.clone());
        }
        let value = json!({
            "current": current,
            "routable": routable,
            "groups": groups,
            "failures": failures
        });
        Ok(IJsonValue::parse(&serde_json::to_vec(&value)?)?)
    }

    /// Resolve the immutable configuration view which the next worker spawn
    /// for `session_id` would capture. Session-local model selection is read
    /// from the thread folder and therefore precedes workspace/global
    /// defaults exactly as it does at launch.
    pub fn session_config_snapshot(
        &self,
        session_id: &str,
    ) -> Result<profile::ConfigSnapshot, NativeEndpointError> {
        validate_session_id(session_id)?;
        let scope = profile::SessionScope::for_session_folder(self.active_folder(session_id)?)?;
        let repository = profile::ConfigRepository::open(self.store.root())?;
        Ok(scope.config(&repository)?)
    }

    /// Freeze user-selected execution settings at input admission, before worker startup or
    /// provider I/O. The immutable config asset retains the rest of the submission context.
    pub fn submission_snapshot(&self, session_id: &str) -> Result<IJsonValue, NativeEndpointError> {
        let config = self.session_config_snapshot(session_id)?;
        let assets = store::AssetStore::new(self.active_folder(session_id)?.join("assets"))?;
        let (digest, _) = config.publish(&assets)?;
        Self::submission_metadata(&config, &digest)
    }

    pub fn submission_metadata(
        config: &profile::ConfigSnapshot,
        digest: &str,
    ) -> Result<IJsonValue, NativeEndpointError> {
        let provider = config
            .session_settings
            .as_ref()
            .map(|s| s.provider.as_str())
            .or(config.settings.default_provider.as_deref());
        let model = config
            .session_settings
            .as_ref()
            .map(|s| s.model.as_str())
            .or(config.settings.default_model.as_deref());
        Ok(IJsonValue::parse(&serde_json::to_vec(&json!({
            "configDigest": digest, "provider": provider, "model": model,
            "reasoningEffort": config.session_settings.as_ref().and_then(|s| s.reasoning_effort.as_deref()),
        }))?)?)
    }

    /// Older input records predate submission snapshots. Their turn's immutable run config
    /// still records the selection. Expose that recorded fact without changing journal identity
    /// or consulting today's mutable session settings. Missing historical assets do not hide history.
    pub fn hydrate_historical_submissions(
        &self,
        session_id: &str,
        entries: &mut [crate::SessionHistoryEntry],
    ) {
        // Only a user message without its own submission snapshot needs the ledger. A page
        // with none (every message the current Kernel wrote, or a page of assistant events)
        // does not decode the thread at all.
        let needs_history = entries.iter().any(|entry| {
            entry.event.event_type == "user/message"
                && serde_json::to_value(&entry.event.data)
                    .is_ok_and(|data| data.get("submission").is_none())
        });
        if !needs_history {
            return;
        }
        let Ok(folder) = self.active_folder(session_id) else {
            return;
        };
        let Ok(bytes) = fs::read(folder.join("main.jsonl")) else {
            return;
        };
        let Some(projection) = scan_valid_prefix(&bytes, schema::READER_VERSION).projection else {
            return;
        };
        let Ok(assets) = store::AssetStore::new(folder.join("assets")) else {
            return;
        };
        let mut digest = None;
        let mut inputs = std::collections::BTreeMap::new();
        let mut submissions = std::collections::BTreeMap::new();
        for event in &projection.events {
            let Ok(value) = serde_json::to_value(event.raw()) else {
                continue;
            };
            match event.kind() {
                EventKind::Genesis => {
                    digest = value
                        .get("config")
                        .and_then(|c| c.get("digest"))
                        .and_then(Value::as_str)
                        .map(str::to_owned);
                }
                EventKind::RunStart => {
                    digest = value
                        .get("config_digest")
                        .and_then(Value::as_str)
                        .map(str::to_owned);
                }
                EventKind::Input => {
                    inputs.insert(event.seq(), value);
                }
                EventKind::TurnOpen => {
                    let Some(seqs) = value
                        .get("trigger")
                        .and_then(|t| t.get("inputs"))
                        .and_then(Value::as_array)
                    else {
                        continue;
                    };
                    let historical = digest.as_deref().and_then(|digest| {
                        let bytes = assets.read_verified(&format!("sha256-{digest}")).ok()?;
                        let config = profile::ConfigSnapshot::decode(&bytes).ok()?;
                        Self::submission_metadata(&config, digest).ok()
                    });
                    for seq in seqs.iter().filter_map(Value::as_u64) {
                        let submission = inputs
                            .get(&seq)
                            .and_then(|input| input.get("submission"))
                            .and_then(|s| IJsonValue::parse(&serde_json::to_vec(s).ok()?).ok())
                            .or_else(|| historical.clone());
                        if let Some(submission) = submission {
                            submissions.insert(format!("input-{seq}"), submission);
                        }
                    }
                }
                _ => {}
            }
        }
        for entry in entries {
            if entry.event.event_type != "user/message" {
                continue;
            }
            let Ok(mut data) = serde_json::to_value(&entry.event.data) else {
                continue;
            };
            if data.get("submission").is_some() {
                continue;
            }
            let Some(submission) = data
                .get("id")
                .and_then(Value::as_str)
                .and_then(|id| submissions.get(id))
            else {
                continue;
            };
            let Ok(value) = serde_json::to_value(submission) else {
                continue;
            };
            data["submission"] = value;
            if let Ok(bytes) = serde_json::to_vec(&data)
                && let Ok(value) = IJsonValue::parse(&bytes)
            {
                entry.event.data = value;
            }
        }
    }

    pub fn create_session(
        &self,
        session_id: &str,
        execution: &schema::ExecutionConfig,
        config_digest: &str,
        resume: ResumePolicy,
        timestamp: &str,
        origin: &OriginTuple,
    ) -> Result<bool, NativeEndpointError> {
        validate_session_id(session_id)?;
        if origin.target != session_id {
            return Err(NativeEndpointError::Origin);
        }
        let execution =
            profile::ConfigRepository::open(self.store.root())?.normalize_execution(execution)?;
        let genesis = event(
            json!({"v":1,"seq":1,"ts":timestamp,"kind":"genesis","thread":session_id,"cwd":execution.cwd,"execution":execution,"format":1,"min_reader":schema::EXECUTION_READER,"min_writer":1,"resume":resume,"config":{"digest":config_digest},"origin_key":origin.key,"origin_tuple":origin}),
        )?;
        let created = self
            .store
            .create_thread(session_id, genesis)
            .map_err(map_store_error)?
            .created;
        if created {
            self.invalidate_session_cache(session_id);
        }
        Ok(created)
    }

    pub fn prompt(
        &self,
        session_id: &str,
        timestamp: &str,
        origin: &OriginTuple,
        content: IJsonValue,
        steer: bool,
    ) -> Result<MutationReceipt, NativeEndpointError> {
        self.prompt_with_operation(session_id, timestamp, origin, content, steer, "submit")
    }

    pub fn prompt_for_endpoint(
        &self,
        session_id: &str,
        timestamp: &str,
        origin: &OriginTuple,
        content: IJsonValue,
        steer: bool,
    ) -> Result<MutationReceipt, NativeEndpointError> {
        self.prompt_with_operation(
            session_id,
            timestamp,
            origin,
            content,
            steer,
            "session.prompt",
        )
    }

    fn prompt_with_operation(
        &self,
        session_id: &str,
        timestamp: &str,
        origin: &OriginTuple,
        content: IJsonValue,
        steer: bool,
        operation: &str,
    ) -> Result<MutationReceipt, NativeEndpointError> {
        self.validate_origin(session_id, origin, operation)?;
        let outcome = self
            .store
            .append_keyed_with_projection_if(session_id, origin, |seq, projection| {
                if steer && !projection.lifecycle.steer_window_open() {
                    return Ok(None);
                }
                let submission = self.submission_snapshot(session_id).map_err(store_error)?;
                let mut value = json!({
                    "v": 1, "seq": seq, "ts": timestamp, "kind": "input",
                    "content": content, "origin_key": origin.key, "origin_tuple": origin,
                    "submission": submission,
                });
                if steer {
                    value["steer"] = Value::Bool(true);
                }
                event(value).map(Some).map_err(store_error)
            })
            .map_err(map_store_error)?;
        match outcome {
            ConditionalAppendOutcome::Appended(appended) => Ok(appended.into()),
            ConditionalAppendOutcome::Skipped => Err(NativeEndpointError::SteerUnavailable),
        }
    }

    pub fn update_queue(
        &self,
        session_id: &str,
        timestamp: &str,
        origin: &OriginTuple,
        supersedes: &[SeqRange],
    ) -> Result<MutationReceipt, NativeEndpointError> {
        self.keyed(session_id, origin, "queue_edit", |seq| {
            event(json!({
                "v": 1, "seq": seq, "ts": timestamp, "kind": "queue_edit",
                "supersedes": supersedes, "origin_key": origin.key, "origin_tuple": origin,
            }))
        })
    }

    pub fn rename_session(
        &self,
        session_id: &str,
        timestamp: &str,
        origin: &OriginTuple,
        title: &str,
    ) -> Result<MutationReceipt, NativeEndpointError> {
        self.rename_session_with_operation(session_id, timestamp, origin, title, "rename")
    }

    pub fn rename_session_for_endpoint(
        &self,
        session_id: &str,
        timestamp: &str,
        origin: &OriginTuple,
        title: &str,
    ) -> Result<MutationReceipt, NativeEndpointError> {
        self.rename_session_with_operation(session_id, timestamp, origin, title, "session.rename")
    }

    fn rename_session_with_operation(
        &self,
        session_id: &str,
        timestamp: &str,
        origin: &OriginTuple,
        title: &str,
        operation: &str,
    ) -> Result<MutationReceipt, NativeEndpointError> {
        self.keyed(session_id, origin, operation, |seq| {
            event(json!({
                "v": 1, "seq": seq, "ts": timestamp, "kind": "meta", "title": title,
                "origin_key": origin.key, "origin_tuple": origin,
            }))
        })
    }

    /// Persists the deterministic first-input title only when no title has
    /// ever been written. The decision and append share the ledger lock, so
    /// concurrent dispatchers can start at most one model refinement.
    pub fn seed_automatic_title_if_missing(
        &self,
        session_id: &str,
        timestamp: &str,
        origin: &OriginTuple,
        title: &str,
    ) -> Result<Option<MutationReceipt>, NativeEndpointError> {
        self.validate_origin(session_id, origin, AUTOMATIC_TITLE_SEED_OPERATION)?;
        let outcome = self
            .store
            .append_keyed_with_projection_if(session_id, origin, |seq, projection| {
                if projection.events.iter().any(|item| {
                    *item.kind() == EventKind::Meta && item.string_field("title").is_some()
                }) {
                    return Ok(None);
                }
                event(json!({
                    "v": 1, "seq": seq, "ts": timestamp, "kind": "meta", "title": title,
                    "origin_key": origin.key, "origin_tuple": origin,
                }))
                .map(Some)
                .map_err(store_error)
            })
            .map_err(map_store_error)?;
        Ok(match outcome {
            ConditionalAppendOutcome::Appended(outcome) => Some(outcome.into()),
            ConditionalAppendOutcome::Skipped => None,
        })
    }

    /// Appends a session notice as a keyed `meta` record. The caller validates
    /// nothing about the running worker: the store lock serializes the append
    /// against the worker's own writes, exactly as the automatic title does.
    pub fn record_session_notice(
        &self,
        session_id: &str,
        timestamp: &str,
        origin: &OriginTuple,
        notice: &SessionNotice,
    ) -> Result<Option<MutationReceipt>, NativeEndpointError> {
        self.validate_origin(session_id, origin, SESSION_NOTICE_OPERATION)?;
        let payload = json!({
            "severity": notice.severity.as_str(),
            "classification": notice.classification,
            "operation": notice.operation,
            "message": notice.message,
        });
        let outcome =
            self.store
                .append_keyed_with_projection_if(session_id, origin, |seq, projection| {
                    // A notice that repeats the newest one, with no input in between,
                    // says nothing new (the same degraded launch on every worker
                    // restart); fold it. An input after it is a fresh attempt the
                    // user made, and its outcome must be shown again.
                    let latest_notice = projection.events.iter().rposition(|item| {
                        *item.kind() == EventKind::Meta && item.has_field("notice")
                    });
                    if let Some(index) = latest_notice {
                        let repeats = serde_json::to_value(projection.events[index].raw())
                            .ok()
                            .and_then(|value| value.get("notice").cloned())
                            .is_some_and(|previous| previous == payload);
                        let input_since = projection.events[index + 1..]
                            .iter()
                            .any(|item| *item.kind() == EventKind::Input);
                        if repeats && !input_since {
                            return Ok(None);
                        }
                    }
                    event(json!({
                        "v": 1, "seq": seq, "ts": timestamp, "kind": "meta",
                        "notice": payload,
                        "origin_key": origin.key, "origin_tuple": origin,
                    }))
                    .map(Some)
                    .map_err(store_error)
                })
                .map_err(map_store_error)?;
        Ok(match outcome {
            ConditionalAppendOutcome::Appended(outcome) => Some(outcome.into()),
            ConditionalAppendOutcome::Skipped => None,
        })
    }

    /// Replaces an automatic fallback only while it is still authoritative.
    /// Any manual or otherwise-owned title written before this compare-and-
    /// append wins permanently.
    pub fn refine_automatic_title(
        &self,
        session_id: &str,
        timestamp: &str,
        origin: &OriginTuple,
        title: &str,
    ) -> Result<Option<MutationReceipt>, NativeEndpointError> {
        self.validate_origin(session_id, origin, AUTOMATIC_TITLE_REFINE_OPERATION)?;
        let outcome = self
            .store
            .append_keyed_with_projection_if(session_id, origin, |seq, projection| {
                let latest_title = projection.events.iter().rev().find(|item| {
                    *item.kind() == EventKind::Meta && item.string_field("title").is_some()
                });
                let remains_automatic_seed = latest_title
                    .map(Event::origin_tuple)
                    .transpose()
                    .map_err(store::StoreError::from)?
                    .flatten()
                    .is_some_and(|tuple| tuple.op == AUTOMATIC_TITLE_SEED_OPERATION);
                if !remains_automatic_seed {
                    return Ok(None);
                }
                event(json!({
                    "v": 1, "seq": seq, "ts": timestamp, "kind": "meta", "title": title,
                    "origin_key": origin.key, "origin_tuple": origin,
                }))
                .map(Some)
                .map_err(store_error)
            })
            .map_err(map_store_error)?;
        Ok(match outcome {
            ConditionalAppendOutcome::Appended(outcome) => Some(outcome.into()),
            ConditionalAppendOutcome::Skipped => None,
        })
    }

    /// Keyed append whose builder owns the locked main ledger (checkpoint and
    /// asset publication allowed before the event). `None` when the builder
    /// declined; a repeated origin key returns the original seq as
    /// deduplicated. The caller validates the origin operation.
    pub fn author_keyed_with_ledger<F>(
        &self,
        session_id: &str,
        origin: &OriginTuple,
        build: F,
    ) -> Result<Option<MutationReceipt>, NativeEndpointError>
    where
        F: FnOnce(&mut store::LockedLedger) -> Result<Option<Event>, store::StoreError>,
    {
        validate_session_id(session_id)?;
        if origin.target != session_id {
            return Err(NativeEndpointError::Origin);
        }
        let outcome = self
            .store
            .append_keyed_with_ledger_if(session_id, origin, build)
            .map_err(map_store_error)?;
        Ok(match outcome {
            ConditionalAppendOutcome::Appended(outcome) => Some(outcome.into()),
            ConditionalAppendOutcome::Skipped => None,
        })
    }

    pub fn cancel(
        &self,
        session_id: &str,
        timestamp: &str,
        origin: &OriginTuple,
    ) -> Result<MutationReceipt, NativeEndpointError> {
        self.cancel_with_operation(session_id, timestamp, origin, "stop")
    }

    pub fn cancel_for_endpoint(
        &self,
        session_id: &str,
        timestamp: &str,
        origin: &OriginTuple,
    ) -> Result<MutationReceipt, NativeEndpointError> {
        self.cancel_with_operation(session_id, timestamp, origin, "session.cancel")
    }

    fn cancel_with_operation(
        &self,
        session_id: &str,
        timestamp: &str,
        origin: &OriginTuple,
        operation: &str,
    ) -> Result<MutationReceipt, NativeEndpointError> {
        validate_session_id(session_id)?;
        self.validate_origin(session_id, origin, operation)?;
        let outcome = self
            .store
            .append_keyed_with_projection(session_id, origin, |seq, projection| {
                let generation = projection
                    .events
                    .iter()
                    .filter(|item| matches!(item.kind(), schema::EventKind::StopRequested))
                    .filter_map(|item| item.integer_field("generation"))
                    .max()
                    .unwrap_or(0)
                    + 1;
                event(json!({
                "v": 1, "seq": seq, "ts": timestamp, "kind": "stop_requested",
                "generation": generation, "origin_key": origin.key, "origin_tuple": origin,
                }))
                .map_err(store_error)
            })
            .map_err(map_store_error)?;
        Ok(outcome.into())
    }

    pub fn fork_session(
        &self,
        operation_id: &str,
        source: &str,
        destination: &str,
        timestamp: &str,
    ) -> Result<String, NativeEndpointError> {
        validate_session_id(source)?;
        validate_session_id(destination)?;
        self.store
            .begin_fork(operation_id, source, destination, timestamp)
            .map_err(map_store_error)?;
        self.store.recover_rewrites().map_err(map_store_error)?;
        self.invalidate_session_cache(source);
        self.invalidate_session_cache(destination);
        Ok(destination.to_owned())
    }

    pub fn archive_session(&self, session_id: &str) -> Result<ArchiveResult, NativeEndpointError> {
        validate_session_id(session_id)?;
        self.store.archive(session_id).map_err(map_store_error)?;
        self.invalidate_session_cache(session_id);
        Ok(ArchiveResult {
            archived_session_ids: vec![session_id.to_owned()],
        })
    }

    pub fn unarchive_session(
        &self,
        session_id: &str,
    ) -> Result<UnarchiveResult, NativeEndpointError> {
        validate_session_id(session_id)?;
        self.store.unarchive(session_id).map_err(map_store_error)?;
        self.invalidate_session_cache(session_id);
        Ok(UnarchiveResult {
            session_id: session_id.to_owned(),
        })
    }

    pub fn reconcile_projection(&self, session_id: &str) -> Result<i64, NativeEndpointError> {
        let records = self.reconciled_records(session_id)?;
        match records.last().map(|record| record.event.seq) {
            Some(seq) => i64::try_from(seq).map_err(|_| NativeEndpointError::SequenceOverflow(seq)),
            None => Ok(-1),
        }
    }

    fn invalidate_session_cache(&self, session_id: &str) {
        self.projection_cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .entries
            .remove(session_id);
    }

    fn reconciled_records(
        &self,
        session_id: &str,
    ) -> Result<Arc<Vec<JournalRecord>>, NativeEndpointError> {
        let folder = match self.active_folder(session_id) {
            Ok(folder) => folder,
            Err(error) => {
                self.invalidate_session_cache(session_id);
                return Err(error);
            }
        };
        let main_path = folder.join("main.jsonl");
        let endpoint_path = folder.join(JOURNAL_FILE);
        let main_fp = match FileFingerprint::from_path(&main_path) {
            Ok(fp) => fp,
            Err(error) => {
                self.invalidate_session_cache(session_id);
                return Err(error.into());
            }
        };
        let endpoint_fp = match FileFingerprint::from_path_opt(&endpoint_path) {
            Ok(fp) => fp,
            Err(error) => {
                self.invalidate_session_cache(session_id);
                return Err(error.into());
            }
        };

        let session_lock = {
            let mut cache = self
                .projection_cache
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some(records) = cache.touch_get(session_id, &main_fp, endpoint_fp.as_ref()) {
                return Ok(records);
            }
            cache.session_lock(session_id)
        };

        let _session_guard = session_lock
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        let main_fp = match FileFingerprint::from_path(&main_path) {
            Ok(fp) => fp,
            Err(error) => {
                self.invalidate_session_cache(session_id);
                return Err(error.into());
            }
        };
        let endpoint_fp = match FileFingerprint::from_path_opt(&endpoint_path) {
            Ok(fp) => fp,
            Err(error) => {
                self.invalidate_session_cache(session_id);
                return Err(error.into());
            }
        };

        let candidate = {
            let mut cache = self
                .projection_cache
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some(records) = cache.touch_get(session_id, &main_fp, endpoint_fp.as_ref()) {
                return Ok(records);
            }
            let can_catch_up = cache.entries.get(session_id).is_some_and(|entry| {
                endpoint_fp.as_ref() == Some(&entry.endpoint_fp)
                    && main_fp.same_identity(&entry.main_fp)
                    && main_fp.len >= entry.main_fp.len
                    && main_fp.len > entry.valid_byte_offset
            });
            if can_catch_up {
                cache.entries.remove(session_id)
            } else {
                cache.entries.remove(session_id);
                None
            }
        };

        if let Some(entry) = candidate
            && let Some((updated, cacheable)) = try_incremental_catchup(&folder, &main_path, entry)?
        {
            let records = updated.records.clone();
            if cacheable {
                self.projection_cache
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .insert(session_id.to_owned(), updated);
            }
            return Ok(records);
        }

        let (records, entry) = reconcile_cold(&folder, &main_path, &endpoint_path)?;
        if let Some(entry) = entry {
            self.projection_cache
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .insert(session_id.to_owned(), entry);
        }
        Ok(records)
    }

    pub fn history(
        &self,
        session_id: &str,
        before_seq: Option<u64>,
        max_messages: Option<usize>,
    ) -> Result<HistoryPage, NativeEndpointError> {
        let records = self.reconciled_records(session_id)?;
        Ok(history_page(&records, before_seq, max_messages)?)
    }

    fn keyed<F>(
        &self,
        session_id: &str,
        origin: &OriginTuple,
        expected_operation: &str,
        build: F,
    ) -> Result<MutationReceipt, NativeEndpointError>
    where
        F: FnOnce(u64) -> Result<Event, NativeEndpointError>,
    {
        self.validate_origin(session_id, origin, expected_operation)?;
        let outcome = self
            .store
            .append_keyed(session_id, origin, |seq| build(seq).map_err(store_error))
            .map_err(map_store_error)?;
        Ok(outcome.into())
    }

    fn validate_origin(
        &self,
        session_id: &str,
        origin: &OriginTuple,
        expected_operation: &str,
    ) -> Result<(), NativeEndpointError> {
        validate_session_id(session_id)?;
        if origin.target != session_id || origin.op != expected_operation {
            return Err(NativeEndpointError::Origin);
        }
        Ok(())
    }

    fn active_folder(&self, session_id: &str) -> Result<std::path::PathBuf, NativeEndpointError> {
        validate_session_id(session_id)?;
        if self.store.root().join("archive").join(session_id).is_dir() {
            return Err(NativeEndpointError::Archived);
        }
        let folder = self.store.root().join("threads").join(session_id);
        if !folder.is_dir() {
            return Err(NativeEndpointError::NotFound);
        }
        Ok(folder)
    }
}

fn scan_prefix_lines(bytes: &[u8], validator: &mut schema::LedgerValidator) -> (Vec<Event>, usize) {
    let mut events = Vec::new();
    let mut cursor = 0usize;
    while cursor < bytes.len() {
        let rest = &bytes[cursor..];
        let Some(relative_lf) = rest.iter().position(|byte| *byte == b'\n') else {
            break;
        };
        let line_end = cursor + relative_lf;
        if line_end == cursor {
            break;
        }
        match Event::decode_canonical(&bytes[cursor..line_end]).and_then(|event| {
            validator.push(event.clone())?;
            Ok(event)
        }) {
            Ok(event) => {
                events.push(event);
                cursor = line_end + 1;
            }
            Err(_) => break,
        }
    }
    (events, cursor)
}

fn try_incremental_catchup(
    folder: &Path,
    main_path: &Path,
    mut entry: SessionProjectionEntry,
) -> Result<Option<(SessionProjectionEntry, bool)>, NativeEndpointError> {
    let mut file = fs::File::open(main_path)?;
    let fd_before = FileFingerprint::from_metadata(&file.metadata()?);
    if !fd_before.same_identity(&entry.main_fp)
        || fd_before.len < entry.main_fp.len
        || fd_before.len <= entry.valid_byte_offset
    {
        return Ok(None);
    }
    file.seek(SeekFrom::Start(entry.valid_byte_offset))?;
    let mut tail_bytes = Vec::new();
    file.read_to_end(&mut tail_bytes)?;
    let fd_after = FileFingerprint::from_metadata(&file.metadata()?);
    let path_after = FileFingerprint::from_path(main_path)?;
    if !fd_after.same_identity(&entry.main_fp) || fd_after.len < entry.main_fp.len {
        return Ok(None);
    }
    let stable_main = fd_after == path_after
        && entry
            .valid_byte_offset
            .saturating_add(tail_bytes.len() as u64)
            == fd_after.len;

    let (new_events, consumed) = scan_prefix_lines(&tail_bytes, &mut entry.validator);
    entry.valid_byte_offset = entry.valid_byte_offset.saturating_add(consumed as u64);
    if new_events.is_empty() {
        entry.main_fp = fd_after;
        return Ok(Some((entry, stable_main)));
    }

    let new_records =
        entry
            .projector
            .project_incremental_records(&new_events, folder, &entry.records)?;
    let Some(new_endpoint_fp) =
        EndpointJournal::append_verified_tail(folder, &entry.endpoint_fp, &new_records)?
    else {
        return Ok(None);
    };
    Arc::make_mut(&mut entry.records).extend(new_records);
    entry.endpoint_fp = new_endpoint_fp;
    entry.main_fp = fd_after;
    Ok(Some((entry, stable_main)))
}

fn reconcile_cold(
    folder: &Path,
    main_path: &Path,
    endpoint_path: &Path,
) -> Result<(Arc<Vec<JournalRecord>>, Option<SessionProjectionEntry>), NativeEndpointError> {
    let mut file = fs::File::open(main_path)?;
    let fd_before = FileFingerprint::from_metadata(&file.metadata()?);
    let mut bytes = Vec::with_capacity(usize::try_from(fd_before.len).unwrap_or(0));
    file.read_to_end(&mut bytes)?;
    let fd_after = FileFingerprint::from_metadata(&file.metadata()?);
    let path_after = FileFingerprint::from_path(main_path)?;
    let stable_main =
        fd_before == fd_after && fd_after == path_after && bytes.len() as u64 == fd_after.len;

    let mut validator = schema::LedgerValidator::new(schema::READER_VERSION);
    let (events, valid_bytes) = scan_prefix_lines(&bytes, &mut validator);
    if events.is_empty() {
        return Err(NativeEndpointError::Store(store::StoreError::Corruption(
            "thread ledger has no valid genesis prefix".to_owned(),
        )));
    }
    let journal = EndpointJournal::open(folder)?;
    let mut projector = Projector::default();
    projector.reconcile(&events, &journal)?;
    let records = Arc::new(journal.records()?);
    drop(journal);
    let entry =
        if stable_main && let Some(endpoint_fp) = FileFingerprint::from_path_opt(endpoint_path)? {
            Some(SessionProjectionEntry {
                main_fp: fd_after,
                valid_byte_offset: valid_bytes as u64,
                validator,
                projector,
                endpoint_fp,
                records: records.clone(),
                last_used: 0,
            })
        } else {
            None
        };
    Ok((records, entry))
}

fn event(value: Value) -> Result<Event, NativeEndpointError> {
    let bytes = serde_json::to_vec(&value)?;
    Ok(Event::from_value(IJsonValue::parse(&bytes)?)?)
}

fn store_error(error: NativeEndpointError) -> store::StoreError {
    store::StoreError::Corruption(error.to_string())
}

fn map_store_error(error: store::StoreError) -> NativeEndpointError {
    match error {
        store::StoreError::Archived => NativeEndpointError::Archived,
        store::StoreError::NotFound => NativeEndpointError::NotFound,
        other => NativeEndpointError::Store(other),
    }
}

#[derive(Debug, Error)]
pub enum NativeEndpointError {
    #[error("endpoint IO failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("endpoint JSON failed: {0}")]
    Json(#[from] serde_json::Error),
    #[error("endpoint schema failed: {0}")]
    Schema(#[from] schema::SchemaError),
    #[error("endpoint store failed: {0}")]
    Store(#[from] store::StoreError),
    #[error("endpoint journal failed: {0}")]
    Journal(#[from] crate::JournalError),
    #[error("endpoint projection failed: {0}")]
    Projection(#[from] crate::ProjectionError),
    #[error("endpoint profile failed: {0}")]
    Profile(#[from] profile::ProfileError),
    #[error("endpoint history failed: {0}")]
    History(#[from] crate::history::HistoryError),
    #[error("endpoint type failed: {0}")]
    Type(#[from] crate::types::EndpointTypeError),
    #[error("origin tuple does not target this session/operation")]
    Origin,
    #[error("session is archived")]
    Archived,
    #[error("session was not found")]
    NotFound,
    #[error("current turn no longer accepts steering")]
    SteerUnavailable,
    #[error("endpoint sequence {0} cannot be represented on the v2 wire")]
    SequenceOverflow(u64),
    #[error("inventory ledger lacks a timestamp")]
    InventoryTimestamp,
    #[error("inventory genesis lacks a workspace id")]
    InventoryWorkspace,
}

#[cfg(test)]
mod cache_tests {
    use super::*;

    fn test_origin(session_id: &str, op: &str, key: &str) -> OriginTuple {
        OriginTuple {
            principal: "p".to_owned(),
            client: "c".to_owned(),
            target: session_id.to_owned(),
            op: op.to_owned(),
            key: key.to_owned(),
        }
    }

    fn session_id_for(index: usize) -> String {
        format!("018f0000-0000-7000-8000-{index:012x}")
    }

    fn test_execution(cwd: &Path) -> schema::ExecutionConfig {
        serde_json::from_value(json!({ "cwd": cwd.canonicalize().expect("canonical cwd") }))
            .expect("execution config")
    }

    #[test]
    fn bounded_cache_evicts_lru_and_mutations_invalidate() {
        let root = tempfile::tempdir().expect("root");
        let project = tempfile::tempdir().expect("project");
        let endpoint = NativeEndpoint::open(root.path()).expect("endpoint");
        let execution = test_execution(project.path());
        let total = MAX_PROJECTION_CACHE_SESSIONS + 5;
        for index in 0..total {
            let sid = session_id_for(index);
            endpoint
                .create_session(
                    &sid,
                    &execution,
                    "cfg",
                    ResumePolicy::Never,
                    "2026-08-26T09:00:00.000Z",
                    &test_origin(&sid, "session.create", &format!("create-{index}")),
                )
                .expect("create");
            endpoint
                .prompt_for_endpoint(
                    &sid,
                    "2026-08-26T09:00:01.000Z",
                    &test_origin(&sid, "session.prompt", &format!("prompt-{index}")),
                    IJsonValue::parse_str(r#"[{"type":"text","text":"hi"}]"#).expect("content"),
                    false,
                )
                .expect("prompt");
            endpoint.reconcile_projection(&sid).expect("reconcile");
        }
        {
            let cache = endpoint
                .projection_cache
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            assert_eq!(cache.entries.len(), MAX_PROJECTION_CACHE_SESSIONS);
            assert!(!cache.entries.contains_key(&session_id_for(0)));
            assert!(cache.entries.contains_key(&session_id_for(total - 1)));
        }

        let target = session_id_for(total - 1);
        endpoint.archive_session(&target).expect("archive");
        assert!(
            !endpoint
                .projection_cache
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .entries
                .contains_key(&target)
        );
        endpoint.unarchive_session(&target).expect("unarchive");
        endpoint.reconcile_projection(&target).expect("reconcile");
        let forked = session_id_for(total + 10);
        endpoint
            .fork_session("fork-1", &target, &forked, "2026-08-26T09:00:02.000Z")
            .expect("fork");
        let cache = endpoint
            .projection_cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        assert!(!cache.entries.contains_key(&target));
        assert!(!cache.entries.contains_key(&forked));
    }

    #[test]
    fn partial_trailing_line_only_advances_valid_byte_offset_across_complete_lines() {
        use std::io::Write;

        let root = tempfile::tempdir().expect("root");
        let project = tempfile::tempdir().expect("project");
        let endpoint = NativeEndpoint::open(root.path()).expect("endpoint");
        let sid = session_id_for(1);
        let execution = test_execution(project.path());
        endpoint
            .create_session(
                &sid,
                &execution,
                "cfg",
                ResumePolicy::Never,
                "2026-08-26T09:00:00.000Z",
                &test_origin(&sid, "session.create", "create-1"),
            )
            .expect("create");
        endpoint
            .prompt_for_endpoint(
                &sid,
                "2026-08-26T09:00:01.000Z",
                &test_origin(&sid, "session.prompt", "prompt-1"),
                IJsonValue::parse_str(r#"[{"type":"text","text":"hello"}]"#).expect("content"),
                false,
            )
            .expect("prompt");
        let initial = endpoint.history(&sid, None, None).expect("initial history");
        assert_eq!(initial.events.len(), 0);
        let main_path = root.path().join("threads").join(&sid).join("main.jsonl");
        let initial_len = fs::metadata(&main_path).expect("meta").len();

        let third_event = Event::decode(
            &serde_json::to_vec(&json!({
                "v": 1,
                "seq": 3,
                "ts": "2026-08-26T09:00:02.000Z",
                "kind": "meta",
                "title": "Partial Test",
                "origin_key": "m1",
                "origin_tuple": test_origin(&sid, "rename", "m1"),
            }))
            .expect("json"),
        )
        .expect("event");
        let mut encoded = serde_json_canonicalizer::to_vec(third_event.raw()).expect("canonical");
        encoded.push(b'\n');
        let split = encoded.len() / 2;

        // Append only first half (partial line, no LF).
        let mut file = fs::OpenOptions::new()
            .append(true)
            .open(&main_path)
            .expect("open append");
        file.write_all(&encoded[..split]).expect("partial write");
        file.sync_all().expect("sync");
        drop(file);

        let during_partial = endpoint.history(&sid, None, None).expect("partial history");
        assert_eq!(during_partial.events.len(), 0);
        {
            let cache = endpoint
                .projection_cache
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let entry = cache.entries.get(&sid).expect("cached");
            assert_eq!(entry.valid_byte_offset, initial_len);
            assert_eq!(entry.main_fp.len, initial_len + split as u64);
        }

        // Complete the trailing line.
        let mut file = fs::OpenOptions::new()
            .append(true)
            .open(&main_path)
            .expect("open append");
        file.write_all(&encoded[split..]).expect("rest write");
        file.sync_all().expect("sync");
        drop(file);

        let completed = endpoint
            .history(&sid, None, None)
            .expect("completed history");
        assert_eq!(completed.events.len(), 1);
        assert_eq!(completed.events[0].event.event_type, "session/title");
        {
            let cache = endpoint
                .projection_cache
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let entry = cache.entries.get(&sid).expect("cached");
            assert_eq!(entry.valid_byte_offset, initial_len + encoded.len() as u64);
        }
    }
}
