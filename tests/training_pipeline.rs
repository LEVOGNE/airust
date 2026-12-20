#![cfg(feature = "training-pipeline")]
use airust::{feedback::*, learned_ranking::*, quality::*, quality_gates::*, training_pipeline::*};
fn dataset() -> (FeedbackLedger, Vec<TrainingItem>, CurationPolicy) {
    let mut l = FeedbackLedger::default();
    let mut items = Vec::new();
    let mut ids = Vec::new();
    for i in 0..40 {
        for positive in [true, false] {
            let id = format!("{i}-{positive}");
            let q = format!("topic{i}");
            let doc = if positive {
                format!("topic{i} answer")
            } else {
                format!("other{i}")
            };
            l.record(
                FeedbackEvent::new(
                    &id,
                    "n",
                    &q,
                    &doc,
                    if positive {
                        Rating::Helpful
                    } else {
                        Rating::Unhelpful
                    },
                )
                .unwrap(),
            )
            .unwrap();
            items.push(TrainingItem::new(&id, q, doc).unwrap());
            ids.push(id);
        }
    }
    (
        l,
        items,
        CurationPolicy::new(ids)
            .unwrap()
            .with_minimums(1, 1)
            .unwrap(),
    )
}
fn model(epochs: usize) -> LinearModel {
    train(
        &[
            TrainingExample::new("q", "q answer", true).unwrap(),
            TrainingExample::new("q", "other", false).unwrap(),
        ],
        &mut LexicalFeatures,
        &TrainingOptions::new(TrainingConfig::new(epochs, 0.2, 0.01, 5.).unwrap()),
    )
    .unwrap()
}
fn evaluation(recipe: &str) -> EvaluationRun {
    let c = CaseMeasurement::evaluate(
        "q",
        "q",
        &["a"],
        &Judgments::new([("a", 1)]).unwrap(),
        1,
        UnjudgedPolicy::RequireJudged,
        None,
    )
    .unwrap();
    EvaluationRun::new("fixture", "0".repeat(64), recipe, vec![c], None).unwrap()
}
#[test]
fn explicit_trust_is_required_and_unjudged_items_do_not_become_negatives() {
    let (l, items, p) = dataset();
    let empty = CurationPolicy::new(Vec::<String>::new()).unwrap();
    assert!(curate_feedback("n", &l, &items, &empty).unwrap().is_empty());
    let d = curate_feedback("n", &l, &items, &p).unwrap();
    assert_eq!(d.len(), 80);
    assert!(curate_feedback("other", &l, &items, &p).unwrap().is_empty());
}
#[test]
fn feedback_retraction_marks_dataset_stale_and_rebuild_removes_the_label() {
    let (mut l, items, p) = dataset();
    let d = curate_feedback("n", &l, &items, &p).unwrap();
    l.retract("0-true").unwrap();
    assert!(!d.is_current(&l).unwrap());
    assert_eq!(curate_feedback("n", &l, &items, &p).unwrap().len(), 79);
}
#[test]
fn grouped_training_has_no_query_leakage_and_reports_dataset_identity() {
    let (l, items, p) = dataset();
    let d = curate_feedback("n", &l, &items, &p).unwrap();
    let result = train_grouped(
        &d,
        &mut LexicalFeatures,
        &TrainingOptions::default(),
        25,
        42,
    )
    .unwrap();
    let groups = result
        .training_indices()
        .iter()
        .map(|i| d.examples()[*i].group())
        .collect::<std::collections::BTreeSet<_>>();
    assert!(result
        .holdout_indices()
        .iter()
        .all(|i| !groups.contains(d.examples()[*i].group())));
    assert_eq!(result.dataset_fingerprint(), d.fingerprint().unwrap());
    assert!(result.evaluation().loss.is_finite());
}
#[test]
fn dataset_roundtrip_is_versioned_and_tampering_is_rejected() {
    let (l, items, p) = dataset();
    let d = curate_feedback("n", &l, &items, &p).unwrap();
    let json = d.to_json().unwrap();
    assert!(json.contains("topic0"));
    let copy = TrainingDataset::from_json(&json).unwrap();
    assert_eq!(copy.fingerprint().unwrap(), d.fingerprint().unwrap());
    let mut v: serde_json::Value = serde_json::from_str(&json).unwrap();
    v["data"]["rows"][0]["relevant"] = serde_json::json!(false);
    assert!(TrainingDataset::from_json(&v.to_string()).is_err());
}
#[test]
fn duplicate_content_is_not_multiplied_and_conflicting_groups_fail() {
    let (l, mut items, p) = dataset();
    let copy = TrainingItem::new("duplicate", "topic0", "topic0 answer").unwrap();
    items.push(copy);
    assert_eq!(curate_feedback("n", &l, &items, &p).unwrap().len(), 80);
    items.push(
        TrainingItem::new("conflict", "topic0", "topic0 answer")
            .unwrap()
            .with_group("other-group")
            .unwrap(),
    );
    assert!(curate_feedback("n", &l, &items, &p).is_err());
}
#[test]
fn promotion_checks_gate_model_identity_and_registry_revision() {
    let mut registry = ModelRegistry::new("r", 4).unwrap();
    let m = model(50);
    let b = evaluation("baseline");
    let c = evaluation(&format!("airust-linear-v1/{}", m.fingerprint().unwrap()));
    let gate = compare_runs(&b, &c, &GatePolicy::default()).unwrap();
    let empty = registry.revision().unwrap();
    registry.promote(&empty, m.clone(), &b, &c, &gate).unwrap();
    assert!(matches!(
        registry.promote(&empty, m, &b, &c, &gate),
        Err(PipelineError::Conflict)
    ));
    let m = model(100);
    let wrong = evaluation("not-the-model");
    let gate = compare_runs(&c, &wrong, &GatePolicy::default()).unwrap();
    let rev = registry.revision().unwrap();
    assert!(matches!(
        registry.promote(&rev, m, &c, &wrong, &gate),
        Err(PipelineError::NotApproved)
    ));
    assert_eq!(rev, registry.revision().unwrap());
}
#[test]
fn model_history_roundtrips_and_rollback_prevents_aba() {
    let mut registry = ModelRegistry::new("r", 2).unwrap();
    let a = model(40);
    let b = model(100);
    let ea = evaluation(&format!("airust-linear-v1/{}", a.fingerprint().unwrap()));
    let eb = evaluation(&format!("airust-linear-v1/{}", b.fingerprint().unwrap()));
    let initial = evaluation("baseline");
    let gate = compare_runs(&initial, &ea, &GatePolicy::default()).unwrap();
    let rev = registry.revision().unwrap();
    let a_rev = registry.promote(&rev, a, &initial, &ea, &gate).unwrap();
    let gate = compare_runs(&ea, &eb, &GatePolicy::default()).unwrap();
    let b_rev = registry.promote(&a_rev, b, &ea, &eb, &gate).unwrap();
    let mut copy = ModelRegistry::from_json(&registry.to_json().unwrap()).unwrap();
    let returned = copy.rollback(&b_rev).unwrap();
    assert_eq!(returned.model_fingerprint(), a_rev.model_fingerprint());
    assert_ne!(returned.generation(), a_rev.generation());
    assert!(matches!(
        copy.rollback(&a_rev),
        Err(PipelineError::Conflict)
    ));
}
#[test]
fn ties_and_vote_margins_are_excluded() {
    let mut l = FeedbackLedger::default();
    l.record(FeedbackEvent::new("a", "n", "q", "d", Rating::Helpful).unwrap())
        .unwrap();
    l.record(FeedbackEvent::new("b", "n", "q", "d", Rating::Unhelpful).unwrap())
        .unwrap();
    let p = CurationPolicy::new(["a".into(), "b".into()]).unwrap();
    assert!(
        curate_feedback("n", &l, &[TrainingItem::new("d", "q", "d").unwrap()], &p)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn dataset_checksum_covers_exact_wire_data_before_validation() {
    use sha2::{Digest, Sha256};
    let (ledger, items, policy) = dataset();
    let dataset = curate_feedback("n", &ledger, &items, &policy).unwrap();
    let wire = dataset.to_json().unwrap();
    let (_, body) = wire.split_once(",\"data\":").unwrap();
    let data = body.strip_suffix('}').unwrap();
    let checksum = |body: &str| {
        let mut hash = Sha256::new_with_prefix(b"airust-training-pipeline-v1");
        hash.update(body.as_bytes());
        format!("{:x}", hash.finalize())
    };
    assert_eq!(dataset.fingerprint().unwrap(), checksum(data));
    assert_eq!(
        TrainingDataset::from_json(&wire)
            .unwrap()
            .to_json()
            .unwrap(),
        wire
    );
    let invalid = data.replacen("\"schema_version\":1", "\"schema_version\":0", 1);
    assert_ne!(invalid, data);
    let envelope = |hash: &str| format!(r#"{{"checksum":"{hash}","data":{invalid}}}"#);
    assert!(matches!(
        TrainingDataset::from_json(&envelope(&checksum(data))),
        Err(PipelineError::Invalid("dataset checksum"))
    ));
    assert!(matches!(
        TrainingDataset::from_json(&envelope(&checksum(&invalid))),
        Err(PipelineError::Invalid("dataset metadata"))
    ));
}

#[path = "support/fuzz_dataset.rs"]
mod fuzz_dataset;

#[test]
fn dataset_import_campaign_checks_seeds_and_error_order() {
    use fuzz_dataset::DatasetCampaign;
    for seed in [
        b"dataset:V".as_slice(),
        b"dataset:R{}",
        b"dataset:R\xff",
        b"dataset:M\0\x01x",
        b"dataset:Gquery",
        b"dataset:E",
        b"dataset:C",
    ] {
        DatasetCampaign::exercise(seed.strip_prefix(DatasetCampaign::PREFIX).unwrap());
    }
}

#[test]
fn dataset_import_accepts_exactly_sixteen_mib_then_reports_budget() {
    let (ledger, items, policy) = dataset();
    let dataset = curate_feedback("n", &ledger, &items, &policy).unwrap();
    let mut bytes = dataset.to_json().unwrap().into_bytes();
    let limit = 16 * 1024 * 1024;
    bytes.reserve_exact(limit + 1 - bytes.len());
    bytes.resize(limit, b' ');
    assert_eq!(
        TrainingDataset::from_json(std::str::from_utf8(&bytes).unwrap())
            .unwrap()
            .fingerprint()
            .unwrap(),
        dataset.fingerprint().unwrap()
    );
    bytes.push(b' ');
    assert!(matches!(
        TrainingDataset::from_json(std::str::from_utf8(&bytes).unwrap()),
        Err(PipelineError::Budget)
    ));
}

#[test]
fn curated_rows_keep_trusted_event_order_and_skip_rejected_pairs() {
    let mut ledger = FeedbackLedger::default();
    let votes = [
        ("e1", "accepted", Rating::Helpful),
        ("u1", "accepted", Rating::Unhelpful),
        ("e2", "few", Rating::Helpful),
        ("e3", "accepted", Rating::Helpful),
        ("e4", "tied", Rating::Helpful),
        ("e5", "tied", Rating::Unhelpful),
        ("e6", "accepted", Rating::Unhelpful),
        ("e7", "accepted", Rating::Helpful),
        ("e8", "unlisted", Rating::Helpful),
        ("e9", "unlisted", Rating::Helpful),
    ];
    for (id, query, rating) in votes {
        ledger
            .record(FeedbackEvent::new(id, "n", query, "answer", rating).unwrap())
            .unwrap();
    }
    let items = ["accepted", "few", "tied"].map(|q| TrainingItem::new(q, q, "answer").unwrap());
    let trusted = votes
        .iter()
        .map(|v| v.0.to_owned())
        .filter(|id| id.starts_with('e'));
    let policy = CurationPolicy::new(trusted)
        .unwrap()
        .with_minimums(2, 1)
        .unwrap();
    let dataset = curate_feedback("n", &ledger, &items, &policy).unwrap();
    let wire: serde_json::Value = serde_json::from_str(&dataset.to_json().unwrap()).unwrap();
    let rows = wire["data"]["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 1, "{wire}");
    assert_eq!(rows[0]["id"], "accepted");
    assert_eq!(
        rows[0]["events"],
        serde_json::json!(["e1", "e3", "e6", "e7"])
    );
    assert_eq!(
        (rows[0]["helpful"].as_u64(), rows[0]["unhelpful"].as_u64()),
        (Some(3), Some(1))
    );
    assert_eq!(wire["data"]["considered"], 3);
    assert_eq!(
        TrainingDataset::from_json(&dataset.to_json().unwrap())
            .unwrap()
            .to_json()
            .unwrap(),
        dataset.to_json().unwrap()
    );
}

#[test]
fn dataset_and_registry_written_by_0_6_11_are_rewritten_byte_for_byte() {
    fn same(name: &str, original: &str, rewritten: &str) {
        let first = original
            .bytes()
            .zip(rewritten.bytes())
            .position(|(a, b)| a != b)
            .unwrap_or(original.len().min(rewritten.len()));
        assert!(
            rewritten == original,
            "{name}: first differing byte at {first}: {:?} != {:?}",
            String::from_utf8_lossy(
                &original.as_bytes()[first.min(original.len())..(first + 40).min(original.len())]
            ),
            String::from_utf8_lossy(
                &rewritten.as_bytes()
                    [first.min(rewritten.len())..(first + 40).min(rewritten.len())]
            )
        );
    }
    let original = include_str!("fixtures/compat-0.6.11/training-dataset.json");
    let dataset = TrainingDataset::from_json(original).unwrap();
    assert_eq!((dataset.len(), dataset.considered()), (80, 80));
    let checksum = original
        .strip_prefix("{\"checksum\":\"")
        .unwrap()
        .split_once('"')
        .unwrap()
        .0;
    assert_eq!(dataset.fingerprint().unwrap(), checksum);
    {
        use sha2::{Digest, Sha256};
        let data = original
            .split_once(",\"data\":")
            .unwrap()
            .1
            .strip_suffix('}')
            .unwrap();
        let mut hash = Sha256::new_with_prefix(b"airust-training-pipeline-v1");
        hash.update(data.as_bytes());
        assert_eq!(format!("{:x}", hash.finalize()), checksum);
    }
    same("dataset", original, &dataset.to_json().unwrap());
    let original = include_str!("fixtures/compat-0.6.11/model-registry.json");
    let registry = ModelRegistry::from_json(original).unwrap();
    let revision = registry.revision().unwrap();
    assert_eq!(revision.generation(), 2);
    assert_eq!(
        revision.model_fingerprint(),
        Some("6334bc6e2594cf38d90002ee554a5687f3cf2f5eca6a26a4a8349c5b6f4114b5")
    );
    same("registry", original, &registry.to_json().unwrap());
    let expected: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/compat-0.6.11/model-scores-expected.json"
    ))
    .unwrap();
    let documents: Vec<&str> = expected["documents"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d.as_str().unwrap())
        .collect();
    let bits = |model: &LinearModel| -> serde_json::Value {
        use airust::reranking::Reranker;
        let mut features = LexicalFeatures;
        let mut reranker = LinearReranker::new(model, &mut features).unwrap();
        serde_json::Value::from(
            reranker
                .score(expected["query"].as_str().unwrap(), &documents)
                .unwrap()
                .into_iter()
                .map(|score| format!("{:016x}", score.to_bits()))
                .collect::<Vec<_>>(),
        )
    };
    let current = registry.current().unwrap();
    assert_eq!(
        current.fingerprint().unwrap(),
        expected["current"]["fingerprint"]
    );
    assert_eq!(bits(current), expected["current"]["score_bits"]);
    let mut copy = ModelRegistry::from_json(original).unwrap();
    copy.rollback(&revision).unwrap();
    let previous = copy.current().unwrap();
    assert_eq!(
        previous.fingerprint().unwrap(),
        expected["previous"]["fingerprint"]
    );
    assert_eq!(bits(previous), expected["previous"]["score_bits"]);
}
