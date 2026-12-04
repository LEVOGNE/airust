# EXCERPTBOUND1

Zweig `opt/EXCERPTBOUND1`, Commit `621899b51294927dfd2a0e949b8b5924b8fa3a92` auf `8da1818`.

Der früheste Start stammt aus dem ersten enthaltenen Treffer der zuvor nach Start sortierten Liste. Die übrigen Treffer liefern das größte Ende, auch wenn eine spätere Spanne in einer früheren liegt.

Allokationen / angeforderte Bytes / Spitze in Bytes. Der Vergleich umfasst Text, Grund, absolute Spanne, jedes Highlight und das Kürzungsflag. Der Fehlerfall enthält eine ungültige Phrasengrenze.

| Fall | A | A2 | B |
|---|---:|---:|---:|
| ordinary | 690 / 327272 / 126078 | 690 / 327272 / 126078 | 685 / 326280 / 126078 |
| full | 725 / 348832 / 126078 | 725 / 348832 / 126078 | 717 / 340672 / 126078 |
| leading | 686 / 324192 / 126078 | 686 / 324192 / 126078 | 681 / 323200 / 126078 |
| paragraph | 692 / 327290 / 126078 | 692 / 327290 / 126078 | 687 / 326298 / 126078 |
| no-match | 620 / 251239 / 126055 | 620 / 251239 / 126055 | 620 / 251239 / 126055 |
| invalid | 629 / 283902 / 126078 | 629 / 283902 / 126078 | 629 / 283902 / 126078 |
| empty | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |

A und A2 wurden aus getrennten Archiven in eigenen Zielordnern gebaut. Alle Ausgaben und gespeicherten Fehler stimmen byteweise in A, A2 und B überein.

Die Mutation verwendet das zuletzt besuchte Ende. Zwei innere Termtreffer kürzen die größere Phrase, der Vergleich des gewählten Textes schlägt fehl.

Der neue Test besteht auf der Basis und nach Rücknahme. Der Diff der wiederhergestellten Quellen zum Kandidaten ist leer. Die Testdatei ist in keiner Miri-Gruppe enthalten.

Basis: 21 Tests der betroffenen Datei bestanden.
Kandidat nach Rücknahme: 21 Tests der betroffenen Datei bestanden.

Quick --candidate `20261204T023508Z-73c5289f` bestanden.

Ausgeführt: fmt/default, clippy-default/default, clippy-all/default, test-default/default, test-all/default, fuzz-lexical/short.
Übernommen: contracts/default, controller/default, pdf-backend/default.
