# CTLSTATUS1

Zweig `opt/CTLSTATUS1`, Commit `659ba67` auf `106e192`. Geändert sind ausschließlich `scripts/testctl.py` und `tests/testctl_test.py`.

Quick und Tiefenplanung prüfen dieselben Erfolgsbelege. Beide Bereichseinträge müssen `passed` sein, mit derselben nicht leeren Run-ID, passendem Fingerprint und lesbaren Zeitstempeln mit Zeitzone bis einschließlich der aktuellen Zeit. Das Bereichsmanifest muss zu seiner ID und den aktuellen Eingaben passen. Ein beschädigter Beleg wird mit Grund in `notes` übergangen. Ein gültiger Fehlschlag für denselben Fingerprint bleibt im Tiefenprofil ein gemeldeter Fehlschlag. Quick behält seine übliche Wiederholung bei.

Statuswurzeln und `baselines` in falscher Form werden über den bestehenden Sicherungspfad gesichert und im Lauf als leer behandelt. Ein fehlendes oder beschädigtes Quick-Baseline-Manifest führt zum Vergleich gegen Git HEAD. Manifestprüfungen liegen vor dem Schreiben neuer Belege. Ein gerade neu geschriebenes Manifest macht einen zuvor beschädigten gemeinsamen Altbeleg im selben Lauf nicht gültig. Fehlende Log- und Gesamtberichtsdateien entwerten einen sonst vollständigen Beleg nicht. Statusformat, Exit-Codes und `termination` aus CTLABORT1 sind unverändert.

## Rotprobe und gesunder Beleg

`verify.sh` hält Befehle und Exit-Codes fest. Die Rotprobe lädt unverändertes `testctl.py` aus dem Basisarchiv und verwendet dieselbe Testdatei wie der Kandidat. Von 14 neuen Tests scheitern alle 13 Schadensfälle auf der Basis (9 Assertions, 4 Fehler), der gesunde Kontrollfall besteht. Alle 47 Tests bestehen auf dem Kandidaten, einschließlich der 33 bestehenden Tests.

`healthy-transfer.py` schreibt mit der Basis einen echten Bereichsstatus und gibt beiden Controller-Ständen anschließend bytegleich denselben Status und dieselben Manifestdateien. Der Controller-Digest ist in dieser Laborprobe auf die Basis festgesetzt, um die normale Fingerprint-Invalidierung nach einer Skriptänderung von der Format- und Wiederverwendungsprüfung zu trennen. Beide Stände rechnen den gleichen Lauf an, ohne einen neuen Bereich auszuführen.

## Ausgeführt

- Rotprobe Exit 1, gesunder Kontrolltest auf der Basis Exit 0, alle 47 Controller-Tests auf dem Kandidaten Exit 0, Übergabe desselben gesunden Status zwischen beiden Ständen Exit 0. Die Befehle und Exit-Codes stehen jeweils in den vollständigen Protokollen.
- Quick `20261213T064544Z-c7a5b084` auf dem sauberen Kandidaten mit vier Cargo-Jobs, eigenem Status und eigenem Zielordner. Der vollständige Kandidat steht im Laufbericht und in `candidate`. Acht Bereiche grün und Exit 0. Standardfeatures 279 bestanden, alle Features 1.122 bestanden, PDF-Backend 16 bestanden. Der Controller-Bereich hat alle 47 Tests erneut ausgeführt und bestanden.
- Start um 07:45:05 MEZ bei beendeter Nachtroutine. Der Lauf war von 07:49:18 bis 07:49:58 MEZ wegen Last pausiert und wurde als derselbe Lauf fortgesetzt. Die Sperre der Nachtroutine wurde nur lesend geprüft. Testfälle und Berichte nutzten ausschließlich eigene temporäre Statusordner.

## Übernommen

Keine Quick-Ergebnisse übernommen. Der gesunde Kontrollstatus wurde in der gezielten Vergleichsprobe von beiden Ständen wie erwartet angerechnet.

## Übersprungen

Keine Quick-Bereiche übersprungen. Drei All-Features-Tests waren ignoriert. Keine Miri-, Fuzz- oder Messläufe.

## Lücken

Die Regressionstests verwenden gezielt beschädigte Testdateien. Über das geprüfte Statusformat und die betroffenen Belegfelder hinaus gibt es keine allgemeine Reparatur oder vollständige Validierung sämtlicher Statusfelder. Verwaiste temporäre Dateien und vorhandene echte Statusdateien bleiben unberührt.
