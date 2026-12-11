#![cfg(feature = "feedback")]

use airust::feedback::{FeedbackError, FeedbackEvent, FeedbackLedger, FeedbackLimits, Rating};
use serde_json::error::Category::{self, Data, Syntax};

fn event(i: usize) -> FeedbackEvent {
    FeedbackEvent::new(
        format!("event-{i}"),
        "n",
        "query",
        "document",
        Rating::Helpful,
    )
    .unwrap()
}

fn events(count: usize) -> String {
    (0..count)
        .map(|i| serde_json::to_string(&event(i)).unwrap())
        .collect::<Vec<_>>()
        .join(",")
}

fn ledger(events: &str) -> String {
    format!(r#"{{"schema_version":1,"revision":9,"events":[{events}]}}"#)
}

fn assert_error(input: &str, limits: FeedbackLimits, category: Option<Category>, expected: &str) {
    let error = FeedbackLedger::from_json(input, limits).unwrap_err();
    match (&error, category) {
        (FeedbackError::Json(error), Some(category)) => assert_eq!(error.classify(), category),
        (FeedbackError::InvalidData(_) | FeedbackError::Limit(_), None) => {}
        _ => panic!("unexpected error kind: {error:?}"),
    }
    assert_eq!(error.to_string(), expected);
}

#[test]
fn feedback_count_oracle_preserves_error_precedence() {
    let limits = FeedbackLimits::new(1, 16 * 1024).unwrap();
    let excess = events(2);
    let count_error = "invalid feedback data: schema/count/revision";
    assert_error(&ledger(&excess), limits, None, count_error);

    let invalid_event = events(1).replacen(r#""id":"event-0""#, r#""id":"""#, 1);
    assert_error(
        &ledger(&invalid_event),
        limits,
        None,
        "invalid feedback data: event identity/fingerprints",
    );
    assert_error(
        &ledger(&format!(
            "{invalid_event},{}",
            serde_json::to_string(&event(1)).unwrap()
        )),
        limits,
        None,
        count_error,
    );
    let syntax = ledger(&format!("{excess},?"));
    let column = syntax.find('?').unwrap() + 1;
    assert_error(
        &syntax,
        limits,
        Some(Syntax),
        &format!("expected value at line 1 column {column}"),
    );
    let wrong_type = ledger(&format!("{excess},false"));
    let column = wrong_type.rfind("false").unwrap() + "false".len();
    assert_error(
        &wrong_type, limits, Some(Data),
        &format!("invalid type: boolean `false`, expected struct FeedbackEvent at line 1 column {column}"),
    );
    let mut trailing = ledger(&excess);
    let column = trailing.len() + 2;
    trailing.push_str(" {}");
    assert_error(
        &trailing,
        limits,
        Some(Syntax),
        &format!("trailing characters at line 1 column {column}"),
    );
    assert_error(
        &syntax,
        FeedbackLimits::new(1, 16).unwrap(),
        None,
        "feedback limit exceeded: JSON bytes",
    );
}

#[test]
fn feedback_count_oracle_preserves_envelope_errors() {
    let limits = FeedbackLimits::new(1, 16 * 1024).unwrap();
    for (input, message) in [
        ("{}", "missing field `schema_version` at line 1 column 2"),
        (
            r#"{"extra":1}"#,
            "unknown field `extra`, expected one of `schema_version`, `revision`, `events` at line 1 column 8",
        ),
        (
            r#"{"events":[],"events":[]}"#,
            "duplicate field `events` at line 1 column 21",
        ),
        ("[1,0]", "invalid length 2, expected struct LedgerData with 3 elements at line 1 column 5"),
        ("null", "invalid type: null, expected struct LedgerData at line 1 column 4"),
    ] {
        assert_error(input, limits, Some(Data), message);
    }
}

#[test]
fn feedback_count_oracle_preserves_export_and_fingerprint_at_limit() {
    let limits = FeedbackLimits::new(2, 16 * 1024).unwrap();
    for count in 0..=2 {
        let mut original = FeedbackLedger::with_limits(limits);
        for i in 0..count {
            original.record(event(i)).unwrap();
        }
        let expected = original.to_json().unwrap();
        for input in [expected.clone(), format!("[1,{count},[{}]]", events(count))] {
            let imported = FeedbackLedger::from_json(&input, limits).unwrap();
            assert_eq!(imported.len(), count);
            assert_eq!(imported.to_json().unwrap(), expected);
            assert_eq!(
                imported.profile_fingerprint("n").unwrap(),
                original.profile_fingerprint("n").unwrap(),
            );
        }
    }
}

#[test]
fn feedback_count_oracle_preserves_reordered_fields_and_array_arity() {
    let limits = FeedbackLimits::new(1, 16 * 1024).unwrap();
    let encoded = events(1);
    let canonical = r#"{"schema_version":1,"revision":0,"events":[]}"#;
    assert_error(
        "[1,0]",
        limits,
        Some(Data),
        "invalid length 2, expected struct LedgerData with 3 elements at line 1 column 5",
    );
    assert_error(
        "[1,0,[],null]",
        limits,
        Some(Syntax),
        "trailing characters at line 1 column 9",
    );
    assert_eq!(
        FeedbackLedger::from_json("[1,0,[]]", limits)
            .unwrap()
            .to_json()
            .unwrap(),
        canonical
    );

    let ordered = FeedbackLedger::from_json(&ledger(&encoded), limits).unwrap();
    for input in [
        format!(r#"{{"events":[{encoded}],"revision":9,"schema_version":1}}"#),
        format!("[1,9,[{encoded}]]"),
    ] {
        let imported = FeedbackLedger::from_json(&input, limits).unwrap();
        assert_eq!(imported.to_json().unwrap(), ordered.to_json().unwrap());
        assert_eq!(
            imported.profile_fingerprint("n").unwrap(),
            ordered.profile_fingerprint("n").unwrap()
        );
    }
}

#[test]
fn feedback_count_oracle_rejects_an_escaped_duplicate_field() {
    let input = r#"{"schema_version":1,"revision":0,"events":[],"ev\u0065nts":[]}"#;
    let duplicate = r#""ev\u0065nts""#;
    let column = input.find(duplicate).unwrap() + duplicate.len();
    assert_error(
        input,
        FeedbackLimits::new(1, 16 * 1024).unwrap(),
        Some(Data),
        &format!("duplicate field `events` at line 1 column {column}"),
    );
}
