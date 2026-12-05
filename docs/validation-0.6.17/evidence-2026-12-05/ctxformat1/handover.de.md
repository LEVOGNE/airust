# CTXFORMAT1 (geschlossen, nicht übernommen)

Zweig opt/CTXFORMAT1, Commit f4fe6f0f38bf2fa2d8cac72d40d0bbbe573c486e, Basis 4ad4bb7. Umsetzung und Laborprogramme vom Analyse-Agenten; Zählung, Rotprobe und Auswertung vom Chef-Entwickler am 2026-12-05.

Der Kandidat schreibt die drei Standardformate des `ContextAgent` direkt in einen String, statt jede Antwort zu klonen und Einzelstrings zu verbinden. Am Code ist er richtig: `Display` von `ResponseFormat` liefert dieselben Zeichen wie die bisherige Umwandlung in `String`, Trennzeichen und leerer Verlauf bleiben gleich, und die Ausgaben aller 36 Fälle sind in A, A2 und B bytegleich. Basis-Orakel grün, Rotprobe rot, nach Rücknahme grün.

Entscheidung nach der vor der Zählung festgelegten Regel: Wird ein Fall in angeforderten Bytes oder im Spitzenheap schlechter, ist der Kandidat geschlossen. Die angeforderten Bytes sinken in jedem Fall, aber der Spitzenheap steigt in 3 Fällen: qa-1-long, qa-32-short, sentence-32-long. Ursache aus dem Code: Der Ergebnisstring wächst schrittweise und verdoppelt dabei seine Kapazität; das bisherige `join` legte das Ergebnis mit exakter Länge an. Am deutlichsten bei 32 langen Antworten im Satzformat (115.515 → 144.528 Bytes).

Ein Nachfolger müsste den String vorab genau groß genug anlegen; für JSON-Antworten ist die Länge erst nach dem Formatieren bekannt. Nicht eingeplant.

DHAT je Fall, Zahlen als Allokationen / angeforderte Bytes / Spitzenheap in Bytes.

| Fall | A | A2 | B |
| --- | ---: | ---: | ---: |
| qa-0-short | 2 / 20 / 20 | 2 / 20 / 20 | 2 / 20 / 20 |
| qa-0-long | 2 / 20 / 20 | 2 / 20 / 20 | 2 / 20 / 20 |
| qa-0-json | 2 / 20 / 20 | 2 / 20 / 20 | 2 / 20 / 20 |
| qa-1-short | 7 / 143 / 78 | 7 / 143 / 78 | 6 / 133 / 78 |
| qa-1-long | 10 / 9425 / 4124 | 10 / 9425 / 4124 | 9 / 7375 / 4176 |
| qa-1-json | 15 / 1061 / 733 | 15 / 1061 / 733 | 8 / 284 / 148 |
| qa-32-short | 146 / 12852 / 2172 | 146 / 12852 / 2172 | 13 / 4624 / 2300 |
| qa-32-long | 260 / 480967 / 142932 | 260 / 480967 / 142932 | 14 / 284759 / 142868 |
| qa-32-json | 300 / 33192 / 3714 | 300 / 33192 / 3714 | 13 / 5916 / 2946 |
| list-0-short | 5 / 101 / 66 | 5 / 101 / 66 | 5 / 99 / 66 |
| list-0-long | 5 / 101 / 66 | 5 / 101 / 66 | 5 / 99 / 66 |
| list-0-json | 5 / 101 / 66 | 5 / 101 / 66 | 5 / 99 / 66 |
| list-1-short | 12 / 206 / 76 | 12 / 206 / 76 | 7 / 133 / 76 |
| list-1-long | 13 / 10457 / 4168 | 13 / 10457 / 4168 | 9 / 7347 / 4168 |
| list-1-json | 19 / 1136 / 757 | 19 / 1136 / 757 | 9 / 278 / 142 |
| list-32-short | 166 / 13827 / 3029 | 166 / 13827 / 3029 | 14 / 4370 / 2172 |
| list-32-long | 226 / 426330 / 153872 | 226 / 426330 / 153872 | 14 / 284235 / 142612 |
| list-32-json | 298 / 33183 / 4204 | 298 / 33183 / 4204 | 14 / 5662 / 2818 |
| sentence-0-short | 6 / 308 / 170 | 6 / 308 / 170 | 6 / 276 / 160 |
| sentence-0-long | 6 / 308 / 170 | 6 / 308 / 170 | 6 / 276 / 160 |
| sentence-0-json | 6 / 308 / 170 | 6 / 308 / 170 | 6 / 276 / 160 |
| sentence-1-short | 11 / 405 / 188 | 11 / 405 / 188 | 7 / 376 / 188 |
| sentence-1-long | 12 / 8599 / 3247 | 12 / 8599 / 3247 | 8 / 5517 / 3247 |
| sentence-1-json | 17 / 1235 / 757 | 17 / 1235 / 757 | 7 / 432 / 229 |
| sentence-32-short | 165 / 12732 / 2434 | 165 / 12732 / 2434 | 11 / 4336 / 2168 |
| sentence-32-long | 225 / 349733 / 115515 | 225 / 349733 / 115515 | 14 / 288123 / 144528 |
| sentence-32-json | 297 / 31420 / 3264 | 297 / 31420 / 3264 | 11 / 5628 / 2814 |
| custom-0-short | 5 / 117 / 72 | 5 / 117 / 72 | 5 / 117 / 72 |
| custom-0-long | 5 / 117 / 72 | 5 / 117 / 72 | 5 / 117 / 72 |
| custom-0-json | 5 / 117 / 72 | 5 / 117 / 72 | 5 / 117 / 72 |
| custom-1-short | 8 / 179 / 76 | 8 / 179 / 76 | 8 / 179 / 76 |
| custom-1-long | 8 / 1199 / 1096 | 8 / 1199 / 1096 | 8 / 1199 / 1096 |
| custom-1-json | 11 / 876 / 773 | 11 / 876 / 773 | 11 / 876 / 773 |
| custom-32-short | 100 / 9094 / 8990 | 100 / 9094 / 8990 | 100 / 9094 / 8990 |
| custom-32-long | 100 / 41734 / 41630 | 100 / 41734 / 41630 | 100 / 41734 / 41630 |
| custom-32-json | 166 / 24428 / 24324 | 166 / 24428 / 24324 | 166 / 24428 / 24324 |
