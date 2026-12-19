#![doc = include_str!("../docs/MEMORY.md")]
use crate::evidence_freshness::SourceVersion;
use crate::reasoning::Statement;
use crate::versioning::{ChangeMetadata, ExpectedRevision, Revision, VersionError, VersionedIndex};
use crate::KnowledgeEntry;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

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
    #[cfg(test)]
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

#[derive(Debug, Clone, Serialize)]
struct Meta {
    provenance: Vec<(String, String)>,
    #[serde(serialize_with = "Meta::serialize_claims")]
    claims: Option<Arc<[Statement]>>,
    created_at: u64,
    updated_at: u64,
    pinned: bool,
    superseded_by: Option<String>,
}

impl Meta {
    fn shared(claims: Vec<Statement>) -> Option<Arc<[Statement]>> {
        (!claims.is_empty()).then(|| Arc::from(claims))
    }

    fn claims(&self) -> &[Statement] {
        self.claims.as_deref().unwrap_or_default()
    }

    fn visible(&self) -> Option<Arc<[Statement]>> {
        self.superseded_by
            .is_none()
            .then(|| self.claims.clone())
            .flatten()
    }

    fn serialize_claims<S: serde::Serializer>(
        claims: &Option<Arc<[Statement]>>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        claims.as_deref().unwrap_or_default().serialize(serializer)
    }

    #[cfg(test)]
    fn stored(&self) -> StoredMeta {
        StoredMeta {
            provenance: self.provenance.clone(),
            claims: self.claims().iter().map(Claim::from_statement).collect(),
            created_at: self.created_at,
            updated_at: self.updated_at,
            pinned: self.pinned,
            superseded_by: self.superseded_by.clone(),
        }
    }
}

type IndexedRecords = BTreeMap<Arc<str>, Option<Arc<[Statement]>>>;

#[derive(Default)]
struct ClaimIndex {
    by_subject: BTreeMap<String, BTreeMap<String, IndexedRecords>>,
}

impl ClaimIndex {
    fn records(&self, subject: &str, predicate: &str) -> Option<&IndexedRecords> {
        self.by_subject.get(subject)?.get(predicate)
    }

    fn insert_all(
        &mut self,
        id: &Arc<str>,
        claims: &[Statement],
        visible: Option<&Arc<[Statement]>>,
    ) {
        for claim in claims {
            self.insert(claim, id, visible);
        }
    }

    fn set_visible(&mut self, id: &str, claims: &[Statement], visible: Option<&Arc<[Statement]>>) {
        for claim in claims {
            if let Some(slot) = self
                .by_subject
                .get_mut(claim.subject())
                .and_then(|predicates| predicates.get_mut(claim.predicate()))
                .and_then(|records| records.get_mut(id))
            {
                *slot = visible.cloned();
            }
        }
    }

    fn insert(&mut self, statement: &Statement, id: &Arc<str>, visible: Option<&Arc<[Statement]>>) {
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
        if !records.contains_key(&**id) {
            records.insert(Arc::clone(id), visible.cloned());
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
struct Snapshot<Predicates = BTreeSet<String>, Records = BTreeMap<String, StoredMeta>> {
    format: u32,
    policy: ConflictPolicy,
    single_valued: Predicates,
    versioned: String,
    meta: Records,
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
            for (record, visible) in records.iter().filter(|(record, _)| &***record != excluding) {
                let Some(existing_claims) = visible else {
                    continue;
                };
                for existing in existing_claims.iter() {
                    if let Some(kind) = self.conflict(existing, incoming) {
                        found.push(MemoryConflict {
                            kind,
                            existing_record: record.to_string(),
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
        let claims = Meta::shared(claims);
        if let Some(shared) = &claims {
            self.claims
                .insert_all(&Arc::from(id.as_str()), shared, Some(shared));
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
        if !dry_run && !removed.is_empty() {
            let change = ChangeMetadata::default().with_reason("retention")?;
            for (id, _) in &removed {
                let head = self
                    .index
                    .version(id)
                    .ok_or(MemoryError::InvalidData("retention head"))?;
                if head.is_deleted() {
                    return Err(VersionError::AlreadyDeleted(id.clone()).into());
                }
            }
            let count = u64::try_from(removed.len()).map_err(|_| VersionError::Exhausted)?;
            self.index
                .sequence()
                .checked_add(count)
                .ok_or(VersionError::Exhausted)?;

            let mut marked = BTreeSet::new();
            let outcome = removed
                .iter()
                .try_for_each(|(id, _)| self.retire(id, change.clone(), &mut marked));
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

    fn snapshot(&self, versioned: String) -> Snapshot<&BTreeSet<String>, &BTreeMap<String, Meta>> {
        Snapshot {
            format: 1,
            policy: self.policy,
            single_valued: &self.single_valued,
            versioned,
            meta: &self.meta,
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
        let live = store.index.index();
        if live.len() != snapshot.meta.len()
            || !live
                .entries()
                .map(|entry| &entry.id)
                .eq(snapshot.meta.keys())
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
            let claims = Meta::shared(
                meta.claims
                    .iter()
                    .map(Claim::statement)
                    .collect::<Result<Vec<_>, _>>()?,
            );
            if let Some(shared) = &claims {
                let visible = meta.superseded_by.is_none().then_some(shared);
                store
                    .claims
                    .insert_all(&Arc::from(id.as_str()), shared, visible);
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
        record.claims().iter().any(|claim| {
            other
                .claims()
                .iter()
                .any(|existing| self.conflict(existing, claim).is_some())
        })
    }

    fn successor(&self, id: &str) -> Option<String> {
        let meta = self.meta.get(id)?;
        let written = self.index.revision(id)?;
        let mut latest: Option<(Revision, &Arc<str>)> = None;
        for claim in meta.claims() {
            let Some(records) = self.claims.records(claim.subject(), claim.predicate()) else {
                continue;
            };
            for record in records.keys().filter(|record| &***record != id) {
                let Some(revision) = self.index.revision(record) else {
                    continue;
                };
                if revision <= written || latest.is_some_and(|(found, _)| revision <= found) {
                    continue;
                }
                let Some(other) = self.meta.get(&**record) else {
                    continue;
                };
                if other
                    .claims()
                    .iter()
                    .any(|existing| self.conflict(existing, claim).is_some())
                {
                    latest = Some((revision, record));
                }
            }
        }
        latest.map(|(_, record)| record.to_string())
    }

    fn supersede(&mut self, id: &str, by: Option<&str>) {
        let Some(meta) = self.meta.get_mut(id) else {
            return;
        };
        let previous = std::mem::replace(&mut meta.superseded_by, by.map(str::to_owned));
        if previous.is_some() != by.is_some() {
            let claims = meta.claims.clone();
            let visible = meta.visible();
            self.claims
                .set_visible(id, claims.as_deref().unwrap_or_default(), visible.as_ref());
        }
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

    fn retire(
        &mut self,
        id: &str,
        change: ChangeMetadata,
        marked: &mut BTreeSet<String>,
    ) -> Result<(), MemoryError> {
        let current = self
            .index
            .revision(id)
            .ok_or(MemoryError::InvalidData("retention head"))?;
        self.index
            .delete(id, ExpectedRevision::Exact(current), change)?;
        marked.append(&mut self.release(id));
        Ok(())
    }

    fn release(&mut self, id: &str) -> BTreeSet<String> {
        if let Some(meta) = self.meta.remove(id) {
            for claim in meta.claims() {
                self.claims.remove(claim, id);
            }
            if let Some(other) = &meta.superseded_by {
                self.unlink(other, id);
            }
        }
        self.superseding.remove(id).unwrap_or_default()
    }
}

#[cfg(test)]
mod conflict_index_tests {
    use super::*;

    #[test]
    fn snapshot_writers_match_owned_wire_bytes_with_supersession_and_floats() {
        let floats = [1.0 / 11.0, 14f64.sqrt(), 0.009099999999999999, 0.1 + 0.2];
        let mut store = MemoryStore::new()
            .with_policy(ConflictPolicy::SupersedeOlder)
            .with_single_valued(["place"])
            .unwrap();
        for (now, (id, object)) in [("z", "first"), ("a", "second")].into_iter().enumerate() {
            store
                .remember(
                    KnowledgeEntry::new(id, "line\nwith \"quotes\"")
                        .with_metadata(serde_json::json!({"values": floats})),
                    vec![SourceVersion::new("source", "v1").unwrap()],
                    vec![
                        Statement::new("café", "place", object).unwrap(),
                        Statement::new("note", "contains", "tab")
                            .unwrap()
                            .with_negative(true),
                    ],
                    ExpectedRevision::Absent,
                    ChangeMetadata::default(),
                    now as u64,
                )
                .unwrap();
        }
        store
            .remember(
                KnowledgeEntry::new("empty", "no claims"),
                vec![],
                vec![],
                ExpectedRevision::Absent,
                ChangeMetadata::default(),
                3,
            )
            .unwrap();
        store.pin("z", true).unwrap();
        assert_eq!(store.superseded_by("z"), Some("a"));
        let baseline = include_bytes!("../tests/fixtures/testpin/memory.json");
        assert_eq!(store.to_json().unwrap().as_bytes(), baseline);
        assert_eq!(
            store.to_json_with_limit(baseline.len()).unwrap().as_bytes(),
            baseline
        );
        let inner = store.versioned().to_json().unwrap();
        let inner_bytes = inner.len();
        let reference: Snapshot = Snapshot {
            format: 1,
            policy: store.policy,
            single_valued: store.single_valued.clone(),
            versioned: inner,
            meta: store
                .meta
                .iter()
                .map(|(id, m)| (id.clone(), m.stored()))
                .collect(),
        };
        let expected = serde_json::to_string(&reference).unwrap();
        assert_eq!(store.to_json().unwrap(), expected);
        assert_eq!(store.to_json_with_limit(expected.len()).unwrap(), expected);
        for limit in [expected.len() - 1, inner_bytes - 1] {
            assert!(matches!(
                store.to_json_with_limit(limit),
                Err(MemoryError::Limit("snapshot bytes"))
            ));
        }
        let restored = MemoryStore::from_json(&expected).unwrap();
        assert_eq!(restored.to_json().unwrap(), expected);
        for (i, value) in floats.iter().enumerate() {
            let metadata = restored
                .versioned()
                .index()
                .get("a")
                .unwrap()
                .metadata
                .as_ref()
                .unwrap();
            assert_eq!(
                metadata["values"][i].as_f64().unwrap().to_bits(),
                value.to_bits()
            );
        }
    }

    struct Reference;

    impl Reference {
        fn conflicts(
            store: &MemoryStore,
            claims: &[Statement],
            excluding: &str,
        ) -> Vec<MemoryConflict> {
            let records: Vec<(&String, StoredMeta)> = store
                .meta
                .iter()
                .map(|(id, meta)| (id, meta.stored()))
                .collect();
            let mut found = Vec::new();
            for incoming in claims {
                for (record, stored) in &records {
                    if record.as_str() == excluding || stored.superseded_by.is_some() {
                        continue;
                    }
                    let existing: Vec<Statement> = stored
                        .claims
                        .iter()
                        .map(|claim| claim.statement().unwrap())
                        .collect();
                    if !existing.iter().any(|claim| {
                        claim.subject() == incoming.subject()
                            && claim.predicate() == incoming.predicate()
                    }) {
                        continue;
                    }
                    for claim in &existing {
                        if let Some(kind) = store.conflict(claim, incoming) {
                            found.push(MemoryConflict {
                                kind,
                                existing_record: (*record).clone(),
                                existing: claim.clone(),
                                incoming: incoming.clone(),
                            });
                        }
                    }
                }
            }
            found
        }
    }

    struct Sequence {
        state: u64,
        store: MemoryStore,
        ids: Vec<String>,
        checks: usize,
    }

    impl Sequence {
        fn new(policy: ConflictPolicy, seed: u64) -> Self {
            Self {
                state: seed,
                store: MemoryStore::new()
                    .with_policy(policy)
                    .with_history_limit(8)
                    .with_single_valued(["p0"])
                    .unwrap(),
                ids: (0..14).map(|n| format!("m{n:02}")).collect(),
                checks: 0,
            }
        }

        fn next(&mut self, bound: u64) -> u64 {
            self.state = self
                .state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (self.state >> 33) % bound
        }

        fn claims(&mut self) -> Vec<Statement> {
            let count = self.next(6) as usize;
            let mut claims = Vec::with_capacity(count + 1);
            for _ in 0..count {
                let claim = Statement::new(
                    format!("s{}", self.next(5)),
                    format!("p{}", self.next(3)),
                    format!("o{}", self.next(3)),
                )
                .unwrap()
                .with_negative(self.next(6) == 0);
                claims.push(claim);
            }
            if count > 0 && self.next(5) == 0 {
                claims.push(claims[0].clone());
            }
            claims
        }

        fn id(&mut self) -> String {
            let pick = self.next(self.ids.len() as u64) as usize;
            self.ids[pick].clone()
        }

        fn check(&mut self, step: usize) {
            for _ in 0..4 {
                let probe = self.claims();
                let excluding = if self.next(2) == 0 {
                    String::new()
                } else {
                    self.id()
                };
                assert_eq!(
                    self.store.conflicts_for(&probe, &excluding),
                    Reference::conflicts(&self.store, &probe, &excluding),
                    "step {step}, excluding {excluding:?}"
                );
                self.checks += 1;
            }
        }

        fn remember(&mut self, step: usize) {
            let id = self.id();
            let claims = self.claims();
            let expected_conflicts = Reference::conflicts(&self.store, &claims, &id);
            let expected = self
                .store
                .versioned()
                .revision(&id)
                .map_or(ExpectedRevision::Absent, ExpectedRevision::Exact);
            let entry = KnowledgeEntry::new(&id, format!("record {id} step {step}"));
            let source = SourceVersion::new(format!("q{}", self.next(3)), "v1").unwrap();
            let outcome = self.store.remember(
                entry,
                vec![source],
                claims,
                expected,
                ChangeMetadata::default(),
                step as u64,
            );
            match outcome {
                Ok(outcome) => assert_eq!(outcome.conflicts, expected_conflicts, "step {step}"),
                Err(MemoryError::Rejected(conflicts)) => {
                    assert_eq!(self.store.policy(), ConflictPolicy::Reject);
                    assert!(!conflicts.is_empty());
                    assert_eq!(conflicts, expected_conflicts, "step {step}");
                }
                Err(error) => panic!("step {step}: {error:?}"),
            }
        }

        fn widen_single_valued(&mut self) {
            let store = std::mem::take(&mut self.store);
            self.store = store.with_single_valued(["p1"]).unwrap();
        }

        fn step(&mut self, step: usize) {
            match self.next(20) {
                0..=8 => self.remember(step),
                9..=11 => {
                    let id = self.id();
                    if self.store.is_pinned(&id).is_some() {
                        let revision = self.store.versioned().revision(&id).unwrap();
                        self.store
                            .forget(
                                &id,
                                ExpectedRevision::Exact(revision),
                                ChangeMetadata::default(),
                            )
                            .unwrap();
                    }
                }
                12 => {
                    let id = self.id();
                    let pinned = self.next(2) == 0;
                    let _ = self.store.pin(&id, pinned);
                }
                13..=14 => {
                    let policy = RetentionPolicy {
                        max_records: Some(self.store.len().saturating_sub(2)),
                        max_age_seconds: (self.next(2) == 0).then_some(30),
                    };
                    self.store
                        .apply_retention(&policy, step as u64, false)
                        .unwrap();
                }
                15 => {
                    let sequence = self.store.versioned().sequence();
                    if sequence > 0 {
                        self.store.purge_forgotten(Revision::new(sequence).unwrap());
                    }
                }
                16..=17 => {
                    let json = self.store.to_json().unwrap();
                    self.store = MemoryStore::from_json(&json).unwrap();
                    assert_eq!(self.store.to_json().unwrap(), json, "step {step}");
                }
                _ => self.remember(step),
            }
            self.check(step);
        }
    }

    #[test]
    fn indexed_conflicts_match_the_metadata_reference_through_random_sequences() {
        let steps = if cfg!(miri) { 25 } else { 400 };
        let mut checks = 0;
        for policy in [
            ConflictPolicy::Report,
            ConflictPolicy::Reject,
            ConflictPolicy::SupersedeOlder,
        ] {
            for seed in [1u64, 7, 0x5eed, 42] {
                let mut sequence = Sequence::new(policy, seed);
                for step in 0..steps {
                    if step == steps / 2 {
                        sequence.widen_single_valued();
                    }
                    sequence.step(step);
                }
                checks += sequence.checks;
            }
        }
        assert!(checks > 0);
    }
}
