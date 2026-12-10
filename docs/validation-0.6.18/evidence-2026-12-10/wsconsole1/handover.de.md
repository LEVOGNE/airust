# WSCONSOLE1

Basis e1a8568ed8a3fdbbcf6f598781caa3f430109b41, Kandidat df70110c16ec8bdf57b0c8d12ec36b574beec375.

Die Zählung umfasst je einen Verbindungsrückblick oder eine Live-Nachricht ohne Socket-I/O. Kalte und bereits initialisierte Serialisierung sind getrennt. Das Format folgt auch bei einem Consumer mit serde_json/preserve_order der bisherigen JSON-Map. Mutex und Abonnement liegen wie in der Basis außerhalb der Änderung.

8 Fälle auf drei getrennten Archiven und Zielordnern. Ausgaben und Fehler bytegleich, A/A2 identisch. Vorabregel: Steigen angeforderte Bytes oder Spitze, ohne Aufnahme schließen. Keine Durchsatz- oder Zeitmessung.

Alle Fälle erfüllen die Aufnahmeregel.

Allokationen, angeforderte Bytes, Spitzenheap.

| Fall | A | A2 | B |
| --- | ---: | ---: | ---: |
| 0-cold | 5 / 778 / 778 | 5 / 778 / 778 | 4 / 762 / 762 |
| 0-warm | 5 / 778 / 778 | 5 / 778 / 778 | 1 / 128 / 128 |
| 1-cold | 14 / 1504 / 1504 | 14 / 1504 / 1504 | 4 / 762 / 762 |
| 1-warm | 14 / 1504 / 1504 | 14 / 1504 / 1504 | 1 / 128 / 128 |
| 500-cold | 3516 / 494594 / 429186 | 3516 / 494594 / 429186 | 13 / 131578 / 65536 |
| 500-warm | 3516 / 494594 / 429186 | 3516 / 494594 / 429186 | 10 / 130944 / 65536 |
| log-cold | 12 / 1458 / 1458 | 12 / 1458 / 1458 | 4 / 762 / 762 |
| log-warm | 12 / 1458 / 1458 | 12 / 1458 / 1458 | 1 / 128 / 128 |

Zusätzlich mit serde_json/preserve_order. Dieselben Zählgrößen, A und A2 identisch und alle Frames bytegleich.

| Fall | A | A2 | B |
| --- | ---: | ---: | ---: |
| 0-cold | 6 / 510 / 510 | 6 / 510 / 510 | 5 / 494 / 494 |
| 0-warm | 6 / 510 / 510 | 6 / 510 / 510 | 1 / 128 / 128 |
| 1-cold | 16 / 1008 / 1008 | 16 / 1008 / 1008 | 5 / 494 / 494 |
| 1-warm | 16 / 1008 / 1008 | 16 / 1008 / 1008 | 1 / 128 / 128 |
| 500-cold | 4017 / 380326 / 314918 | 4017 / 380326 / 314918 | 14 / 131310 / 65536 |
| 500-warm | 4017 / 380326 / 314918 | 4017 / 380326 / 314918 | 10 / 130944 / 65536 |
| log-cold | 14 / 922 / 922 | 14 / 922 / 922 | 5 / 494 / 494 |
| log-warm | 14 / 922 / 922 | 14 / 922 / 922 | 1 / 128 / 128 |

Rotprobe (siehe rot.diff) scheiterte am benannten Test, Quelldiff nach Rücknahme leer, Test grün.
Quick 20261210T225639Z-f0b9ec30 bestanden.
executed fmt/default, clippy-default/default, clippy-all/default, test-default/default, test-all/default
reused contracts/default, controller/default, pdf-backend/default
skipped keine
