# LRSPLIT1

Commit 94bc27d60b71fddc86fadf6b515642d9a5f2ef82 auf 36c3a742868a42af6fdf9e1b207305d4fb254e06.

120 Beispiele, 60 Gruppen. A und A2 benötigen jeweils 120 Hexformatierungen und 120 Parse-Aufrufe, B jeweils null. Referenzvergleich für vier Seeds und vier Holdout-Prozentsätze einschließlich leerer Partitionen.

Basis, Basiskopie und Kandidat im Verhaltenstest grün. Die Fehlervariante liest den Digest-Präfix in Little-Endian. Rot an digest_prefix_preserves_grouped_split_indices.

Quick-Kandidat 20261203T062314Z-1ca53211, 8 Bereiche ausgeführt, 0 übernommen, 0 übersprungen, 0 Lücken. Zielordner <host> Beide Clippy-Konfigurationen mit -D warnings bestanden. Die neuen Integrationstests fallen in keine der konfigurierten Miri-Gruppen.

Quelldifferenzen der Laborarme mit prepare-run.py reproduzierbar. Geänderte Quelldateien und Hashes in A/A2/B/rot unter sources.json. Counts und Lauf-IDs in result.json, vollständiger quick-Beleg in quick.json. nice 19, höchstens vier Baujobs.
