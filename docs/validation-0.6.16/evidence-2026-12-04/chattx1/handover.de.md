# CHATTX1

Commit `ba33d5090f191205c3d2d413035a833011cb20b6` auf `1393da831d8d9b81c641566102b84d6428d3d091`, Zweig `opt/CHATTX1`.

Die Route versucht weiterhin die Speicherung, nachdem die Antwort bereitsteht, und liefert auch bei SQLite-Fehlern ihre normale Antwort aus. Sie fügt Frage und Antwort ein und aktualisiert den Zeitstempel im selben Commit. Die Einzeloperation add_message behält ihre Signatur und liefert die eingefügte ID.

Der Regressionstest legt einen vorhandenen Verlauf mit festem Vorher-Zeitstempel an. Ein TEMP-Trigger kann die zweite Nachricht verweigern. Beim Erfolg werden Reihenfolge, Inhalt, Konfidenz und aktualisierter Zeitstempel geprüft, beim Fehler der alte Verlauf und sein alter Zeitstempel. Beide Prüfungen öffnen die Datei neu. Das Labor verweigert zusätzlich die erste Nachricht oder das Zeitstempel-Update. Die vollständig serialisierte Routen-Antwort wurde für jede Variante verglichen.

Gezählt wurde mit dem SQLite-Commit-Hook nur während des Routenaufrufs. Der Hook erlaubt jeden Commit, die gezielt ausgelösten Fehler treten vor dem Commit auf. Die Aufbauten, TEMP-Trigger und die Wiederöffnung sind von der Zählung ausgenommen. A und A2 stammen aus unabhängigen Archiven der Basis, B aus einem Archiv des Kandidaten, alle mit eigenen Cargo-Zielordnern und mit rusqlite/hooks nur im Labor. Die Spalten nennen SQLite-Commits, in Klammern Schreibereignisse an der Chat-Tabelle für updated_at.

| Weg und Auslösepunkt | A | A2 | B |
| --- | ---: | ---: | ---: |
| chat_pair-success | 2 (2) | 2 (2) | 1 (1) |
| chat_pair-first | 1 (1) | 1 (1) | 0 (0) |
| chat_pair-last | 1 (1) | 1 (1) | 0 (0) |
| chat_pair-stamp | 0 (0) | 0 (0) | 0 (0) |

Die .reply-Dateien sind für jeden Fall über alle drei Arme bytegleich. Die vollständigen Protokolle enthalten die Basis-Rotproben und die grünen Kandidatenläufe.

Quick `20261204T121901Z-2e6dd405` bestanden.
Ausgeführt: fmt/default, clippy-default/default, clippy-all/default, test-default/default (277 bestanden, 0 ignoriert), test-all/default (1081 bestanden, 3 ignoriert).
Übernommen: contracts/default, controller/default, pdf-backend/default.
Übersprungen: keine.
Die Web-Routentests liegen in keiner Miri-Gruppe. Es gab keine Zeitmessung.
