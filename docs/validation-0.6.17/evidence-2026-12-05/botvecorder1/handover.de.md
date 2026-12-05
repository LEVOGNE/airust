# BOTVECORDER1

Zweig opt/BOTVECORDER1, Commit 8e6d371b34076acc8c21885b4efd4b1c35a21909, Basis 639a78c0261c807710bc7e3c558f0e204b77d89a. Umgesetzt, gezählt und geprüft vom Chef-Entwickler am 2026-12-05 (der Analyse-Agent stand ohne Guthaben).

`VectorDB::rebuild_all` fügte die Terme jedes Dokuments in der Reihenfolge einer `HashMap` mit Zufallsschlüssel ein; zwei Neuaufbauten derselben Daten speicherten dieselben Zeilen (Quelle, Term, Score) unter verschiedenen Zeilen-IDs. `compute_tf` sammelt die Termhäufigkeiten jetzt in einer `BTreeMap`, die Zeilen eines Dokuments erscheinen in Termreihenfolge. Werte, Suchergebnisse und die eine Transaktion bleiben gleich.

Zählung mit DHAT um einen vollständigen Neuaufbau auf In-Memory-SQLite, Zahlen als Allokationen / angeforderte Bytes / Spitzenheap in Bytes. A und A2 aus getrennten Archiven der Basis mit eigenem Zielordner, B aus dem Kandidaten. A und A2 zählen gleich; die Ausgaben (Ergebnis und sortierte Zeilen mit Score-Bits, Anzahl, höchste ID) sind in A, A2 und B gleich. Fälle: leer, ein Dokument ohne Terme, ein Dokument, 64 Dokumente mit zwei wiederholten Termen (repeat), 64 Dokumente mit je vier eindeutigen Termen (unique, 256 Terme), 64 Dokumente mit je 64 Termen (wide).

| Fall | A | A2 | B |
| --- | ---: | ---: | ---: |
| empty | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| no_terms | 5 / 668 / 667 | 5 / 668 / 667 | 5 / 668 / 667 |
| one | 22 / 1577 / 1318 | 22 / 1577 / 1318 | 22 / 1797 / 1538 |
| repeat | 1169 / 70324 / 28802 | 1169 / 70324 / 28802 | 1169 / 84404 / 29022 |
| unique | 1369 / 139932 / 57660 | 1369 / 139932 / 57660 | 1305 / 136092 / 57600 |
| wide | 13409 / 1909724 / 652614 | 13409 / 1909724 / 652614 | 13665 / 1613020 / 650064 |

Zwei Fälle werden teurer: Bei Dokumenten mit nur einem oder zwei verschiedenen Termen kostet der erste Baumknoten 220 Bytes mehr je Dokument als die kleine Hash-Tabelle (one und repeat: Spitze +220 Bytes, repeat angefordert +14.080 Bytes für 64 Dokumente). Ab einigen Termen je Dokument ist die `BTreeMap` billiger (wide: 1.909.724 → 1.613.020 Bytes angefordert, Spitze 652.614 → 650.064). Für diesen Punkt war vor der Zählung festgelegt, dass eine Verschlechterung nicht automatisch schließt, sondern zwischen Reproduzierbarkeit und Kosten entschieden wird. Entscheidung: aufgenommen, weil die Spitze höchstens um 220 Bytes steigt und reale Frage-Antwort-Paare mehr als zwei Terme haben.

Basis-Orakel: der bestehende Test `rebuilt_scores_and_rank_order_match_for_repeated_and_unique_terms` besteht in A, A2 und B. Neuer Test `rebuilds_store_the_same_rows_under_the_same_ids`: zwei Datenbanken aus denselben Daten speichern dieselben Zeilen unter denselben IDs, die Terme einer Quelle sind aufsteigend. Rotprobe (zurück zur `HashMap`): der neue Test scheitert mit verschiedener Zeilenfolge, nach Rücknahme kein Quelldiff und Einzeltest grün. Keine Zeitmessung. Die Web-Tests liegen außerhalb der Miri-Gruppen.
