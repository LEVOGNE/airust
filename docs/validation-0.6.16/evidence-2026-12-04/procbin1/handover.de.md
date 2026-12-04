# PROCBIN1

Zweig opt/PROCBIN1, Commit `578b0a9b423dfba2f54d8f31e0640a9c6d7bc30f`, Basis `8803fe3a1e9117061092b0f419f3d9713956ec86`.

Die Aufrufe des Binärfilters und seine logischen Zeichenbesuche werden am tatsächlichen Schleifeniterator gezählt. Sechs Fälle prüfen lesbaren Unicode-Text, je ein Symbol und ein Ersatzzeichen an und über der 10-%-Grenze sowie eine leere Zeile. Verglichen werden Zählergebnis des Bots, freigegebene Paare und die Zustände aller Rohzeilen. Rotprobe mit Ablehnung bereits bei genau 10 %.

Das Paar in Klammern zählt die Aufrufe des Binärfilters und die insgesamt besuchten Unicode-Zeichen.

| Fall | A | A2 | B |
| --- | --- | --- | --- |
| standard 1 | "A? Grüße." [2, 54] | "A? Grüße." [2, 54] | "A? Grüße." [1, 27] |
| standard 2 | "A? Bbbbb🦀." [2, 60] | "A? Bbbbb🦀." [2, 60] | "A? Bbbbb🦀." [1, 30] |
| standard 3 | "A? Bbbb🦀." [1, 27] | "A? Bbbb🦀." [1, 27] | "A? Bbbb🦀." [1, 27] |
| standard 4 | "A? Bbbbb�." [2, 60] | "A? Bbbbb�." [2, 60] | "A? Bbbbb�." [1, 30] |
| standard 5 | "A? Bbbb�." [1, 27] | "A? Bbbb�." [1, 27] | "A? Bbbb�." [1, 27] |
| standard 6 | "" [1, 0] | "" [1, 0] | "" [1, 0] |

Die .out-Dateien enthalten die Antworten bzw. Daten und Zustände. A, A2 und B wurden aus eigenen Quellkopien in getrennte Zielordner gebaut. Die Zählung liefert keine Laufzeitmessung.

Quick `20261204T114411Z-2a7c2ec8` bestanden. Eigener Zielordner im jeweiligen Worktree.

Ausgeführt: fmt/default, clippy-default/default, clippy-all/default, test-default/default (277 bestanden, 0 ignoriert), test-all/default (1075 bestanden, 3 ignoriert).
Übernommen: contracts/default, controller/default, pdf-backend/default.
Übersprungen: keine.
Lücken im Quick: keine.
Die Web-Tests gehören zu keiner Gruppe in scripts/run_miri.py.
