# BOTSEARCH1

Der lokale Zweig opt/BOTSEARCH1 enthält c671f2e836e3af9128e8ae2180fa4bdc2b855074 auf 19eca5cb13893253a89a336459fa2e7c9d5ebec0. Die SQL-Abfrage für Rang und LIMIT ist dieselbe. Bis zu 256 bereits platzierte IDs bilden eine Abfrage auf approved_data. Die Positionsnummer ordnet die gelesenen Treffer und verweist auf die bereits berechneten Score-Bits. Fehlende Quellen verbrauchen ihren Rangplatz.

## SQL je Suche

SQLite trace_v2 zählt jede ausgeführte Anweisung nach dem Aufbau der In-Memory-Datenbank. 520 Kandidaten, fehlende Quelle auf Rang 1, Gleichstände und optionale URLs. Die Datei signaturen.tsv enthält für jeden ausgegebenen Treffer ID, Score-Bits, Eingabe, Ausgabe und URL. A und B liefern bytegleich SHA-256 5886b8d1a8d8a7b920760638b671b2541f56e59c866ff0c810d3db2946914eb3.

| Suche | Treffer | Basis | Kandidat |
|---|---:|---:|---:|
| leer, k=5 | 0 | 0 | 0 |
| cat, k=0 | 0 | 1 | 1 |
| cat, k=1 | 0 | 2 | 2 |
| cat, k=5 | 4 | 6 | 2 |
| cat, k=256 | 255 | 257 | 2 |
| cat, k=257 | 256 | 258 | 3 |
| cat, k=800 | 519 | 521 | 4 |

## Prüfungen

Der Referenztest mit Einzelabfragen besteht auf Basis und Kandidat. Er vergleicht auch zwei nicht dekodierbare Spalten in unterschiedlichen Treffern und prüft, dass der erste Fehler in Rangreihenfolge wortgleich zurückkommt. Eine absichtlich umgedrehte Reihenfolge in der Sammelabfrage scheitert im selben Test. Die SQL-Zählgrenze scheitert auf A und hält auf B. Quellen und Abweichung für den Zugriff des Zählers auf die Verbindung stehen unter count/.

quick --candidate 20261203T022230Z-a42496b1 lief im zweigeigenen Zielordner. fmt, beide Clippy-Konfigurationen und beide Testsuiten wurden ausgeführt (273 bzw. 1.023 bestanden). Verträge, Controller und PDF-Backend wurden vom Vorlauf übernommen. Keine übersprungenen Bereiche und keine Lücken. Drei im All-Features-Testsatz als ignored markierte Einzeltests. Der Vorlauf deckte einen ungeeigneten SQLite-Rückgabetyp auf. Der endgültige Stand liest die Position als u16 und wandelt sie verlustfrei in usize.
