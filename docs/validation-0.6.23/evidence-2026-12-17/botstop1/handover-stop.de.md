# BOTSTOP1

Zweig `opt/BOTSTOP1`, Commit und Basis stehen in `candidate` und `basis`.
Die Basis enthält BOTFINISH1 und PROCCLAIM1.

## Ausgeführt

- Mit einer Barriere nach dem ersten gespeicherten Paar stoppt der
  Scheduler einen echten Processor gegen eine isolierte SQLite-Datenbank.
  Der laufende Worker hält die Sperre. Ein Start vor seinem Ende scheitert.
  Der Worker speichert beide Paare der reservierten Quelle und lässt die
  zweite auf `pending`. Der Supervisor schließt den Lauf mit `error`,
  `Stopped by request` und 2/2 ab. Von zwei gleichzeitigen Neustarts
  erhält genau einer den Eintrag und schließt die zweite Quelle mit 1/1 ab.
- Die Bereinigung mit einer veralteten Lauf-ID lässt einen Nachfolger
  eingetragen. Das Crawler-Szenario liefert die erste Seite über einen
  Testabruf und blockiert die zweite. Der Stop beendet den wartenden Abruf,
  behält den bestätigten Eintrag und speichert den Abschluss mit 1/1.
- Für die Rotprobe werden in einem Kandidatenarchiv die vorzeitige
  Freigabe am Stop und die Bereinigung ohne Lauf-ID wieder eingesetzt.
  Der reguläre Stop nutzt anschließend wieder die vollständige Implementierung.

- Rotprobe im getrennt gebauten Archiv. Die Scheduler-Tests erkennen die
  vorzeitige Freigabe und das Entfernen eines Nachfolgers (4 bestanden,
  2 fehlgeschlagen, Exit 101). Der Crawler-Test erkennt die vorzeitig freie
  Map separat (1 fehlgeschlagen, Exit 101). Der Patch steht in `rot.diff`.
  Der vorhandene PROCBOT1-Fehlerfall und `tests/web.rs` sind unverändert.

- Frischer Kandidaten-Quick `20261217T035736Z-ec365fd4` auf `f2f8d47ebf6825c3fccc413f23b6a81b9acb8862`, Exit 0, 1912 Sekunden im Wrapper, 15 Bereiche grün. Das All-Features-Testfeld zählt 1135 bestanden, 4 ignoriert. Der Testprozess ist auf vier Threads begrenzt.
- Ausgeführt wurden `fmt/default`, `clippy-default/default`, `clippy-all/default`, `test-default/default`, `test-all/default`, `contracts/default`, `controller/default`, `pdf-backend/default`, `concurrency/short`, `fuzz-lexical/short`, `fuzz-knowledge/short`, `fuzz-memory/short`, `fuzz-mcp/short`, `fuzz-model-worker/short`, `fuzz-pdf/short`.

## Änderung für HTTP-Clients

| Zugriff | Bisher | Jetzt |
| --- | --- | --- |
| `POST /api/bots/:id/stop` bei laufendem Bot | 200 mit `{"success":true}`, Sperre sofort entfernt | 200 mit demselben Körper als Bestätigung der Anforderung, auch bei erneutem Stop während der Bot noch registriert ist |
| Bot-Status während noch Arbeit läuft | `running: false` direkt nach Stop | `running: true` bis Arbeit und Abschluss fertig sind |
| Sofortiges `POST /api/bots/:id/start` | Konnte trotz auslaufender Arbeit einen weiteren Lauf anlegen | Bei weiter laufendem Bot HTTP 500, `Bot is already running`; nach Ende wieder möglich |
| Laufliste nach einem Stop | Lauf konnte ohne Endzeit auf `running` bleiben | Nach Abschluss `error`, Endzeit, `Stopped by request` und die gezählten Ergebnisse |

Für den CHANGELOG. Ein Stop bestätigt jetzt die Anforderung. Der Bot bleibt
bis zum Ende seiner Arbeit als laufend registriert. Gestoppte Läufe
erscheinen mit Endzeit und Zählern in der Laufliste.

Der Processor beobachtet das Signal vor der nächsten Quelle. Die laufende
Quelle wird vollständig verarbeitet. Die Höchstdauer hängt daher vom Rest
der aktuellen Quelle, Paartransaktionen und Schreibsperren ab. Es gibt
keine feste Wanduhrgrenze. Ein wartender Crawler-Abruf wird beim nächsten
Poll fallengelassen. Er wartet dafür weder auf DNS (dort 5 Sekunden Timeout)
noch auf HTTP (30 Sekunden Timeout). Synchrone Abschnitte wie HTML-Verarbeitung
und SQLite können bis zur Rückkehr aus dem jeweiligen Aufruf verzögern.

## Quell-Latenz

Beobachtet auf dem Tower, eine Messung des Debug-Testprogramms aus dem
grünen Kandidaten-Quick. 21 Wiederholungen in einem Prozess, sieben je
Größe, je Wiederholung eine neue SQLite-Datei. Der Timer reicht vom Signal
nach dem Claim bis zur Rückkehr des Processors. Der separate Abschluss in
`bot_runs` liegt außerhalb des Intervalls. Alle Quellen und Paare sind
synthetisch. Der Lauf verwendete kein Netzwerk.

Laufbeginn 05:30:35 und Ende 05:35:27 (Exit 0). Die Minutenlast lag vor
dem Start bei 5,29 und unmittelbar danach bei 5,18. Vor und nach dem Lauf
war kein anderer AIRust-Bau oder Test und kein <neighbour project>-Benchmark sichtbar.
Die unabhängigen Akzeptanztests ohne Benchmark-Argument und der Miri-Lauf
eines anderen Projekts sind im Start- und Endprotokoll eingetragen. Eine
Vorprüfung ohne Start wurde wegen eines noch nicht zugeordneten Cargo-
Prozesses abgewiesen. Die Zuordnung wurde vor dem Start anhand des
Kindprozesses überprüft. Messprogramm und Auswertungsplan blieben gleich.

| Paare | Quellbytes | Wiederholungen | Median µs | Maximum µs |
| ---: | ---: | ---: | ---: | ---: |
| 2 | 84 | 7 | 223191 | 290726 |
| 64 | 2688 | 7 | 7764724 | 8870932 |
| 256 | 10752 | 7 | 30805632 | 35690889 |

Die Werte beschreiben diesen Testaufbau und seine protokollierte Hostlast.
Die 21 unveränderten Einzelwerte, einschließlich des größten Werts,
stehen in `messung/rohwerte.log`. Programm- und Quellprüfsummen, Commit
und Startbedingungen stehen im selben Ordner.

## Übernommen

Der frische Status enthielt keine früheren Testerfolge.

## Übersprungen

Der Quick-Bericht führt keine übersprungenen Bereiche. Separate Tiefenläufe gehörten nicht zu diesem Kandidatenlauf.

## Lücken

- unsafe code in crates/airust-pdf-backend/src/document.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json
- unsafe code in crates/airust-pdf-backend/src/ffi.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json
- unsafe code in crates/airust-pdf-backend/src/rendering/text_rasterizer.rs is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json

HTTP-Folgen sind aus den unveränderten Routen und den Scheduler-Tests
abgeleitet. Der neue Abbruchtest kontrolliert einen ersetzten Abruf.
Damit sind eine reale Netzwerkstrecke und die Wanduhrdauer eines externen
Abrufs ungeprüft. Die Quell-Latenzprüfung endet mit der Rückkehr des
Processors, vor dem UPDATE des Supervisors.

Die erste Rotprobe mit einem schon genutzten Cargo-Zielordner ist
verworfen. Cargo startete darin ein altes Testprogramm mit vier
BOTFINISH1-Tests. Der Wrapper erkannte die fehlenden Stop-Tests.
`rot-cache-vorlauf.log` hält diesen Versuch fest. Die gültigen
Rotproben und der Quick verwenden getrennte neue Build-Verzeichnisse.

`fuzz-pdf-short` endete nach der Korpuswiedergabe. INITED und DONE meldeten beide 1519 Einheiten.
