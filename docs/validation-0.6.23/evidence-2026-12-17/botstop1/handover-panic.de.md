# BOTSTOP1 Nachbesserung nach Worker-Panic

Zweig `opt/BOTSTOP1`, Folgecommit `51603f7` auf `f2f8d47`.
Der Supervisor startet die Arbeit in einem eigenen Tokio-Task und wartet
dessen Ende ab. Ein Panic kann den Supervisor damit nicht überspringen.
Ein fehlgeschlagener Join schließt die Zeile mit `error` und dem festen
Text `Task error: bot work did not complete` ab. So landet der Panic-Text
nicht neu in der Laufzeile. Der Stop-Empfänger geht an den Worker, und
der Supervisor wartet wie bisher auf dessen Ende.

## Ausgeführt

Der Test löst einen Panic im Worker aus und prüft die freigegebene Map,
`is_running == false`, Endzeit, Fehlerstatus und einen erfolgreichen
Neustart. In der Rotprobe wird nur dieser Test auf dem unveränderten
Produktcode von `f2f8d47` ergänzt.

`src/web/bots/processor.rs` ist in beiden Commits bytegleich. Die beiden
Git-Blob-IDs lauten `d204d1439aa6706b781c24a807a31a05cbe490ac`.
Das Messprogramm rief den Processor direkt auf. Deshalb gelten die
21 Rohwerte aus `local-lab/opt-BOTSTOP1/messung/` weiter. Die Messung
wurde nicht wiederholt.

- Frischer Kandidaten-Quick `20261217T071049Z-646a2138` auf `51603f7d3d4b64eba626eaf6f0b6630b00edd4c2`, Exit 0, 1218 Sekunden im Wrapper, 15 Bereiche grün. Das All-Features-Testfeld zählt 1136 bestanden, 4 ignoriert. Der Testprozess ist auf vier Threads begrenzt.
- Ausgeführt wurden `fmt/default`, `clippy-default/default`, `clippy-all/default`, `test-default/default`, `test-all/default`, `contracts/default`, `controller/default`, `pdf-backend/default`, `concurrency/short`, `fuzz-lexical/short`, `fuzz-knowledge/short`, `fuzz-memory/short`, `fuzz-mcp/short`, `fuzz-model-worker/short`, `fuzz-pdf/short`.

## Commits und Syncs pro Paar

- `src/web/bots/db.rs:463` startet eine `IMMEDIATE`-Transaktion je
  Paar. Die Duplikatprüfung anhand des Hashs erfolgt in derselben
  Transaktion wie die Inserts in Roh- und Freigabetabelle. Ein neues
  Paar führt genau zu einem Commit. Beim Duplikat folgt ein Rollback
  ohne Commit. Der bedingte Claim erzeugt bei Erfolg einen weiteren
  Autocommit je Quelle, vor dem Start der gemessenen Zeit.
- Der Web-Datenbanköffner setzt weder `journal_mode` noch
  `synchronous` (`src/web/db.rs:92`, `Cargo.toml:31`).
  Für die neue reguläre Datei der Messvorrichtung ergibt der
  eingebundene SQLite-Standard `DELETE` und `FULL`. Auf dem
  gewöhnlichen Rollback-Journal-Pfad ohne Cache-Spill fordert der
  Pager je schreibendem Commit zwei Datei-Syncs fürs Journal
  (`syncJournal`) und einen für die Datenbank
  (`sqlite3PagerCommitPhaseOne`). `unixSync` sichert beim neu
  angelegten Journal zusätzlich einmal das Verzeichnis dauerhaft,
  sofern es sich zum Sync öffnen lässt. Damit sind für diesen
  Standardpfad typischerweise drei Datei-Syncs und ein Verzeichnis-Sync
  zu erwarten. Der tatsächlich gebaute SQLite-Archivcode hat ein
  undefiniertes `fsync`-Symbol, kein `fdatasync`-Symbol.
- Die Herleitung stammt aus `sqlite3.c` von libsqlite3-sys
  0.40.0 (`syncJournal`, `sqlite3PagerSync`, `unixSync`,
  `full_fsync`). Systemaufrufe und ihr Zeitanteil wurden in
  BOTSTOP1 nicht gezählt. Der Anteil der Syncs an den rund
  120 ms je Paar bleibt eine Hypothese. Andere Journal-Modi,
  Fehlerpfade und zusätzliche Pager-Schreibvorgänge können die
  Anzahl ändern.

## Obergrenze für Paarversuche aus einer Crawler-Seite

Der Crawler begrenzt den HTTP-Body auf 2.097.152 Byte, bevor
der Text decodiert und aus dem DOM gesammelt wird
(`src/web/bots/crawler.rs:451`). Der Processor entfernt Leerzeilen
in `clean_content` (`src/web/bots/processor.rs:180`). Die
Titelfunktion kann unabhängig von der Strategie bis zu zwei Paare
hinzufügen (`:441`).

| Strategie | Kandidaten der Strategie | Mit Titel |
| --- | ---: | ---: |
| `heading_content` | höchstens 1 | höchstens 3 |
| `paragraph` | höchstens 1 | höchstens 3 |
| `sentence` | konservativ höchstens 1.048.576 | konservativ höchstens 1.048.578 |

`heading_content` sammelt ab der ersten passenden Überschrift den
Rest des Textes. Seine einzige innere Abbruchbedingung setzt eine
Leerzeile voraus. `paragraph` teilt bei zwei aufeinanderfolgenden
Zeilenumbrüchen, die nach der Bereinigung fehlen
(`src/web/bots/processor.rs:339` und `:389`).

Für `sentence` bestehen `p` Paare aus mindestens `2p` nichtleeren
Sätzen. Jeder Satz benötigt mindestens ein Nicht-Leerzeichen aus dem
decodierten Text. Zwei Sätze belegen verschiedene Textstellen, und
Weglassen kurzer Sätze ändert daran nichts (`:420`, Satztrennung
`:271`). HTML-Entitäten erzeugen aus einer Darstellung mindestens
derselben Länge höchstens zwei Unicode-Skalarwerte. Das Zusammenfügen
der Textknoten fügt nur Zeilenumbrüche hinzu. Die Anzahl der
Nicht-Leerzeichen aus einem HTTP-Body mit `B` Byte bleibt so höchstens
`B`. Bei frei wählbarem `min_length` ergibt sich
`floor(B/2)` als sichere Obergrenze für Satzpaare. Für
einen einzeiligen ASCII-Text ohne Markup ergibt die notwendige Trennung
mit je einem Leerzeichen die engere Schranke
`floor((B+1)/4)`, also 524.288 Satzpaare bei 2 MiB.
Die allgemeine Schranke ist konservativ. Sie sagt nicht, dass die
größte Anzahl erreicht wird oder dass die Paare unterschiedliche
Hashes haben und geschrieben werden.

Eine feste obere Stop-Latenz folgt daraus nicht. Schreibsperren, I/O
und die Dauer der einzelnen Transaktion haben im Scheduler keine
garantierte Wanduhrgrenze. Eine Multiplikation der konservativen
Paarzahl mit rund 120 ms ergibt knapp 35 Stunden als reine
Rechnung bei gleicher Zeit je neuem Paar. Die Messung deckt bis zu
256 Paare ab und trägt keine solche Zeitprognose.

## Übernommen

Der frische Status enthielt keine früheren Testerfolge.

## Übersprungen

Der Quick-Bericht führt keine übersprungenen Bereiche. Separate Tiefenläufe gehörten nicht zu diesem Kandidatenlauf.

## Lücken

- unsafe code in crates/airust-pdf-backend/src/document.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json
- unsafe code in crates/airust-pdf-backend/src/ffi.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json
- unsafe code in crates/airust-pdf-backend/src/rendering/text_rasterizer.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json

Die drei bekannten Backend-Hinweise aus PDFMIRI1 bleiben im Bericht.
Für diese Nachbesserung gab es keinen eigenen Tiefenlauf.

## Überschneidung mit <neighbour project>

Zeiten in Europe/Berlin. Der <neighbour project>-Messtreiber war ab 07:25:09
aktiv. Die Rotprobe startete um 08:08:51 bei Minutenlast 2,27 und
endete mit dem erwarteten Exit 101. Der Quick startete um 08:10:49
bei Minutenlast 3,03 und endete um 08:31:07. Der Messtreiber war
beim Quick-Start aktiv. Die bis dahin bekannte Regel prüfte die
sichtbaren Benchmark-Kinder, nicht den Messtreiber.

Die protokollierte Prüfung im Zwei-Sekunden-Takt von 08:14:23 bis
08:31:06 fand kein laufendes Benchmark-Kind. Auch bei den
Stichproben vor diesem Intervall war keins sichtbar. Vor 08:14:23
liegt keine lückenlose Prozessbeobachtung vor. Die höchste
protokollierte Minutenlast war 10,10 um 08:14:23. Der Quick lief
nach der ausdrücklichen Anweisung zu Ende und wurde nicht
angehalten. Um 08:27:50 war der Messtreiber erstmals nicht
mehr sichtbar. Belege stehen in `maschinenauslastung.log` und
`ueberschneidung.log`.

`fuzz-pdf-short` endete nach der Korpuswiedergabe. INITED und DONE meldeten beide 1519 Einheiten.
