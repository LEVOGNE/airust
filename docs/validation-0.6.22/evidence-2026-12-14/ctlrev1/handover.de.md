# CTLREV1

`opt/CTLREV1` auf `6a2cf7f`, Kandidat `a51b47b`. Geändert sind `scripts/testctl.py` und `tests/testctl_test.py`.

Der Bericht nennt den HEAD des Git-Arbeitsbaums der ausgeführten Controller-Datei, den vollständigen Ziel-Commit, den Controller-Digest und Pfad sowie Digest des geladenen Plans. Die JSON-Felder heißen `invoking_checkout`, `target_commit`, `controller_sha256` und `plan`. Die Identitätszeile in der Textausgabe enthält dieselben Angaben. Der Plan-Digest wird aus denselben Rohbytes berechnet, die beim Laden dekodiert werden.

`invoking_checkout.clean` bezeichnet den gesamten aufrufenden Git-Arbeitsbaum. `invoking_checkout.controller_clean` und `plan.clean` weisen den Git-Zustand der beiden Dateien separat aus. Bei einem Plan in einem anderen Git-Arbeitsbaum bezieht sich `plan.clean` auf diesen Arbeitsbaum. Ohne Git-Information steht für HEAD oder Sauberkeit `null`. Ein externer Plan und ein loser Controller behalten ihren Digest. Unterschiedliche aufrufende und geprüfte Commits erscheinen als Hinweis. Der Hinweis zählt nicht als Prüffehler.

Die Auswahl und die Berechnung der Fingerprints verwenden weiterhin dieselben Eingaben. Die geänderte Controller-Datei hat erwartungsgemäß einen neuen Digest und kann damit alte Fingerprints entwerten.

## Ausgeführt

- Rotprobe mit bytegleichem Controller aus `git archive 6a2cf7f` und den sechs neuen Tests. Exit 1. In allen sechs Fällen fehlte `invoking_checkout` bei ansonsten bestandenem Aufruf.
- Controller-Suite auf `a51b47b`, Exit 0, 65 Tests bestanden. Die sechs neuen Tests decken ältere und gleiche Zielrevision, getrenntes `--root` mit relativem externem `--plan`, lokale Änderungen an Controller und Plan, Quick mit einer unbeteiligten lokalen Änderung sowie eine lose Controller-Datei ohne Git-HEAD ab. Alle 59 bestehenden Tests sind unverändert. Der Planabgleich meldet 40 Konfigurationen, Exit 0.
- Frischer `quick --candidate` unter `20261214T064555Z-c6794cd9` auf `a51b47bedcd803db6cd8fd686c82ee57f21c5197`, Exit 0. Acht Standardbereiche (472,1 s), `concurrency/short` und alle sechs kurzen Fuzz-Läufe (zusammen 688,6 s). Gesamtdauer 19 min 24 s. In den sechs Suchbudgets wurde kein Absturz gefunden. Das Buildlog bestätigt den Pfad `local-lab/wt-CTLREV1`. Die Controller-Suite im Quick zählt 65 bestandene Tests.
- JSON und Text nennen denselben aufrufenden und geprüften Commit. Arbeitsbaum, Controller und Plan werden als sauber ausgewiesen. Beide SHA-256-Angaben stimmen mit separat berechneten Prüfsummen überein. Quick meldet keine Abweichung der Commits.
- Maximal vier Cargo-Jobs, eigener Ziel- und Statusordner, `nice -n 10`, `ionice -c2 -n7`. Lastpause von 07:52:01 bis 07:52:51 Uhr Berlin im Controller-Bereich. AIRust meldete zum Beginn des Fensters einen fremden Cargo-Testlauf als Begleitlast.

## Übernommen

Der frische Quick rechnete keine früheren Ergebnisse an.

## Übersprungen

Der Controller meldete keine übersprungenen Bereiche. Cargo meldete drei ignorierte All-Features-Tests und zwei ignorierte Tests in `concurrency/short`. Der Rückfall wählte keine Miri-Gruppe. Die nächtliche Routine und die tiefen Konfigurationen des realen Plans waren nicht Teil der Prüfung.

## Lücken

- Der Quick meldet die drei bekannten PDFMIRI1-Treffer außerhalb der Miri-Gruppen (`document.rs`, `ffi.rs`, `rendering/text_rasterizer.rs`). Die Entscheidung steht in `43b0883`.
- `--rev` ist über isolierte Git-Fixtures des Nightly-Profils geprüft. `full --rev` verwendet dieselbe Erfassung. Ein echter Full-Lauf war nicht beauftragt.
- Werkzeugversionen stammen weiterhin aus dem aufrufenden Kontext der Steuerung. Eine spätere Änderung müsste die Werkzeugabfragen im tatsächlichen Arbeitsbaum mit der Umgebung der jeweiligen Prüfung ausführen, deren Cache danach trennen und die Wirkung auf Fingerprints und Wiederverwendung gesondert absichern.

`belege.sha256` enthält die Prüfsummen für Übergabe, Diff, Testbefehle und Belege.
