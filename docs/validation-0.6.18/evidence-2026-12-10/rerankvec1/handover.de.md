# RERANKVEC1

Basis e1a8568, Übernahme der Scores in src/reranking/local.rs. Das eigenständige DHAT-Programm beginnt nach der Inferenz mit vorbereiteten Paaren aus Position und f32-Score. Es reproduziert die Vec<Option<f64>>-Variante und zählt eine hypothetische Variante mit einem Vec<f64> und NaN als Leerwert.

Alle endlichen Scores, auch negatives Null, werden anhand der Bits verglichen. Die Fehlerfälle prüfen Anzahl, Indexbereich, doppelten Index und nicht endliche Scores. In den kombinierten Fehlerfällen muss der Indexfehler zuerst kommen. Die Modellinferenz und der vollständige Reranking-Pfad sind in dieser Zählung nicht enthalten.

| Fall | A | A2 | Ein Vektor |
| --- | ---: | ---: | ---: |
| debug-0-ok | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| debug-1-ok | 1 / 16 / 16 | 1 / 16 / 16 | 1 / 8 / 8 |
| debug-1024-ok | 1 / 16384 / 16384 | 1 / 16384 / 16384 | 1 / 8192 / 8192 |
| debug-16-count | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| debug-16-duplicate | 1 / 256 / 256 | 1 / 256 / 256 | 1 / 128 / 128 |
| debug-16-index | 1 / 256 / 256 | 1 / 256 / 256 | 1 / 128 / 128 |
| debug-16-nonfinite | 1 / 256 / 256 | 1 / 256 / 256 | 1 / 128 / 128 |
| debug-16-ok | 1 / 256 / 256 | 1 / 256 / 256 | 1 / 128 / 128 |
| debug-256-ok | 1 / 4096 / 4096 | 1 / 4096 / 4096 | 1 / 2048 / 2048 |
| release-0-ok | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| release-1-ok | 1 / 16 / 16 | 1 / 16 / 16 | 1 / 8 / 8 |
| release-1024-ok | 1 / 16384 / 16384 | 1 / 16384 / 16384 | 1 / 8192 / 8192 |
| release-16-count | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| release-16-duplicate | 1 / 256 / 256 | 1 / 256 / 256 | 1 / 128 / 128 |
| release-16-index | 1 / 256 / 256 | 1 / 256 / 256 | 1 / 128 / 128 |
| release-16-nonfinite | 1 / 256 / 256 | 1 / 256 / 256 | 1 / 128 / 128 |
| release-16-ok | 1 / 256 / 256 | 1 / 256 / 256 | 1 / 128 / 128 |
| release-256-ok | 1 / 4096 / 4096 | 1 / 4096 / 4096 | 1 / 2048 / 2048 |

Zählgrößen pro Zelle sind Allokationen, angeforderte Bytes und Spitzenheap. A und A2 wiederholen denselben Rechenweg in getrennten Prozessen desselben Laborprogramms. Laufzeit wurde nicht gemessen.
