# SEMDUP1

Commit a5d58809e97396d8af028d2797274b5015eb203a auf f732db5ad2127b527add6d0dc130e0f3dd40436a.

128 IDs mit je sieben UTF-8-Bytes. Bei A und A2 je 128 Kopien und 896 kopierte Bytes für die Duplikatprüfung, bei B jeweils null. Enthalten sind Tests auf Vorrang des früheren Fehlers, ausbleibende Inferenz und unveränderte Vektoren. Der Test für späten Providerfehler bleibt im semantischen Testsatz.

Basis, Basiskopie und Kandidat im Verhaltenstest grün. Die Fehlervariante validiert den Text vor der Duplikatprüfung derselben Position. Rot an batch_duplicate_precedes_validation_only_at_the_same_position.

Quick-Kandidat 20261203T061916Z-7f7b0fa1, 1 Bereiche ausgeführt, 7 übernommen, 0 übersprungen, 0 Lücken. Zielordner <host> Beide Clippy-Konfigurationen mit -D warnings bestanden. Die Maschine unterbrach den ersten Lauf vor dessen Abschluss. Sieben bereits erfolgreiche Bereiche auf demselben Stand wurden übernommen, pdf-backend/default wurde separat erfolgreich ausgeführt. Die neuen Integrationstests fallen in keine der konfigurierten Miri-Gruppen.

Quelldifferenzen der Laborarme mit prepare-run.py reproduzierbar. Geänderte Quelldateien und Hashes in A/A2/B/rot unter sources.json. Counts und Lauf-IDs in result.json, vollständiger quick-Beleg in quick.json. nice 19, höchstens vier Baujobs.
