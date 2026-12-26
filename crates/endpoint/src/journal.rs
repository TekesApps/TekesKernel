use std::collections::{HashMap, HashSet};
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use store::{DirectoryLock, FullSync, NamedLock};
use thiserror::Error;

use crate::types::{EndpointTypeError, MAX_SAFE_SEQUENCE, SessionEvent};

/// Record version of the durable projection. Bumped whenever the deterministic
/// projection of an existing ledger changes bytes, including fixed text; a journal written under an
/// earlier version is retired on open and rebuilt from the ledger (endpoint
/// seqs are reassigned, clients re-baseline), never merged.
pub const JOURNAL_RECORD_VERSION: u64 = 8;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JournalRecord {
    pub v: u64,
    pub event: SessionEvent,
    pub kernel_seqs: Vec<u64>,
    pub slot: String,
}

impl JournalRecord {
    pub fn validate(&self, expected_seq: u64) -> Result<(), JournalError> {
        if self.v != JOURNAL_RECORD_VERSION || self.event.seq != expected_seq {
            return Err(JournalError::Corruption(format!(
                "record at endpoint seq {expected_seq} has v={} seq={}",
                self.v, self.event.seq
            )));
        }
        self.event.validate()?;
        if self.kernel_seqs.iter().any(|seq| *seq > MAX_SAFE_SEQUENCE)
            || self.kernel_seqs.windows(2).any(|pair| pair[0] >= pair[1])
        {
            return Err(JournalError::Corruption(
                "kernel_seqs must be sorted and unique".to_owned(),
            ));
        }
        if self.slot.is_empty() || self.kernel_seqs.is_empty() {
            return Err(JournalError::Corruption(
                "record must name its kernel slot and causal seqs".to_owned(),
            ));
        }
        Ok(())
    }

    pub fn canonical_bytes(&self) -> Result<Vec<u8>, JournalError> {
        serde_json_canonicalizer::to_vec(self)
            .map_err(|error| JournalError::Canonical(error.to_string()))
    }
}

/// The endpoint journal: the deterministic projection of the semantic ledger
/// into public `SessionEvent` rows, one file per thread folder.
pub const JOURNAL_FILE: &str = "endpoint.jsonl";
pub const LOCK_FILE: &str = "endpoint.lock";

/// Journals written under the earlier filename also persisted provider stream
/// chunks, which are transient now, and the earlier request journal cached
/// holds the ledger already carries. Neither can be read as a ledger
/// projection, so both are retired on open; the projector rebuilds
/// `endpoint.jsonl` from the semantic ledger (endpoint seqs are reassigned,
/// clients re-baseline) and requests are derived from the ledger.
/// A journal whose first record carries an earlier `v` was projected by an
/// older deterministic projection; its rows can no longer be reproduced
/// byte-for-byte from the ledger, so the file (and its lock) are retired and
/// the projector rebuilds `endpoint.jsonl` on the next publish.
fn retire_outdated_journal(folder: &Path, journal: &Path, lock: &Path) -> Result<(), JournalError> {
    if !journal.exists() {
        return Ok(());
    }
    let file = fs::File::open(journal)?;
    let mut reader = BufReader::new(file);
    let mut first = Vec::new();
    loop {
        first.clear();
        let read = reader.read_until(b'\n', &mut first)?;
        if read == 0 {
            return Ok(());
        }
        if first.last() == Some(&b'\n') {
            first.pop();
        }
        if !first.is_empty() {
            break;
        }
    }
    let version = serde_json::from_slice::<serde_json::Value>(&first)
        .ok()
        .and_then(|value| value.get("v").and_then(serde_json::Value::as_u64));
    if version == Some(JOURNAL_RECORD_VERSION) {
        return Ok(());
    }
    fs::remove_file(journal)?;
    if lock.exists() {
        fs::remove_file(lock)?;
    }
    fs::File::open(folder)?.sync_all()?;
    Ok(())
}

fn retire_legacy_journal(folder: &Path, journal: &Path) -> Result<(), JournalError> {
    if journal.exists() {
        return Ok(());
    }
    let mut removed = false;
    for name in [
        "endpoint-v2.jsonl",
        "endpoint-v2.lock",
        "endpoint-requests-v2.jsonl",
        "endpoint-requests-v2.lock",
    ] {
        let legacy = folder.join(name);
        if legacy.exists() {
            fs::remove_file(&legacy)?;
            removed = true;
        }
    }
    if removed {
        fs::File::open(folder)?.sync_all()?;
    }
    Ok(())
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct FileFingerprint {
    pub len: u64,
    pub modified: Option<std::time::SystemTime>,
    #[cfg(unix)]
    pub dev: u64,
    #[cfg(unix)]
    pub ino: u64,
    #[cfg(unix)]
    pub ctime: i64,
    #[cfg(unix)]
    pub ctime_nsec: i64,
}

impl FileFingerprint {
    pub fn from_metadata(meta: &fs::Metadata) -> Self {
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;
        Self {
            len: meta.len(),
            modified: meta.modified().ok(),
            #[cfg(unix)]
            dev: meta.dev(),
            #[cfg(unix)]
            ino: meta.ino(),
            #[cfg(unix)]
            ctime: meta.ctime(),
            #[cfg(unix)]
            ctime_nsec: meta.ctime_nsec(),
        }
    }

    pub fn from_path(path: &Path) -> Result<Self, std::io::Error> {
        Ok(Self::from_metadata(&fs::metadata(path)?))
    }

    pub fn from_path_opt(path: &Path) -> Result<Option<Self>, std::io::Error> {
        match fs::metadata(path) {
            Ok(meta) => Ok(Some(Self::from_metadata(&meta))),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    pub fn same_identity(&self, other: &Self) -> bool {
        #[cfg(unix)]
        {
            self.dev == other.dev && self.ino == other.ino
        }
        #[cfg(not(unix))]
        {
            let _ = other;
            true
        }
    }
}

/// See `EndpointJournal::tail_summary`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct JournalTail {
    /// File length the cache describes: `rows`/`last_seq`/`last_kernel_seq` are exactly the
    /// content of the first `len` bytes (one snapshot).
    pub len: u64,
    pub rows: u64,
    pub last_seq: Option<u64>,
    pub last_kernel_seq: u64,
    /// SHA-256 of the exact first `len` bytes of `endpoint.jsonl`.
    pub sha256: [u8; 32],
}

pub struct EndpointJournal {
    path: PathBuf,
    lock_path: PathBuf,
    _lifecycle: DirectoryLock,
    cache: Mutex<Option<JournalCache>>,
}

struct JournalCache {
    file_len: u64,
    hasher: Sha256,
    sha256: [u8; 32],
    records: Vec<JournalRecord>,
    identities: HashMap<String, usize>,
}

impl JournalCache {
    fn new(
        file_len: u64,
        hasher: Sha256,
        records: Vec<JournalRecord>,
    ) -> Result<Self, JournalError> {
        let mut identities = HashMap::with_capacity(records.len());
        for (index, record) in records.iter().enumerate() {
            let identity = identity(record)?;
            if identities.insert(identity, index).is_some() {
                return Err(JournalError::Corruption(
                    "duplicate projection identity".to_owned(),
                ));
            }
        }
        let sha256 = hasher.clone().finalize().into();
        Ok(Self {
            file_len,
            hasher,
            sha256,
            records,
            identities,
        })
    }
}

struct JournalStreamHash {
    file_len: u64,
    prefix_hash: Option<[u8; 32]>,
    full_hash: [u8; 32],
}

fn hash_file_stream(
    path: &Path,
    prefix_len: Option<u64>,
) -> Result<JournalStreamHash, JournalError> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut prefix_hash =
        prefix_len.and_then(|limit| (limit == 0).then(|| Sha256::digest([]).into()));
    let mut total = 0_u64;
    let mut buffer = [0_u8; 16 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        let chunk = &buffer[..read];
        if let Some(limit) = prefix_len
            && prefix_hash.is_none()
            && total < limit
        {
            let remaining = usize::try_from(limit - total).unwrap_or(usize::MAX);
            if remaining <= read {
                hasher.update(&chunk[..remaining]);
                prefix_hash = Some(hasher.clone().finalize().into());
                if remaining < read {
                    hasher.update(&chunk[remaining..]);
                }
            } else {
                hasher.update(chunk);
            }
        } else {
            hasher.update(chunk);
        }
        total = total.saturating_add(read as u64);
    }
    Ok(JournalStreamHash {
        file_len: total,
        prefix_hash,
        full_hash: hasher.finalize().into(),
    })
}

impl EndpointJournal {
    pub fn open(thread_folder: impl AsRef<Path>) -> Result<Self, JournalError> {
        let folder = thread_folder.as_ref();
        if !folder.is_dir() {
            return Err(JournalError::Corruption(format!(
                "thread folder does not exist: {}",
                folder.display()
            )));
        }
        let lifecycle = DirectoryLock::shared(folder)?;
        let path = folder.join(JOURNAL_FILE);
        let lock_path = folder.join(LOCK_FILE);
        retire_legacy_journal(folder, &path)?;
        retire_outdated_journal(folder, &path, &lock_path)?;
        let journal_was_missing = !path.exists();
        let lock_was_missing = !lock_path.exists();
        OpenOptions::new().create(true).append(true).open(&path)?;
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(&lock_path)?;
        if journal_was_missing || lock_was_missing {
            std::fs::File::open(folder)?.sync_all()?;
        }
        let journal = Self {
            path,
            lock_path,
            _lifecycle: lifecycle,
            cache: Mutex::new(None),
        };
        journal.repair_tail()?;
        Ok(journal)
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    #[must_use]
    pub fn thread_folder(&self) -> &Path {
        self.path
            .parent()
            .expect("endpoint journal always has a thread-folder parent")
    }

    pub fn records(&self) -> Result<Vec<JournalRecord>, JournalError> {
        let _lock = NamedLock::shared(&self.lock_path)?;
        let mut cache = self
            .cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        self.refresh_cache_unlocked(&mut cache)?;
        Ok(cache.as_ref().expect("cache was refreshed").records.clone())
    }

    /// Returns one durable endpoint event without cloning the complete journal. Long-lived
    /// writers keep this lookup O(1) after append; a second journal instance still refreshes from
    /// disk when another process has extended the file.
    pub fn event(&self, seq: u64) -> Result<Option<SessionEvent>, JournalError> {
        let _lock = NamedLock::shared(&self.lock_path)?;
        let mut cache = self
            .cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        self.refresh_cache_unlocked(&mut cache)?;
        let Ok(index) = usize::try_from(seq) else {
            return Ok(None);
        };
        Ok(cache
            .as_ref()
            .expect("cache was refreshed")
            .records
            .get(index)
            .map(|record| record.event.clone()))
    }

    pub fn last_seq(&self) -> Result<Option<u64>, JournalError> {
        Ok(self.tail_summary()?.last_seq)
    }

    /// Row count, last endpoint seq and last causal Kernel seq, read from the cache without
    /// cloning the journal (`records()` clones every row).
    pub fn tail_summary(&self) -> Result<JournalTail, JournalError> {
        let _lock = NamedLock::shared(&self.lock_path)?;
        let mut cache = self
            .cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        self.refresh_cache_unlocked(&mut cache)?;
        let snapshot = cache.as_ref().expect("cache was refreshed");
        let records = &snapshot.records;
        let last = records.last();
        Ok(JournalTail {
            len: snapshot.file_len,
            rows: records.len() as u64,
            last_seq: last.map(|record| record.event.seq),
            last_kernel_seq: last
                .and_then(|record| record.kernel_seqs.last().copied())
                .unwrap_or(0),
            sha256: snapshot.sha256,
        })
    }

    /// Resolves a public endpoint sequence to the durable Kernel prefix it
    /// completely represents. Fork anchors are legal only at the last slot of
    /// one projection group; accepting an earlier 1:N slot would materialize
    /// only part of one Kernel fact.
    /// The endpoint seq a fork anchors to when the caller names none: the
    /// last record when no turn is open, otherwise the final slot of the
    /// projection group that ended the last settled turn. `None` when the
    /// journal is empty or its only turn is still open.
    pub fn last_settled_endpoint_seq(&self) -> Result<Option<u64>, JournalError> {
        let records = self.records()?;
        let Some(last) = records.last() else {
            return Ok(None);
        };
        let last_start = records
            .iter()
            .rposition(|record| record.event.event_type == "turn/start");
        let last_end = records
            .iter()
            .rposition(|record| record.event.event_type == "turn/end");
        let open_turn = match (last_start, last_end) {
            (Some(start), Some(end)) => start > end,
            (Some(_), None) => true,
            (None, _) => false,
        };
        if !open_turn {
            return Ok(Some(last.event.seq));
        }
        let Some(end) = last_end else {
            return Ok(None);
        };
        let anchor = records[end].kernel_seqs.last().copied();
        let mut index = end;
        while records
            .get(index + 1)
            .is_some_and(|next| next.kernel_seqs.last().copied() == anchor)
        {
            index += 1;
        }
        Ok(Some(records[index].event.seq))
    }

    pub fn kernel_anchor_for_endpoint_seq(&self, endpoint_seq: u64) -> Result<u64, JournalError> {
        let records = self.records()?;
        let index = usize::try_from(endpoint_seq)
            .map_err(|_| JournalError::EndpointSeqNotFound(endpoint_seq))?;
        let record = records
            .get(index)
            .ok_or(JournalError::EndpointSeqNotFound(endpoint_seq))?;
        let anchor = record.kernel_seqs.last().copied().ok_or_else(|| {
            JournalError::Corruption("kernel projection lacks causal anchor".to_owned())
        })?;
        if records
            .get(index + 1)
            .is_some_and(|next| next.kernel_seqs.last().copied() == Some(anchor))
        {
            return Err(JournalError::IncompleteProjectionGroup(endpoint_seq));
        }
        Ok(anchor)
    }

    pub fn append_kernel(
        &self,
        kernel_seqs: Vec<u64>,
        slot: impl Into<String>,
        event: SessionEvent,
    ) -> Result<SessionEvent, JournalError> {
        self.append_kernel_batch(vec![(kernel_seqs, slot.into(), event)])
            .map(|mut events| events.remove(0))
    }

    /// Appends all slots produced by one Kernel event under one journal lock
    /// and one durability barrier. Existing prefix slots are reused after a
    /// crash; only missing slots are appended, in the supplied order.
    pub fn append_kernel_batch(
        &self,
        projections: Vec<(Vec<u64>, String, SessionEvent)>,
    ) -> Result<Vec<SessionEvent>, JournalError> {
        if projections.is_empty() {
            return Ok(Vec::new());
        }
        let mut anchors = projections
            .iter()
            .map(|(kernel_seqs, _, _)| kernel_seqs.last().copied());
        let anchor = anchors.next().flatten();
        if anchor.is_none() || anchors.any(|candidate| candidate != anchor) {
            return Err(JournalError::Corruption(
                "kernel projection batch must share one causal anchor".to_owned(),
            ));
        }
        let candidates = projections
            .into_iter()
            .map(|(kernel_seqs, slot, event)| JournalRecord {
                v: JOURNAL_RECORD_VERSION,
                event,
                kernel_seqs,
                slot,
            })
            .collect();
        self.append_batch(candidates)
    }

    fn append_batch(
        &self,
        mut candidates: Vec<JournalRecord>,
    ) -> Result<Vec<SessionEvent>, JournalError> {
        if candidates.is_empty() {
            return Ok(Vec::new());
        }
        let _lock = NamedLock::exclusive(&self.lock_path)?;
        let mut cache_slot = self
            .cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        self.refresh_cache_unlocked(&mut cache_slot)?;
        let cache = cache_slot.as_mut().expect("cache was refreshed");
        let mut results = Vec::with_capacity(candidates.len());
        let mut bytes = Vec::new();
        let mut appended_missing = false;
        for mut candidate in candidates.drain(..) {
            let candidate_identity = identity(&candidate)?;
            if let Some(existing_index) = cache.identities.get(&candidate_identity).copied() {
                let existing = &cache.records[existing_index];
                if appended_missing {
                    return Err(JournalError::Corruption(
                        "projection batch has an existing slot after a missing slot".to_owned(),
                    ));
                }
                candidate.event.seq = existing.event.seq;
                if candidate.canonical_bytes()? != existing.canonical_bytes()? {
                    return Err(JournalError::IdentityConflict(existing.event.seq));
                }
                results.push(existing.event.clone());
                continue;
            }
            appended_missing = true;
            candidate.event.seq = u64::try_from(cache.records.len())
                .map_err(|_| JournalError::Corruption("journal length overflow".to_owned()))?;
            candidate.validate(candidate.event.seq)?;
            let mut line = candidate.canonical_bytes()?;
            line.push(b'\n');
            bytes.extend_from_slice(&line);
            results.push(candidate.event.clone());
            cache
                .identities
                .insert(candidate_identity, cache.records.len());
            cache.records.push(candidate);
        }
        if !bytes.is_empty() {
            let mut file = OpenOptions::new().append(true).open(&self.path)?;
            file.write_all(&bytes)?;
            FullSync::full_sync(&file)?;
            cache.file_len = cache.file_len.saturating_add(bytes.len() as u64);
            cache.hasher.update(&bytes);
            cache.sha256 = cache.hasher.clone().finalize().into();
        }
        Ok(results)
    }

    /// Atomically replaces `endpoint.jsonl` with a complete set of records
    /// freshly projected from a verified semantic ledger.
    pub fn replace_verified(&self, records: Vec<JournalRecord>) -> Result<(), JournalError> {
        let _ = self.replace_verified_locked(records, false, || Ok(true))?;
        Ok(())
    }

    /// Atomically replaces an empty `endpoint.jsonl` with records freshly
    /// projected from a verified offline ledger, refusing to overwrite any
    /// concurrent write or stale snapshot.
    ///
    /// Returns `Ok(true)` when replaced (or when both the empty file and
    /// `records` are empty), and `Ok(false)` when the on-disk journal is no
    /// longer empty or `still_current` returns `Ok(false)` under the exclusive
    /// journal lock.
    pub fn replace_verified_if_empty<F>(
        &self,
        records: Vec<JournalRecord>,
        still_current: F,
    ) -> Result<bool, JournalError>
    where
        F: FnOnce() -> Result<bool, JournalError>,
    {
        self.replace_verified_locked(records, true, still_current)
    }

    /// Atomically replaces `endpoint.jsonl` only when `still_current` returns
    /// `Ok(true)` under the exclusive journal lock.
    pub fn replace_verified_if_current<F>(
        &self,
        records: Vec<JournalRecord>,
        still_current: F,
    ) -> Result<bool, JournalError>
    where
        F: FnOnce() -> Result<bool, JournalError>,
    {
        self.replace_verified_locked(records, false, still_current)
    }

    fn replace_verified_locked<F>(
        &self,
        records: Vec<JournalRecord>,
        require_empty: bool,
        still_current: F,
    ) -> Result<bool, JournalError>
    where
        F: FnOnce() -> Result<bool, JournalError>,
    {
        let _lock = NamedLock::exclusive(&self.lock_path)?;
        if require_empty {
            match fs::metadata(&self.path) {
                Ok(meta) if meta.is_file() && meta.len() == 0 => {}
                Ok(_) => return Ok(false),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
                Err(error) => return Err(error.into()),
            }
        }
        if !still_current()? {
            return Ok(false);
        }
        if require_empty && records.is_empty() {
            *self
                .cache
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) =
                Some(JournalCache::new(0, Sha256::new(), Vec::new())?);
            return Ok(true);
        }
        let mut bytes = Vec::new();
        for (index, record) in records.iter().enumerate() {
            record.validate(index as u64)?;
            let mut line = record.canonical_bytes()?;
            line.push(b'\n');
            bytes.extend_from_slice(&line);
        }
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        let new_cache = JournalCache::new(bytes.len() as u64, hasher, records)?;
        let temp = self
            .thread_folder()
            .join(format!("endpoint.rebuild.{}.tmp", std::process::id()));
        {
            let mut file = OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(&temp)?;
            file.write_all(&bytes)?;
            FullSync::full_sync(&file)?;
        }
        fs::rename(&temp, &self.path)?;
        fs::File::open(self.thread_folder())?.sync_all()?;
        *self
            .cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(new_cache);
        Ok(true)
    }

    fn repair_tail(&self) -> Result<(), JournalError> {
        let _lock = NamedLock::exclusive(&self.lock_path)?;
        let bytes = fs::read(&self.path)?;
        let (records, valid_len) = parse_records(&bytes, true)?;
        if valid_len != bytes.len() {
            let file = OpenOptions::new().write(true).open(&self.path)?;
            file.set_len(valid_len as u64)?;
            FullSync::full_sync(&file)?;
        }
        // The pass above already validated every record under the exclusive lock; keep its
        // result instead of discarding it and parsing the same bytes again on first use.
        let mut hasher = Sha256::new();
        hasher.update(&bytes[..valid_len]);
        let cache = JournalCache::new(valid_len as u64, hasher, records)?;
        *self
            .cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(cache);
        Ok(())
    }

    fn refresh_cache_unlocked(&self, cache: &mut Option<JournalCache>) -> Result<(), JournalError> {
        if let Some(cached) = cache.as_ref() {
            let stream = hash_file_stream(&self.path, Some(cached.file_len))?;
            if stream.file_len == cached.file_len {
                if stream.full_hash == cached.sha256 {
                    return Ok(());
                }
                return Err(JournalError::Corruption(
                    "endpoint journal prefix checksum mismatch".to_owned(),
                ));
            }
            if stream.file_len > cached.file_len && stream.prefix_hash != Some(cached.sha256) {
                return Err(JournalError::Corruption(
                    "endpoint journal prefix checksum mismatch".to_owned(),
                ));
            }
        }
        let bytes = fs::read(&self.path)?;
        let (records, valid_len) = parse_records(&bytes, false)?;
        if valid_len != bytes.len() {
            return Err(JournalError::Corruption("partial journal tail".to_owned()));
        }
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        *cache = Some(JournalCache::new(bytes.len() as u64, hasher, records)?);
        Ok(())
    }

    /// Appends pre-validated `records` directly to `endpoint.jsonl` when its on-disk
    /// fingerprint still matches `expected_fp` under the folder and journal locks.
    /// Returns `Ok(None)` if the journal was modified or retired concurrently so the caller
    /// can fall back to a full reconciliation.
    pub(crate) fn append_verified_tail(
        thread_folder: impl AsRef<Path>,
        expected_fp: &FileFingerprint,
        records: &[JournalRecord],
    ) -> Result<Option<FileFingerprint>, JournalError> {
        if records.is_empty() {
            return Ok(Some(expected_fp.clone()));
        }
        let folder = thread_folder.as_ref();
        if !folder.is_dir() {
            return Err(JournalError::Corruption(format!(
                "thread folder does not exist: {}",
                folder.display()
            )));
        }
        let _lifecycle = DirectoryLock::shared(folder)?;
        let path = folder.join(JOURNAL_FILE);
        let lock_path = folder.join(LOCK_FILE);
        if !path.is_file() || !lock_path.is_file() {
            return Ok(None);
        }
        let _lock = NamedLock::exclusive(&lock_path)?;
        let mut file = match OpenOptions::new().read(true).append(true).open(&path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        let fd_fp = FileFingerprint::from_metadata(&file.metadata()?);
        let Some(path_fp) = FileFingerprint::from_path_opt(&path)? else {
            return Ok(None);
        };
        if &fd_fp != expected_fp || &path_fp != expected_fp {
            return Ok(None);
        }
        let mut bytes = Vec::new();
        let mut batch_identities = HashSet::with_capacity(records.len());
        for record in records {
            record.validate(record.event.seq)?;
            let id = identity(record)?;
            if !batch_identities.insert(id) {
                return Err(JournalError::Corruption(
                    "duplicate projection identity".to_owned(),
                ));
            }
            let mut line = record.canonical_bytes()?;
            line.push(b'\n');
            bytes.extend_from_slice(&line);
        }
        file.write_all(&bytes)?;
        FullSync::full_sync(&file)?;
        Ok(Some(FileFingerprint::from_path(&path)?))
    }
}

fn parse_records(
    bytes: &[u8],
    allow_partial_tail: bool,
) -> Result<(Vec<JournalRecord>, usize), JournalError> {
    schema::metrics::note_journal_parse(bytes.len());
    let mut records = Vec::new();
    let mut offset = 0;
    let mut identities = HashSet::new();
    while offset < bytes.len() {
        let Some(relative_end) = bytes[offset..].iter().position(|byte| *byte == b'\n') else {
            if allow_partial_tail {
                return Ok((records, offset));
            }
            return Err(JournalError::Corruption("partial journal tail".to_owned()));
        };
        let end = offset + relative_end;
        if end == offset {
            return Err(JournalError::Corruption("blank journal line".to_owned()));
        }
        let line = &bytes[offset..end];
        let record: JournalRecord = serde_json::from_slice(line)?;
        if record.canonical_bytes()? != line {
            return Err(JournalError::Corruption(
                "journal line is not canonical JSON".to_owned(),
            ));
        }
        record.validate(records.len() as u64)?;
        let identity = identity(&record)?;
        if !identities.insert(identity) {
            return Err(JournalError::Corruption(
                "duplicate projection identity".to_owned(),
            ));
        }
        records.push(record);
        offset = end + 1;
    }
    Ok((records, offset))
}

fn identity(record: &JournalRecord) -> Result<String, JournalError> {
    let anchor = record.kernel_seqs.last().ok_or_else(|| {
        JournalError::Corruption("kernel projection lacks causal anchor".to_owned())
    })?;
    Ok(format!("kernel:{anchor}:{}", record.slot))
}

#[derive(Debug, Error)]
pub enum JournalError {
    #[error("endpoint journal IO failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("endpoint journal JSON failed: {0}")]
    Json(#[from] serde_json::Error),
    #[error("endpoint event is invalid: {0}")]
    Type(#[from] EndpointTypeError),
    #[error("endpoint journal store failed: {0}")]
    Store(#[from] store::StoreError),
    #[error("endpoint journal canonicalization failed: {0}")]
    Canonical(String),
    #[error("endpoint journal corruption: {0}")]
    Corruption(String),
    #[error("projection identity at endpoint seq {0} changed bytes")]
    IdentityConflict(u64),
    #[error("endpoint seq {0} does not exist")]
    EndpointSeqNotFound(u64),
    #[error("endpoint seq {0} is not the last slot of its Kernel projection group")]
    IncompleteProjectionGroup(u64),
}

#[cfg(test)]
mod tests {
    use schema::IJsonValue;

    use super::*;

    fn event(event_type: &str) -> SessionEvent {
        SessionEvent {
            event_type: event_type.to_owned(),
            seq: 99,
            time: 0.0,
            data: IJsonValue::parse_str("{}").expect("data"),
            ignorable: None,
            source_event_seqs: None,
            surface_op: None,
        }
    }

    #[test]
    fn append_is_durable_and_idempotent() {
        let folder = tempfile::tempdir().expect("folder");
        let journal = EndpointJournal::open(folder.path()).expect("journal");
        let first = journal
            .append_kernel(vec![3], "turn-start", event("turn/start"))
            .expect("append");
        assert_eq!(first.seq, 0);
        let retry = journal
            .append_kernel(vec![3], "turn-start", event("turn/start"))
            .expect("retry");
        assert_eq!(retry.seq, 0);
        assert_eq!(journal.records().expect("records").len(), 1);
    }

    #[test]
    fn an_outdated_record_version_retires_the_journal_on_open() {
        let folder = tempfile::tempdir().expect("tempdir");
        fs::write(
            folder.path().join(JOURNAL_FILE),
            b"{\"event\":{\"data\":{},\"eventType\":\"turn/start\",\"seq\":0,\"time\":1.0},\"kernel_seqs\":[1],\"slot\":\"turn-start\",\"v\":2}\n",
        )
        .expect("outdated journal");
        fs::write(folder.path().join(LOCK_FILE), b"").expect("lock");
        let journal = EndpointJournal::open(folder.path()).expect("open");
        assert!(
            journal.records().expect("records").is_empty(),
            "v2 rows are not carried over"
        );
        drop(journal);
        let reopened = EndpointJournal::open(folder.path()).expect("reopen");
        assert!(reopened.records().expect("records").is_empty());
    }

    #[test]
    fn a_legacy_journal_is_retired_on_open_and_rebuilt_from_the_ledger() {
        let folder = tempfile::tempdir().expect("folder");
        fs::write(folder.path().join("endpoint-v2.jsonl"), b"{\"v\":2}\n").expect("legacy");
        fs::write(folder.path().join("endpoint-v2.lock"), b"").expect("legacy lock");
        let journal = EndpointJournal::open(folder.path()).expect("journal");
        assert!(journal.records().expect("records").is_empty());
        assert!(!folder.path().join("endpoint-v2.jsonl").exists());
        assert!(!folder.path().join("endpoint-v2.lock").exists());
        assert!(folder.path().join(JOURNAL_FILE).is_file());
    }

    #[test]
    fn partial_tail_is_truncated() {
        let folder = tempfile::tempdir().expect("folder");
        let journal = EndpointJournal::open(folder.path()).expect("journal");
        journal
            .append_kernel(vec![3], "turn-start", event("turn/start"))
            .expect("append");
        let mut file = OpenOptions::new()
            .append(true)
            .open(journal.path())
            .expect("open");
        file.write_all(b"{\"v\":2").expect("tear");
        drop(file);
        let reopened = EndpointJournal::open(folder.path()).expect("repair");
        assert_eq!(reopened.records().expect("records").len(), 1);
    }

    #[test]
    fn fork_anchor_requires_the_last_projection_slot() {
        let folder = tempfile::tempdir().expect("folder");
        let journal = EndpointJournal::open(folder.path()).expect("journal");
        journal
            .append_kernel_batch(vec![
                (vec![3, 4], "turn-start".to_owned(), event("turn/start")),
                (vec![3, 4], "user-message".to_owned(), event("user/message")),
            ])
            .expect("projection group");

        assert!(matches!(
            journal.kernel_anchor_for_endpoint_seq(0),
            Err(JournalError::IncompleteProjectionGroup(0))
        ));
        assert_eq!(journal.kernel_anchor_for_endpoint_seq(1).unwrap(), 4);
        assert!(matches!(
            journal.kernel_anchor_for_endpoint_seq(2),
            Err(JournalError::EndpointSeqNotFound(2))
        ));
    }

    #[test]
    fn outdated_version_retires_using_first_nonempty_line_only() {
        let folder = tempfile::tempdir().expect("tempdir");
        let mut outdated = b"\n\n{\"v\":2,\"seq\":0}\n".to_vec();
        outdated.extend(std::iter::repeat_n(b'x', 256 * 1024));
        fs::write(folder.path().join(JOURNAL_FILE), outdated).expect("outdated");
        fs::write(folder.path().join(LOCK_FILE), b"").expect("lock");
        let journal = EndpointJournal::open(folder.path()).expect("open");
        assert!(journal.records().expect("records").is_empty());

        drop(journal);
        let current_record = JournalRecord {
            v: JOURNAL_RECORD_VERSION,
            event: SessionEvent {
                seq: 0,
                ..event("turn/start")
            },
            kernel_seqs: vec![1],
            slot: "turn-start".to_owned(),
        };
        let mut current_line = current_record.canonical_bytes().expect("canonical");
        current_line.push(b'\n');
        fs::write(folder.path().join(JOURNAL_FILE), &current_line).expect("current");
        let reopened = EndpointJournal::open(folder.path()).expect("reopen current");
        assert_eq!(reopened.records().expect("records").len(), 1);
    }

    fn make_record(seq: u64, kernel_seq: u64, slot: &str) -> JournalRecord {
        JournalRecord {
            v: JOURNAL_RECORD_VERSION,
            event: SessionEvent {
                seq,
                ..event("turn/start")
            },
            kernel_seqs: vec![kernel_seq],
            slot: slot.to_owned(),
        }
    }

    #[test]
    fn replace_verified_if_empty_populates_empty_journal_atomically_and_updates_cache() {
        let folder = tempfile::tempdir().expect("folder");
        let journal = EndpointJournal::open(folder.path()).expect("journal");
        let records = vec![
            make_record(0, 1, "turn-start"),
            make_record(1, 2, "turn-end"),
        ];
        let replaced = journal
            .replace_verified_if_empty(records.clone(), || Ok(true))
            .expect("replace");
        assert!(replaced);
        let tail = journal.tail_summary().expect("tail");
        assert_eq!(tail.rows, 2);
        assert_eq!(tail.last_seq, Some(1));
        assert_eq!(tail.last_kernel_seq, 2);
        assert_eq!(journal.records().expect("cached records"), records);

        let reopened = EndpointJournal::open(folder.path()).expect("reopen");
        assert_eq!(reopened.records().expect("disk records"), records);
    }

    #[test]
    fn replace_verified_if_empty_refuses_to_overwrite_non_empty_journal() {
        let folder = tempfile::tempdir().expect("folder");
        let journal = EndpointJournal::open(folder.path()).expect("journal");
        let writer = EndpointJournal::open(folder.path()).expect("writer");
        writer
            .append_kernel(vec![10], "turn-start", event("turn/start"))
            .expect("concurrent append");
        let expected = fs::read(folder.path().join(JOURNAL_FILE)).expect("existing bytes");

        let mut called = false;
        let replaced = journal
            .replace_verified_if_empty(vec![make_record(0, 1, "stale")], || {
                called = true;
                Ok(true)
            })
            .expect("refuse non-empty");
        assert!(!replaced);
        assert!(!called, "must bail before still_current when non-empty");
        assert_eq!(
            fs::read(folder.path().join(JOURNAL_FILE)).expect("after"),
            expected
        );
    }

    #[test]
    fn replace_verified_if_empty_aborts_when_source_snapshot_is_stale() {
        let folder = tempfile::tempdir().expect("folder");
        let journal = EndpointJournal::open(folder.path()).expect("journal");
        let replaced = journal
            .replace_verified_if_empty(vec![make_record(0, 1, "stale")], || Ok(false))
            .expect("stale abort");
        assert!(!replaced);
        assert_eq!(
            fs::metadata(folder.path().join(JOURNAL_FILE))
                .expect("meta")
                .len(),
            0
        );
        assert!(journal.records().expect("records").is_empty());
    }

    #[test]
    fn replace_verified_if_empty_handles_empty_record_set_without_mutating_file() {
        let folder = tempfile::tempdir().expect("folder");
        let journal = EndpointJournal::open(folder.path()).expect("journal");
        let before = fs::metadata(folder.path().join(JOURNAL_FILE)).expect("meta");
        #[cfg(unix)]
        let before_ino = {
            use std::os::unix::fs::MetadataExt;
            before.ino()
        };
        let replaced = journal
            .replace_verified_if_empty(Vec::new(), || Ok(true))
            .expect("empty replace");
        assert!(replaced);
        let after = fs::metadata(folder.path().join(JOURNAL_FILE)).expect("meta after");
        assert_eq!(after.len(), 0);
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            assert_eq!(after.ino(), before_ino);
        }
        assert_eq!(journal.tail_summary().expect("tail").rows, 0);
    }

    #[test]
    fn replace_verified_if_current_aborts_when_stale_without_overwriting_existing_rows() {
        let folder = tempfile::tempdir().expect("folder");
        let journal = EndpointJournal::open(folder.path()).expect("journal");
        journal
            .append_kernel(vec![10], "turn-start", event("turn/start"))
            .expect("seed existing");
        let expected = fs::read(folder.path().join(JOURNAL_FILE)).expect("existing bytes");
        let replaced = journal
            .replace_verified_if_current(vec![make_record(0, 1, "stale")], || Ok(false))
            .expect("stale abort");
        assert!(!replaced);
        assert_eq!(
            fs::read(folder.path().join(JOURNAL_FILE)).expect("after"),
            expected
        );
    }
}

#[cfg(test)]
mod repair_cache_tests {
    use super::*;

    #[test]
    fn open_keeps_the_validated_records_so_the_first_use_does_not_parse_again() {
        let folder = tempfile::tempdir().unwrap();
        {
            let journal = EndpointJournal::open(folder.path()).unwrap();
            for index in 0..3_u64 {
                journal
                    .append_kernel(
                        vec![index + 1],
                        format!("slot-{index}"),
                        SessionEvent {
                            event_type: "turn/start".to_owned(),
                            seq: 0,
                            time: 1.0,
                            data: schema::IJsonValue::parse_str(r#"{"turn":0}"#).unwrap(),
                            ignorable: None,
                            source_event_seqs: None,
                            surface_op: None,
                        },
                    )
                    .unwrap();
            }
        }
        // A torn final line is repaired and the repaired content is what the cache serves.
        let path = folder.path().join(JOURNAL_FILE);
        let mut bytes = std::fs::read(&path).unwrap();
        bytes.extend_from_slice(b"{\"torn\":");
        std::fs::write(&path, bytes).unwrap();
        let journal = EndpointJournal::open(folder.path()).unwrap();
        assert_eq!(journal.records().unwrap().len(), 3);
        assert_eq!(journal.last_seq().unwrap(), Some(2));
        assert!(std::fs::read(&path).unwrap().ends_with(b"\n"));
    }

    /// K7: `tail_summary` reports the length together with the rows it describes, so a card's
    /// journal block never mixes a row count from one moment with a length from another.
    #[test]
    fn tail_summary_length_and_rows_come_from_one_snapshot() {
        let folder = tempfile::tempdir().unwrap();
        let journal = EndpointJournal::open(folder.path()).unwrap();
        let path = folder.path().join(JOURNAL_FILE);
        for index in 0..4_u64 {
            journal
                .append_kernel(
                    vec![index + 1],
                    format!("slot-{index}"),
                    SessionEvent {
                        event_type: "turn/start".to_owned(),
                        seq: 0,
                        time: 1.0,
                        data: schema::IJsonValue::parse_str(r#"{"turn":0}"#).unwrap(),
                        ignorable: None,
                        source_event_seqs: None,
                        surface_op: None,
                    },
                )
                .unwrap();
            let tail = journal.tail_summary().unwrap();
            assert_eq!(tail.rows, index + 1);
            assert_eq!(tail.last_seq, Some(index));
            assert_eq!(tail.last_kernel_seq, index + 1);
            assert_eq!(tail.len, std::fs::metadata(&path).unwrap().len());
        }
    }

    #[test]
    fn same_length_in_place_mutation_is_detected_by_prefix_checksum() {
        let folder = tempfile::tempdir().unwrap();
        let journal = EndpointJournal::open(folder.path()).unwrap();
        for index in 0..3_u64 {
            journal
                .append_kernel(
                    vec![index + 1],
                    format!("slot-{index}"),
                    SessionEvent {
                        event_type: "turn/start".to_owned(),
                        seq: 0,
                        time: 1.0,
                        data: schema::IJsonValue::parse_str(r#"{"turn":0}"#).unwrap(),
                        ignorable: None,
                        source_event_seqs: None,
                        surface_op: None,
                    },
                )
                .unwrap();
        }
        let path = folder.path().join(JOURNAL_FILE);
        let original = std::fs::read(&path).unwrap();
        let mut mutated = original.clone();
        let pos = mutated
            .windows(b"slot-1".len())
            .position(|window| window == b"slot-1")
            .expect("slot-1 present");
        mutated[pos..pos + 6].copy_from_slice(b"slot-9");
        assert_eq!(mutated.len(), original.len());
        std::fs::write(&path, &mutated).unwrap();

        let err = journal
            .tail_summary()
            .expect_err("in-place mutation must fail checksum check");
        assert!(matches!(err, JournalError::Corruption(_)));
    }
}
