#![cfg(feature = "mcp")]

#[path = "support/fuzz_mcp.rs"]
mod fuzz_mcp;

#[test]
fn mcp_sessions_keep_reply_ids_limits_and_knowledge() {
    for seed in [
        include_bytes!("fixtures/fuzz-seeds/mcp/actions").as_slice(),
        include_bytes!("fixtures/fuzz-seeds/mcp/truncated"),
        include_bytes!("fixtures/fuzz-seeds/mcp/id-budget"),
        include_bytes!("fixtures/fuzz-seeds/mcp/raw"),
    ] {
        fuzz_mcp::McpCampaign::exercise(seed);
    }
}

#[test]
fn raw_mcp_frames_preserve_the_next_ping() {
    let ping =
        serde_json::to_vec(&serde_json::json!({"jsonrpc":"2.0","id":0,"method":"ping"})).unwrap();
    let mut at_limit = ping.clone();
    at_limit.resize(1023, b' ');
    let mut over_limit = at_limit.clone();
    over_limit.push(b' ');
    for line in [
        b"not\n json".as_slice(),
        b"\xff",
        b"{",
        b"[]",
        b"{}",
        b"0x",
        br#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        br#"{"jsonrpc":"2.0","method":"ping","id":5e1}"#,
        b"\xef\xbb\xbf{\"jsonrpc\":\"2.0\",\"method\":\"p\ning\",\"id\":\"raw\"}\r",
        &ping,
        &at_limit,
        &over_limit,
    ] {
        let mut input = vec![0x80];
        input.extend_from_slice(line);
        fuzz_mcp::McpCampaign::exercise(&input);
    }
}
