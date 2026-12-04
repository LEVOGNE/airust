# SPANVAL1

Zweig `opt/SPANVAL1`, Commit `22c76cea0239c21a6caca4f4cd4dc91071343e5b` auf `8da1818`.

Beide Endpunkte nutzen denselben Zeileniterator. Die öffentliche Einzelpositionsprüfung und die Spannenprüfung verwenden dieselbe Spaltenprüfung.

Erfolgreich vom Split-Iterator gelieferte Zeilen. Der erfolglose Abruf hinter der letzten Zeile zählt keine weitere Zeile. Die Testquelle enthält 512 CRLF-Zeilen und eine leere Schlusszeile.

| Fall | A | A2 | B |
|---|---:|---:|---:|
| same | 1024 | 1024 | 512 |
| multi | 768 | 768 | 512 |
| final | 1025 | 1025 | 513 |
| bad-start | 256 | 256 | 256 |
| bad-end | 768 | 768 | 512 |
| past | 769 | 769 | 513 |

A und A2 wurden aus getrennten Archiven in eigenen Zielordnern gebaut. Alle Ausgaben und gespeicherten Fehler stimmen byteweise in A, A2 und B überein.

Die Mutation überspringt die erste Spaltenprüfung. Der Test akzeptiert dann fälschlich ein ungültiges Startbyte.

Der neue Test besteht auf der Basis und nach Rücknahme. Der Diff der wiederhergestellten Quellen zum Kandidaten ist leer. Die Testdatei ist in keiner Miri-Gruppe enthalten.

Basis: 17 Tests der betroffenen Datei bestanden.
Kandidat nach Rücknahme: 17 Tests der betroffenen Datei bestanden.

Quick --candidate `20261204T023038Z-bdc48e53` bestanden.

Ausgeführt: fmt/default, clippy-default/default, clippy-all/default, test-default/default, test-all/default.
Übernommen: contracts/default, controller/default, pdf-backend/default.
