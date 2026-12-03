# TFIDFDOCS1
    
Zweig opt/TFIDFDOCS1, Commit 7686850bbca89a2ce9891e097bb6cf84041fa6f0 auf 0f8e232b4ea5e3e02902d50878c1a6360a81f4c5. Speicher für den Antwortplatz bleibt auch bei leerer oder nur aus Leerraum bestehender Eingabe erhalten.

## Deterministischer Nachweis

Eingabebytes für die tiefe Kopie in docs; zwei vollständige Trainingsaufrufe je Fall, TfidfAgent und ContextAgent<TfidfAgent>. Die Vorhersagen werden nach dem Zählen abgefragt. zaehlung.tsv enthält die vollständigen Zahlen und die Prüfsumme der Ausgaben je Fall. 4 Fälle. A und A2 stammen aus unabhängigen Archiven der Basis und stimmen in allen Zählungen und Ausgaben überein. Das vollständige Ausgabeorakel von B stimmt mit A überein. Die Dateien A.out, A2.out und B.out enthalten die ungekürzten Belege.

## Verhaltenstest und Fehlervariante

Der Regressionstest empty_inputs_keep_response_positions_across_train_and_append bestand auf Basis und Kandidat. Die im eigenen Target neu übersetzte Fehlervariante scheiterte am benannten Test. rot-test.log enthält die verletzte Zusicherung. Die vollständigen Laboränderungen gegenüber dem jeweiligen Git-Stand stehen in den fünf *-labor.patch. Die Cargo-Targets waren je Arm getrennt.

## Kandidatenprüfung

quick --candidate 20261203T043320Z-1a28da8d auf 7686850b. 8 Prüfbereiche ausgeführt, 0 übernommen, 0 übersprungen, 0 Lücken. Clippy für Standard und alle Features bestand mit -D warnings. All-Features-Tests {'failed': 0, 'ignored': 3, 'passed': 1034}. Die drei planmäßig ignorierten Fälle sind die beiden nur über ihre Elterntests gestarteten Hilfstests und der große Memory-Grenztest für das schwere Profil. Eigener Zielordner <host>



Alle Builds mit nice 19 und höchstens vier Cargo-Jobs. Die Zahlen sind Operations- bzw. Speicherzählungen.
