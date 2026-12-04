use airust::{
    feedback::{FeedbackEvent, FeedbackLedger, Rating},
    training_pipeline::{
        curate_feedback, CurationPolicy, PipelineError, TrainingDataset, TrainingItem,
    },
};
use sha2::{Digest, Sha256};
use std::sync::OnceLock;

pub struct DatasetCampaign;

impl DatasetCampaign {
    pub const PREFIX: &'static [u8] = b"dataset:";

    fn export() -> &'static str {
        static EXPORT: OnceLock<String> = OnceLock::new();
        EXPORT.get_or_init(|| {
            let mut ledger = FeedbackLedger::default();
            ledger
                .record(FeedbackEvent::new("e", "n", "Frage", "Grüße", Rating::Helpful).unwrap())
                .unwrap();
            let items = [TrainingItem::new("i", "Frage", "Grüße").unwrap()];
            let policy = CurationPolicy::new(["e".to_owned()])
                .unwrap()
                .with_minimums(1, 1)
                .unwrap();
            curate_feedback("n", &ledger, &items, &policy)
                .unwrap()
                .to_json()
                .unwrap()
        })
    }

    fn roundtrip(dataset: TrainingDataset) {
        let wire = dataset.to_json().unwrap();
        let again = TrainingDataset::from_json(&wire).unwrap();
        assert_eq!(again.to_json().unwrap(), wire);
        assert_eq!(again.fingerprint().unwrap(), dataset.fingerprint().unwrap());
        assert_eq!(again.considered(), dataset.considered());
        assert_eq!(again.len(), dataset.len());
        for (a, b) in again.examples().iter().zip(dataset.examples()) {
            assert_eq!(
                (a.query(), a.document(), a.group(), a.relevant()),
                (b.query(), b.document(), b.group(), b.relevant())
            );
        }
    }

    fn arbitrary(bytes: &[u8]) {
        if let Ok(text) = std::str::from_utf8(bytes) {
            if let Ok(dataset) = TrainingDataset::from_json(text) {
                Self::roundtrip(dataset);
            }
        }
    }

    pub fn exercise(action: &[u8]) {
        let Some((&op, payload)) = action.split_first() else {
            return;
        };
        match op {
            b'V' => Self::roundtrip(TrainingDataset::from_json(Self::export()).unwrap()),
            b'M' => {
                let mut wire = Self::export().as_bytes().to_vec();
                for edit in payload.as_chunks::<3>().0 {
                    let i = usize::from(u16::from_le_bytes([edit[0], edit[1]])) % wire.len();
                    wire[i] = edit[2];
                }
                Self::arbitrary(&wire);
            }
            b'E' | b'C' | b'G' => {
                let (header, data) = Self::export().split_once(",\"data\":").unwrap();
                let body = data.strip_suffix('}').unwrap();
                if op == b'G' {
                    let query = format!(
                        "Q {}",
                        String::from_utf8_lossy(&payload[..payload.len().min(512)])
                    );
                    let encoded = serde_json::to_string(&query).unwrap();
                    let body = body.replace("\"query\":\"Frage\"", &format!("\"query\":{encoded}"));
                    let wire = Self::envelope(&body);
                    let dataset = TrainingDataset::from_json(&wire).unwrap();
                    assert_eq!(dataset.to_json().unwrap(), wire);
                    assert_eq!(dataset.considered(), 1);
                    assert_eq!(dataset.len(), 1);
                    let example = &dataset.examples()[0];
                    assert_eq!(example.query(), query);
                    assert_eq!(example.document(), "Grüße");
                    assert!(example.relevant());
                    Self::roundtrip(dataset);
                } else {
                    let invalid = body.replacen("\"schema_version\":1", "\"schema_version\":0", 1);
                    assert_ne!(body, invalid);
                    if op == b'E' {
                        let wire = format!("{header},\"data\":{invalid}}}");
                        assert!(matches!(
                            TrainingDataset::from_json(&wire),
                            Err(PipelineError::Invalid("dataset checksum"))
                        ));
                    } else {
                        assert!(matches!(
                            TrainingDataset::from_json(&Self::envelope(&invalid)),
                            Err(PipelineError::Invalid("dataset metadata"))
                        ));
                    }
                }
            }
            _ => Self::arbitrary(payload),
        }
    }

    fn envelope(body: &str) -> String {
        let mut hash = Sha256::new_with_prefix(b"airust-training-pipeline-v1");
        hash.update(body.as_bytes());
        format!(r#"{{"checksum":"{:x}","data":{body}}}"#, hash.finalize())
    }
}
