# QGMETRICS1

Zweig `opt/QGMETRICS1`, Commit `db1c79d3596c427d169410279fb2786805452efa` auf `8da1818`.

Die öffentliche Slice-Funktion und EvaluationRun nutzen einen Iterator über geliehene QueryMetrics. Die Additionen folgen der Eingabereihenfolge. Gemischte Konfigurationen werden vor doppelten Fall-IDs gemeldet.

Allokationen / angeforderte Bytes / Spitze in Bytes. Verglichen werden das gesamte serialisierte Ergebnis, der Fingerabdruck, alle vier Mittelwerte als Bitmuster sowie Typ und Text bei Fehlern.

| Fall | A | A2 | B |
|---|---:|---:|---:|
| empty | 2 / 13 / 13 | 2 / 13 / 13 | 2 / 13 / 13 |
| one | 5 / 2416 / 2320 | 5 / 2416 / 2320 | 4 / 2320 / 2320 |
| many | 1153 / 448522 / 352522 | 1153 / 448522 / 352522 | 1152 / 352522 / 352522 |
| duplicate | 6 / 2611 / 2323 | 6 / 2611 / 2323 | 5 / 2323 / 2323 |
| mixed | 3 / 301 / 301 | 3 / 301 / 301 | 2 / 13 / 13 |

A und A2 wurden aus getrennten Archiven in eigenen Zielordnern gebaut. Alle Ausgaben und gespeicherten Fehler stimmen byteweise in A, A2 und B überein.

Die Mutation kehrt die Eingabereihenfolge der Summierung um. Der neue Test erkennt die Änderung am Bitmuster des mittleren Kehrwerts des Rangs.

Der neue Test besteht auf der Basis und nach Rücknahme. Der Diff der wiederhergestellten Quellen zum Kandidaten ist leer. Die Testdatei ist in keiner Miri-Gruppe enthalten.

Basis: 8 Tests der betroffenen Datei bestanden.
Kandidat nach Rücknahme: 8 Tests der betroffenen Datei bestanden.

Quick --candidate `20261204T024111Z-9e965152` bestanden.

Ausgeführt: fmt/default, clippy-default/default, clippy-all/default, test-default/default, test-all/default.
Übernommen: contracts/default, controller/default, pdf-backend/default.
