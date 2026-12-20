#![cfg(feature = "evidence-freshness")]
use airust::{evidence_freshness::*, reasoning::*};
use std::collections::BTreeSet;
fn facts() -> Vec<Fact> {
    [('a', 'b'), ('b', 'c'), ('c', 'd')]
        .iter()
        .enumerate()
        .map(|(i, (a, b))| {
            Fact::new(
                format!("f{i}"),
                Statement::new(a.to_string(), "edge", b.to_string()).unwrap(),
            )
            .unwrap()
            .with_sources(["s".into()])
            .unwrap()
        })
        .collect()
}
fn rules() -> Vec<Rule> {
    vec![Rule::new(
        "transitive",
        vec![
            Pattern::new(Term::variable("a"), "edge", Term::variable("b")).unwrap(),
            Pattern::new(Term::variable("b"), "edge", Term::variable("c")).unwrap(),
        ],
        Pattern::new(Term::variable("a"), "edge", Term::variable("c")).unwrap(),
    )
    .unwrap()]
}
fn receipt() -> EvidenceReceipt {
    let f = facts();
    let r = rules();
    let s = [SourceVersion::new("s", "v1").unwrap()];
    let result = infer(&f, &r, &ReasoningOptions::new("r1", ["s".into()]).unwrap()).unwrap();
    capture_evidence(
        &result,
        &EvidenceView::new("r1", &f, &r, &s).unwrap(),
        &FreshnessOptions::default(),
    )
    .unwrap()
}
#[test]
fn roundtrip_and_unrelated_generation_change_preserve_valid_dependencies() {
    let p = receipt();
    let o = FreshnessOptions::default();
    let copy = EvidenceReceipt::from_json(&p.to_json(&o).unwrap(), &o).unwrap();
    assert_eq!(p.fingerprint().unwrap(), copy.fingerprint().unwrap());
    let f = facts();
    let r = rules();
    let s = [SourceVersion::new("s", "v1").unwrap()];
    assert!(verify_evidence(
        &copy,
        &EvidenceView::new("unrelated-new-revision", &f, &r, &s).unwrap(),
        &o
    )
    .unwrap()
    .all_current());
}
#[test]
fn changed_sources_invalidate_dependent_proposals_without_mutation() {
    let p = receipt();
    let before = p.fingerprint().unwrap();
    let f = facts();
    let r = rules();
    let s = [SourceVersion::new("s", "v2").unwrap()];
    let report = verify_evidence(
        &p,
        &EvidenceView::new("r2", &f, &r, &s).unwrap(),
        &FreshnessOptions::default(),
    )
    .unwrap();
    assert!(report
        .proofs()
        .iter()
        .all(|p| p.state == FreshnessState::Stale));
    assert_eq!(before, p.fingerprint().unwrap());
}
#[test]
fn deletion_and_scope_revocation_are_distinct_and_scoped_checks_stop_early() {
    let p = receipt();
    let mut f = facts();
    f.remove(0);
    let r = rules();
    let s = [SourceVersion::new("s", "v1").unwrap()];
    let view = EvidenceView::new("r2", &f, &r, &s).unwrap();
    let report = verify_evidence(&p, &view, &FreshnessOptions::default()).unwrap();
    assert!(report
        .proofs()
        .iter()
        .any(|p| p.state == FreshnessState::Missing));
    let allowed = BTreeSet::new();
    let report = verify_evidence(
        &p,
        &view.with_allowed_facts(&allowed).unwrap(),
        &FreshnessOptions::default(),
    )
    .unwrap();
    assert!(report
        .proofs()
        .iter()
        .all(|p| p.state == FreshnessState::NotAllowed
            && p.findings.iter().all(|f| f.kind == "not_allowed")));
}
#[test]
fn altered_fact_and_rule_content_are_detected() {
    let p = receipt();
    let mut f = facts();
    f[0] = Fact::new("f0", Statement::new("other", "edge", "b").unwrap())
        .unwrap()
        .with_sources(["s".into()])
        .unwrap();
    let s = [SourceVersion::new("s", "v1").unwrap()];
    let r = rules();
    assert!(!verify_evidence(
        &p,
        &EvidenceView::new("r2", &f, &r, &s).unwrap(),
        &FreshnessOptions::default()
    )
    .unwrap()
    .all_current());
    let f = facts();
    let newrule = Rule::new(
        "transitive",
        r[0].body().to_vec(),
        Pattern::new(Term::variable("a"), "changed", Term::variable("c")).unwrap(),
    )
    .unwrap();
    assert!(verify_evidence(
        &p,
        &EvidenceView::new("r2", &f, &[newrule], &s).unwrap(),
        &FreshnessOptions::default()
    )
    .unwrap()
    .proofs()
    .iter()
    .all(|p| p.state == FreshnessState::Stale));
}
#[test]
fn capture_replays_proof_and_rejects_mismatched_views() {
    let f = facts();
    let r = rules();
    let result = infer(&f, &r, &ReasoningOptions::new("r1", ["s".into()]).unwrap()).unwrap();
    let s = [SourceVersion::new("s", "v1").unwrap()];
    assert!(capture_evidence(
        &result,
        &EvidenceView::new("wrong", &f, &r, &s).unwrap(),
        &FreshnessOptions::default()
    )
    .is_err());
    let mut changed = f.clone();
    changed[0] = Fact::new("f0", Statement::new("x", "edge", "y").unwrap())
        .unwrap()
        .with_sources(["s".into()])
        .unwrap();
    assert!(capture_evidence(
        &result,
        &EvidenceView::new("r1", &changed, &r, &s).unwrap(),
        &FreshnessOptions::default()
    )
    .is_err());
    assert!(capture_evidence(
        &result,
        &EvidenceView::new("r1", &f, &r, &[]).unwrap(),
        &FreshnessOptions::default()
    )
    .is_err());
}
#[test]
fn tampered_unknown_duplicate_and_oversized_receipts_fail() {
    let o = FreshnessOptions::default();
    let p = receipt();
    let json = p.to_json(&o).unwrap();
    let mut v: serde_json::Value = serde_json::from_str(&json).unwrap();
    v["data"]["revision"] = serde_json::json!("tampered");
    assert!(EvidenceReceipt::from_json(&v.to_string(), &o).is_err());
    assert!(EvidenceReceipt::from_json(&" ".repeat(16 * 1024 * 1024 + 1), &o).is_err());
    assert!(FreshnessOptions::default().with_byte_limit(1).is_err());
    assert!(SourceVersion::new("s", "\n").is_err());
}
#[cfg(feature = "execution")]
#[test]
fn interruption_is_an_error_without_partial_freshness_success() {
    use airust::execution::*;
    let t = CancellationToken::new();
    t.cancel();
    let o = FreshnessOptions::default().with_control(WorkControl::new(t));
    let f = facts();
    let r = rules();
    let s = [SourceVersion::new("s", "v1").unwrap()];
    assert!(matches!(
        verify_evidence(
            &receipt(),
            &EvidenceView::new("r2", &f, &r, &s).unwrap(),
            &o
        ),
        Err(FreshnessError::Execution(ExecutionError::Cancelled))
    ));
}

#[test]
fn receipt_envelope_has_the_same_byte_limit_for_capture_export_and_import() {
    use sha2::{Digest, Sha256};
    let facts = facts();
    let rules = rules();
    let sources = [SourceVersion::new("s", "v\"東京").unwrap()];
    let result = infer(
        &facts,
        &rules,
        &ReasoningOptions::new("r1", ["s".into()]).unwrap(),
    )
    .unwrap();
    let view = EvidenceView::new("r1", &facts, &rules, &sources).unwrap();
    let capture = |opts: &FreshnessOptions| capture_evidence(&result, &view, opts);
    let opts = FreshnessOptions::default();
    let receipt = capture(&opts).unwrap();
    let json = receipt.to_json(&opts).unwrap();
    let (checksum, data) = json
        .strip_prefix("{\"checksum\":\"")
        .unwrap()
        .split_once("\",\"data\":")
        .unwrap();
    let data = data.strip_suffix('}').unwrap();
    let mut hash = Sha256::new_with_prefix(b"airust-evidence-v1");
    hash.update(data.as_bytes());
    assert_eq!(checksum, format!("{:x}", hash.finalize()));
    assert_eq!(receipt.fingerprint().unwrap(), checksum);
    let limit = FreshnessOptions::default()
        .with_byte_limit(json.len())
        .unwrap();
    assert_eq!(capture(&limit).unwrap().to_json(&limit).unwrap(), json);
    assert_eq!(
        EvidenceReceipt::from_json(&json, &limit)
            .unwrap()
            .to_json(&limit)
            .unwrap(),
        json
    );
    let short = limit.with_byte_limit(json.len() - 1).unwrap();
    assert!(matches!(capture(&short), Err(FreshnessError::Budget)));
    assert!(matches!(
        receipt.to_json(&short),
        Err(FreshnessError::Budget)
    ));
    assert!(matches!(
        EvidenceReceipt::from_json(&json, &short),
        Err(FreshnessError::Budget)
    ));
}

#[cfg(feature = "feedback")]
#[test]
fn receipt_and_ledger_match_fixtures_from_0_6_13() {
    use airust::feedback::{FeedbackEvent, FeedbackLedger, FeedbackLimits, Rating};

    let facts: Vec<_> = [
        ("Straße", "東京\"q"),
        ("東京\"q", "end\\x"),
        ("end\\x", "Ziel"),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (from, to))| {
        Fact::new(format!("f{i}"), Statement::new(from, "edge", to).unwrap())
            .unwrap()
            .with_sources(["s\"é".into()])
            .unwrap()
    })
    .collect();
    let rules = rules();
    let sources = [SourceVersion::new("s\"é", "v\"東京").unwrap()];
    let reasoning = ReasoningOptions::new("r1", ["s\"é".into()]).unwrap();
    let view = EvidenceView::new("r1", &facts, &rules, &sources).unwrap();
    let options = FreshnessOptions::default();
    let receipt =
        capture_evidence(&infer(&facts, &rules, &reasoning).unwrap(), &view, &options).unwrap();
    let expected = include_str!("fixtures/testpin/evidence-receipt.json");
    let fingerprint = include_str!("fixtures/testpin/evidence-receipt.fingerprint");
    for item in [
        receipt,
        EvidenceReceipt::from_json(expected, &options).unwrap(),
    ] {
        assert_eq!(item.to_json(&options).unwrap(), expected);
        assert_eq!(item.fingerprint().unwrap(), fingerprint);
    }

    let mut filled = FeedbackLedger::default();
    for (id, ns, query, doc, rating) in [
        (
            "東京-1",
            "café\"\\",
            "  Straße  Q ",
            "Doc é",
            Rating::Helpful,
        ),
        ("a\"b", "tenant", "é", "文", Rating::Unhelpful),
    ] {
        filled
            .record(FeedbackEvent::new(id, ns, query, doc, rating).unwrap())
            .unwrap();
    }
    for (ledger, expected) in [
        (
            FeedbackLedger::default(),
            include_str!("fixtures/testpin/feedback-ledger-empty.json"),
        ),
        (
            filled,
            include_str!("fixtures/testpin/feedback-ledger.json"),
        ),
    ] {
        assert_eq!(ledger.to_json().unwrap(), expected);
        let restored = FeedbackLedger::from_json(expected, FeedbackLimits::default()).unwrap();
        assert_eq!(restored.to_json().unwrap(), expected);
    }
}

#[test]
fn receipts_written_by_0_6_11_are_rewritten_byte_for_byte_with_the_same_fingerprint() {
    use sha2::{Digest, Sha256};
    for (name, original, proofs) in [
        (
            "full",
            include_str!("fixtures/compat-0.6.11/evidence-receipt.json"),
            3,
        ),
        (
            "empty",
            include_str!("fixtures/compat-0.6.11/evidence-receipt-empty.json"),
            0,
        ),
    ] {
        let (checksum, data) = original
            .strip_prefix("{\"checksum\":\"")
            .unwrap()
            .split_once("\",\"data\":")
            .unwrap();
        let data = data.strip_suffix('}').unwrap();
        let mut hash = Sha256::new_with_prefix(b"airust-evidence-v1");
        hash.update(data.as_bytes());
        assert_eq!(format!("{:x}", hash.finalize()), checksum, "{name}");
        let exact = if original.len() >= 1024 {
            FreshnessOptions::default()
                .with_byte_limit(original.len())
                .unwrap()
        } else {
            assert!(matches!(
                FreshnessOptions::default().with_byte_limit(original.len()),
                Err(FreshnessError::Budget)
            ));
            FreshnessOptions::default()
        };
        let receipt = EvidenceReceipt::from_json(original, &exact).unwrap();
        assert_eq!(receipt.len(), proofs, "{name}");
        assert_eq!(receipt.fingerprint().unwrap(), checksum, "{name}");
        let rewritten = receipt.to_json(&exact).unwrap();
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
        if original.len() > 1024 {
            let short = exact.with_byte_limit(original.len() - 1).unwrap();
            assert!(
                matches!(
                    EvidenceReceipt::from_json(original, &short),
                    Err(FreshnessError::Budget)
                ),
                "{name}"
            );
        }
    }
}
