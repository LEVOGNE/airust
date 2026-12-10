# TATOEBA1

Basis e1a8568ed8a3fdbbcf6f598781caa3f430109b41, Kandidat 1abc4e3a1be05798dc3687304da3ef3b2f994a51.

Die Zählung beginnt nach dem Multipart-Lesen und endet vor dem Speichern. Im Laborarchiv von A und A2 liegt der alte Parserblock bytegleich in derselben Funktion wie in B. Das Orakel sendet echte Multipart-Felder an den Handler und vergleicht JSON-Antwort, persistierte Paare, das Zeilenlimit und den UTF-8-Fehler am Dateiende.

7 Fälle auf drei getrennten Archiven und Zielordnern. Ausgaben und Fehler bytegleich, A/A2 identisch. Vorabregel: Steigen angeforderte Bytes oder Spitze, ohne Aufnahme schließen. Keine Durchsatz- oder Zeitmessung.

Alle Fälle erfüllen die Aufnahmeregel.

Allokationen, angeforderte Bytes, Spitzenheap.

| Fall | A | A2 | B |
| --- | ---: | ---: | ---: |
| empty | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| single | 5 / 544 / 544 | 5 / 544 / 544 | 3 / 461 / 461 |
| extra | 9227 / 929344 / 307314 | 9227 / 929344 / 307314 | 4106 / 476736 / 247808 |
| small-error | 4 / 214 / 124 | 4 / 214 / 124 | 3 / 210 / 120 |
| limit | 200001 / 14400000 / 1600064 | 200001 / 14400000 / 1600064 | 0 / 0 / 0 |
| over | 200003 / 14400110 / 1600076 | 200003 / 14400110 / 1600076 | 2 / 102 / 68 |
| utf8-first | 4 / 1600219 / 1600129 | 4 / 1600219 / 1600129 | 3 / 210 / 120 |

Rotprobe (siehe rot.diff) scheiterte am benannten Test, Quelldiff nach Rücknahme leer, Test grün.
Quick 20261210T224703Z-675aa556 bestanden.
executed test-all/default
reused fmt/default, clippy-default/default, clippy-all/default, test-default/default, contracts/default, controller/default, pdf-backend/default
skipped keine
