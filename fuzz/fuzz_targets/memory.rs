#![no_main]

#[path = "../../tests/support/fuzz_memory.rs"]
mod fuzz_memory;

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    fuzz_memory::MemoryCampaign::exercise(data);
});
