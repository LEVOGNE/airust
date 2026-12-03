# FUZZKB1 Rotprobe

Zweig `opt/FUZZKB1` (`d627417`), auf `work-0.6.13` als `41bab86`. Geprüft auf `7668d54` vom Analyse-Agenten am 2026-12-03, Einzeltest `training_restore_covers_legacy_json_unicode_and_malformed_inputs` in `tests/knowledge_snapshots.rs`.

Produktvariante (`produktvariante.patch`): `KnowledgeBase::load_bounded` validiert nur Beispiele mit Metadaten. Dadurch wird ein älteres Trainingsbeispiel ohne Metadaten mit negativem Gewicht angenommen.

- Unveränderter Stand: bestanden (`original.log`).
- Variante mit der Kampagne vor FUZZKB1: bestanden (`alte-kampagne.log`). Die alte Kampagne lud bei ungeradem erstem Byte nur mit einem Byte zu wenig und prüfte das Ergebnis des exakten Ladens nicht gegen eine Erwartung.
- Variante mit der neuen Kampagne: gescheitert mit Exit 101 an `tests/support/fuzz_knowledge.rs:54` (`left: Some([... "weight": -1.0 ...])`, `right: None`) (`neue-kampagne.log`).
- Rücknahme: bestanden, `git diff` und `git status --porcelain` leer (`ruecknahme.*`).

Das Orakel stellt die Implementierung nach (UTF-8, `Vec<TrainingExample>`, `validate`). Es ist ein Regressionsanker, keine unabhängige Referenz. Host-Pfade sind durch `<tmp>`, `<lab>` und `<repo>` ersetzt.
