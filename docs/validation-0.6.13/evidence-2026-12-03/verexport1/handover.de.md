# VEREXPORT1
    
Zweig opt/VEREXPORT1, Commit 8da495dd1b7a883ab6d638629701473f85643057 auf 0f8e232b4ea5e3e02902d50878c1a6360a81f4c5. Im direkten und im eingebetteten Export bleiben die ID-Ordnung, Tombstones, Journal, Float-Werte und Bytegrenzen erhalten.

## Deterministischer Nachweis

Elemente im temporären Eintragsvektor und im Vektor der Versionsköpfe. Speicherzählung je einzelner Serialisierung. Die Signatur umfasst das vollständige Ergebnis einschließlich der Fehlerkategorie. zaehlung.tsv enthält die vollständigen Zahlen und die Prüfsumme der Ausgaben je Fall. 16 Fälle. A und A2 stammen aus unabhängigen Archiven der Basis und stimmen in allen Zählungen und Ausgaben überein. Das vollständige Ausgabeorakel von B stimmt mit A überein. Die Dateien A.out, A2.out und B.out enthalten die ungekürzten Belege.

## Verhaltenstest und Fehlervariante

Der Regressionstest snapshot_sequences_preserve_head_order_tombstones_and_float_bytes bestand auf Basis und Kandidat. Die im eigenen Target neu übersetzte Fehlervariante scheiterte am benannten Test. rot-test.log enthält die verletzte Zusicherung. Die vollständigen Laboränderungen gegenüber dem jeweiligen Git-Stand stehen in den fünf *-labor.patch. Die Cargo-Targets waren je Arm getrennt.

## Kandidatenprüfung

quick --candidate 20261203T050151Z-ef9de830 auf 8da495dd. 8 Prüfbereiche ausgeführt, 0 übernommen, 0 übersprungen, 0 Lücken. Clippy für Standard und alle Features bestand mit -D warnings. All-Features-Tests {'failed': 0, 'ignored': 3, 'passed': 1034}. Die drei planmäßig ignorierten Fälle sind die beiden nur über ihre Elterntests gestarteten Hilfstests und der große Memory-Grenztest für das schwere Profil. Eigener Zielordner <host>

fuzz-memory/short bestand. Das Protokoll dokumentiert das begrenzte Suchbudget.

Alle Builds mit nice 19 und höchstens vier Cargo-Jobs. Die Zahlen sind Operations- bzw. Speicherzählungen.
