# Quickstart: the first 15 minutes

This guide goes from an empty directory to a searched record, a returned source passage and an optional MCP connection. Steps 1 to 4 need Rust 1.89 or newer and nothing else: no model, server, database or network service.

Every Rust example on this page is compiled and run by `cargo test --all-features`, and before a release also with only the `documents` feature (`cargo test --doc --no-default-features --features documents`, with the current and the minimum Rust). The same calls as steps 2 and 3 run without any feature in the README example. Where a step names an example program, the repository checks run it.

## 1. Install

```bash
cargo new airust-demo
cd airust-demo
cargo add airust@0.6.12 --no-default-features
```

Default features are empty. If that version is not on [crates.io](https://crates.io/crates/airust) yet, use the newest one listed there.

Each Rust program below replaces the whole content of `src/main.rs`; run it with `cargo run` in the `airust-demo` directory.

## 2. Create knowledge records

A record has an ID that your application owns, its text and optional JSON metadata. `upsert` validates the record, then adds it or replaces the record with the same ID.

```rust
use airust::{Engine, KnowledgeEntry};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut engine = Engine::new();
    engine.upsert(KnowledgeEntry::new("ownership", "Rust ownership protects memory."))?;
    engine.upsert(KnowledgeEntry::new("scripting", "Python helps with scripting."))?;
    assert_eq!(engine.len(), 2);

    let saved = engine.to_json()?;
    let restored = Engine::from_json(&saved)?;
    assert_eq!(restored.len(), 2);
    Ok(())
}
```

`to_json` and `from_json` keep the original records; the search index is rebuilt on load. Your application decides where the JSON is stored.

## 3. Search

```rust
use airust::{Engine, KnowledgeEntry};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let engine = Engine::from_entries([
        KnowledgeEntry::new("ownership", "Rust ownership protects memory."),
        KnowledgeEntry::new("scripting", "Python helps with scripting."),
    ])?;
    let hits = engine.search("Rust memory", 5);
    assert_eq!(hits[0].entry.id, "ownership");
    println!("{} {:.3} {:?}", hits[0].entry.id, hits[0].score, hits[0].matched_terms);
    assert!(engine.search("kubernetes", 5).is_empty());
    Ok(())
}
```

Search is lexical (BM25 by default). A score ranks results; it is not a probability. A query without a matching word returns an empty list. In a clone of the AIRust repository, `cargo run --locked --example core` runs the same calls on its own four records.

## 4. Return the source

To show where a result comes from, bind the text to an identified revision of its source. Add the `documents` feature:

```bash
cargo add airust@0.6.12 --no-default-features --features documents
```

```rust
use airust::documents::{DocumentLimits, DocumentSnapshot, SourceFingerprint, TextSpace};
use airust::Engine;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let original = b"the original bytes of manual.pdf";
    let limits = DocumentLimits::default();
    let snapshot = DocumentSnapshot::from_pages(
        "manual:42",
        SourceFingerprint::from_bytes(original, &limits)?,
        "extract-v1",
        TextSpace::Cleaned,
        [
            (1, "Install the engine first.".into()),
            (2, "Byte positions refer to this exact snapshot.".into()),
        ],
        &limits,
    )?;
    let passage = snapshot.page_passage(2)?;
    let engine = Engine::from_entries([passage.to_entry(&snapshot)?])?;

    let hit = &engine.search("positions", 1)[0];
    passage.validate_entry(&snapshot, hit.entry)?;
    let start = hit.entry.text.find("positions").unwrap();
    let located = passage.subspan(&snapshot, start, start + "positions".len())?;

    assert_eq!(located.resolve(&snapshot)?, "positions");
    assert_eq!(located.page_number(), Some(2));
    println!(
        "revision {} page 2 bytes {}..{}",
        located.revision(),
        located.span().start_byte(),
        located.span().end_byte()
    );
    snapshot.verify_source(original)?;
    Ok(())
}
```

The passage carries the document ID, the revision of the extracted text, the page and a UTF-8 byte range. `resolve` returns the exact text for that range, and `verify_source` fails when the original bytes have changed. Keep the snapshot together with its passages: save the snapshot with `DocumentSnapshot::to_json` and each passage you want to keep with `Passage::to_json`; after restoring the snapshot with `DocumentSnapshot::from_json`, load each passage with `snapshot.passage_from_json`. In a clone of the AIRust repository the same flow runs as `cargo run --locked --features documents --example documents`. The [document contract](DOCUMENTS.md) and the [citation checks](CITATIONS.md) explain the details.

To keep records with their source versions over time, and to see which records are out of date when a source changes, continue with the [memory lifecycle](MEMORY.md).

## 5. Optional: connect an MCP client or a local model

AIRust does not generate text. An agent or a local model asks it for evidence and writes the answer itself.

**MCP client.** Save records as a JSON array in a file such as `knowledge.json`, install the read-only server, start it with the absolute path of that file and name it in your client's configuration:

```json
[{"id": "ownership", "text": "Rust ownership protects memory."}]
```

```bash
cargo install airust --version 0.6.12 --locked --no-default-features --features mcp --bin airust-mcp
airust-mcp --knowledge /absolute/path/knowledge.json
```

```json
{
  "mcpServers": {
    "airust": {
      "command": "/absolute/path/to/airust-mcp",
      "args": ["--knowledge", "/absolute/path/knowledge.json"]
    }
  }
}
```

The server speaks MCP over standard input and output, opens no port and offers five read-only tools. The connected client can read every loaded record, and returned text is untrusted content. The repository tests drive the real executable over stdio (`tests/mcp_cli.rs`). [Client configuration, schemas and limits](MCP.md), [trust boundary](MCP-SECURITY.md).

**Local model.** The reference application can add vectors from an embedding service that already runs on the loopback interface, and a local ONNX reranker. Follow the [pilot guide](PILOT.md) and [local reranking](LOCAL-RERANKING.md). You select the service and supply the model files; AIRust starts no service and never downloads a model during a build or a test. This step has no automatically tested example on this page; the model-backed checks are described in [local reranking](LOCAL-RERANKING.md).

## Where to go next

- [Task cookbook](API-COOKBOOK.md): which API and feature fit which task
- [Memory lifecycle](MEMORY.md): provenance, declared claims, retention and source freshness
- [Feature and platform support](SUPPORT.md)
- [Complete reference application](REFERENCE-APPLICATION.md): Markdown import, citations and MCP
