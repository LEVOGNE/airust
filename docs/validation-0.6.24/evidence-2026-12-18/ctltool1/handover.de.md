# CTLTOOL1 – Übergabe

**Kandidat `1d3ec34e7dfd0eaba4add54cc72e1fc3a7865d72` auf `ee6efe078cc448d43454ff4babb294bf8f49920e` (Kopf von `work-0.6.23` beim Abzweigen).**
BOTERRMSG1 war beim Abzweigen noch separat übergeben. Die Änderungen betreffen verschiedene Dateien.

Jeder Ausführungs-Workspace hat einen eigenen Probe-Cache. Status, Fingerprint und Fuzz-Sysroot beziehen Rust-Werkzeugdaten aus diesem Workspace. Quick nutzt den Arbeitsbaum der Ausführung, ebenso ein ausdrücklich mit `--in-place` gestartetes Profil. Fehlende Git-Belege für die beobachtenden Identitätsfelder erscheinen als unbekannt. Für Zielauflösung, Worktree-Anlage und die Sauberkeitsprüfung des Kandidaten bleiben Git-Fehler blockierend.

Bei gleichem Controller-Digest erzeugen identische Werkzeugwerte am alten und neuen Probeort denselben Fingerprint. Beim Versionswechsel invalidiert der geänderte Controller-Digest weiterhin alte Belege nach der bestehenden Regel. CTLEST1 ändert die Planungsschätzung für `fuzz-pdf/short` auf 450 s. Fuzz-Budget 180 s und äußeres Limit 2.400 s bleiben gleich.

## Ausgeführt

- Rotprobe Probeort: Rust-Werte wieder am Aufrufort ermittelt. Der isolierte Test scheitert an Werkzeugwerten, Fingerprint und Probeort, Exit 1.
- Rotprobe OSError: Die optionalen Git-Proben lassen den Fehler wieder durch. Der Berichtstest endet mit dem erwarteten `FileNotFoundError`, Exit 1.
- Frischer Kandidaten-Quick `20261218T143655Z-387ec943`, Exit 0, 1247 s, 15 Bereiche.
- Controller 80 Tests grün. Planabgleich für 40 Konfigurationen grün.
- Die äußere Sitzungsabfrage meldete Exit 1. Das Wrapper-Log enthält den direkt nach dem Controller-Aufruf erfassten Exit 0. Der Quick-Bericht für den Kandidaten bestätigt `overall: passed`, ohne Abbruch.

| Fuzz-Bereich | INITED | DONE | Ausführungen danach |
|---|---:|---:|---:|
| fuzz-lexical/short | 974 | 3334 | 2360 |
| fuzz-knowledge/short | 7 | 9551 | 9544 |
| fuzz-memory/short | 2 | 60668 | 60666 |
| fuzz-mcp/short | 5 | 3731 | 3726 |
| fuzz-model-worker/short | 2 | 1835765 | 1835763 |
| fuzz-pdf/short | 1519 | 3674 | 2155 |

## Übernommen

0 frühere Ergebnisse angerechnet.

## Übersprungen

Der Quick meldet keine übersprungenen Bereiche.
- Vertiefte Profile und ein echter Darwin-Lauf lagen außerhalb dieses Nachweises.

## Lücken

Der Host-Triple stammt weiterhin aus dem Plan oder aus dessen Ladeumgebung. Die Werkzeugabfrage bildet Cargo-Overrides und lokale Cargo-Konfiguration nur soweit ab, wie diese die abgefragte Version ändern. Die Tests simulieren getrennte Rust-Werkzeuge und prüfen den Sysroot-Probeort.

- unsafe code in crates/airust-pdf-backend/src/document.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json
- unsafe code in crates/airust-pdf-backend/src/ffi.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json
- unsafe code in crates/airust-pdf-backend/src/rendering/text_rasterizer.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json

Das Manifest enthält den Kandidaten-Diff, die Rot-Diffs und ihre Quellen-Prüfsummen, die Protokolle und den unveränderten Quick-Bericht. Hostpfade in den Rohlogs vor einer Veröffentlichung ersetzen.
