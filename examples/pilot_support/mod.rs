//! Explicit local case collection. Caller declarations never become verified
//! traffic or independent judgments merely because their source spans validate.
use crate::reference_support::{
    bounded_read, create_new_directory, encode_bounded, path_error, sha256, Result, Workspace,
    MAX_JSON, RECIPE,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::BTreeSet,
    fs,
    io::Write,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

pub const MAX_CASE: usize = 128 * 1024;
const MAX_CASES: usize = 256;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    UserSupplied,
    UserQuestionReplay,
    AssistantAuthored,
    SyntheticTest,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptureRequest {
    pub case_id: String,
    pub query: String,
    pub language: String,
    pub origin: Origin,
    pub origin_evidence: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct WorkspaceIdentity {
    pub collection: String,
    pub revision_sha256: String,
    pub documents: usize,
    pub passages: usize,
}
impl WorkspaceIdentity {
    pub fn of(workspace: &Workspace) -> Self {
        Self {
            collection: workspace.collection.clone(),
            revision_sha256: workspace.identity(),
            documents: workspace.snapshots.len(),
            passages: workspace.index.len(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceRange {
    pub document_id: String,
    pub revision: String,
    pub start_byte: usize,
    pub end_byte: usize,
    pub quote: String,
}
impl SourceRange {
    fn validate(&self, workspace: &Workspace) -> Result<()> {
        let snapshot = workspace
            .snapshots
            .get(&self.document_id)
            .ok_or("unknown source document")?;
        if snapshot.revision() != self.revision
            || self.quote.is_empty()
            || self.quote.len() > 2000
            || snapshot.text().get(self.start_byte..self.end_byte) != Some(self.quote.as_str())
        {
            return Err("source range, quote or document revision differs".into());
        }
        snapshot.passage(self.start_byte, self.end_byte)?;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ReviewerKind {
    Human,
    Assistant,
    Test,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Independence {
    Independent,
    SameAuthor,
    Unknown,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Answerability {
    Supported,
    Unsupported,
    Uncertain,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Review {
    pub reviewer: String,
    pub reviewer_kind: ReviewerKind,
    pub independence: Independence,
    pub answerability: Answerability,
    pub relevant_sources: Vec<SourceRange>,
    pub notes: String,
}
impl Review {
    fn validate(&self, workspace: &Workspace) -> Result<()> {
        label(&self.reviewer, 128)?;
        if self.notes.len() > 4096
            || self.relevant_sources.len() > 32
            || self.independence == Independence::Independent
                && self.reviewer_kind != ReviewerKind::Human
            || self.answerability == Answerability::Supported && self.relevant_sources.is_empty()
            || self.answerability == Answerability::Unsupported && !self.relevant_sources.is_empty()
        {
            return Err("invalid review declaration, answerability or source count".into());
        }
        for source in &self.relevant_sources {
            source.validate(workspace)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    pub recipe: String,
    pub fallback_reason: Option<String>,
    pub reranking: Option<Value>,
    pub query_ms: f64,
    pub truncated: bool,
    pub evidence: Vec<SourceRange>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PilotCase {
    pub schema_version: u32,
    pub captured_unix_ms: u64,
    pub implementation_version: String,
    pub request: CaptureRequest,
    pub workspace: WorkspaceIdentity,
    pub observation: Observation,
    pub review: Option<Review>,
    pub previous_capture_sha256: Option<String>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    payload_sha256: String,
    payload: String,
}

fn label(value: &str, maximum: usize) -> Result<()> {
    if value.trim().is_empty() || value.len() > maximum || value.chars().any(char::is_control) {
        return Err("label is blank, too long or contains controls".into());
    }
    Ok(())
}
fn hash(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn request_valid(request: &CaptureRequest) -> Result<()> {
    if request.case_id.is_empty()
        || request.case_id.len() > 64
        || !request
            .case_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err("case ID must be 1..64 ASCII letters, digits, '-' or '_'".into());
    }
    if request.query.trim().is_empty() || request.query.len() > 4096 {
        return Err("query byte budget or blank query".into());
    }
    if request.language.len() < 2
        || request.language.len() > 32
        || !request
            .language
            .bytes()
            .all(|b| b.is_ascii_alphabetic() || b == b'-')
    {
        return Err("language must be a 2..32 byte language tag".into());
    }
    label(&request.origin_evidence, 2048)
}

pub fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    if !fs::symlink_metadata(parent)
        .map_err(|error| path_error(parent, error))?
        .is_dir()
    {
        return Err("output parent must be a non-symlink directory".into());
    }
    let failed = |error| path_error(path, error);
    let mut file = tempfile::NamedTempFile::new_in(parent).map_err(failed)?;
    file.write_all(bytes).map_err(failed)?;
    file.as_file().sync_all().map_err(failed)?;
    file.persist_noclobber(path)
        .map_err(|error| failed(error.error))?;
    Ok(())
}

pub fn read_request(path: &Path) -> Result<CaptureRequest> {
    let request = serde_json::from_slice(&bounded_read(path, 16 * 1024)?)?;
    request_valid(&request)?;
    Ok(request)
}
impl PilotCase {
    pub fn capture(
        workspace: &Workspace,
        request: CaptureRequest,
        response: &Value,
        query_ms: f64,
    ) -> Result<Self> {
        request_valid(&request)?;
        let hits = response["retrieval"]["hits"]
            .as_array()
            .ok_or("missing hits")?;
        let citations = response["citations"]
            .as_array()
            .ok_or("missing citations")?;
        if hits.len() != citations.len() {
            return Err("citation count differs".into());
        }
        let mut evidence = Vec::new();
        for (hit, citation) in hits.iter().zip(citations) {
            evidence.push(SourceRange {
                document_id: citation["document_id"]
                    .as_str()
                    .ok_or("missing document")?
                    .into(),
                revision: citation["revision"]
                    .as_str()
                    .ok_or("missing revision")?
                    .into(),
                start_byte: usize::try_from(
                    citation["start_byte"].as_u64().ok_or("missing start")?,
                )?,
                end_byte: usize::try_from(citation["end_byte"].as_u64().ok_or("missing end")?)?,
                quote: hit["excerpt"].as_str().ok_or("missing quote")?.into(),
            });
        }
        let result = Self {
            schema_version: 1,
            captured_unix_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)?
                .as_millis()
                .try_into()?,
            implementation_version: airust::VERSION.into(),
            request,
            workspace: WorkspaceIdentity::of(workspace),
            observation: Observation {
                recipe: response["retrieval"]["recipe"]
                    .as_str()
                    .ok_or("missing recipe")?
                    .into(),
                fallback_reason: response["retrieval"]["fallback_reason"]
                    .as_str()
                    .map(str::to_owned),
                reranking: response["retrieval"]["reranking"]
                    .as_object()
                    .map(|_| response["retrieval"]["reranking"].clone()),
                query_ms,
                truncated: response["truncated"]
                    .as_bool()
                    .ok_or("missing truncation")?,
                evidence,
            },
            review: None,
            previous_capture_sha256: None,
        };
        result.validate(workspace, &WorkspaceIdentity::of(workspace))?;
        Ok(result)
    }
    fn validate(&self, workspace: &Workspace, identity: &WorkspaceIdentity) -> Result<()> {
        request_valid(&self.request)?;
        label(&self.implementation_version, 128)?;
        label(&self.observation.recipe, 4096)?;
        if self.schema_version != 1
            || &self.workspace != identity
            || !self.observation.query_ms.is_finite()
            || self.observation.query_ms < 0.0
            || self.observation.evidence.len() > 6
            || self
                .observation
                .evidence
                .iter()
                .map(|s| s.quote.len())
                .sum::<usize>()
                > 12000
            || self
                .previous_capture_sha256
                .as_ref()
                .is_some_and(|s| !hash(s))
            || self
                .observation
                .fallback_reason
                .as_ref()
                .is_some_and(|s| s.len() > 4096)
            || self
                .observation
                .reranking
                .as_ref()
                .is_some_and(|s| serde_json::to_vec(s).map_or(true, |b| b.len() > 8192))
        {
            return Err("case schema, workspace revision, observation or budget differs".into());
        }
        for source in &self.observation.evidence {
            source.validate(workspace)?;
        }
        if let Some(review) = &self.review {
            review.validate(workspace)?;
        }
        Ok(())
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        let payload = String::from_utf8(encode_bounded(self, MAX_CASE)?)?;
        let bytes = encode_bounded(
            &Envelope {
                payload_sha256: sha256(payload.as_bytes()),
                payload,
            },
            MAX_CASE,
        )?;
        write_new(path, &bytes)
    }
    pub fn load(workspace: &Workspace, path: &Path) -> Result<Self> {
        let envelope: Envelope = serde_json::from_slice(&bounded_read(path, MAX_CASE)?)?;
        if sha256(envelope.payload.as_bytes()) != envelope.payload_sha256 {
            return Err("case checksum mismatch".into());
        }
        let case: Self = serde_json::from_str(&envelope.payload)?;
        case.validate(workspace, &WorkspaceIdentity::of(workspace))?;
        Ok(case)
    }
    pub fn reviewed(mut self, workspace: &Workspace, review_path: &Path) -> Result<Self> {
        let review: Review = serde_json::from_slice(&bounded_read(review_path, MAX_CASE)?)?;
        review.validate(workspace)?;
        self.previous_capture_sha256 = Some(sha256(&serde_json::to_vec(&self)?));
        self.review = Some(review);
        self.validate(workspace, &WorkspaceIdentity::of(workspace))?;
        Ok(self)
    }
}

pub fn init(input: &Path, output: &Path, collection: &str) -> Result<Value> {
    let workspace = Workspace::import(input, collection)?;
    create_new_directory(output)?;
    workspace.save(&output.join("workspace"))?;
    create_new_directory(&output.join("cases"))?;
    create_new_directory(&output.join("reviewed"))?;
    let path = fs::canonicalize(output.join("workspace"))?;
    let config = json!({"mcpServers":{"airust-pilot":{"command":std::env::current_exe()?,"args":["serve",path]}}});
    write_new(
        &output.join("mcp-client.json"),
        &serde_json::to_vec_pretty(&config)?,
    )?;
    Ok(
        json!({"schema_version":1,"pilot":fs::canonicalize(output)?,"workspace":WorkspaceIdentity::of(&workspace),"source_recipe":RECIPE,"capture":"explicit only; query and serve do not record cases","mcp_client_config":output.join("mcp-client.json")}),
    )
}

pub fn export(workspace: &Workspace, input: &Path, output: &Path) -> Result<Value> {
    let failed = |error| path_error(input, error);
    if !fs::symlink_metadata(input).map_err(failed)?.is_dir() {
        return Err("case directory must be non-symlink".into());
    }
    let mut paths = Vec::new();
    for item in fs::read_dir(input).map_err(failed)? {
        let item = item.map_err(failed)?;
        if item.path().extension().is_some_and(|s| s == "json") {
            if !item.file_type()?.is_file() {
                return Err("case input must be a regular non-symlink file".into());
            }
            paths.push(item.path());
            if paths.len() > MAX_CASES {
                return Err("case count exceeds 256".into());
            }
        }
    }
    if paths.is_empty() {
        return Err("no pilot cases selected".into());
    }
    paths.sort();
    let mut cases = Vec::new();
    let mut ids = BTreeSet::new();
    let identity = WorkspaceIdentity::of(workspace);
    for path in paths {
        let case = PilotCase::load(workspace, &path)?;
        if !ids.insert(case.request.case_id.clone()) {
            return Err("duplicate case ID; select one immutable revision per case".into());
        }
        cases.push(case);
    }
    cases.sort_by(|a, b| a.request.case_id.cmp(&b.request.case_id));
    let mut bytes = Vec::new();
    for case in &cases {
        serde_json::to_writer(&mut bytes, case)?;
        bytes.push(b'\n');
    }
    if bytes.len() > 32 * 1024 * 1024 {
        return Err("exported cases exceed 32 MiB".into());
    }
    let user_cases = cases
        .iter()
        .filter(|c| c.request.origin == Origin::UserSupplied)
        .count();
    let replayed = cases
        .iter()
        .filter(|c| c.request.origin == Origin::UserQuestionReplay)
        .count();
    let reviewed = cases
        .iter()
        .filter(|c| {
            c.review.as_ref().is_some_and(|r| {
                r.reviewer_kind == ReviewerKind::Human
                    && r.independence == Independence::Independent
            })
        })
        .count();
    let qualified = cases
        .iter()
        .filter(|c| {
            c.request.origin == Origin::UserSupplied
                && c.review.as_ref().is_some_and(|r| {
                    r.reviewer_kind == ReviewerKind::Human
                        && r.independence == Independence::Independent
                })
        })
        .count();
    // Reserve the destination atomically. All semantic validation happens above;
    // the manifest is published last so an I/O failure is never a complete export.
    create_new_directory(output)?;
    workspace.save(&output.join("workspace"))?;
    write_new(&output.join("cases.jsonl"), &bytes)?;
    let source = bounded_read(&output.join("workspace/workspace.json"), MAX_JSON)?;
    let manifest = json!({"format":"airust-pilot-export-v1","schema_version":1,"workspace":identity,"cases":cases.len(),"declared_user_supplied":user_cases,"user_question_replays":replayed,"declared_independent_human_reviews":reviewed,"declared_live_and_independently_reviewed":qualified,"origin_assurance":"caller declarations, not authenticated traffic or reviewer identities","evaluation_ready":false,"evaluation_readiness":if qualified>=50 {"awaiting frozen source-family split and policy"} else {"awaiting at least 50 genuine independently reviewed pilot questions"},"artifacts":{"cases.jsonl":{"sha256":sha256(&bytes),"bytes":bytes.len()},"workspace/workspace.json":{"sha256":sha256(&source),"bytes":source.len()}}});
    write_new(
        &output.join("manifest.json"),
        &serde_json::to_vec_pretty(&manifest)?,
    )?;
    Ok(manifest)
}

#[cfg(feature = "quality")]
pub mod evaluation {
    use super::*;
    use airust::{
        documents::Passage,
        execution::WorkControl,
        quality::{evaluate_ranking, Judgments, UnjudgedPolicy},
    };

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum RelevanceMatch {
        Contained,
        Overlap,
    }

    pub struct RangeJudgments<'a> {
        workspace: &'a Workspace,
        rule: RelevanceMatch,
    }
    impl<'a> RangeJudgments<'a> {
        pub fn new(workspace: &'a Workspace, rule: RelevanceMatch) -> Self {
            Self { workspace, rule }
        }

        fn matches(&self, passage: &Passage, source: &SourceRange) -> Result<bool> {
            let snapshot = self
                .workspace
                .snapshots
                .get(passage.document_id())
                .ok_or("missing document revision")?;
            let (start, end) = (passage.span().start_byte(), passage.span().end_byte());
            Ok(passage.document_id() == source.document_id
                && snapshot.revision() == source.revision
                && match self.rule {
                    RelevanceMatch::Contained => {
                        start <= source.start_byte && source.end_byte <= end
                    }
                    RelevanceMatch::Overlap => source.start_byte < end && start < source.end_byte,
                })
        }

        pub fn judgments(&self, case_id: &str, sources: &[SourceRange]) -> Result<Judgments> {
            let mut relevant = BTreeSet::new();
            for source in sources {
                let mut found = false;
                for (id, passage) in &self.workspace.passages {
                    if self.matches(passage, source)? {
                        relevant.insert(id.clone());
                        found = true;
                    }
                }
                if !found {
                    return Err(match self.rule {
                        RelevanceMatch::Contained => {
                            format!("review range spans passages: {case_id}")
                        }
                        RelevanceMatch::Overlap => {
                            format!("review range meets no passage: {case_id}")
                        }
                    }
                    .into());
                }
            }
            Ok(Judgments::new(relevant.into_iter().map(|id| (id, 1)))?)
        }

        pub fn score(
            &self,
            case_id: &str,
            sources: &[SourceRange],
            ranking: &[String],
        ) -> Result<(f64, bool)> {
            let judgments = self.judgments(case_id, sources)?;
            let ndcg = evaluate_ranking(ranking, &judgments, 10, UnjudgedPolicy::NonRelevant)?
                .ndcg_at_k()
                .ok_or("no relevant passage for an answerable case")?;
            let hit = ranking
                .iter()
                .take(6)
                .any(|id| judgments.grade(id).is_some_and(|grade| grade > 0));
            Ok((ndcg, hit))
        }
    }

    pub struct FrozenEvaluation {
        workspace: Workspace,
        cases: Vec<(PilotCase, String)>,
        manifest_sha256: String,
        rule: RelevanceMatch,
        ndcg_minimum: f64,
        hit_minimum: f64,
    }
    impl FrozenEvaluation {
        const FORMAT: &'static str = "airust-pilot-evaluation-freeze-v1";
        const ARTIFACTS: [(&'static str, usize); 3] = [
            ("workspace/workspace.json", MAX_JSON),
            ("cases.jsonl", 32 * 1024 * 1024),
            ("plan.json", 64 * 1024),
        ];

        pub fn load(frozen: &Path, checked_manifest_sha256: &str) -> Result<Self> {
            let bytes = bounded_read(&frozen.join("manifest.json"), 16 * 1024)?;
            let manifest_sha256 = sha256(&bytes);
            if manifest_sha256 != checked_manifest_sha256 {
                return Err("frozen manifest differs from the checked manifest".into());
            }
            let manifest: Value = serde_json::from_slice(&bytes)?;
            if manifest["format"] != Self::FORMAT || manifest["quality_gate_passed"] != json!(false)
            {
                return Err("frozen manifest format".into());
            }
            let mut contents = Vec::new();
            for (name, limit) in Self::ARTIFACTS {
                let content = bounded_read(&frozen.join(name), limit)?;
                if manifest["artifacts"][name]["sha256"] != json!(sha256(&content)) {
                    return Err(format!("frozen artifact changed: {name}").into());
                }
                contents.push(content);
            }
            let plan: Value = serde_json::from_slice(&contents[2])?;
            if plan["schema_version"] != json!(2) {
                return Err("the reference-v2 evaluator requires plan schema 2".into());
            }
            let quality = &plan["policy"]["quality"];
            let rule: RelevanceMatch = serde_json::from_value(quality["relevance_match"].clone())?;
            let ndcg_minimum = quality["ndcg_at_10_minimum"]
                .as_f64()
                .ok_or("plan quality floors")?;
            let hit_minimum = quality["hit_at_6_minimum"]
                .as_f64()
                .ok_or("plan quality floors")?;
            let workspace = Workspace::load(&frozen.join("workspace"))?;
            let identity = WorkspaceIdentity::of(&workspace);
            if manifest["workspace"] != serde_json::to_value(&identity)? {
                return Err("frozen workspace identity".into());
            }
            let mut cases = Vec::new();
            for line in contents[1].split(|&byte| byte == b'\n') {
                if line.is_empty() {
                    continue;
                }
                let mut row: Value = serde_json::from_slice(line)?;
                let assignment = row
                    .as_object_mut()
                    .and_then(|row| row.remove("assignment"))
                    .ok_or("frozen case without assignment")?;
                let split = assignment["split"]
                    .as_str()
                    .ok_or("frozen case assignment")?
                    .to_owned();
                let case: PilotCase = serde_json::from_value(row)?;
                case.validate(&workspace, &identity)?;
                if case.review.is_none() {
                    return Err("frozen case without review".into());
                }
                cases.push((case, split));
            }
            Ok(Self {
                workspace,
                cases,
                manifest_sha256,
                rule,
                ndcg_minimum,
                hit_minimum,
            })
        }

        pub fn run(&self, part: &str, control: impl Fn() -> Result<WorkControl>) -> Result<Value> {
            if part != "development" && part != "evaluation" {
                return Err("part must be development or evaluation".into());
            }
            let judge = RangeJudgments::new(&self.workspace, self.rule);
            let mut outcomes = Vec::new();
            let (mut ndcg_sum, mut hit_sum, mut answerable) = (0.0, 0.0, 0usize);
            let (mut negatives, mut returned_on_negative) = (0usize, 0usize);
            for (case, _) in self.cases.iter().filter(|(_, split)| split == part) {
                let case_id = &case.request.case_id;
                let review = case.review.as_ref().ok_or("frozen case without review")?;
                let reply = self.workspace.query(&case.request.query, control()?)?;
                let six: Vec<String> = reply["retrieval"]["hits"]
                    .as_array()
                    .ok_or("workspace reply without hits")?
                    .iter()
                    .map(|hit| {
                        hit["id"]
                            .as_str()
                            .map(str::to_owned)
                            .ok_or("hit without ID")
                    })
                    .collect::<std::result::Result<_, _>>()?;
                let ranking = self.workspace.ranked_passage_ids(
                    &case.request.query,
                    &self.workspace.retrieval_options(10, &control()?)?,
                )?;
                CutoffAgreement::check(case_id, &six, &ranking)?;
                match review.answerability {
                    Answerability::Supported => {
                        let (ndcg, hit) =
                            judge.score(case_id, &review.relevant_sources, &ranking)?;
                        answerable += 1;
                        ndcg_sum += ndcg;
                        hit_sum += f64::from(u8::from(hit));
                        outcomes.push(json!({"case_id": case_id, "answerability": "supported", "ndcg_at_10": ndcg, "hit_at_6": hit, "returned": ranking.len()}));
                    }
                    Answerability::Unsupported => {
                        negatives += 1;
                        returned_on_negative += usize::from(!six.is_empty());
                        outcomes.push(json!({"case_id": case_id, "answerability": "unsupported", "candidate_returned": !six.is_empty()}));
                    }
                    Answerability::Uncertain => {
                        return Err(
                            format!("frozen case with uncertain answerability: {case_id}").into(),
                        )
                    }
                }
            }
            let mean = |sum: f64| (answerable > 0).then(|| sum / answerable as f64);
            Ok(json!({
                "format": "airust-reference-v2-evaluation-v1",
                "manifest_sha256": self.manifest_sha256,
                "part": part,
                "profile": "lexical",
                "relevance_match": self.rule,
                "cases": outcomes,
                "answerable_cases": answerable,
                "mean_ndcg_at_10": mean(ndcg_sum),
                "mean_hit_at_6": mean(hit_sum),
                "ndcg_at_10_minimum": self.ndcg_minimum,
                "hit_at_6_minimum": self.hit_minimum,
                "unsupported_cases": negatives,
                "candidate_returned_on_negative": (negatives > 0).then(|| returned_on_negative as f64 / negatives as f64),
                "timings": "not measured",
                "resources": "not measured",
                "quality_gate_passed": false,
                "quality_gate_reason": "one part with the lexical profile only; development selection, losses against the baseline, timings, resources and independent cases are not established by this report"
            }))
        }
    }

    pub struct CutoffAgreement;
    impl CutoffAgreement {
        pub fn check(case_id: &str, six: &[String], ranking: &[String]) -> Result<()> {
            if six != &ranking[..ranking.len().min(6)] {
                return Err(format!(
                    "ranking differs between cutoff 6 and 10: {case_id} (6: {}, 10: {})",
                    six.len(),
                    ranking.len()
                )
                .into());
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use airust::execution::WorkControl;
    fn sample() -> Workspace {
        Workspace::from_texts(
            "pilot",
            vec![(
                "guide.md".into(),
                "Café — Rust ownership protects memory.\n\nOther notes.".into(),
            )],
        )
        .unwrap()
    }
    fn captured(workspace: &Workspace) -> PilotCase {
        let request = CaptureRequest {
            case_id: "synthetic-001".into(),
            query: "Café Rust".into(),
            language: "de".into(),
            origin: Origin::SyntheticTest,
            origin_evidence: "Explicit synthetic unit-test fixture".into(),
        };
        let response = workspace
            .query(&request.query, WorkControl::default())
            .unwrap();
        PilotCase::capture(workspace, request, &response, 1.25).unwrap()
    }
    #[test]
    fn immutable_case_round_trip_preserves_origin_and_utf8_source_ranges() {
        let workspace = sample();
        let case = captured(&workspace);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("case.json");
        case.save(&path).unwrap();
        let bytes = fs::read(&path).unwrap();
        assert!(case.save(&path).is_err());
        assert_eq!(bytes, fs::read(&path).unwrap());
        let restored = PilotCase::load(&workspace, &path).unwrap();
        assert_eq!(restored.request.origin, Origin::SyntheticTest);
        assert!(!restored.observation.evidence.is_empty());
        assert!(restored.review.is_none());
    }
    #[test]
    fn valid_checksum_does_not_accept_stale_revisions_or_split_utf8() {
        let workspace = sample();
        let mut case = captured(&workspace);
        let dir = tempfile::tempdir().unwrap();
        case.observation.evidence[0].start_byte = 4;
        case.save(&dir.path().join("invalid.json")).unwrap();
        assert!(PilotCase::load(&workspace, &dir.path().join("invalid.json")).is_err());
        let changed = Workspace::from_texts(
            "pilot",
            vec![("guide.md".into(), "Changed Rust source".into())],
        )
        .unwrap();
        let original = captured(&workspace);
        original.save(&dir.path().join("original.json")).unwrap();
        assert!(PilotCase::load(&changed, &dir.path().join("original.json")).is_err());
    }
    #[test]
    fn export_keeps_unreviewed_synthetic_cases_out_of_real_evaluation_counts() {
        let workspace = sample();
        let dir = tempfile::tempdir().unwrap();
        let cases = dir.path().join("cases");
        fs::create_dir(&cases).unwrap();
        captured(&workspace).save(&cases.join("one.json")).unwrap();
        let output = dir.path().join("export");
        let manifest = export(&workspace, &cases, &output).unwrap();
        assert_eq!(manifest["declared_user_supplied"], 0);
        assert_eq!(manifest["evaluation_ready"], false);
        assert!(export(&workspace, &cases, &output).is_err());
        let original = fs::read(output.join("cases.jsonl")).unwrap();
        assert_eq!(
            manifest["artifacts"]["cases.jsonl"]["sha256"],
            sha256(&original)
        );
        assert_eq!(
            Workspace::load(&output.join("workspace"))
                .unwrap()
                .identity(),
            workspace.identity()
        );
    }
    #[test]
    fn review_claims_require_exact_sources_and_human_role_for_independence() {
        let workspace = sample();
        let case = captured(&workspace);
        let source = case.observation.evidence[0].clone();
        let mut review = Review {
            reviewer: "test-reviewer".into(),
            reviewer_kind: ReviewerKind::Test,
            independence: Independence::Independent,
            answerability: Answerability::Supported,
            relevant_sources: vec![source],
            notes: "synthetic review, not human evidence".into(),
        };
        assert!(review.validate(&workspace).is_err());
        review.independence = Independence::SameAuthor;
        assert!(review.validate(&workspace).is_ok());
        review.relevant_sources[0].revision = "stale".into();
        assert!(review.validate(&workspace).is_err());
    }
    #[test]
    fn duplicate_cases_and_oversized_inputs_fail_before_creating_an_export() {
        let workspace = sample();
        let dir = tempfile::tempdir().unwrap();
        let cases = dir.path().join("cases");
        fs::create_dir(&cases).unwrap();
        let case = captured(&workspace);
        case.save(&cases.join("one.json")).unwrap();
        case.save(&cases.join("two.json")).unwrap();
        let output = dir.path().join("export");
        assert!(export(&workspace, &cases, &output).is_err());
        assert!(!output.exists());
        let mut bad = case.request;
        bad.query = "x".repeat(4097);
        assert!(request_valid(&bad).is_err());
        bad.query = "Rust".into();
        bad.case_id = "../../outside".into();
        assert!(request_valid(&bad).is_err());
    }
}

#[cfg(all(test, feature = "quality"))]
mod evaluation_tests {
    use super::evaluation::*;
    use super::*;
    use airust::execution::WorkControl;

    fn three_paragraphs() -> (Workspace, Vec<String>) {
        let workspace = Workspace::from_texts(
            "pilot",
            vec![(
                "guide.md".into(),
                "Alpha intro.\n\nCafe Rust memory.\n\nTokyo stays.".into(),
            )],
        )
        .unwrap();
        let mut passages: Vec<_> = workspace
            .passages
            .iter()
            .map(|(id, passage)| (passage.span().start_byte(), id.clone()))
            .collect();
        passages.sort();
        let ids = passages.into_iter().map(|(_, id)| id).collect();
        (workspace, ids)
    }

    fn range(workspace: &Workspace, start: usize, end: usize) -> SourceRange {
        let (document_id, snapshot) = workspace.snapshots.iter().next().unwrap();
        SourceRange {
            document_id: document_id.clone(),
            revision: snapshot.revision().to_owned(),
            start_byte: start,
            end_byte: end,
            quote: snapshot.text()[start..end].to_owned(),
        }
    }

    fn close(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 1e-12, "{actual} != {expected}");
    }

    #[test]
    fn range_judgments_score_contained_and_overlap_on_a_hand_computed_case() {
        let (workspace, ids) = three_paragraphs();
        assert_eq!(ids.len(), 3);
        let within_second = range(&workspace, 19, 30);
        let across_first_two = range(&workspace, 6, 18);
        let ranking = vec![ids[2].clone(), ids[1].clone(), ids[0].clone()];
        let contained = RangeJudgments::new(&workspace, RelevanceMatch::Contained);
        let (ndcg, hit) = contained
            .score("hand", &[within_second.clone()], &ranking)
            .unwrap();
        close(ndcg, 0.6309297535714575);
        assert!(hit);
        let overlap = RangeJudgments::new(&workspace, RelevanceMatch::Overlap);
        let sources = [within_second, across_first_two];
        let (ndcg, hit) = overlap.score("hand", &sources, &ranking).unwrap();
        close(ndcg, 0.6934264036172708);
        assert!(hit);
        let partial = vec![ids[2].clone(), ids[1].clone()];
        let (ndcg, _) = overlap.score("hand", &sources, &partial).unwrap();
        close(ndcg, 0.38685280723454163);
        let (ndcg, hit) = overlap.score("hand", &sources, &ranking[..1]).unwrap();
        close(ndcg, 0.0);
        assert!(!hit);
    }

    #[test]
    fn an_answerable_range_that_meets_no_passage_stops_the_evaluation() {
        let (workspace, ids) = three_paragraphs();
        let across = range(&workspace, 6, 18);
        let between = range(&workspace, 12, 14);
        let error = RangeJudgments::new(&workspace, RelevanceMatch::Contained)
            .score("case-x", &[across], &ids)
            .unwrap_err();
        assert_eq!(error.to_string(), "review range spans passages: case-x");
        let error = RangeJudgments::new(&workspace, RelevanceMatch::Overlap)
            .score("case-y", &[between], &ids)
            .unwrap_err();
        assert_eq!(error.to_string(), "review range meets no passage: case-y");
    }

    fn reply_ids(workspace: &Workspace, query: &str) -> Vec<String> {
        workspace.query(query, WorkControl::default()).unwrap()["retrieval"]["hits"]
            .as_array()
            .unwrap()
            .iter()
            .map(|hit| hit["id"].as_str().unwrap().to_owned())
            .collect()
    }

    fn reference() -> Workspace {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reference-v1");
        Workspace::import(&fixture.join("sources"), "airust-reference").unwrap()
    }

    #[test]
    fn the_ranking_at_ten_starts_with_the_reply_at_six() {
        let workspace = reference();
        let mut longer = 0;
        for query in [
            "memory safety",
            "search index",
            "Unicode text",
            "cache",
            "snapshot revision",
        ] {
            let six = reply_ids(&workspace, query);
            let ranking = workspace
                .ranked_passage_ids(
                    query,
                    &workspace
                        .retrieval_options(10, &WorkControl::default())
                        .unwrap(),
                )
                .unwrap();
            CutoffAgreement::check(query, &six, &ranking).unwrap();
            longer += usize::from(ranking.len() > 6);
        }
        assert!(longer > 0);
    }

    #[test]
    fn a_ranking_cut_by_its_output_budget_stops_with_both_lengths() {
        let workspace = reference();
        let query = "memory safety";
        let six = reply_ids(&workspace, query);
        assert_eq!(six.len(), 6);
        let cut = (1..=48)
            .rev()
            .filter_map(|kib| {
                let options = workspace
                    .retrieval_options(10, &WorkControl::default())
                    .unwrap()
                    .with_byte_budgets(4096, 12000, 2000, kib * 1024)
                    .unwrap();
                workspace.ranked_passage_ids(query, &options).ok()
            })
            .find(|ranking| !ranking.is_empty() && ranking.len() < six.len())
            .unwrap();
        let error = CutoffAgreement::check(query, &six, &cut).unwrap_err();
        assert_eq!(
            error.to_string(),
            format!(
                "ranking differs between cutoff 6 and 10: {query} (6: 6, 10: {})",
                cut.len()
            )
        );
    }

    struct Frozen {
        directory: tempfile::TempDir,
        manifest_sha256: String,
    }
    impl Frozen {
        fn case(workspace: &Workspace, id: &str, query: &str, review: Review) -> Value {
            let request = CaptureRequest {
                case_id: id.into(),
                query: query.into(),
                language: "en".into(),
                origin: Origin::SyntheticTest,
                origin_evidence: "Explicit synthetic unit-test fixture".into(),
            };
            let response = workspace.query(query, WorkControl::default()).unwrap();
            let mut case = PilotCase::capture(workspace, request, &response, 1.0).unwrap();
            case.review = Some(review);
            let mut row = serde_json::to_value(&case).unwrap();
            row["assignment"] = json!({"family": id, "split": "evaluation"});
            row
        }
        fn review(answerability: Answerability, sources: Vec<SourceRange>) -> Review {
            Review {
                reviewer: "synthetic".into(),
                reviewer_kind: ReviewerKind::Test,
                independence: Independence::SameAuthor,
                answerability,
                relevant_sources: sources,
                notes: "synthetic test case".into(),
            }
        }
        fn write(schema: u32) -> Self {
            let (workspace, _) = three_paragraphs();
            let directory = tempfile::tempdir().unwrap();
            let root = directory.path();
            workspace.save(&root.join("workspace")).unwrap();
            let supported = Self::case(
                &workspace,
                "case-1",
                "Rust memory",
                Self::review(Answerability::Supported, vec![range(&workspace, 19, 30)]),
            );
            let unsupported = Self::case(
                &workspace,
                "case-2",
                "volcano",
                Self::review(Answerability::Unsupported, Vec::new()),
            );
            let mut cases = Vec::new();
            for row in [supported, unsupported] {
                cases.extend(serde_json::to_vec(&row).unwrap());
                cases.push(b'\n');
            }
            fs::write(root.join("cases.jsonl"), &cases).unwrap();
            let plan = json!({"schema_version": schema, "policy": {"quality": {"relevance_match": "contained", "ndcg_at_10_minimum": 0.75, "hit_at_6_minimum": 0.8}}});
            fs::write(root.join("plan.json"), serde_json::to_vec(&plan).unwrap()).unwrap();
            let artifacts: serde_json::Map<String, Value> =
                ["workspace/workspace.json", "cases.jsonl", "plan.json"]
                    .iter()
                    .map(|name| {
                        (
                            (*name).to_owned(),
                            json!({"sha256": sha256(&fs::read(root.join(name)).unwrap())}),
                        )
                    })
                    .collect();
            let manifest = json!({"format": "airust-pilot-evaluation-freeze-v1", "workspace": WorkspaceIdentity::of(&workspace), "quality_gate_passed": false, "artifacts": artifacts});
            let bytes = serde_json::to_vec(&manifest).unwrap();
            fs::write(root.join("manifest.json"), &bytes).unwrap();
            Self {
                directory,
                manifest_sha256: sha256(&bytes),
            }
        }
    }

    #[test]
    fn a_frozen_evaluation_reports_one_lexical_part_and_never_passes_the_gate() {
        let frozen = Frozen::write(2);
        let evaluation =
            FrozenEvaluation::load(frozen.directory.path(), &frozen.manifest_sha256).unwrap();
        let report = evaluation
            .run("evaluation", || Ok(WorkControl::default()))
            .unwrap();
        assert_eq!(report["quality_gate_passed"], false);
        assert_eq!(report["profile"], "lexical");
        assert_eq!(report["part"], "evaluation");
        assert_eq!(report["manifest_sha256"], frozen.manifest_sha256);
        assert_eq!(report["timings"], "not measured");
        assert_eq!(report["resources"], "not measured");
        assert_eq!(report["answerable_cases"], 1);
        assert_eq!(report["unsupported_cases"], 1);
        assert_eq!(report["cases"].as_array().unwrap().len(), 2);
        let empty = evaluation
            .run("development", || Ok(WorkControl::default()))
            .unwrap();
        assert_eq!(empty["answerable_cases"], 0);
        assert_eq!(empty["quality_gate_passed"], false);
        assert!(evaluation
            .run("training", || Ok(WorkControl::default()))
            .is_err());
    }

    #[test]
    fn a_frozen_evaluation_refuses_schema_one_another_manifest_and_changed_cases() {
        let frozen = Frozen::write(1);
        let Err(error) = FrozenEvaluation::load(frozen.directory.path(), &frozen.manifest_sha256)
        else {
            panic!("frozen evaluation loaded");
        };
        assert_eq!(
            error.to_string(),
            "the reference-v2 evaluator requires plan schema 2"
        );
        let frozen = Frozen::write(2);
        assert!(FrozenEvaluation::load(frozen.directory.path(), &"0".repeat(64)).is_err());
        let cases = frozen.directory.path().join("cases.jsonl");
        let mut bytes = fs::read(&cases).unwrap();
        bytes.push(b'\n');
        fs::write(&cases, bytes).unwrap();
        let Err(error) = FrozenEvaluation::load(frozen.directory.path(), &frozen.manifest_sha256)
        else {
            panic!("frozen evaluation loaded");
        };
        assert_eq!(error.to_string(), "frozen artifact changed: cases.jsonl");
    }
}
