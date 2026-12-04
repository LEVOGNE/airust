#![no_main]

#[path = "../../tests/support/fuzz_knowledge.rs"]
mod fuzz_knowledge;

#[cfg(feature = "dataset")]
#[path = "../../tests/support/fuzz_dataset.rs"]
mod fuzz_dataset;

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    #[cfg(feature = "dataset")]
    if let Some(action) = data.strip_prefix(fuzz_dataset::DatasetCampaign::PREFIX) {
        static FIRST: std::sync::Once = std::sync::Once::new();
        FIRST.call_once(|| eprintln!("knowledge: dataset mode reached"));
        fuzz_dataset::DatasetCampaign::exercise(action);
        return;
    }
    fuzz_knowledge::KnowledgeCampaign::exercise(data);
});
