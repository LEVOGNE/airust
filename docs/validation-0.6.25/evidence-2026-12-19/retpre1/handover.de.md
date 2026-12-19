# RETPRE1 – Übergabe

**Kandidat `dbb07169f62d1ec609b448fa4a96ed38777f2422` auf `6075e96`.**

Bei `Exhausted` bleibt der Store unverändert, statt teilweise zu löschen.

Je gewählter ID kommt vor den Löschungen ein Lookup im Revisionskopf-Baum mit Prüfung des Deleted-Flags hinzu. Der Änderungsgrund wird einmal validiert. Eine geprüfte Addition testet den Platz für die ganze Serie. Kein Laufzeitvergleich.

## Ausgeführt

- Exhausted bei `u64::MAX - 1` lässt den Snapshot bytegleich. Bei `u64::MAX - 2` gelingt die gesamte Serie.
- Die Rotprobe ohne Vorprüfung lässt den Exhausted-Test mit Exit 101 scheitern.
- Das gemischte Orakel (Alter, Kapazität, Pin und Supersession) erzeugt auf Basis und Kandidat denselben Snapshot.
- Der neue Exhausted-Test lief mit den Flags der Miri-Gruppe `memory` und bestand.
- Frischer Kandidaten-Quick `20261219T064714Z-75a79a06`, Exit 0, 1266 s, 15 Bereiche. Alle drei neuen Tests im All-Features-Log bestanden.

## Übernommen und Grenzen

0 frühere Ergebnisse angerechnet. Die Miri-Prüfung umfasst den gezielten Exhausted-Test.

- unsafe code in crates/airust-pdf-backend/src/document.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json
- unsafe code in crates/airust-pdf-backend/src/ffi.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json
- unsafe code in crates/airust-pdf-backend/src/rendering/text_rasterizer.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json

Die Host-Prüfung erlaubte den Quick-Start. Der Rusterpret-Messtreiber startete um 08:06:35 Uhr während der Quick-Endphase. Der Quick endete um 08:08:19 Uhr. Ob ein Benchmark-Kind schon vor diesem Ende lief, ist nicht belegt. Der Doctest wartet auf ein freies Fenster.

Diffs, Prüfprotokolle, Quick-Bericht und die beiden Orakel-Snapshots sind im Manifest erfasst.
