# BOTFINISH1

Zweig `opt/BOTFINISH1`, Commit `5f4bdfffd3f4601c638f8a6d006132f0e79cc33b`,
Basis `f46a51386d3de4bd0f606e07e76422c30d7e82ea`.

## Ausgeführt

- Rotprobe mit dem unveränderten Scheduler und DB-Code der Basis. Nur das
  neue Testmodul wurde ins getrennte Archiv übernommen. Der Subprozesstest
  fand keine Abschlussdiagnosen. Der Test für eine fehlende Zeile bekam
  fälschlich Erfolg. Ergebnis 1 bestanden, 2 fehlgeschlagen, Exit 101.
- Der Test am Kandidaten lehnt das UPDATE per SQLite-Trigger nach realer
  Processor-Arbeit und im Fehlerzweig ab. Er erfasst stderr aus demselben
  Testbinärprogramm als Kindprozess, prüft die exakten Diagnosen und die
  unveränderten Zeilen. Nach Aufhebung der Trigger werden neue Läufe regulär
  abgeschlossen. Der Fall mit null betroffenen Zeilen ist separat geprüft.
- Der alte Scheduler konnte beim fehlerhaften Abschluss weiterhin einen
  API-Erfolg für Start melden und einen dauerhaft auf `running` stehenden
  Lauf hinterlassen. Das HTTP-Verhalten und der gespeicherte Laufzustand
  bleiben gleich. stderr meldet den fehlgeschlagenen Abschluss jetzt einmal
  mit Bot-ID, Lauf-ID, beabsichtigtem Status und SQL-Fehlerklasse oder
  Zeilenanzahl. Statische Texte des ursprünglichen Lauffehlers bleiben
  erhalten. Bei dynamischen Fehlern wird die Fehlerstelle ausgegeben.
  Dynamische Details können URLs, Inhalte oder Geheimnisse enthalten und
  werden ausgelassen. Der gespeicherte Lauffehler normal abgeschlossener
  Fehlerläufe bleibt unverändert.
- Maschinenzeit der Rotprobe. Vorprüfung und Start 03:04:46, neuer
  Rusterpret-Benchmark kurz danach (geschätzt 03:04:47, erstmals um 03:05:22
  beobachtet). Eigene Prozessgruppe ab 03:05:34 pausiert, spätestens nach
  48 Sekunden ab Start. In den Kontrollen von 03:10:45 bis 03:13:16 war
  kein Benchmark mehr sichtbar. Fortsetzung 03:13:26. Die sekundengenaue
  Benchmark-Startzeit ist aus der Prozesslaufzeit geschätzt.
- Der erste Quick auf `de40cc5` wurde für eine Nachbesserung bewusst
  unterbrochen (`20261217T021402Z-01724b87`, Exit 1, Bericht fehlgeschlagen,
  `fuzz-lexical/short` unvollständig). Der endgültige Quick hat einen
  frischen Statusordner und nutzt nur den vorhandenen Cargo-Baucache.
- Zweite Rotprobe auf dem endgültigen Stand. Mit `eprintln!` an Stelle
  des fehlertoleranten Schreibens scheitert der Unix-Subprozesstest für eine
  geschlossene stderr-Pipe (1 Fehlschlag, Exit 101). Mit der Fehlerbehandlung
  wird die Laufsperre auch bei fehlgeschlagenem Schreiben der Diagnose frei.

- Frischer Kandidaten-Quick `20261217T022426Z-453ddf82` auf `5f4bdfffd3f4601c638f8a6d006132f0e79cc33b`, Exit 0, 1280 Sekunden im Wrapper, 15 Bereiche grün. Das All-Features-Testfeld zählt 1129 bestanden, 3 ignoriert.
- Ausgeführt wurden `fmt/default`, `clippy-default/default`, `clippy-all/default`, `test-default/default`, `test-all/default`, `contracts/default`, `controller/default`, `pdf-backend/default`, `concurrency/short`, `fuzz-lexical/short`, `fuzz-knowledge/short`, `fuzz-memory/short`, `fuzz-mcp/short`, `fuzz-model-worker/short`, `fuzz-pdf/short`.

## Übernommen

Der frische Status enthielt keine früheren Testerfolge.

## Übersprungen

Der Quick-Bericht führt keine übersprungenen Bereiche. Separate Tiefenläufe gehörten nicht zu diesem Kandidatenlauf.

## Lücken

- unsafe code in crates/airust-pdf-backend/src/document.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json
- unsafe code in crates/airust-pdf-backend/src/ffi.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json
- unsafe code in crates/airust-pdf-backend/src/rendering/text_rasterizer.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json

Die simulierten Abschlussfehler stammen aus SQLite-Triggern. Ein reales
volles Dateisystem und eine externe SQLite-Schreibsperre wurden für diesen
Nachweis nicht erzeugt.

Die drei Miri-Pfade des PDF-Backends sind die schon in PDFMIRI1
eingeordneten Meldungen. Im PDF-Kurzlauf dauerte die Korpusinitialisierung
98 Sekunden und verbrauchte das Suchbudget. Der Fuzzer meldete 1.519
ausgeführte Einheiten und null neu hinzugefügte Einheiten.
