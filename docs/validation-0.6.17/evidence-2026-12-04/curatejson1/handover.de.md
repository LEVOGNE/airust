# CURATEJSON1

Basis 50da046cbeb1d73aaf930d343cd2549e26692772, Kandidat 4441b4de97e79f05d1d59586628cf129474a25e0.

Die Messung umfasst je Prozess nur Kuratierung, Fingerprint, Export oder Import. Die Vergleiche umfassen vollständige Exportbytes, den SHA-256-Fingerprint und Fehler. Die 16-MiB-Fixture kommt über die öffentliche API aus 257 verschiedenen gültigen Zeilen, die um eine berechnete Menge von ASCII-Bytes aufgefüllt sind. Die exakte Grenze und die Überschreitung um ein Byte werden im Laborprogramm geprüft. Beim Import eines inhaltlich fehlerhaften Datensatzes mit falscher Prüfsumme kommt zuerst der Prüfsummenfehler.

Getrennte Archive und Ziele für A, A2, B. 19 Ausgaben bytegleich, A/A2-Zählungen gleich. Keine Zeitmessung. Vorabregel: Steigen angeforderte Bytes oder Spitze in einer Zelle, wird der Kandidat geschlossen.

Allokationen / angeforderte Bytes / Spitzenheap in Bytes.

| Fall | A | A2 | B |
| --- | ---: | ---: | ---: |
| curate-empty | 11 / 1602 / 706 | 11 / 1602 / 706 | 4 / 257 / 193 |
| export-empty | 8 / 1409 / 641 | 8 / 1409 / 641 | 6 / 627 / 372 |
| hash-empty | 3 / 448 / 320 | 3 / 448 / 320 | 1 / 64 / 64 |
| import-empty | 6 / 577 / 449 | 6 / 577 / 449 | 4 / 193 / 193 |
| curate-small | 56 / 6804 / 3207 | 56 / 6804 / 3207 | 41 / 4675 / 3207 |
| export-small | 16 / 2193 / 913 | 16 / 2193 / 913 | 7 / 1243 / 680 |
| hash-small | 4 / 960 / 576 | 4 / 960 / 576 | 1 / 64 / 64 |
| import-small | 32 / 3395 / 2327 | 32 / 3395 / 2327 | 29 / 2499 / 2327 |
| curate-full | 2213 / 304150 / 106140 | 2213 / 304150 / 106140 | 1808 / 151711 / 67467 |
| export-full | 406 / 152503 / 54455 | 406 / 152503 / 54455 | 12 / 39435 / 19776 |
| hash-full | 10 / 65472 / 32832 | 10 / 65472 / 32832 | 1 / 64 / 64 |
| import-full | 1204 / 149855 / 59127 | 1204 / 149855 / 59127 | 1195 / 84447 / 56979 |
| curate-exact | 8772 / 184661035 / 83956159 | 8772 / 184661035 / 83956159 | 7202 / 34146125 / 33742925 |
| export-exact | 1571 / 150514974 / 50278072 | 1571 / 150514974 / 50278072 | 17 / 66905443 / 33484864 |
| hash-exact | 13 / 66816670 / 33440832 | 13 / 66816670 / 33440832 | 1 / 64 / 64 |
| import-exact | 4773 / 100882584 / 50289328 | 4773 / 100882584 / 50289328 | 4761 / 34065978 / 33700149 |
| curate-over | 8772 / 184661038 / 83956162 | 8772 / 184661038 / 83956162 | 7206 / 34146250 / 33742927 |
| import-over | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| import-invalid | 16 / 1889 / 1481 | 16 / 1889 / 1481 | 13 / 993 / 969 |

Basis-Orakel grün, gezielte Fehlervariante rot, nach Rücknahme leerer Quelldiff und Einzeltest grün.

Quick 20261204T135719Z-4373ff78 auf dem Kandidaten bestanden.
Ausgeführt: fmt/default, clippy-default/default, clippy-all/default, test-default/default (277 bestanden, 0 ignoriert), test-all/default (1086 bestanden, 3 ignoriert).
Übernommen: contracts/default, controller/default, pdf-backend/default.
Übersprungen: keine.
