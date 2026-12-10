# MCPCOUNT1

Basis `a0903239ea9025ac5d5ecde0eefcad0bad678f25`. Kandidat `2cb8d21ff6fc668c81799659d3e378dd499dd0d6`, Zweig `opt/MCPCOUNT1`. Produktänderung und zwei Orakeltests in `src/mcp.rs`.

Der Besucher behält den ersten Eintrag jenseits der Grenze, damit `from_entries` die bisherige Fehlerpriorität bestimmt. Alle weiteren Einträge werden einzeln als `KnowledgeEntry` dekodiert und freigegeben. `Deserializer::end` prüft nachgestellte Zeichen vor dem Aufruf von `from_entries`. Der Dateipuffer und die typisierte Dekodierarbeit für alle Elemente bleiben Teil des Imports.

In serde_json 1.0.154 implementiert der JSON-Sequenzzugriff kein eigenes `size_hint` (`src/de.rs`, `SeqAccess`). Die serde-`Vec`-Implementierung verwendet bei `None` Startkapazität null. Der Besucher startet ebenfalls bei null. Die drei DHAT-Zähler sind in beiden gültigen Fällen gleich.

## Heap-Zählung

DHAT 0.3.3 zählt den vollständigen Aufruf von `McpServer::load_knowledge` mit aktiviertem Feature `mcp`, Rust 1.100.1, Dev-Profil ohne Debuginfo, `max_entries = 10.000`. A, A2 und B wurden aus getrennten Git-Archiven gebaut. Verwendete Quellpfade stehen in den Build-Logs. Die aufgelösten Cargo-Lockdateien sind bytegleich. Die Daten bestehen aus eindeutigen IDs und einbyteigen Texten.

| Einträge | Allokationen A/A2 → B | Angeforderte Byte A/A2 → B | Spitzenheap in Byte A/A2 → B |
|---:|---:|---:|---:|
| 5.000 | 44.215 → 44.215 | 7.333.207 → 7.333.207 | 4.049.620 → 4.049.620 |
| 10.000 | 81.716 → 81.716 | 13.733.199 → 13.733.199 | 8.098.532 → 8.098.532 |
| 10.001 | 20.029 → 20.029 | 5.602.277 → 5.602.277 | 2.701.448 → 2.701.448 |
| 100.000 | 200.030 → 200.027 | 27.192.321 → 8.842.241 | 14.085.761 → 4.190.737 |

A und A2 stimmen in allen Zählern überein. A/A2/B liefern dieselben Importergebnisse der vier Fälle. Kein Fall steigt in angeforderten Bytes oder Spitzenheap.

## Orakel und Gegenprobe

Die acht Fehlerfälle bestehen auf Basis und Kandidat mit identischer Fehlerart und identischen Meldungsbytes. Die gültigen Fälle mit 0, 1 und 2 Einträgen vergleichen Index-JSON, Stats-JSON und die serialisierte MCP-Suchantwort mit `from_entries`. Die Dateibytegrenze wird dabei jeweils exakt erreicht. Ein Abbruch der Dekodierung nach dem ersten überzähligen Eintrag ändert im späten Syntaxfall die Meldung von `expected value` zu `trailing characters`. Die Rotprobe endet mit Exit 101. Nach Rücknahme stimmen die Quellbytes mit dem Kandidaten überein und beide Orakeltests bestehen wieder.

## Quick

`20261210T232817Z-16d245eb` auf dem sauberen Kandidaten. Alle acht regulären Quick-Bereiche wurden ausgeführt und bestanden. Default 279 Tests bestanden. All Features 1.104 bestanden, 3 ignoriert. PDF-Backend 16 bestanden. Beide neuen Orakeltests liefen namentlich in All Features. Keine Ergebnisse aus früheren Läufen übernommen.

Der separate Laborplan lässt während der laufenden Tiefenkette die Miri- und Fuzz-Bereiche aus. Damit stehen insbesondere `fuzz-mcp` und `fuzz-knowledge` aus. Die versionierte Testplanung wurde unverändert verwendet, wo die Quick-Suite sie selbst über den Controller-Vertrag prüft.
