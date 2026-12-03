# KBSAVE1

Lokaler Zweig `opt/KBSAVE1`, Commit `5929eb6dc87568ace32a83b0a8288e862065004b` auf `f95a6c00b74660b69527e3b453f6900cd9ecf0f5`. Der bestehende atomare Dateischreiber übernimmt die Pretty-JSON-Ausgabe über einen BufWriter. Validierung läuft vor dem Öffnen des Ziels. Flush, Rechteübernahme und Dateisynchronisierung liegen vor der Veröffentlichung. Schreibfehler behalten ihren I/O-Fehlertyp. Der exklusive PDF-Weg und der überschreibende Weg von pdf2kb verwenden denselben Schreiber mit ihrer bisherigen Veröffentlichungspolitik.

| Weg mit 2.048 Beispielen | Zusätzlicher Spitzenheap A = A2 | B | Allokationen A → B | Schreibaufrufe der temporären Datei A → B | Dateimodus |
|---|---:|---:|---:|---:|---|
| Bestehende Wissensdatei ersetzen | 2.097.457 B | 8.441 B | 20 → 6 | 1 → 137 | 0640 |
| Neue PDF-Wissensdatei exklusiv anlegen | 2.097.368 B | 8.352 B | 19 → 5 | 1 → 137 | 0600 |

Alle sechs frisch gestarteten Zählprogramme schrieben 1.103.702 Byte mit SHA-256 `549727410aa4c31a8d58867cf46faa297f602349ad5cfa259f0fde9f02bc76c0`. Der Bytevergleich gegen die bisherige Pretty-Serialisierung erfolgt nach Ende von DHAT. Der Spitzenbedarf schließt die vorher angelegten Trainingsdaten aus. strace zählt tatsächliche Schreib-Systemaufrufe auf die temporäre Datei. Ein Geschwindigkeitsgewinn wurde nicht geprüft.

Der öffentliche Regressionstest ist auf Basis und Kandidat grün. Er umfasst leere und gefüllte Bestände, Unicode, JSON-Ausgaben, exklusive Neuanlage, vorhandenes Ziel und ungültiges Gewicht vor Dateizugriff. Eine Gegenprobe mit kompakter JSON-Ausgabe scheitert im eigenen Build am Bytevergleich. Ein im Kandidatentest erzwungener Flushfehler nach Datenübergabe an die temporäre Datei ergibt StorageFull. Alte Zielbytes und Verzeichnisinhalt bleiben erhalten.

Quick `20261203T013939Z-9816abcb` ist grün. Fünf Bereiche liefen frisch, darunter beide Clippy-Konfigurationen. Verträge, Steuerung und PDF-Backend stammen aus dem Vorlauf `20261203T012834Z-6b49ce0a`. Dort meldete Clippy einen ungenutzten Dateihelfer im Standard-Testbau. Der abgelieferte Commit schränkt dessen Übersetzung auf seine Aufrufer ein. Standardtests 273 bestanden, alle Features 1.021 bestanden und drei regulär ignoriert. Keine ausgelassenen Bereiche oder Lücken im Quick. Eigene Cargo-Ziele, nice 19, vier Baujobs. Rohdaten liegen in count/, weitere Prüfprotokolle neben dieser Datei.
- Zusätzlicher Lauf fuzz-knowledge/short (20261203T020434Z-ce002e24) mit 663 Ausführungen. Im Budget kein Artefakt.
- Zusätzlicher Lauf fuzz-pdf/short (20261203T020607Z-820135d0) mit 1519 Ausführungen. Im Budget kein Artefakt.
