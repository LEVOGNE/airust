# CTLFUZZ2 – Übergabe

**Kandidat `7aceb118fc3c96fda13674e7311d94120581f943` auf `f389aa49125889babf980196ad2373d93492a9ea`.** Das kurze PDF-Fuzzbudget steigt von 60 auf 180 s. Plan und Dokumentation sind abgeglichen. Controller und übrige Budgets sind unverändert.

- Frischer Kandidaten-Quick `20261217T113945Z-14e1095c`, Exit 0, Ergebnis passed, 1411 s Wandzeit und 15 ausgeführte Bereiche.
- `fuzz-pdf/short` passed. INITED 1519, DONE 3681, Differenz 2162, 181.3 s Laufzeit.
- Controller passed, 75 Tests. Rust-Tests bestanden: Standard 279, alle Features 1136.
- Wiederverwendet: keine Bereiche. Übersprungen: keine Bereiche.
- Berichtslücken: unsafe code in crates/airust-pdf-backend/src/document.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json, unsafe code in crates/airust-pdf-backend/src/ffi.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json, unsafe code in crates/airust-pdf-backend/src/rendering/text_rasterizer.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json.
- PDF-Suchnachweis erfüllt: ja.

Diff, Quick-Bericht, Quick-Protokoll und Bereichslogs sind im Manifest erfasst.
