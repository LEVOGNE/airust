# MCPMETA1 auf 75066e4

fa799422 zählt die serialisierten Metadatenbytes beim Aufruf von McpServer::new mit dem bestehenden BoundedWriter und io::sink. Die Zahl ergibt sich aus der Differenz zwischen Startlimit und Restbudget. Die Serialisierung verwendet denselben Encoder wie vorher. Depth-/Node-Prüfung, ID-/Textbytes, Metadatenlimit und Gesamtlimit bleiben an ihren bisherigen Positionen. Der getrennte Aufruf für Dokumentbindungen, der die JSON-Ausgabe tatsächlich braucht, behält seinen Puffer.

| Frischer Start mit 512 Einträgen | Allokationen A → B | Kumulierte Byte A → B | Spitzenheap in Byte A → B |
|---|---:|---:|---:|
| Ohne Metadaten | 11.039 → 11.039 | 1.768.456 → 1.768.456 | 1.182.163 → 1.182.163 |
| Mit verschachtelten Metadaten | 14.623 → 12.063 | 3.440.136 → 1.809.416 | 1.182.163 → 1.182.163 |

Pro Eintrag enthält die zweite Zelle ein 1.024-Byte-Textfeld sowie Unicode und Zeichen mit JSON-Escaping. DHAT zählt den tatsächlichen Serverstart aus vorbereiteten Einträgen vor ihrer Übergabe; der Aufbau der Eingabe liegt davor. Je zwei frische Prozesse pro Arm und Fall, gleiche Werte innerhalb der Arme. Der Spitzenheap des gesamten Starts wird durch die Änderung in diesen Zellen nicht kleiner.

Der neue Test besteht auf Basis und Kandidat. Die erwartete Feldgröße kommt aus dem tatsächlich erzeugten Referenz-JSON. Gleichzeitige Überschreitungen prüfen die Reihenfolge der Fehler. Die Fehlervariante meldet ein Byte zu wenig und lässt einen zu großen Gesamtbestand durch; der Test scheitert. quick --candidate 20261203T030955Z-456c2cd9 bestand im eigenen Target. Acht Bereiche ausgeführt, darunter beide Clippy-Konfigurationen. Keine übernommenen oder übersprungenen Bereiche, keine Lücke im Quick-Profil. Drei bestehende Einzeltests des All-Features-Satzes sind ignored.
Nach dem Quick-Lauf hielten concurrency/short (103 bestanden, 2 ignored) und fuzz-knowledge/short die vom Diff ausgelösten Kurzprüfungen ein. Im Fuzz-Budget wurde kein Fehler gefunden. Die Miri-Gruppen input, mcp-response und mcp-backend sind vertiefte Nachtprüfungen.
