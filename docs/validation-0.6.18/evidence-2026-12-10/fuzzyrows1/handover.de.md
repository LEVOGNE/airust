# FUZZYROWS1

Basis 22287b5d3905f9b8b4493ce196e783bd0cb51a00, Kandidat 9efe4f239d688e40e1e19425e4e29dd901268c7e.

Das Vertauschen der Argumente transponiert die Levenshtein-Matrix. Die Abweichung vom Diagonalband und die Enddistanz sind symmetrisch. Jeder Pfad mit Kosten höchstens maximum muss jede Zeile innerhalb des Bands mit Präfixkosten höchstens maximum kreuzen. Eine Zeile ohne solchen Zustand kann daher in beiden Orientierungen abbrechen. Die Zahl der besuchten Zellen kann sich ändern. Der kontrollierte Pfad orientiert seine Zeilen bereits an der kürzeren Seite.

36 Fälle auf drei getrennten Archiven und Zielordnern. Ausgaben und Fehler bytegleich, A/A2 identisch. Vorabregel: Steigen angeforderte Bytes oder Spitze, ohne Aufnahme schließen. Keine Durchsatz- oder Zeitmessung.

Alle Fälle erfüllen die Aufnahmeregel.

Allokationen, angeforderte Bytes, Spitzenheap.

| Fall | A | A2 | B |
| --- | ---: | ---: | ---: |
| agent-1-0-forward | 9 / 243 / 175 | 9 / 243 / 175 | 9 / 243 / 175 |
| agent-1-0-reverse | 9 / 243 / 175 | 9 / 243 / 175 | 9 / 243 / 175 |
| agent-1-1-forward | 9 / 262 / 175 | 9 / 262 / 175 | 9 / 246 / 175 |
| agent-1-1-reverse | 9 / 246 / 175 | 9 / 246 / 175 | 9 / 246 / 175 |
| agent-1-64-forward | 10 / 2031 / 1660 | 10 / 2031 / 1660 | 10 / 1007 / 636 |
| agent-1-64-reverse | 10 / 1007 / 636 | 10 / 1007 / 636 | 10 / 1007 / 636 |
| agent-32-0-forward | 11 / 1239 / 928 | 11 / 1239 / 928 | 11 / 1239 / 928 |
| agent-32-0-reverse | 11 / 1239 / 928 | 11 / 1239 / 928 | 11 / 1239 / 928 |
| agent-32-1-forward | 11 / 1270 / 955 | 11 / 1270 / 955 | 11 / 1254 / 939 |
| agent-32-1-reverse | 11 / 1254 / 939 | 11 / 1254 / 939 | 11 / 1254 / 939 |
| agent-32-64-forward | 11 / 3031 / 2528 | 11 / 3031 / 2528 | 11 / 2007 / 1504 |
| agent-32-64-reverse | 11 / 2007 / 1504 | 11 / 2007 / 1504 | 11 / 2007 / 1504 |
| agent-128-0-forward | 11 / 4311 / 3616 | 11 / 4311 / 3616 | 11 / 4311 / 3616 |
| agent-128-0-reverse | 11 / 4311 / 3616 | 11 / 4311 / 3616 | 11 / 4311 / 3616 |
| agent-128-1-forward | 11 / 4342 / 3643 | 11 / 4342 / 3643 | 11 / 4326 / 3627 |
| agent-128-1-reverse | 11 / 4326 / 3627 | 11 / 4326 / 3627 | 11 / 4326 / 3627 |
| agent-128-64-forward | 11 / 6103 / 5216 | 11 / 6103 / 5216 | 11 / 5079 / 4192 |
| agent-128-64-reverse | 11 / 5079 / 4192 | 11 / 5079 / 4192 | 11 / 5079 / 4192 |
| controlled-1-0-forward | 5 / 490 / 426 | 5 / 490 / 426 | 5 / 490 / 426 |
| controlled-1-0-reverse | 5 / 490 / 426 | 5 / 490 / 426 | 5 / 490 / 426 |
| controlled-1-1-forward | 9 / 554 / 426 | 9 / 554 / 426 | 9 / 554 / 426 |
| controlled-1-1-reverse | 9 / 557 / 429 | 9 / 557 / 429 | 9 / 557 / 429 |
| controlled-1-64-forward | 4 / 330 / 266 | 4 / 330 / 266 | 4 / 330 / 266 |
| controlled-1-64-reverse | 4 / 522 / 458 | 4 / 522 / 458 | 4 / 522 / 458 |
| controlled-32-0-forward | 5 / 552 / 488 | 5 / 552 / 488 | 5 / 552 / 488 |
| controlled-32-0-reverse | 5 / 552 / 488 | 5 / 552 / 488 | 5 / 552 / 488 |
| controlled-32-1-forward | 11 / 1500 / 1136 | 11 / 1500 / 1136 | 11 / 1500 / 1136 |
| controlled-32-1-reverse | 11 / 1503 / 1139 | 11 / 1503 / 1139 | 11 / 1503 / 1139 |
| controlled-32-64-forward | 11 / 2064 / 1512 | 11 / 2064 / 1512 | 11 / 2064 / 1512 |
| controlled-32-64-reverse | 11 / 2256 / 1704 | 11 / 2256 / 1704 | 11 / 2256 / 1704 |
| controlled-128-0-forward | 5 / 744 / 680 | 5 / 744 / 680 | 5 / 744 / 680 |
| controlled-128-0-reverse | 5 / 744 / 680 | 5 / 744 / 680 | 5 / 744 / 680 |
| controlled-128-1-forward | 11 / 4380 / 3632 | 11 / 4380 / 3632 | 11 / 4380 / 3632 |
| controlled-128-1-reverse | 11 / 4383 / 3635 | 11 / 4383 / 3635 | 11 / 4383 / 3635 |
| controlled-128-64-forward | 11 / 4944 / 4008 | 11 / 4944 / 4008 | 11 / 4944 / 4008 |
| controlled-128-64-reverse | 11 / 5136 / 4200 | 11 / 5136 / 4200 | 11 / 5136 / 4200 |

Rotprobe (siehe rot.diff) scheiterte am benannten Test, Quelldiff nach Rücknahme leer, Test grün.
Quick 20261210T220743Z-66ca99d7 bestanden.
executed fmt/default, clippy-default/default, clippy-all/default, test-default/default, test-all/default, contracts/default
reused controller/default, pdf-backend/default
skipped keine
