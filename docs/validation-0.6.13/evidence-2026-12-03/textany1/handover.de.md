# TEXTANY1
    
Zweig opt/TEXTANY1, Commit 716c048a43497db7ac771c4232f13ad596631c33 auf 0f8e232b4ea5e3e02902d50878c1a6360a81f4c5. Nur Any ohne Phrase kann den Kandidaten aufgrund der bereits nachgewiesenen Posting-Mitgliedschaft annehmen.

## Deterministischer Nachweis

Filteraufrufe, besuchte Any-Tokens und für All gelesene Tokens. Die Signaturen enthalten Ergebnis-IDs, Score-Bits, Erklärungen, Phrasenspannen, Fortschritt und Abbruchfehler. zaehlung.tsv enthält die vollständigen Zahlen und die Prüfsumme der Ausgaben je Fall. 268 Fälle. A und A2 stammen aus unabhängigen Archiven der Basis und stimmen in allen Zählungen und Ausgaben überein. Das vollständige Ausgabeorakel von B stimmt mit A überein. Die Dateien A.out, A2.out und B.out enthalten die ungekürzten Belege.

## Verhaltenstest und Fehlervariante

Der Regressionstest any_candidates_follow_current_postings_after_replacement_and_removal bestand auf Basis und Kandidat. Die im eigenen Target neu übersetzte Fehlervariante scheiterte am benannten Test. rot-test.log enthält die verletzte Zusicherung. Die vollständigen Laboränderungen gegenüber dem jeweiligen Git-Stand stehen in den fünf *-labor.patch. Die Cargo-Targets waren je Arm getrennt.

## Kandidatenprüfung

quick --candidate 20261203T044455Z-62583fc0 auf 716c048a. 8 Prüfbereiche ausgeführt, 0 übernommen, 0 übersprungen, 0 Lücken. Clippy für Standard und alle Features bestand mit -D warnings. All-Features-Tests {'failed': 0, 'ignored': 3, 'passed': 1034}. Die drei planmäßig ignorierten Fälle sind die beiden nur über ihre Elterntests gestarteten Hilfstests und der große Memory-Grenztest für das schwere Profil. Eigener Zielordner <host>

Miri shared-index. Ein neuer Test bestanden, 1.69 s Aufrufdauer nach Vorbau, 0.70 s laut Testprogramm.
Miri shared-index,advanced-search,execution. Ein neuer Test bestanden, 3.86 s Aufrufdauer nach Vorbau, 2.85 s laut Testprogramm.
fuzz-lexical/short bestand. Das Protokoll dokumentiert das begrenzte Suchbudget.

Alle Builds mit nice 19 und höchstens vier Cargo-Jobs. Die Zahlen sind Operations- bzw. Speicherzählungen.
