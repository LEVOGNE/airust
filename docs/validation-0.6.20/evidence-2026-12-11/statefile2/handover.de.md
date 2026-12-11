# STATEFILE2

Zweig `opt/STATEFILE2`, Commit `151c7ce` auf `b6c3608`. Geändert ist ausschließlich `tests/cli.rs`. Der Ausgangsstand vor STATEFILE1 ist `fc6eea3`; sein Archiv erhält nur dieselbe Testdatei.

## Echter Stopp

Der Integrationstest startet das echte CLI-Binary im Vordergrund in einem privaten temporären Verzeichnis. Hauptdienst und Konsole verwenden zwei benachbarte Loopback-Ports innerhalb des vom Runner bereitgestellten Bereichs. Der Test wartet auf die Startmeldung seines eigenen Kindprozesses und auf HTTP 200 von `/api/status`. Er gleicht die PID in `server.json` mit der PID des Kindes ab und ruft anschließend `airust stop` im selben Verzeichnis auf.

Geprüft sind Exit-Code 0, die vollständige Erfolgsmeldung mit PID, leeres stderr, das tatsächlich empfangene SIGTERM und der reaped Kindprozess. Danach muss `server.json` fehlen. Bei einem Testfehler beendet der Wächter ausschließlich das von diesem Test gestartete Kind. Außerhalb des Runners ohne Portvorgaben verwendet der Test ein freies benachbartes Loopback-Paar.

## Aufräumen nach regulärem Serverende bleibt offen

`src/bin/airust.rs:273–276` erreicht den PID-Abgleich erst nach Rückkehr von `web::start_server`. Dessen drei frühe Rückgaben bei Port-, Bindungs- oder Sicherheitsfehler liegen hinter derselben Vorprüfung, die der CLI-Einstieg bereits vor `run_web_server` durchführt. Der gestartete Server bleibt im Betriebsloop. Neustart und Reset kehren in diesen Loop zurück. `airust stop` sendet SIGTERM, sodass der Zielprozess die Bereinigungsstelle nach dem Loop nicht erreicht. Ein Test über diesen öffentlichen Weg kann den PID-Abgleich deshalb nicht sauber auslösen. Er bleibt ohne Produktänderung offen.

## Nachweise

- Kandidat mit allen Features sowie unveränderter Ausgangscode `fc6eea3` mit `web`: Der gezielte Test besteht jeweils. Beide Protokolle zeigen HTTP 200 auf `127.0.0.1:23880`, Stopp-Exit 0, echten SIGTERM-Abgang und entfernten Zustand.
- Rotprobe im getrennten Kandidatenarchiv: Nur das Entfernen der Zustandsdatei im Stopp-Befehl entfällt. Der Test erreicht die abschließende Dateiprüfung und scheitert mit `stop left server.json behind`. Das Signal wird weiterhin zugestellt. Für den offenen PID-Abgleich bei regulärer Rückkehr gibt es keine Rotprobe.
- Quick `20261211T025149Z-02ed9bd6` auf dem sauberen Kandidaten mit vier Cargo-Jobs. Acht Bereiche ausgeführt, keine Ergebnisse übernommen. Standardfeatures 279 bestanden, alle Features 1.122 bestanden und 3 ignoriert, PDF-Backend 16 bestanden. Der neue Test steht namentlich als bestanden im All-Features-Log. Kein Miri- oder Fuzz-Lauf.
