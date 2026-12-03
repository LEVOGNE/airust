#[path = "support/fuzz_knowledge.rs"]
mod fuzz_knowledge;

#[test]
fn retained_training_snapshots_and_bounded_restore_match_owned_values() {
    #[cfg(miri)]
    let iterations = 8;
    #[cfg(not(miri))]
    let iterations = 128;
    let mut seed = 0x861A_CAFE_u64;
    for length in 0..iterations {
        let mut input = Vec::new();
        for _ in 0..length {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            input.push((seed >> 32) as u8);
        }
        fuzz_knowledge::KnowledgeCampaign::exercise(&input);
    }
}

#[test]
fn training_restore_covers_legacy_json_unicode_and_malformed_inputs() {
    for input in [
        b"[]".as_slice(),
        br#"[{"input":"a","output":"b","weight":1}]"#,
        br#"[{"input":"a","output":"b","weight":-1}]"#,
        br#"[{"input":"a","output":{"Text":"b"},"weight":null}]"#,
        br#"{"examples":[]}"#,
        "Straße 東京 🦀".as_bytes(),
        &[0xFF, 0, 0xA7],
        &[0x08, 0x22],
        &[0x03, 0x22],
        &[0x0b, 0x19],
    ] {
        fuzz_knowledge::KnowledgeCampaign::exercise(input);
    }
}

#[test]
fn saved_examples_match_pretty_json_and_preserve_destinations_on_errors() {
    use airust::{
        agent::{AgentError, ResponseFormat},
        KnowledgeBase,
    };
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("knowledge.json");
    let mut kb = KnowledgeBase::new();
    for i in 0..3 {
        #[cfg(not(miri))]
        {
            kb.save(Some(path.clone())).unwrap();
            let expected = serde_json::to_vec_pretty(kb.get_examples()).unwrap();
            assert_eq!(std::fs::read(&path).unwrap(), expected);
        }
        #[cfg(all(feature = "pdf", not(miri)))]
        {
            let expected = serde_json::to_vec_pretty(kb.get_examples()).unwrap();
            use airust::pdf_loader::{PdfError, PdfLoader};
            let fresh = root.path().join(format!("new-{i}.json"));
            let loader = PdfLoader::new();
            loader.save_knowledge_base_if_absent(&kb, &fresh).unwrap();
            assert!(
                matches!(loader.save_knowledge_base_if_absent(&kb, &fresh), Err(PdfError::IoError(e)) if e.kind() == std::io::ErrorKind::AlreadyExists)
            );
            assert_eq!(std::fs::read(fresh).unwrap(), expected);
        }
        kb.add_example(
            format!("Grüße\n東京-{i}"),
            ResponseFormat::Json(serde_json::json!({"é": ["😀", i]})),
            0.3,
        );
    }
    #[cfg(miri)]
    std::fs::write(&path, serde_json::to_vec_pretty(kb.get_examples()).unwrap()).unwrap();
    let old = std::fs::read(&path).unwrap();
    kb.add_example("invalid".into(), "weight".to_string(), f32::NAN);
    assert!(matches!(
        kb.save(Some(path.clone())),
        Err(AgentError::InvalidInputError(_))
    ));
    assert!(matches!(
        kb.save(Some(root.path().join("missing/target"))),
        Err(AgentError::InvalidInputError(_))
    ));
    let last = kb.get_examples().len() - 1;
    kb.remove_example(last).unwrap();
    let mut before: Vec<_> = std::fs::read_dir(root.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert!(matches!(
        kb.save(Some(root.path().join("missing/target"))),
        Err(AgentError::IoError(e)) if e.kind() == std::io::ErrorKind::NotFound
    ));
    let mut after: Vec<_> = std::fs::read_dir(root.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    before.sort_unstable();
    after.sort_unstable();
    assert_eq!(after, before);
    assert!(!root.path().join("missing").exists());
    assert_eq!(std::fs::read(path).unwrap(), old);
}
