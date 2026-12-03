# REASONFP1
    
Zweig opt/REASONFP1, Commit cd9e76c3e6f6ca575cc09bd8fb951ce7b721737e auf 0f8e232b4ea5e3e02902d50878c1a6360a81f4c5. Der erste Fingerabdruck wird erst an der bisherigen Stelle im akzeptierten Vorschlag berechnet. Die Ablage gehört zu einer bestimmten Regel und zu genau einem infer-Aufruf.

## Deterministischer Nachweis

Aufrufe von Rule::fingerprint. Verglichen wird das vollständige ReasoningResult als JSON einschließlich Beweis, Abbruchgrund und Reihenfolge. zaehlung.tsv enthält die vollständigen Zahlen und die Prüfsumme der Ausgaben je Fall. 13 Fälle. A und A2 stammen aus unabhängigen Archiven der Basis und stimmen in allen Zählungen und Ausgaben überein. Das vollständige Ausgabeorakel von B stimmt mit A überein. Die Dateien A.out, A2.out und B.out enthalten die ungekürzten Belege.

## Verhaltenstest und Fehlervariante

Der Regressionstest each_proposal_uses_its_own_rule_fingerprint_in_each_inference bestand auf Basis und Kandidat. Die im eigenen Target neu übersetzte Fehlervariante scheiterte am benannten Test. rot-test.log enthält die verletzte Zusicherung. Die vollständigen Laboränderungen gegenüber dem jeweiligen Git-Stand stehen in den fünf *-labor.patch. Die Cargo-Targets waren je Arm getrennt.

## Kandidatenprüfung

quick --candidate 20261203T050955Z-51837846 auf cd9e76c3. 8 Prüfbereiche ausgeführt, 0 übernommen, 0 übersprungen, 0 Lücken. Clippy für Standard und alle Features bestand mit -D warnings. All-Features-Tests {'failed': 0, 'ignored': 3, 'passed': 1034}. Die drei planmäßig ignorierten Fälle sind die beiden nur über ihre Elterntests gestarteten Hilfstests und der große Memory-Grenztest für das schwere Profil. Eigener Zielordner <host>



Alle Builds mit nice 19 und höchstens vier Cargo-Jobs. Die Zahlen sind Operations- bzw. Speicherzählungen.
