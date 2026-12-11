# WEBTOKEN1

Zweig `opt/WEBTOKEN1`, Kandidat `aacb157`, Basis `74fc136`. Der Diff steht in `kandidat.diff`. Diese Änderung betrifft den HTTP-Zugang zum Web-Terminal.

## Verhalten

Nach dem Rendern sendet das Terminal genau einen zusätzlichen GET an `/api/status`. Der Handler in `src/web/routes.rs` liest seinen Zustand unter `state.read()`. Der Rust-Test vergleicht den Antwortkörper mit und ohne konfigurierten Token und prüft, dass die Chatliste leer bleibt. Er ruft den Router mit produktiver Zugriffsmiddleware direkt auf und prüft bei fehlendem sowie falschem Token HTTP 401 mit identischem Klartext.

Die verdeckte Tokenzeile verarbeitet die Eingabe separat. Ein akzeptierter Token liegt im privaten Speicher der API-Instanz und wird als Bearer-Header für gleichursprüngliche `/api/`-Aufrufe gesetzt. Der CSRF-Header bleibt Teil der Schreibanfragen. Bei einem späteren 401 wird der Token verworfen und die Abfrage wieder eingeblendet. Abgewiesene Schreibanfragen werden nicht wiederholt.

## JavaScript und Rotproben

Alle fünf Node-Tests bestehen auf den archivierten Kandidatendateien. Sie prüfen den einmaligen Statusaufruf ohne Token, 401 ohne JSON, Abbruch, Formatgrenzen, ungültigen und gültigen Token, erneute Abfrage, Bearer und CSRF, Einschränkung auf den API-Pfad sowie 403, Zeitüberschreitung und Netzwerkfehler. Der Test blockiert Zugriffe des Tokenpfads auf Web Storage, Verlauf und Terminalprotokoll. Der Modus ohne Node meldet `skipped: node not found`.

`red-status` stellt im Archiv die alte Abhängigkeit vom JSON-Fehlercode wieder her. Der Test scheitert, weil die Tokenzeile bei Klartext-401 verborgen bleibt. `red-header` entfernt im zweiten Archiv das Setzen des Bearer-Headers. Der Test scheitert, weil die Statusprüfung die Tokenzeile weiterhin offen hält. Beide Quellen, Diffs und Logs sind in der Prüfsummenliste erfasst.

## Offene Browserprüfung

Darstellung und Maskierung im gerenderten Terminal, tatsächlicher Fokus und Verhalten von Passwortmanagern sind ohne Browser ungeprüft.

## Quick

`testctl quick --candidate` mit vier Cargo-Jobs auf dem sauberen Kandidaten. Lauf `20261211T020629Z-0fdab94c` ist grün. Acht Bereiche ausgeführt, keine Ergebnisse übernommen. Standardfeatures 279 bestanden, alle Features 1.121 bestanden und 3 vom Testprogramm ignoriert, PDF-Backend 16 bestanden. Der neue Router-Test steht namentlich als bestanden im All-Features-Log. Der Lauf hat keine Miri- oder Fuzz-Kampagne gestartet. Der Node-Test wurde separat ausgeführt, da sein Aufruf in `test.sh` liegt.

Anfragen mit Bearer-Header folgen keinen Weiterleitungen. Die vorhandenen Terminal-API-Pfade liefern ihre Antworten direkt.
