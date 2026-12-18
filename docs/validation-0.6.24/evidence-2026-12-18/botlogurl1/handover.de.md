# BOTLOGURL1 – Übergabe

**Kandidat `a5b6dbf3f8e4897ffb2a621ee952da571235201a` auf `b3973d6b16ade92058fe1fa47e8c7206d04f4ac9`.**

Wer stderr liest, sieht bei fehlgeschlagenen Seitenabrufen im Links-Modus weiterhin den Fehlerkontext, kann anhand der Meldung aber nicht mehr erkennen, welche Seite fehlschlug.

Die Meldung verwendet den vorhandenen Klassifizierer und verwirft Schreibfehler von stderr. Der Test startet einen Kindprozess mit einem lokalen Fixture, prüft die exakte Meldung und belegt, dass die folgende Seite gespeichert wurde.

## Ausgeführt

- Einzeltest auf dem Kandidaten bestanden. Rotprobe mit der alten Ausgabe im getrennten Archiv des Kandidaten ergab Exit 101. Die Zusicherung für die URL schlug an.
- Frischer Kandidaten-Quick `20261218T152801Z-f3d41438`, Exit 0, 1239 s, 15 Bereiche. Der neue Test steht als bestanden im All-Features-Log.

| Fuzz-Bereich | INITED | DONE | Ausführungen danach |
|---|---:|---:|---:|
| fuzz-lexical/short | 974 | 2715 | 1741 |
| fuzz-knowledge/short | 7 | 8011 | 8004 |
| fuzz-memory/short | 2 | 63950 | 63948 |
| fuzz-mcp/short | 5 | 3536 | 3531 |
| fuzz-model-worker/short | 2 | 1843785 | 1843783 |
| fuzz-pdf/short | 1519 | 3755 | 2236 |

## Übernommen

0 frühere Ergebnisse angerechnet.

## Übersprungen

Der Quick meldet keine übersprungenen Bereiche.
- Der Kindprozess prüft den Betrieb mit erfasstem stderr. Der Zweig für fehlgeschlagene Schreibvorgänge ist am Code geprüft.

## Lücken

- unsafe code in crates/airust-pdf-backend/src/document.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json
- unsafe code in crates/airust-pdf-backend/src/ffi.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json
- unsafe code in crates/airust-pdf-backend/src/rendering/text_rasterizer.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json

Das Manifest enthält den Kandidaten-Diff, die Rotprobe, die Protokolle und den Quick-Bericht. Hostpfade in den Rohlogs vor einer Veröffentlichung ersetzen.
