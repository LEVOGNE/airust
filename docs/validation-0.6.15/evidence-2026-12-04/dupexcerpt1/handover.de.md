# DUPEXCERPT1 auf c13f276e

Kandidat 18da5ae16859123289b78ca7615d9696afe59761. Die Auswahl prüft die geliehene UTF-8-Teilzeichenkette nach den Ausschnitt- und Metadatenprüfungen. ID, Ausschnitt, Rankingbelege und zulässige Metadaten werden erst für übernommene Treffer kopiert. Die Bestimmung von Highlights bleibt Teil der Ausschnittwahl.

34 Fälle mit bytegleichen vollständigen Antworten oder Fehlern, Meldungsfolgen und Metadatenprüfzählern. Für jede der 570 Fortschrittsmeldungen und 1023 Kontrollpunktpositionen je Arm wurde ein eigener Durchgang mit Abbruch gestartet. Die Ausgabe je Fall enthält auch die Antwort ohne WorkControl. Die Arme haben getrennte Archivauszüge und Cargo-Ziele. A2 und A waren in allen sieben Zählern gleich.

Reihenfolge der Werte: kopierte Nutzbytes von IDs (einschließlich Detail-ID), Ausschnitten, Rankingbelegen und Metadaten, dann Anzahl Allokationen / insgesamt angeforderte Bytes / Spitzenheap in Bytes. Die genaue Nutzbyte-Definition steht in regel.txt. unique enthält nur verschiedene Ausschnitte bei aktiver Auswahl. plain verwendet dieselben verschiedenen Texte bei abgeschalteter Duplikatauswahl.

| Fall | A | A2 | B |
|---|---:|---:|---:|
| empty-prefix | 0 / 0 / 0 / 0 / 7 / 512 / 264 | 0 / 0 / 0 / 0 / 7 / 512 / 264 | 0 / 0 / 0 / 0 / 7 / 512 / 264 |
| empty-details | 0 / 0 / 0 / 0 / 7 / 512 / 264 | 0 / 0 / 0 / 0 / 7 / 512 / 264 | 0 / 0 / 0 / 0 / 7 / 512 / 264 |
| one-prefix | 4 / 11 / 25 / 334 / 30 / 4823 / 2703 | 4 / 11 / 25 / 334 / 30 / 4823 / 2703 | 4 / 11 / 25 / 334 / 30 / 4823 / 2703 |
| one-details | 8 / 11 / 25 / 334 / 56 / 8785 / 3979 | 8 / 11 / 25 / 334 / 56 / 8785 / 3979 | 8 / 11 / 25 / 334 / 56 / 8785 / 3979 |
| plain-prefix | 70 / 182 / 400 / 5350 / 292 / 62618 / 41890 | 70 / 182 / 400 / 5350 / 292 / 62618 / 41890 | 70 / 182 / 400 / 5350 / 292 / 62618 / 41890 |
| plain-details | 140 / 182 / 400 / 5350 / 669 / 93414 / 45928 | 140 / 182 / 400 / 5350 / 669 / 93414 / 45928 | 140 / 182 / 400 / 5350 / 669 / 93414 / 45928 |
| unique-prefix | 70 / 182 / 400 / 5350 / 292 / 62618 / 41890 | 70 / 182 / 400 / 5350 / 292 / 62618 / 41890 | 70 / 182 / 400 / 5350 / 292 / 62618 / 41890 |
| unique-details | 140 / 182 / 400 / 5350 / 669 / 93414 / 45928 | 140 / 182 / 400 / 5350 / 669 / 93414 / 45928 | 140 / 182 / 400 / 5350 / 669 / 93414 / 45928 |
| same-prefix | 70 / 176 / 400 / 5350 / 287 / 26004 / 7662 | 70 / 176 / 400 / 5350 / 287 / 26004 / 7662 | 4 / 11 / 25 / 334 / 122 / 10182 / 6862 |
| same-details | 140 / 176 / 400 / 5350 / 658 / 54482 / 8279 | 140 / 176 / 400 / 5350 / 658 / 54482 / 8279 | 8 / 11 / 25 / 334 / 478 / 38594 / 8138 |
| mixed-prefix | 70 / 176 / 400 / 5350 / 290 / 42132 / 23206 | 70 / 176 / 400 / 5350 / 290 / 42132 / 23206 | 35 / 88 / 200 / 2675 / 202 / 33694 / 23206 |
| mixed-details | 140 / 176 / 400 / 5350 / 660 / 68954 / 25225 | 140 / 176 / 400 / 5350 / 660 / 68954 / 25225 | 70 / 88 / 200 / 2675 / 564 / 60481 / 25225 |
| exact-prefix | 12 / 12 / 27 / 1002 / 59 / 9648 / 5313 | 12 / 12 / 27 / 1002 / 59 / 9648 / 5313 | 8 / 8 / 18 / 668 / 49 / 8617 / 5313 |
| exact-details | 24 / 12 / 27 / 1002 / 90 / 11819 / 5433 | 24 / 12 / 27 / 1002 / 90 / 11819 / 5433 | 16 / 8 / 18 / 668 / 79 / 10784 / 5433 |
| utf8-prefix | 12 / 3 / 27 / 1002 / 58 / 9639 / 5308 | 12 / 3 / 27 / 1002 / 58 / 9639 / 5308 | 8 / 3 / 18 / 668 / 49 / 8612 / 5308 |
| utf8-details | 24 / 3 / 27 / 1002 / 89 / 11833 / 5428 | 24 / 3 / 27 / 1002 / 89 / 11833 / 5428 | 16 / 3 / 18 / 668 / 79 / 10802 / 5428 |
| zero-prefix | 0 / 0 / 0 / 0 / 75 / 5032 / 4784 | 0 / 0 / 0 / 0 / 75 / 5032 / 4784 | 0 / 0 / 0 / 0 / 75 / 5032 / 4784 |
| zero-details | 0 / 0 / 0 / 0 / 75 / 5032 / 4784 | 0 / 0 / 0 / 0 / 75 / 5032 / 4784 | 0 / 0 / 0 / 0 / 75 / 5032 / 4784 |
| metasmall-prefix | 70 / 176 / 400 / 0 / 273 / 20446 / 11379 | 70 / 176 / 400 / 0 / 273 / 20446 / 11379 | 35 / 88 / 200 / 0 / 225 / 19739 / 11379 |
| metasmall-details | 140 / 176 / 400 / 0 / 644 / 55460 / 17494 | 140 / 176 / 400 / 0 / 644 / 55460 / 17494 | 70 / 88 / 200 / 0 / 588 / 54718 / 17494 |
| rerank-prefix | 70 / 176 / 400 / 5350 / 303 / 44483 / 23219 | 70 / 176 / 400 / 5350 / 303 / 44483 / 23219 | 35 / 88 / 200 / 2675 / 215 / 36045 / 23219 |
| rerank-details | 140 / 176 / 400 / 5350 / 673 / 71305 / 25238 | 140 / 176 / 400 / 5350 / 673 / 71305 / 25238 | 70 / 88 / 200 / 2675 / 577 / 62832 / 25238 |
| trim-prefix | 70 / 176 / 400 / 5350 / 378 / 57273 / 17185 | 70 / 176 / 400 / 5350 / 378 / 57273 / 17185 | 35 / 88 / 200 / 2675 / 290 / 48835 / 17185 |
| trim-details | 140 / 176 / 400 / 5350 / 749 / 86143 / 19204 | 140 / 176 / 400 / 5350 / 749 / 86143 / 19204 | 70 / 88 / 200 / 2675 / 653 / 77670 / 19204 |
| late-prefix | 70 / 427 / 400 / 5350 / 292 / 62863 / 42135 | 70 / 427 / 400 / 5350 / 292 / 62863 / 42135 | 70 / 427 / 400 / 5350 / 292 / 62863 / 42135 |
| late-details | 8 / 11 / 25 / 334 / 107 / 8544 / 7026 | 8 / 11 / 25 / 334 / 107 / 8544 / 7026 | 8 / 11 / 25 / 334 / 107 / 8544 / 7026 |
| invalid-prefix | 0 / 0 / 0 / 0 / 67 / 4224 / 4224 | 0 / 0 / 0 / 0 / 67 / 4224 / 4224 | 0 / 0 / 0 / 0 / 67 / 4224 / 4224 |
| invalid-details | 0 / 0 / 0 / 0 / 67 / 4224 / 4224 | 0 / 0 / 0 / 0 / 67 / 4224 / 4224 | 0 / 0 / 0 / 0 / 67 / 4224 / 4224 |
| window-prefix | 12 / 12 / 27 / 1002 / 59 / 9648 / 5313 | 12 / 12 / 27 / 1002 / 59 / 9648 / 5313 | 8 / 8 / 18 / 668 / 49 / 8617 / 5313 |
| window-details | 24 / 12 / 27 / 1002 / 100 / 13110 / 5433 | 24 / 12 / 27 / 1002 / 100 / 13110 / 5433 | 16 / 8 / 18 / 668 / 89 / 12075 / 5433 |
| plainnometa-prefix | 70 / 182 / 400 / 0 / 179 / 29492 / 18236 | 70 / 182 / 400 / 0 / 179 / 29492 / 18236 | 70 / 182 / 400 / 0 / 179 / 29492 / 18236 |
| plainnometa-details | 140 / 182 / 400 / 0 / 557 / 76672 / 30466 | 140 / 182 / 400 / 0 / 557 / 76672 / 30466 | 140 / 182 / 400 / 0 / 557 / 76672 / 30466 |
| uniquenometa-prefix | 70 / 182 / 400 / 0 / 179 / 29492 / 18236 | 70 / 182 / 400 / 0 / 179 / 29492 / 18236 | 70 / 182 / 400 / 0 / 179 / 29492 / 18236 |
| uniquenometa-details | 140 / 182 / 400 / 0 / 557 / 76672 / 30466 | 140 / 182 / 400 / 0 / 557 / 76672 / 30466 | 140 / 182 / 400 / 0 / 557 / 76672 / 30466 |

Erhöhte Zähler: keine.

Im exakten 8-Byte-Fall bleiben nach dem ersten Vierbyte-Treffer vier Bytes frei. Das Duplikat verbraucht nichts, der dritte Treffer passt vollständig. Die Mutation belastet das Budget bei einem Duplikat und verliert den letzten Treffer. Basis und Rücknahme bestanden den Test, Mutation rot mit Exit 101 und leerem Quelldiff nach Rücknahme. window prüft zusätzlich unterschiedliche Volltexte mit gleicher Vierbyte-Teilzeichenkette.

Kandidaten-Quick 20261204T103912Z-fb3fe731, ausgeführt fmt/default, clippy-default/default, clippy-all/default, test-default/default, test-all/default, contracts/default, fuzz-lexical/short, übernommen controller/default, pdf-backend/default, übersprungen keine. Ignorierte Tests im All-Feature-Lauf: 3. tests/retrieval.rs gehört laut scripts/run_miri.py zu keiner Miri-Gruppe. Der Controller merkt miri-index/deep wegen src/text_search.rs aus der Basis für nightly vor. Der Produktdiff dieses Zweigs berührt ausschließlich src/retrieval.rs. Die zusätzliche Vorserie mit leerer Ranking-Evidenz liegt unter evidence-empty. Keine Zeitmessung.
