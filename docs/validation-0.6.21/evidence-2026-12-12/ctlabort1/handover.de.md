# CTLABORT1

Zweig `opt/CTLABORT1`, Commit `297afe9` auf `a9b0239`. Der Diff ändert nur `scripts/testctl.py` und `tests/testctl_test.py`.

Ein beendetes Profil verwendet weiterhin `overall: passed` oder `overall: failed`. Beim Abbruch kommt ein optionales Objekt `termination` hinzu. Es enthält `kind` (`interrupted` oder `controller_error`), Ausnahmetyp und Meldung. Berichte erfolgreicher Läufe und alte Berichte behalten ihr Format. Ein SIGINT im Runner speichert den begonnenen Bereich als `incomplete` und beendet anschließend die Auswahl. Abgeschlossene Bereiche behalten ihre bisherigen Einträge. Ein Abbruch setzt keinen neuen Quick-Baseline-Stand, wenn die Auswahl noch lief.

Der Controller gibt seine Sperre in einem äußeren `finally` frei. Ein fehlgeschlagenes `git worktree remove` wird als Fehler sichtbar und der Controller versucht den Fehlerbericht zu schreiben. Schlägt das Veröffentlichen des Berichts fehl, entfernt der Controller auch eine bereits umbenannte Berichtsdatei. Dadurch bleibt bei simulierter fehlgeschlagener Verzeichnissynchronisierung kein grüner Bericht liegen. Die Ausnahme wird dem Aufrufer weitergereicht.

## Rotprobe und Controller-Tests

`verify.sh` hält Befehle und Logpfade fest. Das Archiv der Basis enthält die sechs neuen Tests und eine per Bytevergleich bestätigte unveränderte `scripts/testctl.py`. Alle sechs Tests scheitern dort. Auf dem sauberen Kandidaten bestehen alle 33 Controller-Tests. Die 27 bestehenden Tests wurden nicht geändert. Die sechs neuen Fälle decken Unterbrechung zwischen zwei Bereichen, Ausnahme vor dem ersten Bereich, Schreibfehler vor und nach Veröffentlichung, fehlgeschlagene Worktree-Entfernung und Unterbrechung eines laufenden Bereichs ab.

## Ausgeführt

- Sechs erwartete Fehlschläge auf der Basis und 33 grüne Controller-Tests auf dem Kandidaten. Der Controller-Bereich des Quick-Laufs hat die 33 Tests erneut ausgeführt und bestanden.
- Eine zusätzliche Probe sendet SIGINT ausschließlich an den von ihr gestarteten Controller. Dessen erster Bereich läuft nachweislich, bevor das Signal eintrifft. Lauf `20261212T221037Z-9a73a78f` endet mit Exit 1, `overall: failed`, `termination.kind: interrupted` und `a/default: incomplete`. Bereich B startet nicht, die Sperre ist frei. Kommando, Ausgabe und JSON-Beleg liegen im Ordner.
- `quick --candidate` mit vier Cargo-Jobs, eigenem Zustand und eigenem Zielordner. Lauf `20261212T220352Z-efe99160` nennt den Commit `297afe9b997d7119b18bda33665effb8aca0a418` und bestand alle acht Bereiche. 279 Standardtests, 1.122 All-Features-Tests und 16 PDF-Backend-Tests bestanden. Es war keine Lastpause nötig.

## Übernommen

Keine Prüfergebnisse übernommen.

## Übersprungen

Keine Quick-Bereiche übersprungen. Drei All-Features-Tests waren ignoriert. Keine Miri-, Fuzz- oder Messläufe.

## Lücken

Die beiden E/A-Fehler beim Berichtsschreiben und die fehlgeschlagene Worktree-Entfernung sind kontrolliert simuliert. SIGTERM, SIGKILL, überlebende Kinder in eigenen Sitzungen und die Host-Zeitgrenze bleiben außerhalb dieses Auftrags.
