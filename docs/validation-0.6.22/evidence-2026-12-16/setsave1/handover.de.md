# SETSAVE1

`opt/SETSAVE1` auf `9559e60`, Kandidat `2a098e6`. Geändert sind `src/web/routes.rs` und `tests/web_token.test.cjs`.

Bei einem SQLite-Schreibfehler lieferte `POST /api/query` für `/settings` bisher HTTP 200 mit `Settings updated: …` und `settings_changed`. Jetzt gibt der Handler den Datenbankfehler als HTTP 500 und `text/plain; charset=utf-8` zurück. Das entspricht `update_settings`, im Router auf `POST /api/settings` registriert. Die Klartextantwort enthält keine Einstellungsänderung. Das Terminal zeigt den Fehler über seinen bestehenden Fehlerpfad. Die Erfolgsantwort ist durch einen Vergleich der vollständigen JSON-Bytes abgesichert, einschließlich Feld- und Änderungsreihenfolge.

Der SQLite-TEMP-Trigger sitzt nur auf der Testverbindung. Er lässt die Änderung an `theme` zu und verweigert bei `/settings light red background` den zweiten Schreibvorgang. Nach erneutem Öffnen entspricht die gesamte Einstellungstabelle dem Stand vor der Anfrage, einschließlich `theme=dark`. Der bisherige Rollback-Test des direkten Einstellungsendpunkts bleibt erhalten.

Beim Lesen der benachbarten Routen fällt ein weiterer absichtlich ignorierter Schreibfehler in derselben Chat-Route auf. `add_chat_pair` wird weiterhin nach den bisherigen CHATTX1-Regeln behandelt. In den benachbarten Handlern `get_settings`, `update_settings` und den Chat-Schreibrouten gibt es keinen weiteren ignorierten Datenbank-Schreibaufruf. Der Bot-Scheduler verwirft getrennt davon zweimal `finish_bot_run`, außerhalb der untersuchten Routen.

## Ausgeführt

- Rust-Rotprobe mit Originalcode aus dem Basisarchiv und ausschließlich überlagertem Testmodul. Exit 101. Der neue Fehlertest beobachtet HTTP 200 statt 500. Bytegenauer Erfolg und direkte Einstellungstransaktion bestehen auf der Basis.
- `node --test tests/web_token.test.cjs`, Exit 0, alle 13 Tests ausgeführt. Der neue Test beobachtet genau einen `POST /api/query`, die Klartext-Fehlermeldung im Terminal sowie den unveränderten Theme-Zustand und DOM-Wert.
- Frischer `quick --candidate` `20261216T180443Z-ae6c57dd` auf `2a098e6`, Exit 0, 15 Bereiche bestanden in 20 min 21 s. Ausgeführt wurden die acht Standardbereiche, `concurrency/short` und alle sechs kurzen Fuzz-Läufe. In den Suchbudgets wurde kein Absturz gefunden. Beide Chat-Einstellungstests stehen namentlich grün im All-Features-Log.
- Maximal vier Cargo-Jobs, `nice`, `ionice`, separater Ziel- und Statusordner. Zwei Lastpausen von zusammen 81 s sind protokolliert. AIRust meldete zum Beginn des Messfensters zwei fremde Cargo-Läufe als Begleitlast.

## Übernommen

Keine früheren Ergebnisse angerechnet.

## Übersprungen

Quick meldete keine übersprungenen Bereiche. Cargo meldete drei ignorierte All-Features- und zwei ignorierte Concurrency-Tests. Der Rückfall wählte keine Miri-Gruppe. Kein eigener Tiefenlauf.

## Lücken

- Quick meldet weiterhin die drei bekannten PDFMIRI1-Treffer außerhalb der Miri-Gruppen.
- Der SQLite-Fehler wurde deterministisch per Trigger erzeugt. Eine volle Platte oder eine blockierte Produktionsdatenbank war nicht Teil der Prüfung.
- Der Terminalpfad ist mit Node und simulierten Fetch-Antworten geprüft. Kein realer Browserlauf.
