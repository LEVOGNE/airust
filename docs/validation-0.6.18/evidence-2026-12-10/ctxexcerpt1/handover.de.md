# CTXEXCERPT1

Basis 22287b5. Die Zähler sitzen nur im Laborarchiv an den Wortgrenzen und beim Aufruf von normalized_characters in excerpt. Sie zählen Iterator-Aufrufe, keine vollständig normalisierten Wörter. Der Vergleich kann nach dem ersten abweichenden Zeichen enden.

Ein Dokument mit 6.001 Wörtern und gemischtem UTF-8. Die Anfrage enthält 1, 8 oder 32 eindeutige Terme. Ein passender Term steht an erster oder letzter Stelle im Dokument. Die abgeschnittene Variante hat ein Budget von 32 Bytes. Bei vollem Budget liegt das ganze Dokument im Ergebnis. Die statisch instrumentierte Basis lief pro Fall in einem eigenen Prozess.

| Terme | Treffer am Anfang | Treffer am Ende | Volles Budget |
| ---: | ---: | ---: | ---: |
| 1 | 1 | 6.001 | 0 |
| 8 | 1 | 48.001 | 0 |
| 32 | 1 | 192.001 | 0 |

DHAT zählt für den gesamten Query-Aufruf. Bei 32 Termen meldet es für alle drei Fälle 90 Allokationen, 6.893 angeforderte Bytes und 2.527 Bytes Spitzenheap. Die wiederholten Iterator-Aufrufe zeigen sich in dieser Probe als zusätzliche Arbeit ohne zusätzlichen Heap. Rohzahlen inklusive Bytepositionen stehen in werte.tsv. Laufzeit wurde nicht gemessen.
