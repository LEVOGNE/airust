# MATCHFIRST1

Basis 50da046cbeb1d73aaf930d343cd2549e26692772, Kandidat ffc2311be4fdb11f618a61f1f82d9c7ef1878264.

Die vor dem Umbau belegte Rangfolge steht in VERTRAG.md. Der Gewinner und alle Top-N-Treffer behalten ihre bisherige Einfügereihenfolge. Der Laborzähler sitzt in der Schleife über die Trainingsbeispiele. Pro Prozess wurde nur predict_with_metadata oder calculate_confidence nach dem Training profiliert. Der Fall „miss“ verwendet denselben Query-Text, aber einen Bestand ohne Treffer.

Getrennte Archive und Ziele für A, A2, B. 24 Ausgaben bytegleich, A/A2-Zählungen gleich. Keine Zeitmessung. Vorabregel: Steigen angeforderte Bytes oder Spitze in einer Zelle, wird der Kandidat geschlossen.

Besuchte Beispiele / Allokationen / angeforderte Bytes / Spitzenheap in Bytes.

| Fall | A | A2 | B |
| --- | ---: | ---: | ---: |
| 1-first-predict | 1 / 7 / 824 / 810 | 1 / 7 / 824 / 810 | 1 / 7 / 824 / 810 |
| 1-first-confidence | 1 / 3 / 110 / 110 | 1 / 3 / 110 / 110 | 1 / 3 / 110 / 110 |
| 1-middle-predict | 1 / 7 / 824 / 810 | 1 / 7 / 824 / 810 | 1 / 7 / 824 / 810 |
| 1-middle-confidence | 1 / 3 / 110 / 110 | 1 / 3 / 110 / 110 | 1 / 3 / 110 / 110 |
| 1-last-predict | 1 / 7 / 824 / 810 | 1 / 7 / 824 / 810 | 1 / 7 / 824 / 810 |
| 1-last-confidence | 1 / 3 / 110 / 110 | 1 / 3 / 110 / 110 | 1 / 3 / 110 / 110 |
| 1-miss-predict | 1 / 3 / 40 / 25 | 1 / 3 / 40 / 25 | 1 / 3 / 40 / 25 |
| 1-miss-confidence | 1 / 2 / 15 / 15 | 1 / 2 / 15 / 15 | 1 / 2 / 15 / 15 |
| 64-first-predict | 64 / 70 / 1328 / 810 | 64 / 70 / 1328 / 810 | 1 / 7 / 824 / 810 |
| 64-first-confidence | 64 / 66 / 614 / 111 | 64 / 66 / 614 / 111 | 1 / 3 / 110 / 110 |
| 64-middle-predict | 64 / 70 / 1329 / 811 | 64 / 70 / 1329 / 811 | 33 / 39 / 1081 / 811 |
| 64-middle-confidence | 64 / 66 / 614 / 111 | 64 / 66 / 614 / 111 | 33 / 35 / 366 / 110 |
| 64-last-predict | 64 / 70 / 1329 / 811 | 64 / 70 / 1329 / 811 | 64 / 70 / 1329 / 811 |
| 64-last-confidence | 64 / 66 / 614 / 110 | 64 / 66 / 614 / 110 | 64 / 66 / 614 / 110 |
| 64-miss-predict | 64 / 66 / 544 / 25 | 64 / 66 / 544 / 25 | 64 / 66 / 544 / 25 |
| 64-miss-confidence | 64 / 65 / 519 / 15 | 64 / 65 / 519 / 15 | 64 / 65 / 519 / 15 |
| 1024-first-predict | 1024 / 1030 / 9008 / 810 | 1024 / 1030 / 9008 / 810 | 1 / 7 / 824 / 810 |
| 1024-first-confidence | 1024 / 1026 / 8294 / 111 | 1024 / 1026 / 8294 / 111 | 1 / 3 / 110 / 110 |
| 1024-middle-predict | 1024 / 1030 / 9010 / 812 | 1024 / 1030 / 9010 / 812 | 513 / 519 / 4922 / 812 |
| 1024-middle-confidence | 1024 / 1026 / 8294 / 111 | 1024 / 1026 / 8294 / 111 | 513 / 515 / 4206 / 110 |
| 1024-last-predict | 1024 / 1030 / 9011 / 813 | 1024 / 1030 / 9011 / 813 | 1024 / 1030 / 9011 / 813 |
| 1024-last-confidence | 1024 / 1026 / 8294 / 110 | 1024 / 1026 / 8294 / 110 | 1024 / 1026 / 8294 / 110 |
| 1024-miss-predict | 1024 / 1026 / 8224 / 25 | 1024 / 1026 / 8224 / 25 | 1024 / 1026 / 8224 / 25 |
| 1024-miss-confidence | 1024 / 1025 / 8199 / 15 | 1024 / 1025 / 8199 / 15 | 1024 / 1025 / 8199 / 15 |

Basis-Orakel grün, gezielte Fehlervariante rot, nach Rücknahme leerer Quelldiff und Einzeltest grün.

Quick 20261204T131930Z-d43a0937 auf dem Kandidaten bestanden.
Ausgeführt: fmt/default, clippy-default/default, clippy-all/default, test-default/default (278 bestanden, 0 ignoriert), test-all/default (1086 bestanden, 3 ignoriert), contracts/default.
Übernommen: controller/default, pdf-backend/default.
Übersprungen: keine.
