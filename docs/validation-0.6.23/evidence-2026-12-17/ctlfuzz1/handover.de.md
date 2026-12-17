# CTLFUZZ1

Zweig `opt/CTLFUZZ1`, Commit und Basis stehen in `candidate` und
`basis`. Die Basis enthält die BOTSTOP1-Nachbesserung.

## Ausgeführt

- JSON-Bericht und Textausgabe melden die kumulativen Zähler bei
  `INITED` und `DONE`, ihre Differenz und die bisherige Bruttolaufzeit.
  Die Differenz zählt Ausführungen nach der Initialisierung. Ob der
  Fuzzer dabei eine neue Eingabe dauerhaft ins Korpus übernimmt, spielt
  dafür keine Rolle.
- Bei gleicher Zählerzahl erscheint `corpus replay only, search budget not met`
  mit Ziel und Konfiguration in `gaps`. Der Bereich und der Gesamtbericht
  bleiben bestanden. Bei einem fehlenden oder widersprüchlichen Marker
  ist die Suche unbekannt. Artefakt und fehlerhafter Exit bleiben rot.
- Rotprobe mit den neuen Tests auf dem unveränderten Controller.
  Die drei neuen Berichtserwartungen scheiterten. Der Kontrolltest
  für Artefakt und fehlerhaften Exit bestand bereits auf der Basis.
  Auf dem Kandidaten bestanden alle 69 Controller-Tests und die
  Konsistenzprüfung des Testplans mit 40 Konfigurationen.
- Rotprobe und Controller-Test liefen vor der Umstellung der Basis
  auf die BOTSTOP1-Nachbesserung. Die Controller- und Testdateien
  sind in den beiden geprüften Fassungen bytegleich. Die nachgezogene
  Rust-Korrektur berührt beide Dateien nicht.
- Die Ladezeittabelle und zwei Entwürfe für Schritt 2 stehen in
  `STUFE2.md`. Die Schätzgrenzen verwenden den vorhandenen frischen
  Quick und die ganzzahlig gerundeten Zähler von libFuzzer.

## Marker-Nachbesserung

`17ccf34` folgt auf `13e987b`. Nur genau ein `INITED` und ein
anschließendes `DONE` mit mindestens genauso vielen Ausführungen
liefern einen Suchbeleg. Bei fehlenden, doppelten, vertauschten
oder sinkenden Zählern sind alle drei Werte leer. `gaps` benennt
den jeweiligen Grund. Ein fehlgeschlagener Bereich mit gleichen
Zählern bleibt rot und bekommt keinen zusätzlichen Replay-Eintrag.

Die vorhandene Erwartung für fehlendes `DONE` wurde an diese
Vorgabe angepasst. Zuvor blieb der isolierte `INITED`-Zähler
im Bericht, jetzt wird das unvollständige Paar vollständig
verworfen. Textausgabe, Status und Testplan kennzeichnen die
bisherigen Sekunden als gesamte Fuzzer-Laufzeit mit Korpusladen.
Budgets, Korpora und Fuzz-Aufrufe blieben gleich.

Die erneute Rotprobe verwendet den unveränderten Controller
von `13e987b` und die neuen Tests. Der ursprünglich wartende
Quick wurde vor dem Start zurückgezogen. Der neue Wrapper wartet
bis der <neighbour project>-Messtreiber und sichtbare Benchmark-Kinder
zwei Minuten lang nicht mehr auftauchen.

Die Marker-Rotprobe scheiterte auf dem unveränderten Controller in
acht von zehn Tests, Exit 1. Alle 75 Controller-Tests und der
Planabgleich für 40 Konfigurationen bestanden auf dem Kandidaten,
je Exit 0. Die Befehle und Rohlogs liegen in `marker-rot.log`,
`marker-controller.log` und `marker-plan.log`.

- Frischer Kandidaten-Quick `20261217T074325Z-12c72b42` auf `17ccf346f9bfb3948d38b49885428914dd1772a2`, Exit 0, 1264 Sekunden im Wrapper, 15 Bereiche grün. Das All-Features-Testfeld zählt 1136 bestanden, 4 ignoriert. Der Testprozess ist auf vier Threads begrenzt.
- Ausgeführt wurden `fmt/default`, `clippy-default/default`, `clippy-all/default`, `test-default/default`, `test-all/default`, `contracts/default`, `controller/default`, `pdf-backend/default`, `concurrency/short`, `fuzz-lexical/short`, `fuzz-knowledge/short`, `fuzz-memory/short`, `fuzz-mcp/short`, `fuzz-model-worker/short`, `fuzz-pdf/short`.

## Übernommen

Der frische Status enthielt keine früheren Testerfolge.

## Übersprungen

Der Quick-Bericht führt keine übersprungenen Bereiche. Separate Tiefenläufe gehörten nicht zu diesem Kandidatenlauf.

## Lücken

- fuzz-pdf/short (pdf): corpus replay only, search budget not met
- unsafe code in crates/airust-pdf-backend/src/document.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json
- unsafe code in crates/airust-pdf-backend/src/ffi.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json
- unsafe code in crates/airust-pdf-backend/src/rendering/text_rasterizer.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json

Der PDF-Kurzlauf spielte 1.519 Einheiten ab und suchte nicht.
Das sind die identischen INITED- und DONE-Zähler im echten Lauf.
Sein Ergebnis blieb bestanden. Die Fuzzer-Laufzeit betrug 112,1 s
einschließlich Korpusladen, die Bereichsdauer mit Bau 331,3 s.
Die fünf anderen Fuzz-Bereiche führten nach INITED weitere Einheiten
aus. Die drei bekannten Backend-Hinweise aus PDFMIRI1 bleiben sichtbar.

Der Kandidat lief von 08:43:25 bis 09:04:29 CET ohne sichtbaren
Messtreiber oder Benchmark-Kind in der beobachteten Zeit ab
08:44:28. Während des Quick stieg die Minutenlast. Um 08:57:41
lag sie bei 25,68, und ein separater <neighbour project>-Programmtest wurde
beobachtet. Wir haben keinen Prozess angehalten. Die Laufzeit ist
daher keine Vergleichsmessung. Tiefenläufe und Änderungen am Korpus
gehören nicht zu diesem Auftrag.
