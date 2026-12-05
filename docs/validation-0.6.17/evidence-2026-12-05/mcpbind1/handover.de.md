# MCPBIND1

Zweig opt/MCPBIND1, Commit 9947c03890ff516d7aee32021cf9c69c2bec466f, Basis e2e967dbaaf5a2a5d0f7bbcc721a50ecf0af8d8d (RESTSCAN1 Rang 6). Entwurf, Umsetzung, Zählung und Prüfung vom Chef-Entwickler am 2026-12-05.

Vorbedingung, am Code belegt: Die Snapshot-Tabelle des MCP-Servers wird nur in `McpServer::new` gefüllt, mit dem Schlüssel `(document_id, revision)` des jeweiligen Snapshots; `from_documents` ruft `new` auf. `binding` findet den Snapshot über Dokument-ID und Revision aus dem Deskriptor, und `passage_from_json` lehnt jede Passage ab, deren Dokument-ID, Revision oder Textraum nicht zum Snapshot passt; die zurückgegebene Passage trägt die Identität des Snapshots. Der zweite Zugriff in `source_for` mit Dokument-ID und Revision der Passage fand daher immer denselben Snapshot, sein Fehler „unknown snapshot“ war unerreichbar. `binding` gibt den gefundenen Snapshot jetzt mit der Passage zurück, `source_for` verwendet ihn; die zweite Suche und ihre zwei neu besitzenden Schlüsselstrings entfallen.

DHAT um `source_for` für jeden Eintrag eines Servers (Spanne 0..4), Zahlen als Allokationen / angeforderte Bytes / Spitzenheap in Bytes. A und A2 aus getrennten Archiven der Basis, B aus dem Kandidaten. A und A2 zählen gleich; die Antworten aller Fälle sind in A, A2 und B bytegleich. Fälle: Einträge ohne Deskriptor (plain, `not_attached`), gebundene Seiten eines geladenen Dokuments (bound), Einträge mit Deskriptor eines nicht geladenen Dokuments (unavailable, `snapshot_unavailable`), je mit 1 und 64 Einträgen. Je gebundener Quelle zwei Allokationen und 70 angeforderte Bytes weniger (Dokument-ID und Revision); Spitze und alle anderen Fälle unverändert.

| Fall | A | A2 | B |
| --- | ---: | ---: | ---: |
| plain-1 | 6 / 697 / 697 | 6 / 697 / 697 | 6 / 697 / 697 |
| plain-64 | 321 / 44662 / 44662 | 321 / 44662 / 44662 | 321 / 44662 / 44662 |
| bound-1 | 94 / 9392 / 5252 | 94 / 9392 / 5252 | 92 / 9322 / 5252 |
| bound-64 | 5953 / 601088 / 281885 | 5953 / 601088 / 281885 | 5825 / 596608 / 281885 |
| unavailable-1 | 8 / 851 / 780 | 8 / 851 / 780 | 8 / 851 / 780 |
| unavailable-64 | 449 / 54464 / 49920 | 449 / 54464 / 49920 | 449 / 54464 / 49920 |

Basis-Orakel: der neue Test `bound_sources_match_their_own_snapshot_for_search_and_matches` (zwei geladene Dokumente, ein nicht geladenes, ein Eintrag ohne Deskriptor; jede gebundene Quelle aus `airust_search` und `airust_find_matches` wird mit der öffentlichen Passage-API gegen ihren eigenen Snapshot geprüft) besteht auf der Basis. Rotprobe (`binding` gibt stets den ersten geladenen Snapshot zurück): der Test scheitert, nach Rücknahme kein Quelldiff und Einzeltest grün. Keine Zeitmessung.
