# FRESHEXPORT1 auf dem 0.6.14-Stapel

opt/FRESHEXPORT1, Commit 53ab0ce, einziger Commit über fb8e9c1. Alle drei vom Patch berührten Dateien stimmen mit dem zuvor geprüften fe8a28d überein. A und A2 stammen aus zwei Archiven von fb8e9c1, B aus 53ab0ce.

## DHAT je Aufruf

Die drei Zahlen je Feld sind Allokationen / insgesamt angeforderte Bytes / Spitzenheap in Bytes. A und A2 sind über die gesamte Ausgabe einschließlich aller Zählwerte bytegleich.

| Belege | Aufruf | A und A2 | B |
|---:|---|---:|---:|
| 0 | capture | 8 / 1228 / 972 | 4 / 714 / 714 |
| 0 | fingerprint | 2 / 192 / 192 | 1 / 64 / 64 |
| 0 | export | 5 / 578 / 322 | 6 / 627 / 372 |
| 0 | import | 4 / 258 / 258 | 3 / 130 / 130 |
| 64 | capture | 3190 / 492152 / 94064 | 2530 / 332352 / 54062 |
| 64 | fingerprint | 10 / 65472 / 32832 | 1 / 64 / 64 |
| 64 | export | 661 / 159864 / 61816 | 13 / 78859 / 39488 |
| 64 | import | 860 / 149520 / 89528 | 851 / 84112 / 57936 |

## Zusätzliche Allokation beim leeren Export

Der leere Beleg ergibt 159 JSON-Bytes. serde_json 1.0.154 reserviert in ser.rs:2217 zunächst 128 B und vergrößert den Ausgabepuffer auf 256 B. BoundedWriter::string beginnt mit Vec::new(). Für dieselben Bytes ergab die Aufzeichnung die Kapazitäten 8, 16, 77, 154 und 308 B. Den drei zusätzlichen Pufferanforderungen stehen zwei Einsparungen gegenüber: der 128-B-Puffer für den Fingerabdruck und die 2-B-Kopie der Revision. Netto ergibt das eine zusätzliche Allokation, 49 zusätzlich angeforderte Bytes und 50 B zusätzliche Spitze. leerer-export/kapazitaeten.txt enthält die Aufzeichnung.

Eine isolierte Gegenprobe änderte an 53ab0ce ausschließlich die Startkapazität auf min(limit, 128). Für dieselben 159 Bytes sank der leere Export dadurch von 6 / 627 / 372 auf 3 / 448 / 320. Diese Variante liegt unter stapel-fb8e9c1/ursache-128, die Zweigspitze enthält den begutachteten Patch.

## Ausgaben, Fehler und Tests

Die RESULT-Spuren umfassen vollständiges JSON, Fingerprint und Grenzfehler. Sie sind unter A, A2 und B bytegleich. Bei gleichzeitig falscher Prüfsumme und ungültigem Schema bzw. Beleg kommt zuerst der Strukturfehler. Alle vier zusätzlichen Fehler stimmen in Debug- und Anzeigetext überein.

Der neue Test besteht auf fb8e9c1. Auf 53ab0ce bestehen alle acht Integrationsfälle mit evidence-freshness,execution. Der Mutant reduziert ausschließlich das Exportlimit um eins. Sieben vorherige Tests bestehen, der neue scheitert beim exakten Limit mit Budget. Rücknahmediff leer. Clippy für evidence-freshness als einziges Feature mit allen Targets und -D warnings ist grün.

Der letzte eigene Quick-Lauf 20261203T210814Z-943481ae galt fe8a28d, acht reguläre Bereiche ausgeführt, acht bestanden. Auf 53ab0ce sind Clippy, Integrationssuite, Rotprobe und DHAT erneut gelaufen. Den gemeinsamen Quick-Lauf auf work-0.6.14 sowie fuzz-knowledge/short führt der Release-Thread.
