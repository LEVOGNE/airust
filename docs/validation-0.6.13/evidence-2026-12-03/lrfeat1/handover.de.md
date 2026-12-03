# LRFEAT1

Commit 36c3a742868a42af6fdf9e1b207305d4fb254e06 auf e1ecc0dc40372eeedd7038b8f090e727858d6055.

Eigene Tokenstrings und durchlaufene Dokument-Bigramme. Eine Anfrage mit einem Token auf 256 Dokumenttokens: 257/255 auf 0/0. Mit zwei Anfragetokens: 258/255 auf 0/255. Sechs Merkmale bitweise, Modell-JSON und Reihenfolge samt Score-Bits gegen die besitzende Referenz verglichen.

Basis, Basiskopie und Kandidat im Verhaltenstest grün. Die Fehlervariante lässt auch bei zwei Anfragetokens das Bigramm aus. Rot an borrowed_features_preserve_bits_model_and_ranked_hits.

Quick-Kandidat 20261203T055422Z-1a5aa35c, 8 Bereiche ausgeführt, 0 übernommen, 0 übersprungen, 0 Lücken. Zielordner <host> Beide Clippy-Konfigurationen mit -D warnings bestanden. Die neuen Integrationstests fallen in keine der konfigurierten Miri-Gruppen.

Quelldifferenzen der Laborarme mit prepare-run.py reproduzierbar. Geänderte Quelldateien und Hashes in A/A2/B/rot unter sources.json. Counts und Lauf-IDs in result.json, vollständiger quick-Beleg in quick.json. nice 19, höchstens vier Baujobs.
