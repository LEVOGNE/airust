# CHATCTX1

Zweig opt/CHATCTX1, Commit `05690572b5bfbe0ccb209ec23bb4811debaa6f95`, Basis `8803fe3a1e9117061092b0f419f3d9713956ec86`.

Gezählt werden explizite Frage- und Antwortklone in der Route bei der Textausgabe und in der Kontextübergabe. Nutzbytes sind UTF-8-Bytes der Strings einschließlich JSON-Schlüssel und -Stringwerte. Zur Drahtdarstellung gerenderte Strings werden gesondert behandelt und gehören nicht zum Klonzähler. Pro Format laufen vier Anfragen; der Custom-Formatter beobachtet die Historie beider Kontextagenten. Rotprobe mit vorzeitigem Ende der Kontextverteilung.

Die vier Zahlen in Klammern sind Kopien der Frage, Kopien der Antwort, kopierte Fragebytes und kopierte Antwortbytes. Die vier Anfragen je Format (Text, Markdown, JSON) haben die Rechtswerte context aktiv und add_context wie in der jeweiligen Zelle. standard nutzt Exact, Fuzzy, TF-IDF und einen Kontextagenten. Der zweite Fall nutzt Exact und zwei Kontextagenten.

| Fall | A | A2 | B |
| --- | --- | --- | --- |
| standard 1 | 0 false true [2, 2, 16, 14] | 0 false true [2, 2, 16, 14] | 0 false true [1, 0, 8, 0] |
| standard 2 | 1 true false [0, 1, 0, 7] | 1 true false [0, 1, 0, 7] | 1 true false [0, 0, 0, 0] |
| standard 3 | 2 true true [5, 5, 40, 35] | 2 true true [5, 5, 40, 35] | 2 true true [1, 0, 8, 0] |
| standard 4 | 3 true false [0, 1, 0, 7] | 3 true false [0, 1, 0, 7] | 3 true false [0, 0, 0, 0] |
| standard 5 | 0 false true [2, 2, 16, 18] | 0 false true [2, 2, 16, 18] | 0 false true [1, 0, 8, 0] |
| standard 6 | 1 true false [0, 1, 0, 9] | 1 true false [0, 1, 0, 9] | 1 true false [0, 0, 0, 0] |
| standard 7 | 2 true true [5, 5, 40, 45] | 2 true true [5, 5, 40, 45] | 2 true true [1, 0, 8, 0] |
| standard 8 | 3 true false [0, 1, 0, 9] | 3 true false [0, 1, 0, 9] | 3 true false [0, 0, 0, 0] |
| standard 9 | 0 false true [2, 2, 16, 4] | 0 false true [2, 2, 16, 4] | 0 false true [1, 0, 8, 0] |
| standard 10 | 1 true false [0, 1, 0, 2] | 1 true false [0, 1, 0, 2] | 1 true false [0, 0, 0, 0] |
| standard 11 | 2 true true [5, 5, 40, 10] | 2 true true [5, 5, 40, 10] | 2 true true [1, 0, 8, 0] |
| standard 12 | 3 true false [0, 1, 0, 2] | 3 true false [0, 1, 0, 2] | 3 true false [0, 0, 0, 0] |
| zwei-kontextagenten 1 | 0 false true [2, 2, 16, 14] | 0 false true [2, 2, 16, 14] | 0 false true [1, 0, 8, 0] |
| zwei-kontextagenten 2 | 1 true false [0, 1, 0, 7] | 1 true false [0, 1, 0, 7] | 1 true false [0, 0, 0, 0] |
| zwei-kontextagenten 3 | 2 true true [4, 4, 32, 28] | 2 true true [4, 4, 32, 28] | 2 true true [2, 1, 16, 7] |
| zwei-kontextagenten 4 | 3 true false [0, 1, 0, 7] | 3 true false [0, 1, 0, 7] | 3 true false [0, 0, 0, 0] |
| zwei-kontextagenten 5 | 0 false true [2, 2, 16, 18] | 0 false true [2, 2, 16, 18] | 0 false true [1, 0, 8, 0] |
| zwei-kontextagenten 6 | 1 true false [0, 1, 0, 9] | 1 true false [0, 1, 0, 9] | 1 true false [0, 0, 0, 0] |
| zwei-kontextagenten 7 | 2 true true [4, 4, 32, 36] | 2 true true [4, 4, 32, 36] | 2 true true [2, 1, 16, 9] |
| zwei-kontextagenten 8 | 3 true false [0, 1, 0, 9] | 3 true false [0, 1, 0, 9] | 3 true false [0, 0, 0, 0] |
| zwei-kontextagenten 9 | 0 false true [2, 2, 16, 4] | 0 false true [2, 2, 16, 4] | 0 false true [1, 0, 8, 0] |
| zwei-kontextagenten 10 | 1 true false [0, 1, 0, 2] | 1 true false [0, 1, 0, 2] | 1 true false [0, 0, 0, 0] |
| zwei-kontextagenten 11 | 2 true true [4, 4, 32, 8] | 2 true true [4, 4, 32, 8] | 2 true true [2, 1, 16, 2] |
| zwei-kontextagenten 12 | 3 true false [0, 1, 0, 2] | 3 true false [0, 1, 0, 2] | 3 true false [0, 0, 0, 0] |

Die .out-Dateien enthalten die Antworten bzw. Daten und Zustände. A, A2 und B wurden aus eigenen Quellkopien in getrennte Zielordner gebaut. Die Zählung liefert keine Laufzeitmessung.

Quick `20261204T113347Z-366bb868` bestanden. Eigener Zielordner im jeweiligen Worktree.

Ausgeführt: fmt/default, clippy-default/default, clippy-all/default, test-default/default (277 bestanden, 0 ignoriert), test-all/default (1075 bestanden, 3 ignoriert), concurrency/short (104 bestanden, 2 ignoriert).
Übernommen: contracts/default, controller/default, pdf-backend/default.
Übersprungen: keine.
Lücken im Quick: keine.
Die Web-Tests gehören zu keiner Gruppe in scripts/run_miri.py.
