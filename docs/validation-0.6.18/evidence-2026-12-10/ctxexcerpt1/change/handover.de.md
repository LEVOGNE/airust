# CTXEXCERPT1 Umsetzung

Basis 66b6c959b96087d7b2ba1ee8fdaf9678be07b7ba. Kandidat 4c12b2d3b59ed0b02525245e57b029c79ea6ca2d.

Die äußere Schleife wählt wie in der Basis den ersten passenden Wortanfang. Die sortierte Liste verwendet den Vektor der Anfragewörter. Bei mehreren Termen verengt jedes normalisierte UTF-8-Byte den Bereich der sortierten Wörter, die dasselbe Präfix teilen. Der Kandidat normalisiert jeden geprüften Textabschnitt einmal. Der Vergleich prüft am Ende die vollständige Wortlänge. Die bestehende Normalisierungsfunktion und die Byteberechnung des Ausschnitts gelten weiterhin.

20 Fälle aus getrennten Archiven und Target-Ordnern. A und A2 zählen identisch. Jede vollständige Ausgabe einschließlich der Bytepositionen ist in A, A2 und B bytegleich. Die beiden letzten Fälle wiederholen den früheren 32-Term-Datensatz mit spätem und frühem Treffer. Der Kein-Treffer-Fall verwendet ein Kompatibilitätszeichen, das der Index zu kg normalisiert und das die ursprüngliche Wortgrenzenerkennung überspringt.

Pro Zelle stehen Aufrufe des Normalisierungsiterators, vom Iterator gelieferte Zeichen, Allokationen, angeforderte Bytes und Spitzenheap. Der Zeichenzähler erfasst die tatsächlich verglichenen normalisierten Zeichen. Die Heapzahlen umfassen die ganze Anfrage. Keine Laufzeitmessung.

| Fall | A | A2 | B |
| --- | ---: | ---: | ---: |
| 1-first | 1 / 2 / 15 / 1718 / 1226 | 1 / 2 / 15 / 1718 / 1226 | 1 / 2 / 14 / 1438 / 1042 |
| 1-middle | 3001 / 3002 / 15 / 1718 / 1226 | 3001 / 3002 / 15 / 1718 / 1226 | 3001 / 3002 / 14 / 1438 / 1042 |
| 1-last | 6001 / 6002 / 15 / 1718 / 1226 | 6001 / 6002 / 15 / 1718 / 1226 | 6001 / 6002 / 14 / 1438 / 1042 |
| 1-none | 6000 / 6000 / 15 / 1718 / 1226 | 6000 / 6000 / 15 / 1718 / 1226 | 6000 / 6000 / 14 / 1438 / 1042 |
| 1-small | 0 / 0 / 15 / 1718 / 1226 | 0 / 0 / 15 / 1718 / 1226 | 0 / 0 / 14 / 1438 / 1042 |
| 1-repeat | 3001 / 3002 / 536 / 65551 / 38018 | 3001 / 3002 / 536 / 65551 / 38018 | 3001 / 3002 / 534 / 52959 / 27245 |
| 8-first | 1 / 2 / 33 / 2492 / 1275 | 1 / 2 / 33 / 2492 / 1275 | 1 / 2 / 32 / 2212 / 1187 |
| 8-middle | 24001 / 24002 / 33 / 2492 / 1275 | 24001 / 24002 / 33 / 2492 / 1275 | 3001 / 3002 / 32 / 2212 / 1187 |
| 8-last | 48001 / 48002 / 33 / 2492 / 1275 | 48001 / 48002 / 33 / 2492 / 1275 | 6001 / 6002 / 32 / 2212 / 1187 |
| 8-none | 48000 / 48000 / 33 / 2492 / 1275 | 48000 / 48000 / 33 / 2492 / 1275 | 6000 / 6000 / 32 / 2212 / 1187 |
| 8-small | 0 / 0 / 33 / 2492 / 1275 | 0 / 0 / 33 / 2492 / 1275 | 0 / 0 / 32 / 2212 / 1187 |
| 8-repeat | 24001 / 24002 / 554 / 67840 / 38235 | 24001 / 24002 / 554 / 67840 / 38235 | 3001 / 3002 / 552 / 55080 / 27350 |
| 32-first | 1 / 2 / 90 / 6868 / 2517 | 1 / 2 / 90 / 6868 / 2517 | 1 / 2 / 86 / 5652 / 2517 |
| 32-middle | 96001 / 96002 / 90 / 6868 / 2517 | 96001 / 96002 / 90 / 6868 / 2517 | 3001 / 3002 / 86 / 5652 / 2517 |
| 32-last | 192001 / 192002 / 90 / 6868 / 2517 | 192001 / 192002 / 90 / 6868 / 2517 | 6001 / 6002 / 86 / 5652 / 2517 |
| 32-none | 192000 / 192000 / 90 / 6868 / 2517 | 192000 / 192000 / 90 / 6868 / 2517 | 6000 / 6000 / 86 / 5652 / 2517 |
| 32-small | 0 / 0 / 90 / 6868 / 2517 | 0 / 0 / 90 / 6868 / 2517 | 0 / 0 / 86 / 5652 / 2517 |
| 32-repeat | 96001 / 96002 / 609 / 71640 / 38979 | 96001 / 96002 / 609 / 71640 / 38979 | 3001 / 3002 / 604 / 57368 / 27710 |
| 32-original | 192001 / 192007 / 90 / 6893 / 2527 | 192001 / 192007 / 90 / 6893 / 2527 | 6001 / 6007 / 86 / 5677 / 2527 |
| 32-originalfirst | 1 / 7 / 90 / 6893 / 2527 | 1 / 7 / 90 / 6893 / 2527 | 1 / 7 / 86 / 5677 / 2527 |

Das Orakel bestand auf der Basis. Die Rotprobe wählt absichtlich das letzte passende Wort. Der Test scheiterte auf den festen Bytepositionen und bestand nach Rücknahme erneut.
Quick 20261210T221851Z-a54ea09d bestanden.

executed fmt/default, clippy-default/default, clippy-all/default, test-default/default (279 Tests), test-all/default (1098 Tests), contracts/default, controller/default, pdf-backend/default (16 Tests)
reused keine
skipped keine
