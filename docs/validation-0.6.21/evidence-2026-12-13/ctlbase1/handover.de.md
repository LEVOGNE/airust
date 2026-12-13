# CTLBASE1

Zweig `opt/CTLBASE1`, Commit `9e3992e` auf `2f55862`. Geändert sind Teststeuerung, Controller-Tests und die zugehörigen Absätze in `docs/TESTPLAN.md`.

Quick ohne brauchbare Baseline wählt alle konfigurierten kurzen Fuzz-Läufe, `concurrency/short` und die Miri-Gruppen, deren Pfade das vorhandene Unsafe-Muster im aktuellen Rust-Baum treffen. Der Bericht nennt den Rückfall und den Grund pro Auswahl. Abgebrochene oder fehlgeschlagene Zusatzprüfungen verhindern eine neue Baseline. Mit gesundem Manifest bleibt die Auswahl beim Inhaltsvergleich. Ohne Baseline und Git-HEAD bleibt der bisherige Berichtshinweis. Wiederverwendung, Exit-Codes, Berichtsformat und Abbruchsemantik verwenden die bestehende Steuerung.

## Geänderte Erwartung und Rotprobe

| Fall im vorhandenen Erstlauf-Test | Basis | Kandidat |
| --- | ---: | ---: |
| Sauberer HEAD enthält bereits die Risikodatei, Status fehlt | 0 kurze Läufe | 1 kurzer Lauf |
| Status danach entfernt und Risikodatei geändert, kumulativer Zähler | 1 | 2 |

Die synthetische Kurzprüfung ist jetzt eine Concurrency-Prüfung, damit das Testsetup einen Bereich aus der neuen Rückfallregel abbildet. Der erste Lauf muss die bereits committete Änderung erfassen. Der zweite Statusverlust darf diesen Fall erneut auslösen. Die übrigen bestehenden Tests wurden nicht geändert.

`verify.sh` hält Befehle, Ausgaben, Laufdauer und Exit-Codes fest. Dieselbe Testdatei läuft für die Rotprobe gegen bytegleiches `scripts/testctl.py` aus dem Basisarchiv. Sechs Fälle scheitern dort, drei Kontrollen bleiben grün. Auf dem Kandidaten bestehen alle 55 Controller-Tests. Der Planabgleich meldet 40 Konfigurationen und übereinstimmende Dokumentation. Die Controller-Tests ersetzen Fuzz- und Miri-Ausführung durch lokale Fixtures; der Kandidaten-Quick nutzt den regulären Plan.

## Ausgeführt

| Prüfung | Ergebnis | Dauer |
| --- | --- | ---: |
| Rotprobe auf `2f55862` | Exit 1, 6 erwartete Fehlschläge und 3 grüne Kontrollen | 5 s |
| Controller-Tests auf `9e3992e` | Exit 0, 55 bestanden | 44 s |
| `plan --check` auf `9e3992e` | Exit 0, 40 Konfigurationen | siehe Log |
| `quick --candidate` mit frischem Status | Exit 0, 15 Bereiche bestanden | 19 min 18 s |

Quick `20261213T140459Z-fab7b0c5` lief laut Bericht auf `9e3992eef594ff44c0284ee5b205e7be5727d6c6`. Die acht Standardbereiche brauchten zusammen 465,8 s, einschließlich 41 s Lastpause im All-Features-Test. Der Rückfall brauchte zusätzlich 687,5 s für `concurrency/short` und die sechs kurzen Fuzz-Läufe (Lexical, Knowledge, Memory, MCP, Model Worker und PDF), einschließlich Kompilierung. PDF allein brauchte 274,0 s. Die Gesamtdauer enthält auch die Steuerung zwischen den Bereichen. Der Bericht enthält den Rückfallgrund je Auswahl, und der isolierte Status weist die neu angelegte Baseline diesem Lauf zu. In den sechs Suchbudgets wurde kein Absturz gefunden.

Quick und Vorprüfungen liefen nacheinander mit maximal vier Cargo-Jobs, `nice -n 10` und `ionice -c2 -n7`. Pause 15:08:31–15:09:12 Uhr Berlin bei einem Rückgang der Minutenlast von 8,84 auf 4,58. AIRust hatte zum Start des Messfensters einen fremden Cargo-Test als Hintergrundlast gemeldet. Die Laufzeit gilt für diesen einzelnen Lauf mit frischem Zielordner und ist keine Schätzung für einen warmen Lauf.

## Übernommen

Quick rechnete aus dem frischen Status keine früheren Ergebnisse an.

## Übersprungen

Der Controller meldete keine übersprungenen Bereiche. Cargo meldete drei ignorierte Tests im All-Features-Test und zwei in `concurrency/short`. Der Rückfall wählte keine Miri-Gruppe, da die Treffer des bestehenden Unsafe-Musters außerhalb aller Gruppen lagen. Tiefe Profile lagen außerhalb des Kandidaten-Quick.

## Lücken

- Der Quick meldet drei Dateien im PDF-Backend außerhalb der Miri-Gruppen: `src/document.rs`, `src/ffi.rs` und `src/rendering/text_rasterizer.rs`. Die Controller-Tests decken die Auswahl einer passenden Miri-Gruppe mit einer lokalen Fixture ab.
- Für einen späteren Vergleich gegen eine ausdrücklich genannte Integrationsbasis wären ein vom Release-Thread bestätigter Git-Commit, sein reproduzierbares Eingabemanifest und ein Test der gezielten Inhaltsdifferenz sowie des Rückfalls bei fehlender Basis nötig.

`belege.sha256` enthält die Prüfsummen für Übergabe, Diff, Testbefehle und Ergebnisbelege.
