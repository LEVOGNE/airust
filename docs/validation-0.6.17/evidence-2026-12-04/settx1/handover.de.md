# SETTX1

Basis 4cd2a19500a05964e7dcafbe3c8077fdad4c23fd. Kandidat fd8308084f1d67a80eca5438ee4a3116f21a6d71.

SQLite-Commit- und Rollback-Hooks wurden nach dem Aufbau der Testdaten auf derselben Verbindung installiert. Die Zählung umfasst allein den Handler. Vorher und nach dem Schließen aller Verbindungen und erneutem Öffnen wird der gesamte Inhalt von settings sortiert ausgegeben. Ein TEMP-Trigger lehnt den tatsächlich letzten INSERT ab, unabhängig von der HashMap-Reihenfolge.

| Fall | A (Commits / Rollbacks) | A2 | B |
| --- | ---: | ---: | ---: |
| put-false | 256 / 0 | 256 / 0 | 1 / 0 |
| chat-false | 3 / 0 | 3 / 0 | 1 / 0 |
| put-true | 255 / 1 | 255 / 1 | 0 / 1 |
| chat-true | 2 / 1 | 2 / 1 | 0 / 1 |
| validate | 0 / 0 | 0 / 0 | 0 / 0 |

PUT mit 256 Paaren und Chat mit drei Änderungen ergeben im Erfolg bytegleiche gespeicherte Schlüssel und Werte. JSON-Objekte der PUT-Erfolgsantwort werden für den Bytevergleich nach Schlüsseln geordnet. Die HashMap erzeugt bereits zwischen A und A2 verschiedene Feldfolgen. Die Rohantworten sind in den Logs enthalten. Chat-Erfolg und -Fehler liefern die gleiche vollständige JSON-Antwort auf allen drei Ständen. Der PUT-Fehler liefert HTTP 500 mit identischem Text. Anzahl, Namens- und Wertlänge, Sprache sowie leeres PUT wurden mit null Commits und null Rollbacks geprüft.

Auf der Basis hinterlässt der letzte Schreibfehler 255 neue PUT-Schlüssel bzw. die ersten beiden Chat-Änderungen. B erhält in beiden Fällen nach erneutem Öffnen jeden Ausgangswert. Die Rotprobe ersetzt den gemeinsamen Schreibweg durch Einzel-Commits. Der Test scheitert am Vergleich nach Neuöffnung, nach Rücknahme ist der Quelldiff leer und der Test grün.

Quick 20261204T141732Z-4c30eecc auf dem Kandidaten bestanden.
executed fmt/default, clippy-default/default, clippy-all/default, test-default/default (277 Tests), test-all/default (1086 Tests), contracts/default
reused controller/default, pdf-backend/default
skipped keine
