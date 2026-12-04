# BOTIDF1

Zweig opt/BOTIDF1, Commit 0a4cec4ef03a70a711f2909c1520404302316f47, Basis c1fd6e3f33156cdf4216519a6100883d51a05341.

Die vorhandene Dokumentfrequenztabelle wird mit derselben Gleitkommaformel an Ort und Stelle in inverse Dokumentfrequenzen umgerechnet. Referenzvergleich über sämtliche gespeicherten Score-Bits sowie Treffer, Reihenfolge und Score-Bits mehrerer Suchanfragen. Der bestehende Trigger-Test prüft den Rollback des gesamten Vektorbestands. DHAT umfasst den vollständigen Neuaufbau auf einer In-Memory-SQLite-Datenbank, ohne Aufbau der Testdaten und ohne nachgelagerte Kontrollabfragen. repeat und unique verwenden je 64 Dokumente mit vier Termvorkommen, unique enthält 256 verschiedene Terme. Die Schrankenprüfung gilt getrennt für jeden Fall und jede der drei Größen.

DHAT je Fall, Zahlen als Allokationen / angeforderte Bytes / Spitzenheap in Bytes. A und A2 aus unabhängigen Archiven der Basis, B aus einem Archiv des Kandidaten, alle mit eigenem Zielordner. Die SQLite-C-Allokationen liegen außerhalb des Rust-Allokators.

| Fall | A | A2 | B |
| --- | ---: | ---: | ---: |
| empty | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| no_terms | 5 / 668 / 667 | 5 / 668 / 667 | 5 / 668 / 667 |
| one | 25 / 1742 / 1483 | 25 / 1742 / 1483 | 22 / 1577 / 1318 |
| repeat | 1172 / 70489 / 28967 | 1172 / 70489 / 28967 | 1169 / 70324 / 28802 |
| unique | 1633 / 176792 / 77644 | 1633 / 176792 / 77644 | 1369 / 139932 / 57660 |

Rotprobe (fehlende Addition von 1 bei der IDF-Umrechnung) im eigenen Target: rebuilt_scores_and_rank_order_match_for_repeated_and_unique_terms rot. Nach Rücknahme kein Quelldiff, Einzeltest grün. Übergabevergleich der Ausgaben je Zählfall bytegleich. Keine Zeitmessung. Die geänderten Web-Tests liegen außerhalb der Miri-Gruppen.

Quick 20261204T125449Z-e580efb2 auf dem Kandidaten bestanden.
Ausgeführt: fmt/default, clippy-default/default, clippy-all/default, test-default/default (277 bestanden, 0 ignoriert), test-all/default (1083 bestanden, 3 ignoriert).
Übernommen: contracts/default, controller/default, pdf-backend/default.
Übersprungen: keine.
