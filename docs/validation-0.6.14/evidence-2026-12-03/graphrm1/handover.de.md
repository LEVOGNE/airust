# GRAPHRM1

Zweig `opt/GRAPHRM1`, Commit `e8165f1585d9d8e2c304ed75eded4b136d8b4bfe` auf `8da1818`.

Beim Löschen werden die Relations-IDs direkt an den aus- und eingehenden Kanten entfernt. Selbstkanten werden beim zweiten Durchgang ausgelassen. Die Graphstruktur wird danach geändert.

Allokationen / angeforderte Bytes / Spitze in Bytes / Iterationsschritte. Der Schrittzähler umfasst beide Adjazenzlisten einschließlich Selbstkanten sowie auf A und A2 die zusätzliche Iteration über die fertig sortierte Kantenmenge. Bei 256 Kanten sind 64 davon Schleifen.

| Fall | A | A2 | B |
|---|---:|---:|---:|
| 0 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| 1 | 2 / 72 / 72 / 3 | 2 / 72 / 72 / 3 | 0 / 0 / 0 / 2 |
| 4 | 3 / 104 / 88 / 9 | 3 / 104 / 88 / 9 | 0 / 0 / 0 / 5 |
| 256 | 33 / 5768 / 3736 / 576 | 33 / 5768 / 3736 / 576 | 0 / 0 / 0 / 320 |

A und A2 wurden aus getrennten Archiven in eigenen Zielordnern gebaut. Alle Ausgaben und gespeicherten Fehler stimmen byteweise in A, A2 und B überein.

Die Mutation lässt sämtliche eingehenden Kanten aus. Der Test findet drei Relations-IDs anstelle der einen unbeteiligten Relation.

Der neue Test besteht auf der Basis und nach Rücknahme. Der Diff der wiederhergestellten Quellen zum Kandidaten ist leer. Die Testdatei ist in keiner Miri-Gruppe enthalten.

Basis: 12 Tests der betroffenen Datei bestanden.
Kandidat nach Rücknahme: 12 Tests der betroffenen Datei bestanden.

Quick `20261204T001246Z-3242bdf0` wurde während test-all wegen des Beginns der Tiefenläufe abgebrochen. Der Lauf ist unvollständig.

Quick --candidate `20261204T022642Z-6dbfc2c5` bestanden.

Ausgeführt: test-all/default.
Übernommen: fmt/default, clippy-default/default, clippy-all/default, test-default/default, contracts/default, controller/default, pdf-backend/default.
