# CTLFOCUS1

`opt/CTLFOCUS1` auf `0bc1589`, Kandidat `4b2438f`. Geändert sind `scripts/testctl.py` und `tests/testctl_test.py`.

Der automatische Nightly-Fokus verwendet dieselbe Restbudgetentscheidung wie der erste Start. Die Rangfolge innerhalb der gewählten Art bleibt bestehen. Passt kein Bereich, bleibt alles sichtbar fällig. Ein expliziter Fokus hat Vorrang.

Nach zwei aufeinanderfolgenden Ergebnissen `incomplete` oder `unavailable` mit demselben Fingerprint überlässt die Konfiguration die Fokuswahl einem startbaren Bereich einer anderen Art mit überalterter Abdeckung. Der verschobene Versuch bleibt in `deferred_due` und erscheint in `known_failures` mit ursprünglicher Run-ID, Ergebnis und Log. Dadurch bleibt der Lauf rot. Ein erster Wiederholungsversuch behält seine Priorität. Ein neuer Fingerprint beginnt die Zählung neu. Der gespeicherte Versuch erhält bei Wiederholung eine zusätzliche Markierung. Frühere Statusdateien bleiben lesbar, sie liefern ohne Markierung keinen Beleg für eine Wiederholung. Die zusätzliche Notiz „nothing due“ entfällt, wenn nur bekannte Fehler vorliegen.

## Ausgeführt

- Rotprobe mit bytegleichem Controller aus `git archive 0bc1589` und den vier neuen Tests. Exit 1. Auf der Basis scheitern die Budgetgrenze und das Verdrängen nach wiederholtem `unavailable`. Die Kontrollen für einen einzelnen `incomplete`-Versuch und einen bekannten `failed` bleiben grün. Der Test erzeugt zunächst einen `unavailable`-Beleg, lässt die erste Wiederholung in der ersten automatischen Nacht laufen und prüft die fremde Art in der zweiten automatischen Nacht.
- Controller-Suite auf `4b2438f`, Exit 0, 59 Tests bestanden. Alle 55 bestehenden Tests sind unverändert. Der Planabgleich meldet 40 Konfigurationen und übereinstimmende Dokumentation, Exit 0.
- Frischer `quick --candidate` unter `20261213T200325Z-ff08c3ba`, laut Bericht auf `4b2438fbe09871ad8968973e8e7080cf8e5453d4`, Exit 0. Acht Standardbereiche (497,0 s), `concurrency/short` und alle sechs kurzen Fuzz-Läufe (zusammen 700,1 s). In den sechs Suchbudgets wurde kein Absturz gefunden. Gesamtdauer 20 min 03 s. Das Buildlog bestätigt den Pfad `local-lab/wt-CTLFOCUS1`. Die Controller-Suite im Quick zählt ebenfalls 59 bestandene Tests.
- Maximal vier Cargo-Jobs, eigener Ziel- und Statusordner, `nice -n 10`, `ionice -c2 -n7`. Der Lauf pausierte im All-Features- und im Controller-Bereich, zusammen 68 s laut den Berliner Zeitstempeln. AIRust meldete zum Beginn des Fensters den fremden Cargo-Testlauf aus `<neighbour project>` als Begleitlast.

## Übernommen

Der frische Quick rechnete keine früheren Ergebnisse an.

## Übersprungen

Der Controller meldete im Quick keine übersprungenen Bereiche. Cargo meldete drei ignorierte All-Features-Tests und zwei ignorierte Tests in `concurrency/short`. Der Rückfall wählte keine Miri-Gruppe. Kein eigener Tiefenlauf auf dem realen Plan.

## Lücken

- Der Quick meldet weiterhin die drei bekannten PDFMIRI1-Treffer außerhalb der Miri-Gruppen (`document.rs`, `ffi.rs`, `rendering/text_rasterizer.rs`). Die Entscheidung aus PDFMIRI1 steht in `43b0883`.
- Die zwei Nightly-Fehler und ihre Kontrollen sind in isolierten Fixtures geprüft. Die nächtliche Routine und ihre Statusdaten waren nicht Teil des Laufs.

Der Versionszweig wurde durch die Übergabe nicht geändert. `belege.sha256` enthält die Prüfsummen von Übergabe, Diff, Testbefehlen und Belegen.
