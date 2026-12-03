# FEEDBACKQ1

Zweigspitze 6518752 auf fed33e8. Beim Reranking wird der Fingerabdruck der Anfrage nach den bisherigen Prüfungen für das erste gültige Dokument gebildet. Jedes weitere Dokument durchläuft die Leer- und Längenprüfungen, bevor das Basismodell die erste Anfrage bekommt. Der Schlüssel-Vektor wächst erst mit gültigen Dokumenten.

| Dokumente | Normalisierungen A/A2 → B | Anfragen-Hashes A/A2 → B |
|---:|---:|---:|
| 0 | 0 → 0 | 0 → 0 |
| 1 | 1 → 1 | 1 → 1 |
| 128 | 128 → 1 | 128 → 1 |

A und A2 lieferten dieselben Zählungen und Ausgaben. Die Ergebnisspuren auf A/A2/B enthalten Score-Bits, vollständige Anpassungen, Aufrufzahl des Basismodells und Fehler. Die Spuren sind bytegleich. Bei 1.000 Dokumenten und einem Leertext an Position 1, 2 oder 1.000 gab das Modell auf allen Armen null Aufrufe ab. Der Spitzenheap für die erste ungültige Zeile blieb bei 1 B. fehlerheap.rs und {A,A2,B}/fehlerheap enthalten alle Zählwerte.

Der neue Test prüft leere und zu große Batches, leere Dokumente, Roh- und Normalisierungsgrenzen, ausbleibende Teilergebnisse und ein vor der Auswertung abgebrochenes WorkControl. Er besteht auf fed33e8 und auf dem Kandidaten. Der Mutant überspringt bei späteren Dokumenten die Leerprüfung. Sieben vorherige Tests bestehen, der neue scheitert. Alle acht Integrationstests bestehen auf der unveränderten Zweigspitze. Die Datei tests/feedback.rs gehört zu keiner der Miri-Gruppen.

Quick auf 6518752: 20261203T205018Z-26355529, acht reguläre Bereiche ausgeführt und bestanden, darunter beide Clippy-Konfigurationen.
