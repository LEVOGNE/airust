#![cfg(feature = "evidence-freshness")]

use airust::evidence_freshness::{EvidenceReceipt, FreshnessError, FreshnessOptions};
use serde_json::error::Category::{self, Data, Syntax};
use sha2::{Digest, Sha256};

const LIMIT: usize = 10_000;

fn proofs(count: usize) -> String {
    let digest = "a".repeat(64);
    (1..=count)
        .map(|id| {
            format!(
                r#"{{"id":{id},"conclusion":"{digest}","facts":[{{"id":"f","value":"{digest}"}}],"rules":[{{"id":"r","value":"{digest}"}}],"sources":[{{"id":"s","value":"v"}}]}}"#
            )
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn envelope(proofs: &str, wrong_checksum: bool) -> (String, String) {
    let data = format!(
        r#"{{"schema_version":1,"revision":"snapshot","closure_complete":true,"proofs":[{proofs}]}}"#
    );
    let mut sha = Sha256::new();
    sha.update(b"airust-evidence-v1");
    sha.update(data.as_bytes());
    let checksum = if wrong_checksum {
        "0".repeat(64)
    } else {
        format!("{:x}", sha.finalize())
    };
    (
        format!(r#"{{"checksum":"{checksum}","data":{data}}}"#),
        checksum,
    )
}

fn assert_error(
    input: &str,
    options: &FreshnessOptions,
    category: Option<Category>,
    expected: &str,
) {
    let error = EvidenceReceipt::from_json(input, options).unwrap_err();
    match (&error, category) {
        (FreshnessError::Json(error), Some(category)) => assert_eq!(error.classify(), category),
        (FreshnessError::Invalid(_) | FreshnessError::Budget, None) => {}
        _ => panic!("unexpected error kind: {error:?}"),
    }
    assert_eq!(error.to_string(), expected);
}

#[test]
fn evidence_count_oracle_preserves_error_precedence() {
    let options = FreshnessOptions::default();
    let excess = proofs(LIMIT + 1);
    let count_error = "invalid evidence receipt/view: receipt schema/count";
    assert_error(&envelope(&excess, false).0, &options, None, count_error);

    let invalid_proof = proofs(1).replacen(r#""id":1"#, r#""id":0"#, 1);
    assert_error(
        &envelope(&invalid_proof, false).0,
        &options,
        None,
        "invalid evidence receipt/view: proof identity/support",
    );
    let invalid_binding = proofs(1).replacen(r#""value":"v""#, r#""value":"""#, 1);
    assert_error(
        &envelope(&invalid_binding, true).0,
        &options,
        None,
        "invalid evidence receipt/view: dependency binding",
    );
    assert_error(
        &envelope(&proofs(1), true).0,
        &options,
        None,
        "invalid evidence receipt/view: checksum",
    );
    let invalid_excess = excess.replacen(r#""value":"v""#, r#""value":"""#, 1);
    for (records, bad_hash) in [
        (&excess, true),
        (&invalid_excess, false),
        (&invalid_excess, true),
    ] {
        assert_error(&envelope(records, bad_hash).0, &options, None, count_error);
    }

    let syntax = envelope(&format!("{excess},?"), true).0;
    let column = syntax.find('?').unwrap() + 1;
    assert_error(
        &syntax,
        &options,
        Some(Syntax),
        &format!("expected value at line 1 column {column}"),
    );
    let wrong_type = envelope(&format!("{excess},false"), true).0;
    let column = wrong_type.rfind("false").unwrap() + "false".len();
    assert_error(
        &wrong_type,
        &options,
        Some(Data),
        &format!(
            "invalid type: boolean `false`, expected struct ProofRecord at line 1 column {column}"
        ),
    );
    let mut trailing = envelope(&excess, true).0;
    let column = trailing.len() + 2;
    trailing.push_str(" {}");
    assert_error(
        &trailing,
        &options,
        Some(Syntax),
        &format!("trailing characters at line 1 column {column}"),
    );
    assert_error(
        &syntax,
        &FreshnessOptions::default().with_byte_limit(1024).unwrap(),
        None,
        "evidence receipt budget exceeded",
    );
}

#[test]
fn evidence_count_oracle_preserves_export_and_fingerprint_at_limit() {
    for count in [0, LIMIT / 2, LIMIT] {
        let (input, checksum) = envelope(&proofs(count), false);
        let options = FreshnessOptions::default()
            .with_byte_limit(input.len().max(1024))
            .unwrap();
        let receipt = EvidenceReceipt::from_json(&input, &options).unwrap();
        assert_eq!(receipt.len(), count);
        assert!(receipt.to_json(&options).unwrap() == input);
        assert_eq!(receipt.fingerprint().unwrap(), checksum);
    }
}

#[test]
fn evidence_count_oracle_checks_null_proofs_before_checksum() {
    let (input, _) = envelope("", true);
    let input = input.replacen(r#""proofs":[]"#, r#""proofs":null"#, 1);
    let column = input.find("null").unwrap() + "null".len();
    assert_error(
        &input,
        &FreshnessOptions::default(),
        Some(Data),
        &format!("invalid type: null, expected a sequence at line 1 column {column}"),
    );
}
