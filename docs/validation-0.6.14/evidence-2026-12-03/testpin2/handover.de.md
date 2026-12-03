# TESTPIN2 – Byte-Fixtures für Beleg und Feedback-Ledger

Commit `ebb4402` auf `c75fe50`, Zweig `opt/TESTPIN2`. Das Repository enthält einen neuen Integrationstest und vier Fixture-Dateien. Der Erzeuger liegt im Labor. `git archive 47cd007` lieferte seine AIRust-Quelle. `bash erzeugen.sh` schrieb Beleg-JSON, dessen Fingerabdruck sowie beide Ledger-Dateien mit dem historischen Programm. Die Revisionskennungen stehen in `staende.txt` und die Dateihashes in `fixture-bytes.sha256`.

Drei Fakten bilden eine Kette. Die transitive Regel liefert drei Beweise, der letzte verwendet alle drei Fakten. Die Eingaben enthalten feste IDs, Unicode, Anführungszeichen und Rückstriche. Das gefüllte Ledger erhält zwei Ereignisse in umgekehrter ID-Reihenfolge mit unterschiedlichen Bewertungen. Das leere Ledger verankert die Darstellung der Revision null.

Der Test vergleicht den öffentlichen Export und den Export nach Import der Fixture direkt mit deren Bytes. Sowohl der zuerst erzeugte als auch der importierte Beleg müssen den gespeicherten Fingerabdruck liefern. Die vier Sollwerte werden im Test ausschließlich über include_str! gelesen.

Die Rotprobe vertauscht in einer separaten Archivkopie die Reihenfolge von checksum und data im Beleg-Umschlag. Der neue Test scheitert am Vergleich gegen die ursprünglichen Bytes. Nach Wiederherstellung der Quelldatei ist der Rücknahmediff leer und derselbe Einzeltest besteht.

Der Einzeltest besteht auf 47cd007 sowie auf ebb4402. Quick --candidate 20261203T231721Z-7ef16bfa führte acht Bereiche aus, alle bestanden, darunter Clippy, Format und der neue Test im Lauf mit allen Features. Keine separate Fuzz-Kampagne. Die Testdatei gehört zu keiner Miri-Gruppe.
