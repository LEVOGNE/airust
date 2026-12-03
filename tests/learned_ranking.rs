#![cfg(feature = "learned-ranking")]
use airust::{learned_ranking::*, reranking::*};
use serde_json::{json, Value};
use std::collections::BTreeSet;
fn data() -> Vec<TrainingExample> {
    (0..60)
        .flat_map(|i| {
            let q = format!("topic{i} detail{i}");
            [
                TrainingExample::new(&q, format!("{q} explanation"), true).unwrap(),
                TrainingExample::new(&q, format!("unrelated{i} archive"), false).unwrap(),
            ]
        })
        .collect()
}
#[test]
fn deterministic_loss_falls_roundtrip_and_unseen_query_ranking() {
    let d = data();
    let m = train(&d, &mut LexicalFeatures, &TrainingOptions::default()).unwrap();
    let m2 = train(&d, &mut LexicalFeatures, &TrainingOptions::default()).unwrap();
    assert_eq!(m.to_json().unwrap(), m2.to_json().unwrap());
    assert!(m.report().final_loss() < m.report().initial_loss());
    let restored = LinearModel::from_json(&m.to_json().unwrap()).unwrap();
    assert_eq!(m.fingerprint().unwrap(), restored.fingerprint().unwrap());
    let mut f = LexicalFeatures;
    let mut s = LinearReranker::new(&restored, &mut f).unwrap();
    let scores = s
        .score(
            "unseen detail",
            &["unrelated archive", "unseen detail explanation"],
        )
        .unwrap();
    assert!(scores[1] > scores[0]);
    assert!(!m.to_json().unwrap().contains("topic0"));
}
#[test]
fn grouped_holdout_is_disjoint_deterministic_and_measured() {
    let d = data();
    let (t, h) = split_grouped(&d, 25, 42).unwrap();
    assert_eq!((t.clone(), h.clone()), split_grouped(&d, 25, 42).unwrap());
    let groups = t.iter().map(|i| d[*i].group()).collect::<BTreeSet<_>>();
    assert!(h.iter().all(|i| !groups.contains(d[*i].group())));
    let trainset = t.iter().map(|i| d[*i].clone()).collect::<Vec<_>>();
    let hold = h.iter().map(|i| d[*i].clone()).collect::<Vec<_>>();
    let m = train(&trainset, &mut LexicalFeatures, &TrainingOptions::default()).unwrap();
    let e = evaluate(&m, &hold, &mut LexicalFeatures).unwrap();
    assert_eq!(e.correct_at_zero, e.examples);
    assert!(e.loss < m.report().initial_loss());
    let same = [
        TrainingExample::new("q", "a", true).unwrap(),
        TrainingExample::new(" Q ", "b", false).unwrap(),
    ];
    assert!(split_grouped(&same, 50, 1).is_err());
}
#[test]
fn limits_invalid_config_and_degenerate_training_are_rejected() {
    for c in [
        (0, 0.1, 0., 1.),
        (201, 0.1, 0., 1.),
        (5, f64::NAN, 0., 1.),
        (5, 0.1, -1., 1.),
        (5, 0.1, 0., 0.),
    ] {
        assert!(TrainingConfig::new(c.0, c.1, c.2, c.3).is_err());
    }
    assert!(TrainingExample::new(" ", "d", true).is_err());
    assert!(TrainingExample::new("q", "x".repeat(65537), true).is_err());
    assert!(train(&[], &mut LexicalFeatures, &TrainingOptions::default()).is_err());
    let one = [TrainingExample::new("q", "d", true).unwrap()];
    assert!(train(&one, &mut LexicalFeatures, &TrainingOptions::default()).is_err());
    assert!(FeatureSchema::new("x", vec!["a".into(), "a".into()]).is_err());
}
struct Bad {
    mode: u8,
    changed: bool,
}
impl FeatureExtractor for Bad {
    fn schema(&self) -> FeatureSchema {
        FeatureSchema::new(if self.changed { "v2" } else { "v1" }, vec!["bias".into()]).unwrap()
    }
    fn extract(&mut self, _: &str, _: &str) -> Result<Vec<f64>, LearningError> {
        match self.mode {
            1 => Ok(vec![f64::NAN]),
            2 => Ok(vec![2.]),
            3 => Ok(vec![]),
            4 => {
                self.changed = true;
                Ok(vec![1.])
            }
            _ => Ok(vec![1.]),
        }
    }
}
#[test]
fn bad_or_stateful_extractors_never_create_models() {
    for mode in 1..=4 {
        assert!(train(
            &data(),
            &mut Bad {
                mode,
                changed: false
            },
            &TrainingOptions::default()
        )
        .is_err());
    }
    let m = train(&data(), &mut LexicalFeatures, &TrainingOptions::default()).unwrap();
    assert!(LinearReranker::new(
        &m,
        &mut Bad {
            mode: 0,
            changed: false
        }
    )
    .is_err());
}
#[test]
fn malformed_artifacts_unknown_fields_dimensions_and_extremes_are_rejected() {
    let m = train(&data(), &mut LexicalFeatures, &TrainingOptions::default()).unwrap();
    let original: Value = serde_json::from_str(&m.to_json().unwrap()).unwrap();
    for (path, value) in [
        (vec!["schema_version"], json!(2)),
        (vec!["weights"], json!([])),
        (vec!["weights"], json!([1e100, 0, 0, 0, 0, 0])),
        (vec!["report", "examples"], json!(0)),
        (vec!["report", "manifest"], json!("bad")),
        (vec!["report", "final_loss"], json!(-1)),
        (vec!["unknown"], json!(1)),
    ] {
        let mut v = original.clone();
        let mut target = &mut v;
        for p in &path[..path.len() - 1] {
            target = &mut target[*p];
        }
        target[path[path.len() - 1]] = value;
        assert!(LinearModel::from_json(&v.to_string()).is_err());
        assert!(serde_json::from_value::<LinearModel>(v).is_err());
    }
    assert!(LinearModel::from_json(&" ".repeat(1024 * 1024 + 1)).is_err());
}

#[test]
fn direct_serde_import_enforces_constructor_and_model_invariants() {
    assert!(serde_json::from_value::<FeatureSchema>(json!({
        "recipe": "test", "names": ["bias", "bias"]
    }))
    .is_err());
    assert!(serde_json::from_value::<TrainingConfig>(json!({
        "epochs": 0, "learning_rate": 0.2, "l2": 0.01, "gradient_clip": 5.0
    }))
    .is_err());
    let model = train(&data(), &mut LexicalFeatures, &TrainingOptions::default()).unwrap();
    let mut report = serde_json::to_value(model.report()).unwrap();
    report["positive"] = json!(report["examples"].as_u64().unwrap());
    assert!(serde_json::from_value::<TrainingReport>(report).is_err());
    let mut artifact = serde_json::to_value(&model).unwrap();
    artifact["schema_version"] = json!(2);
    assert!(serde_json::from_value::<LinearModel>(artifact).is_err());
}

#[test]
fn direct_serde_roundtrip_preserves_valid_model_identity() {
    let model = train(&data(), &mut LexicalFeatures, &TrainingOptions::default()).unwrap();
    let restored: LinearModel = serde_json::from_str(&model.to_json().unwrap()).unwrap();
    assert_eq!(
        restored.fingerprint().unwrap(),
        model.fingerprint().unwrap()
    );
    let config: TrainingConfig =
        serde_json::from_value(serde_json::to_value(model.report().config()).unwrap()).unwrap();
    assert_eq!(config.epochs(), model.report().config().epochs());
}
#[test]
fn custom_schema_is_trainable_and_serialized_recipe_binds_features() {
    let mut f = Bad {
        mode: 0,
        changed: false,
    };
    let m = train(&data(), &mut f, &TrainingOptions::default()).unwrap();
    assert_eq!(m.weights().len(), 1);
    let s = LinearReranker::new(&m, &mut f).unwrap();
    assert!(s.recipe().starts_with("airust-linear-v1/"));
    let mut lexical = LexicalFeatures;
    assert!(LinearReranker::new(&m, &mut lexical).is_err());
}
#[test]
fn lexical_features_are_bounded_with_unicode_and_original_inputs_unchanged() {
    let query = "STRASSE Straße Ａ";
    let doc = "Straße A erklärt Straße";
    let mut f = LexicalFeatures;
    let values = f.extract(query, doc).unwrap();
    assert_eq!(values.len(), 6);
    assert!(values
        .iter()
        .all(|v| v.is_finite() && (0.0..=1.).contains(v)));
    assert_eq!(query, "STRASSE Straße Ａ");
    assert_eq!(doc, "Straße A erklärt Straße");
}
#[cfg(feature = "execution")]
#[test]
fn cancellation_deadline_and_progress_prevent_partial_training() {
    use airust::execution::*;
    use std::sync::{Arc, Mutex};
    let token = CancellationToken::new();
    token.cancel();
    assert!(matches!(
        train(
            &data(),
            &mut LexicalFeatures,
            &TrainingOptions::default().with_control(WorkControl::new(token))
        ),
        Err(LearningError::Execution(ExecutionError::Cancelled))
    ));
    let c = WorkControl::default()
        .with_timeout(std::time::Duration::ZERO)
        .unwrap();
    assert!(matches!(
        train(
            &data(),
            &mut LexicalFeatures,
            &TrainingOptions::default().with_control(c)
        ),
        Err(LearningError::Execution(ExecutionError::DeadlineExceeded))
    ));
    let token = CancellationToken::new();
    let cancel = token.clone();
    let c = WorkControl::new(token).with_observer(move |e: &ProgressEvent| {
        if e.phase() == WorkPhase::Training && e.completed() == 1 {
            cancel.cancel();
        }
    });
    assert!(matches!(
        train(
            &data(),
            &mut LexicalFeatures,
            &TrainingOptions::default().with_control(c)
        ),
        Err(LearningError::Execution(ExecutionError::Cancelled))
    ));
    #[derive(Clone)]
    struct Observer(Arc<Mutex<Vec<ProgressEvent>>>);
    impl ProgressObserver for Observer {
        fn on_progress(&self, e: &ProgressEvent) {
            self.0.lock().unwrap().push(*e);
        }
    }
    let observer = Observer(Arc::new(Mutex::new(Vec::new())));
    let control = WorkControl::default().with_observer(observer.clone());
    train(
        &data(),
        &mut LexicalFeatures,
        &TrainingOptions::default().with_control(control),
    )
    .unwrap();
    let events = observer.0.lock().unwrap();
    assert!(events.iter().any(|e| e.phase() == WorkPhase::Features));
    assert!(events
        .iter()
        .any(|e| e.phase() == WorkPhase::Training && e.completed() == 100));
}

struct OwnedLexicalReference;
impl FeatureExtractor for OwnedLexicalReference {
    fn schema(&self) -> FeatureSchema {
        LexicalFeatures.schema()
    }
    fn extract(&mut self, q: &str, d: &str) -> Result<Vec<f64>, LearningError> {
        let q = airust::text::normalize(q);
        let d = airust::text::normalize(d);
        let qt = airust::text::tokenize(&q);
        let dt = airust::text::tokenize(&d);
        let qs = qt.iter().collect::<BTreeSet<_>>();
        let ds = dt.iter().collect::<BTreeSet<_>>();
        let common = qs.intersection(&ds).count() as f64;
        let pairs = qt.windows(2).collect::<Vec<_>>();
        let docs = dt.windows(2).collect::<BTreeSet<_>>();
        let found = pairs.iter().filter(|p| docs.contains(**p)).count();
        Ok(vec![
            1.,
            common / qs.len().max(1) as f64,
            common / ds.len().max(1) as f64,
            f64::from(!q.is_empty() && d.contains(&q)),
            qt.len().min(dt.len()) as f64 / qt.len().max(dt.len()).max(1) as f64,
            found as f64 / pairs.len().max(1) as f64,
        ])
    }
}
#[test]
fn borrowed_features_preserve_bits_model_and_ranked_hits() {
    let long = "x".repeat(65_536);
    let query = "q".repeat(16_384);
    for (q, d) in [
        ("!!!", "?"),
        ("Å", "A\u{30a} Ａ"),
        ("one", "one two"),
        ("a b a b", "a b"),
        ("ＦＯＯ e\u{301}", "foo-é"),
        (&query, &long),
    ] {
        let bits = |v: Vec<f64>| v.into_iter().map(f64::to_bits).collect::<Vec<_>>();
        assert_eq!(
            bits(LexicalFeatures.extract(q, d).unwrap()),
            bits(OwnedLexicalReference.extract(q, d).unwrap())
        );
    }
    assert!(matches!(
        LexicalFeatures.extract(&format!("{query}x"), "d"),
        Err(LearningError::Budget("query/document bytes"))
    ));
    let samples = data();
    let candidates: Vec<_> = [
        "topic3 archive",
        "unrelated archive",
        "topic3 detail3",
        "topic3 detail3",
    ]
    .iter()
    .enumerate()
    .map(|(i, text)| airust::KnowledgeEntry::new(i.to_string(), *text))
    .collect();
    let compare = |features: &mut dyn FeatureExtractor| {
        let model = train(&samples, features, &TrainingOptions::default()).unwrap();
        let mut scorer = LinearReranker::new(&model, features).unwrap();
        let hits = rerank(
            "topic3 detail3",
            &candidates,
            &mut scorer,
            &RerankOptions::default(),
        )
        .unwrap();
        (
            model.to_json().unwrap(),
            hits.results()
                .iter()
                .map(|h| (h.entry().id.clone(), h.score.unwrap().to_bits()))
                .collect::<Vec<_>>(),
        )
    };
    assert_eq!(
        compare(&mut LexicalFeatures),
        compare(&mut OwnedLexicalReference)
    );
}

#[test]
fn digest_prefix_preserves_grouped_split_indices() {
    use sha2::{Digest, Sha256};
    let d = data();
    for seed in [0u64, 1, 42, u64::MAX] {
        for percent in [1u8, 25, 50, 99] {
            let (hold, train): (Vec<_>, Vec<_>) = (0..d.len()).partition(|i| {
                let mut h = Sha256::new();
                for p in [
                    b"airust-holdout-v1".as_slice(),
                    &seed.to_le_bytes(),
                    d[*i].group().as_bytes(),
                ] {
                    h.update((p.len() as u64).to_le_bytes());
                    h.update(p);
                }
                let hex = format!("{:x}", h.finalize());
                u64::from_str_radix(&hex[..16], 16).unwrap() % 100 < u64::from(percent)
            });
            let actual = split_grouped(&d, percent, seed);
            if train.is_empty() || hold.is_empty() {
                assert!(matches!(
                    actual,
                    Err(LearningError::Invalid("split has an empty partition"))
                ));
            } else {
                assert_eq!(actual.unwrap(), (train, hold));
            }
        }
    }
}
