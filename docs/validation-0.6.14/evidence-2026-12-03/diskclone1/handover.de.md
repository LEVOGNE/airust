# DISKCLONE1 auf de23a1d

A und A2 sind getrennte Builds von de23a1d. B enthält zusätzlich 965d1e7 (Git-Baum a311365aa77d54c25d81a037738f1f253f4b6927). Ein gemessener Aufruf entspricht einem ganzen Stapel. Spalten je Arm: Allokationen / angeforderte Bytes / Spitzenheap in Bytes.

| Stapel | A | A2 | B |
|---|---:|---:|---:|
| put-short-1 | 24/1755/1065 | 24/1755/1065 | 21/1573/883 |
| put-long-1 | 37/3671467/2097881 | 37/3671467/2097881 | 34/3147013/1573427 |
| put-short-256 | 3131/150755/71957 | 3131/150755/71957 | 2363/130849/56083 |
| put-long-256 | 5179/29431853/12633795 | 5179/29431853/12633795 | 4411/25222141/8428115 |
| delete-256 | 571/53299/34697 | 571/53299/34697 | 59/37891/23321 |
| mixed-256 | 1851/102414/53458 | 1851/102414/53458 | 1211/84629/39705 |

Alle sechs Ausgaben einschließlich Generation und Einträgen sind bytegleich. Die Einzelproben verwenden frische Datenbanken. Eine Zeitmessung war nicht Gegenstand der Prüfung.

Kandidat `c964481d437f0cc0375f7ae6db8fea61dfebcac5`. Quick `20261204T033822Z-c90e217e` bestanden. Ausgeführt: fmt/default, clippy-default/default, clippy-all/default, test-default/default, test-all/default, contracts/default, fuzz-lexical/short. Übernommen: controller/default, pdf-backend/default.
