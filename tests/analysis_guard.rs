#![cfg(feature = "cache")]
use airust::{
    cache::{CacheIdentity, IndexCache},
    Engine, KnowledgeEntry,
};
use sha2::{Digest, Sha256};

const EXPECTED_ANALYSIS_VERSION: u32 = 1;
const EXPECTED_SIGNATURE_PREFIX: &str = "airust-text-v1:";
const INDEX_IMAGE_SHA256: &str = "7a8b3ba49c90d815c5694ada0f0a588e378fd723db42473f2bcf95875773ee71";
const BUMP: &str = "The stored index of the fixed corpus changed. If the text analysis changed, raise ANALYSIS_VERSION and the airust-text-vN label in src/cache.rs; if only the cache layout changed, raise its format version. Then renew INDEX_IMAGE_SHA256 here. Only the fixed corpus below is covered.";

struct Corpus;

impl Corpus {
    fn entries() -> Vec<KnowledgeEntry> {
        [
            "Straße STRASSE straße — Ⅻ ﬁle ＡＢＣ ①".to_owned(),
            "e\u{301}cole école ÉCOLE Å Å Ω Ω".to_owned(),
            "東京 東京都 ソフトウェア 한국어 Москва Αθήνα مرحبا שלום".to_owned(),
            "Donaudampfschifffahrtsgesellschaftskapitänsmütze ".repeat(3),
            "rust rust Rust RUST memory\tmemory\nmemory  memory".to_owned(),
            "a\u{200B}b c\u{00A0}d don't co-op 3.14 1,000 #tag @name e-mail@example.org".to_owned(),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, text)| KnowledgeEntry::new(format!("guard-{i}"), text))
        .collect()
    }
}

struct StoredImage {
    header: Vec<u8>,
    analysis_signature: String,
    index_bytes: Vec<u8>,
}

impl StoredImage {
    fn read(bytes: &[u8]) -> Self {
        let (header, payload) = bytes.split_at(64);
        let (_producer, tail) = postcard::take_from_bytes::<&str>(payload).unwrap();
        let (_identity, after_identity) = postcard::take_from_bytes::<CacheIdentity>(tail).unwrap();
        let (analysis, index_bytes) = postcard::take_from_bytes::<&str>(after_identity).unwrap();
        Self {
            header: header[..17].to_vec(),
            analysis_signature: analysis.to_owned(),
            index_bytes: index_bytes.to_vec(),
        }
    }

    fn sha256(&self) -> String {
        let mut hash = Sha256::new();
        hash.update(&self.header);
        hash.update(&self.index_bytes);
        format!("{:x}", hash.finalize())
    }
}

#[test]
fn stored_index_of_the_fixed_corpus_is_bound_to_the_cache_analysis_version() {
    let folder = tempfile::tempdir().unwrap();
    let cache = IndexCache::new(
        folder.path().join("guard.cache"),
        CacheIdentity::new("analysis-guard").unwrap(),
    );
    cache
        .save(&Engine::from_entries(Corpus::entries()).unwrap())
        .unwrap();
    let image = StoredImage::read(&std::fs::read(cache.path()).unwrap());
    assert_eq!(
        u32::from_le_bytes(image.header[12..16].try_into().unwrap()),
        EXPECTED_ANALYSIS_VERSION,
        "{BUMP}"
    );
    assert!(
        image
            .analysis_signature
            .starts_with(EXPECTED_SIGNATURE_PREFIX),
        "{BUMP}"
    );
    assert_eq!(image.sha256(), INDEX_IMAGE_SHA256, "{BUMP}");
    let mut originals = Corpus::entries();
    assert_eq!(
        cache
            .load(&mut originals)
            .unwrap()
            .metadata()
            .analysis_signature(),
        image.analysis_signature
    );
}
