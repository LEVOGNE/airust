# WEBASK1

Zweig `opt/WEBASK1`, Kandidat `9e0b576`, Basis `1363bad`. Ein Commit mit Terminal, Node-Tests, README und STARTUP.

- Chat-Titel enthalten höchstens 60 vollständige Unicode-Codepunkte. Geprüft sind Emoji an Position 59 und 60 und die unveränderte Frage im nachfolgenden Request.
- Die Seite prüft die tatsächliche UTF-8-Länge vor jedem Frage-Request und vor dem Anlegen eines Chats. 4.096 Bytes gehen durch, 2.049 Umlaute werden lokal abgewiesen.
- Bei Fehlern mit `text/plain` wertet die Seite höchstens 2.048 Bytes aus dem Antwortstream aus und zeigt höchstens 512 Codepunkte über die bestehende Textausgabe. 401 und JSON-Fehler behalten ihre Behandlung. Der Test zeigt, dass wie HTML aussehender Klartext wörtlich ausgegeben wird.
- `styles.css` enthält helle Grundfarben für Hintergrund und Text. Die Seite lädt nach erfolgreicher Statusprüfung oder Anmeldung das gespeicherte Theme aus `GET /api/settings` und übernimmt `light` und `dark` aus `settings_changed`. Ein verspäteter Abruf überschreibt keinen neueren Wechsel. Das helle Theme setzt auch das Farbschema explizit auf hell. Die vorhandenen CRT-Effekte bleiben aktiv.
- README verortet SQLite-Tabellen unter dem administrativen HTTP-Endpunkt mit Bearer. STARTUP nennt den separaten WebSocket-Client der Serverkonsole.

## Node und Rotproben

Node 24.20.0. Alle fünf vorhandenen Tests bestehen auf dem archivierten Ausgangsstand. Alle zehn Tests bestehen auf dem archivierten Kandidaten. Sieben Einzelmutationen scheitern mit einer Assertion im zugehörigen Test. Sie stellen den alten Titelschnitt, die Zeichenzählung für das Bytelimit, die unterdrückte Klartextausgabe, eine zu lange Meldung, den fehlenden Start-Theme-Import, den ignorierten Theme-Wechsel und das Überschreiben durch einen verspäteten Startabruf nach. Die Doku-Gegenprüfung vergleicht beide neuen Aussagen mit der Basis.

Die Tests verwenden die produktive JavaScript-Logik mit Fetch- und DOM-Ersatz. Das sichtbare Ergebnis im Browser und die optische Wirkung des hellen Themes wurden nicht geprüft.

## Quick

`testctl quick --candidate` auf dem sauberen Kandidaten mit vier Cargo-Jobs. Lauf `20261211T022805Z-37e81766` ist grün. Acht Bereiche ausgeführt, keine Ergebnisse übernommen. Standardfeatures 279 bestanden, alle Features 1.121 bestanden und 3 vom Testprogramm ignoriert, PDF-Backend 16 bestanden. Kein Miri- oder Fuzz-Lauf. Die Node-Tests liefen separat.
