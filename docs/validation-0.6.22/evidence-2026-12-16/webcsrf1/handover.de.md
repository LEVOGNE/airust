# WEBCSRF1

`opt/WEBCSRF1` auf SETSAVE1 `2a098e6`. `3ad7b11` entfernt den ungenutzten `X-CSRF-Token`-Header, das Cookie-Muster und den Cookie-Zugriff aus dem Terminal. `87d5dec` ergänzt Router-Tests mit echter Herkunftsmiddleware und temporärer SQLite-Datenbank. Geändert sind `src/web/static/app.js`, `tests/web_token.test.cjs` und das Testmodul in `src/web/mod.rs`.

## Origin-Entscheidung

Der Konsolenport liefert ausschließlich `/ws/console` und keine Seite oder Haupt-API-Aufrufe (`src/web/mod.rs:334–351`). Die Hauptseite spricht die eigene API an und enthält keinen Konsolenclient. Eine TLS-Terminierung vor AIRust kann dem Browser trotzdem einen HTTPS-Origin geben, während das Backend eine HTTP-Verbindung sieht. Der vorhandene Vergleich akzeptiert HTTPS mit passendem Host und Port (`src/web/security.rs:112–126`). Die Dokumentation berücksichtigt Reverse Proxies und empfiehlt Transportverschlüsselung außerhalb vertrauenswürdiger Netze (`docs/SECURITY.md:17,25–29`, `docs/MIGRATION-0.1.9.md:35–43`). Ein Vergleich mit dem Backend-Schema würde so eine bisher zulässige Konfiguration ablehnen. Schritt 3 entfällt deshalb. Die neue Matrix belegt den HTTPS-Fall im Router. Ein echter TLS-Proxy ist darin nicht beteiligt.

## Betroffene Aufrufer bei der separat vorgeschlagenen Pflicht zur Herkunftsangabe

- Betrifft externe `curl`-Aufrufe und Skripte, die auf Loopback ohne Bearer und ohne Herkunftsheader schreiben. Vertreter sind die Einstellungsroute, Multipart-Importe und bodylose Aktionen wie das Archivieren eines Chats. `docs/SECURITY.md:25–29` und `docs/MIGRATION-0.1.9.md:35–43` beschreiben die bisherige Zulassung von Kommandozeilenclients.
- Im Repository bildet der neue Test `headerless loopback` genau dieses Verhalten für drei schreibende Routen ab. Bestehende reine Handler- und DB-Tests umgehen die Middleware. Die vorhandenen Bearer-Router-Tests und die GET-Anleitung im README sind von der vorgeschlagenen Schreibregel nicht betroffen.
- In den versionierten Betriebsanleitungen, Skripten und Beispielen wurde kein aktiver header- und tokenloser Schreibaufruf an die AIRust-Web-API gefunden. Die `/api/embed`-POSTs in `examples/reference_profiles/mod.rs` und `scripts/reference_embeddings.py` richten sich an Ollama. Nicht versionierte Betreiberautomatisierung wurde nicht geprüft.

## Ausgeführt

- Node-Rotprobe auf `2a098e6` mit überlagertem Test und unveränderter Terminaldatei. Exit 1, ein erwarteter Fehlschlag. Das alte Skript setzt `X-CSRF-Token` auf den leeren String. Auf `87d5dec` fehlen Header und Cookie-Zugriff, 13 Node-Tests ausgeführt und bestanden, Exit 0.
- Ein gezielter Rust-Router-Test auf `87d5dec`, Exit 0. Die Matrix prüft 21 Requests im Prozess. JSON-Einstellungen (`POST /api/settings`), Multipart-Import (`POST /api/import/tatoeba`) und Archivieren ohne Body (`POST /api/chats/:id/archive`) durchlaufen sieben Fälle: passender HTTP- und HTTPS-Origin, fremder Origin, `null`, falscher Port, `Sec-Fetch-Site: cross-site` und bisher zugelassener Loopback-Aufruf ohne Token und Herkunftsheader. Erfolg führt zur jeweiligen Zustandsänderung. Bei HTTP 403 bleiben Einstellungstabelle, Chatzeile, Trainingsdaten und Anzahl der In-Memory-Beispiele gleich. Der Test selbst dauerte 10,52 s. Die Buildzeit im Log umfasst die Lastpausen.
- Frischer `quick --candidate` `20261216T184750Z-18bae46e` auf `87d5dec2f847e439649ff7ebff2d54de2f50ae6d`, Exit 0, 15 Bereiche bestanden in 21 min 44 s. Acht Standardbereiche, `concurrency/short` und alle sechs kurzen Fuzz-Läufe liefen. In den Suchbudgets wurde kein Absturz gefunden. Der Router-Test steht namentlich grün im All-Features-Log.
- Maximal vier Cargo-Jobs, `nice`, `ionice`, separate Ziel- und Statusordner. Die Router-Prüfung pausierte 19:28:35–19:45:21 und 19:45:56–19:46:56 Uhr Berlin, insgesamt 17 min 46 s. Die zwei späteren Quick-Pausen dauerten zusammen 119 s und lagen im Standardtestteil. Begleitlast waren Abnahmetests von Rusterpret, ein fremder Miri-Lauf und zeitweise ein Release-Test von AIRust. Der Router-Build wurde nach Ende des Release-Tests und bei einer Minutenlast unter 8 fortgesetzt.

## Übernommen

Keine früheren Ergebnisse angerechnet. Der Quick hat einen eigenen frischen Status.

## Übersprungen

Quick meldete keine übersprungenen Bereiche. Cargo meldete drei ignorierte All-Features- und zwei ignorierte Concurrency-Tests. Der Rückfall wählte keine Miri-Gruppe. Kein eigener Tiefenlauf. Für Schritt 3 gab es aufgrund der Proxy-Kompatibilität keine Implementierung und daher keine Rotprobe.

## Lücken

- Kein realer Browser- oder TLS-Proxy-Lauf. Die betreffenden Router-Fälle verwenden kontrollierte Request-Header und temporäre Daten.
- Die drei bekannten PDFMIRI1-Treffer erscheinen weiterhin als Miri-Lücken.
- Die vorgeschlagene Pflicht zum Herkunftsnachweis bei header- und tokenlosen Schreibanfragen ist eine gesonderte Eigentümerentscheidung. Sie ist hier nur über die Betroffenenliste und den bestehenden Router-Vertrag belegt.

Der Produktdiff von SETSAVE1 entspricht dem übernommenen Stand `6ea7b1c`. `belege.sha256` enthält die Prüfsummen für Übergabe, Diff, Testbefehle und Belege.
