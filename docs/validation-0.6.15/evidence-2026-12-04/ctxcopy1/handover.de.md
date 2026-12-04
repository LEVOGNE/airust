# CTXCOPY1 auf 5ee3e824

Kandidat a7bf22dc39e20d5c1cc8651e72abd71ee106bb93. Die beiden Quellen bilden ihre Suchoptionen aus dem Schnitt der geliehenen Filter. Die übrigen Optionsfelder werden per Struct-Update übernommen.

61 Fälle mit vollständigen Antwortbytes bzw. Fehlern, Meldungsfolgen und gleicher Zahl an Kontrollpunkten auf A/A2/B. Bei 717 Fortschrittsmeldungen sowie 2606 einzelnen Kontrollpunkten wurde der Abbruch jeweils in einem eigenen Durchgang ausgelöst. Die Ausgabe enthält auch den Kontrollfall ohne WorkControl. Die endgültige Erfolgsmeldung kann nach dem letzten Kontrollpunkt liegen, dann bleibt der Aufruf erfolgreich. A2 und A sind für jeden Zähler identisch.

Reihenfolge der Werte: kopierte IDs / Metadatenbytes (UTF-8-Schlüssel und -Stringwerte) / Allokationen / angeforderte Bytes / Spitzenheap in Bytes. Die DHAT-Zählung umfasst die gesamte öffentliche Anfrage einschließlich Antwort-JSON. Gegenkontrollen umfassen abweichende BM25-Parameter, TF-IDF, Phrasen, TermOperator::All und enge Analysegrenzen.

| Fall | A | A2 | B |
|---|---:|---:|---:|
| lex-none-0 | 0 / 0 / 98 / 13374 / 7652 | 0 / 0 / 98 / 13374 / 7652 | 0 / 0 / 98 / 13374 / 7652 |
| lex-default-0 | 0 / 0 / 98 / 13374 / 7652 | 0 / 0 / 98 / 13374 / 7652 | 0 / 0 / 98 / 13374 / 7652 |
| lex-base-0 | 0 / 348 / 104 / 14986 / 7652 | 0 / 348 / 104 / 14986 / 7652 | 0 / 174 / 101 / 14180 / 7652 |
| lex-request-0 | 0 / 174 / 101 / 14180 / 7652 | 0 / 174 / 101 / 14180 / 7652 | 0 / 174 / 101 / 14180 / 7652 |
| lex-both-0 | 0 / 359 / 106 / 14997 / 7652 | 0 / 359 / 106 / 14997 / 7652 | 0 / 185 / 103 / 14191 / 7652 |
| lex-conflict-0 | 0 / 348 / 13 / 2235 / 1612 | 0 / 348 / 13 / 2235 / 1612 | 0 / 174 / 10 / 1429 / 806 |
| lex-baseids-0 | 0 / 359 / 106 / 14997 / 7652 | 0 / 359 / 106 / 14997 / 7652 | 0 / 185 / 103 / 14191 / 7652 |
| lex-requestids-0 | 0 / 196 / 106 / 14834 / 7652 | 0 / 196 / 106 / 14834 / 7652 | 0 / 185 / 103 / 14191 / 7652 |
| lex-base-1 | 2 / 348 / 65 / 8928 / 2716 | 2 / 348 / 65 / 8928 / 2716 | 1 / 174 / 60 / 7835 / 2716 |
| lex-request-1 | 1 / 174 / 60 / 7835 / 2716 | 1 / 174 / 60 / 7835 / 2716 | 1 / 174 / 60 / 7835 / 2716 |
| lex-both-1 | 2 / 359 / 68 / 9035 / 2716 | 2 / 359 / 68 / 9035 / 2716 | 1 / 185 / 63 / 7942 / 2716 |
| lex-conflict-1 | 2 / 348 / 18 / 2905 / 2186 | 2 / 348 / 18 / 2905 / 2186 | 1 / 174 / 13 / 1812 / 1093 |
| lex-baseids-1 | 2 / 359 / 67 / 8939 / 2716 | 2 / 359 / 67 / 8939 / 2716 | 1 / 185 / 62 / 7846 / 2716 |
| lex-requestids-1 | 1 / 196 / 65 / 8489 / 2716 | 1 / 196 / 65 / 8489 / 2716 | 1 / 185 / 62 / 7846 / 2716 |
| lex-disjoint-1 | 1 / 174 / 12 / 1716 / 1149 | 1 / 174 / 12 / 1716 / 1149 | 0 / 0 / 7 / 623 / 348 |
| lex-base-1024 | 2048 / 348 / 2490 / 129585 / 116508 | 2048 / 348 / 2490 / 129585 / 116508 | 1024 / 174 / 1292 / 71331 / 59996 |
| lex-request-1024 | 1024 / 174 / 1292 / 71331 / 59996 | 1024 / 174 / 1292 / 71331 / 59996 | 1024 / 174 / 1292 / 71331 / 59996 |
| lex-both-1024 | 1025 / 359 / 1261 / 66196 / 59358 | 1025 / 359 / 1261 / 66196 / 59358 | 1 / 185 / 63 / 7942 / 2716 |
| lex-conflict-1024 | 2048 / 348 / 2337 / 167947 / 117462 | 2048 / 348 / 2337 / 167947 / 117462 | 1024 / 174 / 1139 / 109693 / 59208 |
| lex-baseids-1024 | 2048 / 359 / 2492 / 129596 / 116519 | 2048 / 359 / 2492 / 129596 / 116519 | 1024 / 185 / 1294 / 71342 / 60007 |
| lex-requestids-1024 | 1024 / 196 / 1297 / 71985 / 60007 | 1024 / 196 / 1297 / 71985 / 60007 | 1024 / 185 / 1294 / 71342 / 60007 |
| lex-disjoint-1024 | 1024 / 174 / 1205 / 58877 / 58310 | 1024 / 174 / 1205 / 58877 / 58310 | 0 / 0 / 7 / 623 / 348 |
| lex-none-1-error | 0 / 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 / 0 |
| lex-both-1-error | 2 / 359 / 13 / 2293 / 2197 | 2 / 359 / 13 / 2293 / 2197 | 1 / 185 / 8 / 1200 / 1104 |
| lex-disjoint-1-error | 1 / 174 / 12 / 1716 / 1149 | 1 / 174 / 12 / 1716 / 1149 | 0 / 0 / 7 / 623 / 348 |
| lex-conflict-1-error | 2 / 348 / 18 / 2905 / 2186 | 2 / 348 / 18 / 2905 / 2186 | 1 / 174 / 13 / 1812 / 1093 |
| lex-both-1024-tfidf | 1025 / 359 / 1263 / 66360 / 59358 | 1025 / 359 / 1263 / 66360 / 59358 | 1 / 185 / 65 / 8106 / 2880 |
| text-none-0 | 0 / 0 / 109 / 16732 / 7956 | 0 / 0 / 109 / 16732 / 7956 | 0 / 0 / 109 / 16732 / 7956 |
| text-default-0 | 0 / 0 / 109 / 16732 / 7956 | 0 / 0 / 109 / 16732 / 7956 | 0 / 0 / 109 / 16732 / 7956 |
| text-base-0 | 0 / 522 / 118 / 19150 / 7956 | 0 / 522 / 118 / 19150 / 7956 | 0 / 174 / 112 / 17538 / 7956 |
| text-request-0 | 0 / 174 / 112 / 17538 / 7956 | 0 / 174 / 112 / 17538 / 7956 | 0 / 174 / 112 / 17538 / 7956 |
| text-both-0 | 0 / 533 / 120 / 19161 / 7956 | 0 / 533 / 120 / 19161 / 7956 | 0 / 185 / 114 / 17549 / 7956 |
| text-conflict-0 | 0 / 348 / 13 / 2130 / 1612 | 0 / 348 / 13 / 2130 / 1612 | 0 / 174 / 10 / 1324 / 806 |
| text-baseids-0 | 0 / 533 / 120 / 19161 / 7956 | 0 / 533 / 120 / 19161 / 7956 | 0 / 185 / 114 / 17549 / 7956 |
| text-requestids-0 | 0 / 207 / 120 / 18835 / 7956 | 0 / 207 / 120 / 18835 / 7956 | 0 / 185 / 114 / 17549 / 7956 |
| text-base-1 | 3 / 522 / 69 / 11255 / 3048 | 3 / 522 / 69 / 11255 / 3048 | 1 / 174 / 59 / 9069 / 3048 |
| text-request-1 | 1 / 174 / 59 / 9069 / 3048 | 1 / 174 / 59 / 9069 / 3048 | 1 / 174 / 59 / 9069 / 3048 |
| text-both-1 | 3 / 533 / 72 / 11362 / 3048 | 3 / 533 / 72 / 11362 / 3048 | 1 / 185 / 62 / 9176 / 3048 |
| text-conflict-1 | 2 / 348 / 18 / 2800 / 2186 | 2 / 348 / 18 / 2800 / 2186 | 1 / 174 / 13 / 1707 / 1093 |
| text-baseids-1 | 3 / 533 / 71 / 11266 / 3048 | 3 / 533 / 71 / 11266 / 3048 | 1 / 185 / 61 / 9080 / 3048 |
| text-requestids-1 | 1 / 207 / 67 / 10366 / 3048 | 1 / 207 / 67 / 10366 / 3048 | 1 / 185 / 61 / 9080 / 3048 |
| text-disjoint-1 | 1 / 174 / 12 / 1611 / 1107 | 1 / 174 / 12 / 1611 / 1107 | 0 / 0 / 7 / 518 / 270 |
| text-base-1024 | 3072 / 522 / 3692 / 190153 / 116508 | 3072 / 522 / 3692 / 190153 / 116508 | 1024 / 174 / 1296 / 73645 / 59756 |
| text-request-1024 | 1024 / 174 / 1296 / 73645 / 59756 | 1024 / 174 / 1296 / 73645 / 59756 | 1024 / 174 / 1296 / 73645 / 59756 |
| text-both-1024 | 2049 / 533 / 2458 / 125684 / 59358 | 2049 / 533 / 2458 / 125684 / 59358 | 1 / 185 / 62 / 9176 / 3048 |
| text-conflict-1024 | 2048 / 348 / 2337 / 167842 / 117462 | 2048 / 348 / 2337 / 167842 / 117462 | 1024 / 174 / 1139 / 109588 / 59208 |
| text-baseids-1024 | 3072 / 533 / 3694 / 190164 / 116519 | 3072 / 533 / 3694 / 190164 / 116519 | 1024 / 185 / 1298 / 73656 / 59767 |
| text-requestids-1024 | 1024 / 207 / 1304 / 74942 / 59767 | 1024 / 207 / 1304 / 74942 / 59767 | 1024 / 185 / 1298 / 73656 / 59767 |
| text-disjoint-1024 | 1024 / 174 / 1205 / 58772 / 58268 | 1024 / 174 / 1205 / 58772 / 58268 | 0 / 0 / 7 / 518 / 270 |
| text-none-1-error | 0 / 0 / 3 / 70 / 42 | 0 / 0 / 3 / 70 / 42 | 0 / 0 / 3 / 70 / 42 |
| text-both-1-error | 3 / 533 / 21 / 3456 / 2197 | 3 / 533 / 21 / 3456 / 2197 | 1 / 185 / 11 / 1270 / 1146 |
| text-disjoint-1-error | 1 / 174 / 12 / 1611 / 1107 | 1 / 174 / 12 / 1611 / 1107 | 0 / 0 / 7 / 518 / 270 |
| text-conflict-1-error | 2 / 348 / 18 / 2800 / 2186 | 2 / 348 / 18 / 2800 / 2186 | 1 / 174 / 13 / 1707 / 1093 |
| text-both-1024-tfidf | 2049 / 533 / 2460 / 125848 / 59358 | 2049 / 533 / 2460 / 125848 / 59358 | 1 / 185 / 64 / 9340 / 3212 |
| text-both-1024-phrase | 2049 / 533 / 2462 / 125636 / 59358 | 2049 / 533 / 2462 / 125636 / 59358 | 1 / 185 / 66 / 9128 / 3128 |
| lex-equal-0 | 0 / 522 / 106 / 15160 / 7652 | 0 / 522 / 106 / 15160 / 7652 | 0 / 348 / 103 / 14354 / 7652 |
| lex-equal-1 | 2 / 522 / 68 / 9198 / 2716 | 2 / 522 / 68 / 9198 / 2716 | 1 / 348 / 63 / 8105 / 2716 |
| lex-equal-1024 | 2048 / 522 / 2426 / 180575 / 117462 | 2048 / 522 / 2426 / 180575 / 117462 | 1024 / 348 / 1228 / 122321 / 59208 |
| text-equal-0 | 0 / 696 / 120 / 19324 / 7956 | 0 / 696 / 120 / 19324 / 7956 | 0 / 348 / 114 / 17712 / 7956 |
| text-equal-1 | 3 / 696 / 72 / 11525 / 3048 | 3 / 696 / 72 / 11525 / 3048 | 1 / 348 / 62 / 9339 / 3048 |
| text-equal-1024 | 3072 / 696 / 3628 / 241143 / 117462 | 3072 / 696 / 3628 / 241143 / 117462 | 1024 / 348 / 1232 / 124635 / 59208 |

Erhöhte Zähler: keine.

Der reine Anfrage-Filter wird auf allen Armen einmal für die besitzenden Suchoptionen kopiert. Ein disjunkter ID-Schnitt bricht vor dem Kopieren der Metadaten ab. Bei widersprüchlichen Metadaten kann Context::intersection bereits Teile des Schnitts kopiert haben.

Basis und Rücknahme bestanden den neuen Test. In der Fehlervariante ersetzte TextSource beim Kopieren All durch Any. Sie lieferte zusätzlich ID b. Exit 101, Quelldiff nach Rücknahme leer.

Kandidaten-Quick 20261204T101918Z-d91e81a7, ausgeführt fmt/default, clippy-default/default, clippy-all/default, test-default/default, test-all/default, contracts/default, fuzz-lexical/short, übernommen controller/default, pdf-backend/default, übersprungen keine. Tests/retrieval.rs gehört laut scripts/run_miri.py zu keiner Miri-Gruppe.

feature-advanced-search,retrieval: test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
feature-retrieval: test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
Clippy mit advanced-search allein und -D warnings bestanden. Keine Zeitmessung.
