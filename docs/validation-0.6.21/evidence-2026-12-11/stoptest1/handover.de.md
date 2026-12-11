# STOPTEST1

Zweig `opt/STOPTEST1`, Commit `778e001` auf `3da9e45` für die Version nach 0.6.20. Geändert ist ausschließlich `tests/cli.rs`. `3da9e45` und der eingefrorene Stand `986b4d6` sind für `src` und `tests/cli.rs` quellgleich.

Server und `airust stop` nutzen denselben `TestChild`. Ein Statusfehler oder das Zehn-Sekunden-Timeout beim Stoppen führt zu `kill`, `wait` und einem Testfehler. Nach beobachtetem Exit liest der Test beide Pipes über den Guard. Exit 0, die vollständige Erfolgsmeldung mit PID, leeres stderr, SIGTERM am Server und das fehlende `server.json` bleiben die Erfolgskriterien.

## Rotprobe

Zwei getrennte Git-Archive mit eigenen Cargo-Zielordnern ersetzen nur den Status an der Warteschleife. Beide Varianten fragen den echten Kindprozess ab. Erst nach beobachtetem Exit 0 liefern sie statt `Ok(Some(status))` einen `io::Error` mit dem festen Text `STOPTEST1 injected try_wait error`. `verify.sh` enthält die Befehle und die Logs enthalten die expandierten Cargo-Aufrufe. Die beiden Einbau-Diffs und der Rücknahme-Diff liegen bei.

Die Probe belegt die Weitergabe eines Statusfehlers. Eine noch laufende Instanz wird in dieser Probe nicht beendet, da der Exit bereits beobachtet wurde. Timeout und Aufräumen beim Unwind wurden nicht separat provoziert. Die Portlücke zwischen Reservierung und Serverstart liegt außerhalb des Auftrags.

## Ausgeführt

- Alte Schleife auf `3da9e45` mit injiziertem Fehler: der gezielte Test besteht trotz protokolliertem Exit 0 und Statusfehler. Neue Schleife mit derselben Probe: der Test scheitert mit `could not query stop process status: STOPTEST1 injected try_wait error`.
- Nach Rücknahme ist die Testquelle bytegleich mit dem Kandidaten. Der gezielte Normaltest besteht. Er belegt HTTP 200 über Loopback, Stop-Exit 0, SIGTERM am Server und das entfernte `server.json`.
- `quick --candidate` lief mit vier Cargo-Jobs im eigenen Zielordner. Der Bericht zu `20261211T220408Z-0ce41110` nennt `778e0012a661caee5126ac2ef7ad08412c9ecfbd`. Alle acht Bereiche bestanden. 279 Standardtests, 1.122 All-Features-Tests und 16 PDF-Backend-Tests bestanden. Der Stopp-Test steht namentlich als bestanden im All-Features-Log.
- Quick pausierte bei einer Minutenlast von 9,39 von 23:07:44 bis 23:08:26 MEZ und setzte denselben Lauf bei 4,62 fort. Die Pause steht in `maschinenauslastung.log`.

## Übernommen

Keine Prüfergebnisse übernommen.

## Übersprungen

Keine Quick-Bereiche übersprungen. Drei All-Features-Tests wurden von Cargo als ignoriert gemeldet. Keine Miri-, Fuzz- oder Messläufe.

## Lücken

Die Rotprobe löst den Statusfehler erst am bereits beendeten Kind aus. Das Beenden eines noch laufenden Kinds in diesem Fehlerpfad ist damit ebenso wenig separat geprüft wie das Zehn-Sekunden-Timeout und das Aufräumen beim Unwind.
