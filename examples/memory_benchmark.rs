#![forbid(unsafe_code)]
use airust::{
    evidence_freshness::SourceVersion,
    memory::{MemoryStore, RetentionPolicy, SourceCatalog},
    reasoning::Statement,
    versioning::{ChangeMetadata, ExpectedRevision, VersionedIndex},
    KnowledgeEntry,
};
use std::{error::Error, hint::black_box, process::Command, time::Instant};

const RECORDS: usize = 100_000;

struct Probe;

impl Probe {
    fn rss_bytes() -> u64 {
        Command::new("ps")
            .args(["-o", "rss=", "-p", &std::process::id().to_string()])
            .output()
            .ok()
            .and_then(|out| String::from_utf8(out.stdout).ok())
            .and_then(|text| text.trim().parse::<u64>().ok())
            .map_or(0, |kib| kib * 1024)
    }

    fn entry(i: usize) -> KnowledgeEntry {
        KnowledgeEntry::new(
            format!("r{i:06}"),
            format!(
                "memory record {i} about topic {} and area {}",
                i % 97,
                i % 13
            ),
        )
    }

    fn claims(i: usize, count: usize) -> Vec<Statement> {
        (0..count)
            .map(|k| {
                Statement::new(
                    format!("subject{}", (i * 4 + k) % 50_000),
                    format!("p{k}"),
                    format!("o{}", i % 7),
                )
                .expect("valid")
            })
            .collect()
    }

    fn micros(start: Instant) -> f64 {
        start.elapsed().as_secs_f64() * 1e6
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mode = std::env::args()
        .nth(1)
        .ok_or("expected MODE: versioned | memory0 | memory4")?;
    let baseline = Probe::rss_bytes();
    let mut latencies = Vec::with_capacity(RECORDS);
    let mut extra = serde_json::Map::new();
    match mode.as_str() {
        "versioned" => {
            let mut index = VersionedIndex::new();
            for i in 0..RECORDS {
                let entry = Probe::entry(i);
                let start = Instant::now();
                index.upsert(entry, ExpectedRevision::Absent, ChangeMetadata::default())?;
                latencies.push(Probe::micros(start));
            }
            extra.insert("rss_after_build_bytes".into(), Probe::rss_bytes().into());
            black_box(&index);
        }
        "memory0" | "memory4" => {
            let claims = if mode == "memory4" { 4 } else { 0 };
            let mut store = MemoryStore::new().with_single_valued(["p0", "p1"])?;
            for i in 0..RECORDS {
                let entry = Probe::entry(i);
                let provenance = vec![SourceVersion::new(format!("s{}", i % 1000), "v1")?];
                let statements = Probe::claims(i, claims);
                let start = Instant::now();
                store.remember(
                    entry,
                    provenance,
                    statements,
                    ExpectedRevision::Absent,
                    ChangeMetadata::default(),
                    i as u64,
                )?;
                latencies.push(Probe::micros(start));
            }
            extra.insert("rss_after_build_bytes".into(), Probe::rss_bytes().into());
            let catalog = SourceCatalog::new((0..1000).map(|s| {
                SourceVersion::new(format!("s{s}"), if s % 10 == 0 { "v2" } else { "v1" })
                    .expect("valid")
            }))?;
            let mut freshness = Vec::new();
            for _ in 0..20 {
                let start = Instant::now();
                black_box(store.freshness_report(&catalog));
                freshness.push(Probe::micros(start) / 1000.0);
            }
            let mut retention = Vec::new();
            for round in 0..20 {
                let policy = RetentionPolicy {
                    max_records: Some(RECORDS - 1000 * (round + 1)),
                    max_age_seconds: None,
                };
                let start = Instant::now();
                black_box(store.apply_retention(&policy, RECORDS as u64, false)?);
                retention.push(Probe::micros(start) / 1000.0);
            }
            extra.insert("freshness_pass_ms".into(), freshness.into());
            extra.insert("retention_pass_ms".into(), retention.into());
            extra.insert("records_after_retention".into(), store.len().into());
        }
        _ => return Err("unknown mode".into()),
    }
    println!(
        "{}",
        serde_json::json!({"mode": mode, "records": RECORDS, "rss_baseline_bytes": baseline, "op_latency_us": latencies, "extra": extra})
    );
    Ok(())
}
