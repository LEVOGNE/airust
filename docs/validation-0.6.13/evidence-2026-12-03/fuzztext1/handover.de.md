# FUZZTEXT1 Rotprobe

Zweig `opt/FUZZTEXT1` (`2be9440`), auf `work-0.6.13` als `12d7f9c`. Geprüft auf `7668d54` vom Analyse-Agenten am 2026-12-03, Einzeltest `text_query_mode_checks_overlaps_unicode_and_mixed_operators` in `tests/fuzz_seeds.rs` mit den Features des Fuzz-Ziels `lexical`.

Produktvariante (`produktvariante.patch`): `Phrase::matches` setzt den KMP-Zustand nach einem Treffer auf 0 statt auf den Präfixwert. Überlappende Phrasentreffer gehen dadurch verloren.

- Unveränderter Stand: bestanden (`original.log`).
- Variante mit der Kampagne vor FUZZTEXT1: bestanden (`alte-kampagne.log`); die alte Kampagne hatte keinen Modus für freie Textanfragen.
- Variante mit der neuen Kampagne: gescheitert mit Exit 101 an `tests/support/fuzz_lexical.rs:863` (`left: [(6, 13)]`, `right: [(6, 13), (10, 17)]`) (`neue-kampagne.log`).
- Rücknahme: bestanden, `git diff` und `git status --porcelain` leer (`ruecknahme.*`).

Die Erwartung kommt aus einer Brute-Force-Suche über die Wortfenster dreier fester Dokumente, nicht aus dem Code unter Test. Host-Pfade sind durch `<tmp>`, `<lab>` und `<repo>` ersetzt.
