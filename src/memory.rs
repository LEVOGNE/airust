#![doc = include_str!("../docs/MEMORY.md")]
use crate::evidence_freshness::SourceVersion;
use crate::reasoning::Statement;
use crate::versioning::{ChangeMetadata, ExpectedRevision, Revision, VersionError, VersionedIndex};
use crate::KnowledgeEntry;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, thiserror::Error)]
pub enum MemoryError {
    #[error(transparent)]
    Version(#[from] VersionError),
    #[error("invalid memory input: {0}")]
    Invalid(&'static str),
    #[error("memory limit exceeded: {0}")]
    Limit(&'static str),
    #[error("memory write rejected by conflict policy ({} conflicts)", .0.len())]
    Rejected(Vec<MemoryConflict>),
    #[error("invalid memory snapshot: {0}")]
    InvalidData(&'static str),
    #[error("unsupported memory snapshot format: {0}")]
    UnsupportedVersion(u32),
    #[error("memory snapshot exceeds its input byte limit")]
    InputLimit,
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConflictPolicy {
    Report,
    Reject,
    SupersedeOlder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictKind {
    Opposite,
    SingleValued,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryConflict {
    pub kind: ConflictKind,
    pub existing_record: String,
    pub existing: Statement,
    pub incoming: Statement,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RememberOutcome {
    pub revision: Revision,
    pub conflicts: Vec<MemoryConflict>,
    pub superseded: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryLimits {
    pub max_records: usize,
    pub max_provenance: usize,
    pub max_claims: usize,
    pub max_single_valued: usize,
}

impl Default for MemoryLimits {
    fn default() -> Self {
        Self {
            max_records: 1_000_000,
            max_provenance: 16,
            max_claims: 32,
            max_single_valued: 1024,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RetentionPolicy {
    pub max_records: Option<usize>,
    pub max_age_seconds: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetentionReason {
    Age,
    Capacity,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RetentionReport {
    pub removed: Vec<(String, RetentionReason)>,
    pub kept_pinned: usize,
    pub dry_run: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Freshness {
    Current,
    Stale {
        changed: Vec<String>,
    },
    MissingSource {
        missing: Vec<String>,
        changed: Vec<String>,
    },
    Unverifiable,
}

#[derive(Debug, Clone, Default)]
pub struct SourceCatalog {
    versions: BTreeMap<String, String>,
}

impl SourceCatalog {
    pub fn new(sources: impl IntoIterator<Item = SourceVersion>) -> Result<Self, MemoryError> {
        let mut versions = BTreeMap::new();
        for source in sources {
            if versions
                .insert(source.id().to_owned(), source.version().to_owned())
                .is_some()
            {
                return Err(MemoryError::Invalid("duplicate source in catalog"));
            }
        }
        Ok(Self { versions })
    }
}

#[derive(Debug, Clone)]
pub struct MemoryHit<'a> {
    pub entry: &'a KnowledgeEntry,
    pub score: f64,
    pub freshness: Freshness,
    pub superseded_by: Option<&'a str>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Claim {
    subject: String,
    predicate: String,
    object: String,
    negative: bool,
}

impl Claim {
    fn from_statement(statement: &Statement) -> Self {
        Self {
            subject: statement.subject().to_owned(),
            predicate: statement.predicate().to_owned(),
            object: statement.object().to_owned(),
            negative: statement.negative(),
        }
    }

    fn statement(&self) -> Result<Statement, MemoryError> {
        Statement::new(&self.subject, &self.predicate, &self.object)
            .map(|s| s.with_negative(self.negative))
            .map_err(|_| MemoryError::InvalidData("claim"))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredMeta {
    provenance: Vec<(String, String)>,
    claims: Vec<Claim>,
    created_at: u64,
    updated_at: u64,
    pinned: bool,
    superseded_by: Option<String>,
}

#[derive(Debug, Clone)]
struct Meta {
    provenance: Vec<(String, String)>,
    claims: Vec<Statement>,
    created_at: u64,
    updated_at: u64,
    pinned: bool,
    superseded_by: Option<String>,
}

impl Meta {
    fn stored(&self) -> StoredMeta {
        StoredMeta {
            provenance: self.provenance.clone(),
            claims: self.claims.iter().map(Claim::from_statement).collect(),
            created_at: self.created_at,
            updated_at: self.updated_at,
            pinned: self.pinned,
            superseded_by: self.superseded_by.clone(),
        }
    }
}

#[derive(Default)]
struct ClaimIndex {
    by_subject: BTreeMap<String, BTreeMap<String, BTreeSet<String>>>,
}

impl ClaimIndex {
    fn records(&self, subject: &str, predicate: &str) -> Option<&BTreeSet<String>> {
        self.by_subject.get(subject)?.get(predicate)
    }

    fn insert(&mut self, statement: &Statement, id: &str) {
        let predicates = match self.by_subject.get_mut(statement.subject()) {
            Some(predicates) => predicates,
            None => self
                .by_subject
                .entry(statement.subject().to_owned())
                .or_default(),
        };
        let records = match predicates.get_mut(statement.predicate()) {
            Some(records) => records,
            None => predicates
                .entry(statement.predicate().to_owned())
                .or_default(),
        };
        if !records.contains(id) {
            records.insert(id.to_owned());
        }
    }

    fn remove(&mut self, statement: &Statement, id: &str) {
        let Some(predicates) = self.by_subject.get_mut(statement.subject()) else {
            return;
        };
        if let Some(records) = predicates.get_mut(statement.predicate()) {
            records.remove(id);
            if records.is_empty() {
                predicates.remove(statement.predicate());
            }
        }
        if predicates.is_empty() {
            self.by_subject.remove(statement.subject());
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    format: u32,
    policy: ConflictPolicy,
    single_valued: BTreeSet<String>,
    versioned: String,
    meta: BTreeMap<String, StoredMeta>,
}

pub struct MemoryStore {
    index: VersionedIndex,
    meta: BTreeMap<String, Meta>,
    claims: ClaimIndex,
    superseding: BTreeMap<String, BTreeSet<String>>,
    single_valued: BTreeSet<String>,
    policy: ConflictPolicy,
    limits: MemoryLimits,
}

impl Default for MemoryStore {
    fn default() -> Self {
        Self::new()
    }
}

impl MemoryStore {
    pub const DEFAULT_SNAPSHOT_BYTES: usize = 64 * 1024 * 1024;

    pub fn new() -> Self {
        Self {
            index: VersionedIndex::new(),
            meta: BTreeMap::new(),
            claims: ClaimIndex::default(),
            superseding: BTreeMap::new(),
            single_valued: BTreeSet::new(),
            policy: ConflictPolicy::Report,
            limits: MemoryLimits::default(),
        }
    }

    pub fn with_history_limit(mut self, limit: usize) -> Self {
        self.index = self.index.with_history_limit(limit);
        self
    }

    pub fn with_policy(mut self, policy: ConflictPolicy) -> Self {
        self.policy = policy;
        self
    }

    pub fn with_tracked_id_limit(mut self, limit: usize) -> Self {
        self.index = self.index.with_tracked_id_limit(limit);
        self
    }

    pub fn purge_forgotten(&mut self, through: Revision) -> usize {
        self.index.purge_deleted(through)
    }

    pub fn with_limits(mut self, limits: MemoryLimits) -> Result<Self, MemoryError> {
        if limits.max_records == 0 || limits.max_single_valued < self.single_valued.len() {
            return Err(MemoryError::Invalid("memory limits"));
        }
        self.limits = limits;
        Ok(self)
    }

    pub fn with_single_valued(
        mut self,
        predicates: impl IntoIterator<Item = impl Into<String>>,
    ) -> Result<Self, MemoryError> {
        for predicate in predicates {
            let predicate = predicate.into();
            if !crate::text::Identifier::label(&predicate, 256) {
                return Err(MemoryError::Invalid("single-valued predicate"));
            }
            self.single_valued.insert(predicate);
        }
        if self.single_valued.len() > self.limits.max_single_valued {
            return Err(MemoryError::Limit("single-valued predicates"));
        }
        Ok(self)
    }

    pub fn policy(&self) -> ConflictPolicy {
        self.policy
    }

    pub fn versioned(&self) -> &VersionedIndex {
        &self.index
    }

    pub fn len(&self) -> usize {
        self.meta.len()
    }

    pub fn is_empty(&self) -> bool {
        self.meta.is_empty()
    }

    pub fn is_pinned(&self, id: &str) -> Option<bool> {
        self.meta.get(id).map(|meta| meta.pinned)
    }

    pub fn superseded_by(&self, id: &str) -> Option<&str> {
        self.meta.get(id)?.superseded_by.as_deref()
    }

    pub fn superseded_records<'a>(&'a self, id: &str) -> impl Iterator<Item = &'a str> + 'a {
        self.superseding
            .get(id)
            .into_iter()
            .flatten()
            .map(String::as_str)
    }

    pub fn conflicts_for(&self, claims: &[Statement], excluding: &str) -> Vec<MemoryConflict> {
        let mut found = Vec::new();
        for incoming in claims {
            let Some(records) = self
                .claims
                .records(incoming.subject(), incoming.predicate())
            else {
                continue;
            };
            for record in records.iter().filter(|record| record.as_str() != excluding) {
                let Some(meta) = self.meta.get(record) else {
                    continue;
                };
                if meta.superseded_by.is_some() {
                    continue;
                }
                for existing in &meta.claims {
                    if let Some(kind) = self.conflict(existing, incoming) {
                        found.push(MemoryConflict {
                            kind,
                            existing_record: record.clone(),
                            existing: existing.clone(),
                            incoming: incoming.clone(),
                        });
                    }
                }
            }
        }
        found
    }

    #[allow(clippy::too_many_arguments)]
    pub fn remember(
        &mut self,
        entry: KnowledgeEntry,
        provenance: Vec<SourceVersion>,
        claims: Vec<Statement>,
        expected: ExpectedRevision,
        change: ChangeMetadata,
        now: u64,
    ) -> Result<RememberOutcome, MemoryError> {
        if provenance.len() > self.limits.max_provenance {
            return Err(MemoryError::Limit("provenance items"));
        }
        if claims.len() > self.limits.max_claims {
            return Err(MemoryError::Limit("claims"));
        }
        let mut sources = BTreeSet::new();
        if !provenance.iter().all(|source| sources.insert(source.id())) {
            return Err(MemoryError::Invalid("duplicate provenance source"));
        }
        let existing = self
            .meta
            .get(&entry.id)
            .map(|meta| (meta.created_at, meta.pinned));
        if existing.is_none() && self.meta.len() >= self.limits.max_records {
            return Err(MemoryError::Limit("records"));
        }
        let conflicts = self.conflicts_for(&claims, &entry.id);
        if self.policy == ConflictPolicy::Reject && !conflicts.is_empty() {
            return Err(MemoryError::Rejected(conflicts));
        }
        let id = entry.id.clone();
        let revision = self
            .index
            .upsert(entry, expected, change)
            .map_err(|error| match error {
                VersionError::TrackedIdLimit(_) => MemoryError::Limit("tracked IDs"),
                other => MemoryError::Version(other),
            })?;
        let marked = self.release(&id);
        for claim in &claims {
            self.claims.insert(claim, &id);
        }
        let meta = Meta {
            provenance: provenance
                .iter()
                .map(|source| (source.id().to_owned(), source.version().to_owned()))
                .collect(),
            claims,
            created_at: existing.map_or(now, |(created_at, _)| created_at),
            updated_at: now,
            pinned: existing.is_some_and(|(_, pinned)| pinned),
            superseded_by: None,
        };
        self.meta.insert(id.clone(), meta);
        let mut superseded = Vec::new();
        if self.policy == ConflictPolicy::SupersedeOlder {
            for record in conflicts
                .iter()
                .map(|c| c.existing_record.clone())
                .collect::<BTreeSet<_>>()
            {
                if self.meta.contains_key(&record) {
                    self.supersede(&record, Some(&id));
                    superseded.push(record);
                }
            }
        }
        self.settle(marked);
        Ok(RememberOutcome {
            revision,
            conflicts,
            superseded,
        })
    }

    pub fn pin(&mut self, id: &str, pinned: bool) -> Result<(), MemoryError> {
        let meta = self
            .meta
            .get_mut(id)
            .ok_or(MemoryError::Invalid("unknown memory record"))?;
        meta.pinned = pinned;
        Ok(())
    }

    pub fn forget(
        &mut self,
        id: &str,
        expected: ExpectedRevision,
        change: ChangeMetadata,
    ) -> Result<Revision, MemoryError> {
        let revision = self.index.delete(id, expected, change)?;
        let marked = self.release(id);
        self.settle(marked);
        Ok(revision)
    }

    pub fn apply_retention(
        &mut self,
        policy: &RetentionPolicy,
        now: u64,
        dry_run: bool,
    ) -> Result<RetentionReport, MemoryError> {
        let mut removed: Vec<(String, RetentionReason)> = Vec::new();
        let mut removing = BTreeSet::new();
        if let Some(max_age) = policy.max_age_seconds {
            for (id, meta) in &self.meta {
                if !meta.pinned && now.saturating_sub(meta.updated_at) > max_age {
                    removing.insert(id.clone());
                    removed.push((id.clone(), RetentionReason::Age));
                }
            }
        }
        if let Some(max_records) = policy.max_records {
            let remaining = self.meta.len() - removing.len();
            if remaining > max_records {
                let mut candidates: Vec<_> = self
                    .meta
                    .iter()
                    .filter(|(id, meta)| !meta.pinned && !removing.contains(*id))
                    .map(|(id, meta)| (meta.updated_at, id.clone()))
                    .collect();
                candidates.sort();
                for (_, id) in candidates.into_iter().take(remaining - max_records) {
                    removing.insert(id.clone());
                    removed.push((id, RetentionReason::Capacity));
                }
            }
        }
        let kept_pinned = self.meta.values().filter(|meta| meta.pinned).count();
        if !dry_run {
            let mut marked = BTreeSet::new();
            let outcome = removed
                .iter()
                .try_for_each(|(id, _)| self.retire(id, &mut marked));
            self.settle(marked);
            outcome?;
        }
        Ok(RetentionReport {
            removed,
            kept_pinned,
            dry_run,
        })
    }

    pub fn freshness(&self, id: &str, catalog: &SourceCatalog) -> Option<Freshness> {
        let meta = self.meta.get(id)?;
        if meta.provenance.is_empty() {
            return Some(Freshness::Unverifiable);
        }
        let mut changed = Vec::new();
        let mut missing = Vec::new();
        for (source, version) in &meta.provenance {
            match catalog.versions.get(source) {
                None => missing.push(source.clone()),
                Some(current) if current != version => changed.push(source.clone()),
                Some(_) => {}
            }
        }
        Some(if !missing.is_empty() {
            Freshness::MissingSource { missing, changed }
        } else if !changed.is_empty() {
            Freshness::Stale { changed }
        } else {
            Freshness::Current
        })
    }

    pub fn freshness_report(&self, catalog: &SourceCatalog) -> Vec<(String, Freshness)> {
        self.meta
            .keys()
            .filter_map(|id| self.freshness(id, catalog).map(|f| (id.clone(), f)))
            .collect()
    }

    pub fn search_with_status(
        &self,
        query: &str,
        limit: usize,
        catalog: &SourceCatalog,
    ) -> Vec<MemoryHit<'_>> {
        self.index
            .index()
            .search(query, limit)
            .into_iter()
            .map(|hit| MemoryHit {
                freshness: self
                    .freshness(&hit.entry.id, catalog)
                    .unwrap_or(Freshness::Unverifiable),
                superseded_by: self.superseded_by(&hit.entry.id),
                entry: hit.entry,
                score: hit.score,
            })
            .collect()
    }

    pub fn to_json(&self) -> Result<String, MemoryError> {
        Ok(serde_json::to_string(
            &self.snapshot(self.index.to_json()?),
        )?)
    }

    pub fn to_json_with_limit(&self, max_bytes: usize) -> Result<String, MemoryError> {
        let versioned = self
            .index
            .to_json_with_limit(max_bytes)
            .map_err(|error| match error {
                VersionError::OutputLimit => MemoryError::Limit("snapshot bytes"),
                other => MemoryError::Version(other),
            })?;
        crate::input::BoundedWriter::<Vec<u8>>::string(&self.snapshot(versioned), max_bytes)?
            .ok_or(MemoryError::Limit("snapshot bytes"))
    }

    fn snapshot(&self, versioned: String) -> Snapshot {
        Snapshot {
            format: 1,
            policy: self.policy,
            single_valued: self.single_valued.clone(),
            versioned,
            meta: self
                .meta
                .iter()
                .map(|(id, meta)| (id.clone(), meta.stored()))
                .collect(),
        }
    }

    pub fn from_json(input: &str) -> Result<Self, MemoryError> {
        Self::from_json_with_limit(input, Self::DEFAULT_SNAPSHOT_BYTES)
    }

    pub fn from_json_with_limit(input: &str, max_bytes: usize) -> Result<Self, MemoryError> {
        Self::from_json_with_limits(input, max_bytes, MemoryLimits::default())
    }

    pub fn from_json_with_limits(
        input: &str,
        max_bytes: usize,
        limits: MemoryLimits,
    ) -> Result<Self, MemoryError> {
        if limits.max_records == 0 {
            return Err(MemoryError::Invalid("memory limits"));
        }
        if input.len() > max_bytes {
            return Err(MemoryError::InputLimit);
        }
        let snapshot: Snapshot = serde_json::from_str(input)?;
        if snapshot.format != 1 {
            return Err(MemoryError::UnsupportedVersion(snapshot.format));
        }
        let index = VersionedIndex::from_json_with_limit(&snapshot.versioned, max_bytes)?;
        let mut store = Self {
            index,
            meta: BTreeMap::new(),
            claims: ClaimIndex::default(),
            superseding: BTreeMap::new(),
            single_valued: BTreeSet::new(),
            policy: snapshot.policy,
            limits,
        }
        .with_single_valued(snapshot.single_valued)
        .map_err(|_| MemoryError::InvalidData("single-valued predicates"))?;
        let live: BTreeSet<&str> = store
            .index
            .index()
            .entries()
            .map(|e| e.id.as_str())
            .collect();
        if live.len() != snapshot.meta.len()
            || snapshot.meta.keys().any(|id| !live.contains(id.as_str()))
        {
            return Err(MemoryError::InvalidData("records and metadata disagree"));
        }
        if snapshot.meta.len() > store.limits.max_records {
            return Err(MemoryError::Limit("records"));
        }
        for (id, meta) in snapshot.meta {
            let mut sources = BTreeSet::new();
            if meta.provenance.len() > store.limits.max_provenance
                || meta.claims.len() > store.limits.max_claims
                || meta.created_at > meta.updated_at
                || meta
                    .provenance
                    .iter()
                    .any(|(s, v)| SourceVersion::new(s, v).is_err() || !sources.insert(s.as_str()))
                || meta.superseded_by.as_ref().is_some_and(|other| {
                    *other == id || !crate::text::Identifier::label(other, 4096)
                })
            {
                return Err(MemoryError::InvalidData("record metadata"));
            }
            let claims = meta
                .claims
                .iter()
                .map(Claim::statement)
                .collect::<Result<Vec<_>, _>>()?;
            for claim in &claims {
                store.claims.insert(claim, &id);
            }
            if let Some(other) = &meta.superseded_by {
                store
                    .superseding
                    .entry(other.clone())
                    .or_default()
                    .insert(id.clone());
            }
            store.meta.insert(
                id,
                Meta {
                    provenance: meta.provenance,
                    claims,
                    created_at: meta.created_at,
                    updated_at: meta.updated_at,
                    pinned: meta.pinned,
                    superseded_by: meta.superseded_by,
                },
            );
        }
        Ok(store)
    }

    fn conflict(&self, existing: &Statement, incoming: &Statement) -> Option<ConflictKind> {
        if existing.subject() != incoming.subject() || existing.predicate() != incoming.predicate()
        {
            None
        } else if existing.object() == incoming.object()
            && existing.negative() != incoming.negative()
        {
            Some(ConflictKind::Opposite)
        } else if self.single_valued.contains(incoming.predicate())
            && !existing.negative()
            && !incoming.negative()
            && existing.object() != incoming.object()
        {
            Some(ConflictKind::SingleValued)
        } else {
            None
        }
    }

    fn contradicts(&self, record: &Meta, other: &Meta) -> bool {
        record.claims.iter().any(|claim| {
            other
                .claims
                .iter()
                .any(|existing| self.conflict(existing, claim).is_some())
        })
    }

    fn successor(&self, id: &str) -> Option<String> {
        let meta = self.meta.get(id)?;
        let written = self.index.revision(id)?;
        let mut latest: Option<(Revision, &String)> = None;
        for claim in &meta.claims {
            let Some(records) = self.claims.records(claim.subject(), claim.predicate()) else {
                continue;
            };
            for record in records.iter().filter(|record| record.as_str() != id) {
                let Some(revision) = self.index.revision(record) else {
                    continue;
                };
                if revision <= written || latest.is_some_and(|(found, _)| revision <= found) {
                    continue;
                }
                let Some(other) = self.meta.get(record) else {
                    continue;
                };
                if other
                    .claims
                    .iter()
                    .any(|existing| self.conflict(existing, claim).is_some())
                {
                    latest = Some((revision, record));
                }
            }
        }
        latest.map(|(_, record)| record.clone())
    }

    fn supersede(&mut self, id: &str, by: Option<&str>) {
        let Some(meta) = self.meta.get_mut(id) else {
            return;
        };
        let previous = std::mem::replace(&mut meta.superseded_by, by.map(str::to_owned));
        if let Some(previous) = previous {
            self.unlink(&previous, id);
        }
        if let Some(by) = by {
            self.superseding
                .entry(by.to_owned())
                .or_default()
                .insert(id.to_owned());
        }
    }

    fn unlink(&mut self, superseding: &str, id: &str) {
        if let Some(records) = self.superseding.get_mut(superseding) {
            records.remove(id);
            if records.is_empty() {
                self.superseding.remove(superseding);
            }
        }
    }

    fn settle(&mut self, marked: BTreeSet<String>) {
        for id in marked {
            let Some(meta) = self.meta.get(&id) else {
                continue;
            };
            let Some(current) = meta.superseded_by.as_deref() else {
                continue;
            };
            let next = if self
                .meta
                .get(current)
                .is_some_and(|other| self.contradicts(meta, other))
            {
                Some(current.to_owned())
            } else if self.policy == ConflictPolicy::SupersedeOlder {
                self.successor(&id)
            } else {
                None
            };
            self.supersede(&id, next.as_deref());
        }
    }

    fn retire(&mut self, id: &str, marked: &mut BTreeSet<String>) -> Result<(), MemoryError> {
        let current = self
            .index
            .revision(id)
            .ok_or(MemoryError::InvalidData("retention head"))?;
        self.index.delete(
            id,
            ExpectedRevision::Exact(current),
            ChangeMetadata::default().with_reason("retention")?,
        )?;
        marked.append(&mut self.release(id));
        Ok(())
    }

    fn release(&mut self, id: &str) -> BTreeSet<String> {
        if let Some(meta) = self.meta.remove(id) {
            for claim in &meta.claims {
                self.claims.remove(claim, id);
            }
            if let Some(other) = &meta.superseded_by {
                self.unlink(other, id);
            }
        }
        self.superseding.remove(id).unwrap_or_default()
    }
}
