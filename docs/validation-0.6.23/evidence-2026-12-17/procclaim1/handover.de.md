# PROCCLAIM1

Zweig `opt/PROCCLAIM1`, Commit und Basis stehen in `candidate` und `basis`.
Die Basis enthält BOTFINISH1.

## Ausgeführt

- Der Processor reserviert jede Quelle mit einem einzelnen UPDATE. Nur
  `pending` kann zu `approved` werden. Bei null Treffern erzeugt und zählt
  der Processor keine Paare. Die manuelle Route verwendet wie bisher
  `approve_raw_data`.
- Die Stücktests lassen zwei Läufe die gleiche Quelle vor dem Claim lesen.
  Geprüft werden gleiche und verschiedene Strategien, Ausgangs- und
  Endzustand, Paarinhalte und Zähler jedes Laufs. Eine manuelle Ablehnung
  zwischen Lesen und Claim bleibt erhalten.
- Der normale Einzellauf verwendet einen gewöhnlichen Satzpaar-Eintrag
  und eine binäre Ersatzzeichenquelle. JSON aus dem Basisarchiv und vom
  Kandidaten vergleicht Zähler, geordnete vollständige Rohdatenzeilen
  und alle gespeicherten freigegebenen Paare. Die SQLite-Fixture legt die
  Zeitstempel bei der Anlage identisch fest.
- Die Rotprobe entfernt nur die Bedingung `AND status = 'pending'` in einem
  getrennten Kandidatenarchiv. Sie weist die Nebenläufigkeitsregression und
  das Überschreiben des manuell abgelehnten Zustands nach.
- Das JSON-Orakel besteht auf der archivierten Basis und auf dem Kandidaten. Die Ausgabe ist bytegleich
  (696 Byte einschließlich Zeilenende, SHA-256 `7d856088bde1d037722e96d7e0431e9d7ea1e2883a40d78c0b0d931bcde2572e`).
  In der Rotprobe scheiterten genau die beiden vorgesehenen Claim-Tests
  (22 bestanden, Exit 101). Der vorhandene PROCBOT1-Fehlerfall ist im
  Quelltextvergleich bytegleich und lief in der Rotprobe unverändert grün.

- Frischer Kandidaten-Quick `20261217T034359Z-a5ea0462` auf `f27d012c0aab8720e229a10f79c640a1f2715360`, Exit 0, 652 Sekunden im Wrapper, 15 Bereiche grün. Das All-Features-Testfeld zählt 1132 bestanden, 3 ignoriert. Der Testprozess ist auf vier Threads begrenzt.
- Ausgeführt wurden `fmt/default`, `clippy-default/default`, `clippy-all/default`, `test-default/default`, `test-all/default`, `contracts/default`, `controller/default`, `pdf-backend/default`, `concurrency/short`, `fuzz-lexical/short`, `fuzz-knowledge/short`, `fuzz-memory/short`, `fuzz-mcp/short`, `fuzz-model-worker/short`, `fuzz-pdf/short`.

## Übernommen

Der frische Status enthielt keine früheren Testerfolge.

## Übersprungen

Der Quick-Bericht führt keine übersprungenen Bereiche. Separate Tiefenläufe gehörten nicht zu diesem Kandidatenlauf.

## Lücken

- unsafe code in crates/airust-pdf-backend/src/document.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json
- unsafe code in crates/airust-pdf-backend/src/ffi.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json
- unsafe code in crates/airust-pdf-backend/src/rendering/text_rasterizer.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json

Die Konkurrenztests halten beide Läufe nach dem Lesen derselben Seite an.
Sie prüfen die Auswahl und Persistenz über den echten Processorpfad,
ohne einen HTTP-Server zu starten.

Im ersten Kandidaten-Quick `20261217T031506Z-0ab4174f` (Exit 1) wurde der lexikalische Fuzzer wegen der Maschinenlast ab 04:26 bis 04:33
angehalten, noch vor `INITED`. Die Unterbrechung zählt zur Wanduhrzeit
des Fuzzers. Der Logvergleich weist deshalb nur Korpuswiedergabe nach.
libFuzzer schrieb beim Wiederanlauf eine `slow-unit` mit gemeldeten 407 s.
Die protokollierte Pause von 04:26:13 bis 04:33:00 dauerte ebenfalls
407 s. Bericht, Log und Artefakt des ersten Quicks liegen in
`quick-vorlauf-state`. Der Wiederholungslauf startete ohne Status und
ohne Korpus aus dem ersten Lauf. Nur der Cargo-Baucache wurde übernommen.
Im Wiederholungslauf meldet `fuzz-lexical/short` 974 Einheiten bei
`INITED` und 3.050 bei `DONE`. Nach der Initialisierung wurden 2.076
Einheiten ausgeführt, ohne `slow-unit`-Artefakt.

`fuzz-pdf-short` endete nach der Korpuswiedergabe. INITED und DONE meldeten beide 1519 Einheiten.
