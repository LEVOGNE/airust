#![cfg(all(
    feature = "retrieval",
    feature = "advanced-search",
    feature = "documents",
    feature = "shared-index",
    feature = "execution",
    feature = "cache"
))]

#[path = "support/fuzz_lexical.rs"]
mod fuzz_lexical;

#[path = "support/fuzz_manifest.rs"]
mod fuzz_manifest;

#[test]
fn versioned_lexical_seeds_match_the_manifest_and_replay() {
    fuzz_manifest::SeedManifest::replay("lexical", |bytes| {
        fuzz_lexical::LexicalCampaign::exercise(bytes);
    });
}

#[test]
fn text_query_mode_checks_overlaps_unicode_and_mixed_operators() {
    for case in [
        b"?\x01\x02\x00\x00\x01\x03".as_slice(),
        b"?\x00\x00\x02",
        "?\"café rot\" grün".as_bytes(),
        b"?\"unfinished",
    ] {
        fuzz_lexical::LexicalCampaign::exercise(case);
    }
}
