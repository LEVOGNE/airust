#![no_main]
#![forbid(unsafe_code)]

#[path = "../../tests/support/fuzz_mcp.rs"]
mod fuzz_mcp;

libfuzzer_sys::fuzz_target!(|input: &[u8]| fuzz_mcp::McpCampaign::exercise(input));
