# DELTX1

Commit `44301a7c4582fdead63e078d49014339dccc3639` auf `1393da831d8d9b81c641566102b84d6428d3d091`, Zweig `opt/DELTX1`.

Chat, Kategorie, Vektorsammlung und Bot werden jeweils in einer SQLite-Transaktion gelöscht. Fehler der einzelnen Anweisungen behalten ihren HTTP-Status und den bisherigen Text. Fehler beim Öffnen der Transaktion tragen das Präfix des ersten Schritts, Fehler beim Commit das Präfix des letzten. Das Lösen der Kategoriezuordnung erhält den Trainingsdatensatz.

Der Regressionstest legt pro Tabelle zwei Gruppen in einer echten DB-Datei an, erzwingt im letzten Schritt einen Fehler per TEMP-Trigger oder lässt die Route erfolgreich durchlaufen, schließt die Verbindung und vergleicht jede Spalte aller betroffenen Tabellen nach dem erneuten Öffnen. Die Laborvarianten prüfen zusätzlich die erste Anweisung und beim Bot auch die mittlere.

Gezählt wurde mit dem SQLite-Commit-Hook nur während des Routenaufrufs. Der Hook erlaubt jeden Commit, die gezielt ausgelösten Fehler treten vor dem Commit auf. Die Aufbauten, TEMP-Trigger und die Wiederöffnung sind von der Zählung ausgenommen. A und A2 stammen aus unabhängigen Archiven der Basis, B aus einem Archiv des Kandidaten, alle mit eigenen Cargo-Zielordnern und mit rusqlite/hooks nur im Labor. Die Spalten nennen SQLite-Commits.

| Weg und Auslösepunkt | A | A2 | B |
| --- | ---: | ---: | ---: |
| chats-success | 2 | 2 | 1 |
| chats-first | 0 | 0 | 0 |
| chats-last | 1 | 1 | 0 |
| categories-success | 2 | 2 | 1 |
| categories-first | 0 | 0 | 0 |
| categories-last | 1 | 1 | 0 |
| vector_collections-success | 2 | 2 | 1 |
| vector_collections-first | 0 | 0 | 0 |
| vector_collections-last | 1 | 1 | 0 |
| bots-success | 3 | 3 | 1 |
| bots-first | 0 | 0 | 0 |
| bots-last | 2 | 2 | 0 |
| bots-middle | 1 | 1 | 0 |

Die .reply-Dateien sind für jeden Fall über alle drei Arme bytegleich. Die vollständigen Protokolle enthalten die Basis-Rotproben und die grünen Kandidatenläufe.

Quick `20261204T120803Z-db72a3e4` bestanden.
Ausgeführt: fmt/default, clippy-default/default, clippy-all/default, test-default/default (277 bestanden, 0 ignoriert), test-all/default (1081 bestanden, 3 ignoriert), contracts/default, controller/default, pdf-backend/default (16 bestanden, 0 ignoriert).
Übernommen: keine.
Übersprungen: keine.
Die Web-Routentests liegen in keiner Miri-Gruppe. Es gab keine Zeitmessung.
