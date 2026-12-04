# UTF8TRUNC1

Zweig opt/UTF8TRUNC1, Commit `090b0d2bd396bbfdf64049b5ec69ba4fd0083c79`, Basis `9de8ed61c17c521c15c4981352aa46697a83ad4f`.

Die Kürzung geht vor der Satzsuche bis zur vorherigen UTF-8-Zeichengrenze zurück. Die Rotprobe kompiliert die private Funktion direkt aus dem jeweiligen Git-Objekt mit den beiden unveränderten Unit-Tests aus dem Kandidaten. Der Test für bestehende Schnittgrenzen ist auf beiden Ständen grün. Der Test für übergreifende Zeichen ist auf 9de8ed6 rot (Exit 101) und auf dem Kandidaten grün. Die Dateien *-unit.log enthalten die Originalausgabe.

Der native Prozessortest auf dem Kandidaten prüft die freigegebene Eingangszeile, die erzeugte ausstehende Paarzeile und den Inhalt des freigegebenen Frage-Antwort-Paars.

Quick `20261204T110945Z-0a5f76dd` bestanden. Eigener Zielordner im jeweiligen Worktree.

Ausgeführt: fmt/default, clippy-default/default, clippy-all/default, test-default/default (275 bestanden, 0 ignoriert), test-all/default (1055 bestanden, 3 ignoriert), contracts/default, fuzz-knowledge/short.
Übernommen: controller/default, pdf-backend/default.
Übersprungen: keine.
Lücken im Quick: keine.
Die Web-Tests gehören zu keiner Gruppe in scripts/run_miri.py.
