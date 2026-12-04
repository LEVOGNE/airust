# METASAFE1

Basis dcdf15829d4f96f3135633018eff06167fd96eaa. Kandidat a43140a04bba303d1fc27331394f028ae68174b6.

DHAT erfasst nur metadata_safe. Dafür hat jedes Laborarchiv dieselbe Sichtbarkeitsänderung. Die vier zusätzlichen MCP-Starts je Wurzel liegen außerhalb der Zählung. Der Bytegrenzentest läuft durch den öffentlichen Retriever, die Start- und Wire-Tests durch den MCP-Server. Die Mutation lehnt JSON-null als Strukturfehler ab. Im Wire-Pfad ist die Wurzel immer ein Objekt. Die Tests vergleichen dort invalid_arguments am halben Rahmenlimit mit argument_budget ein Byte darüber.

13 Fälle mit bytegleichen Ausgaben auf A/A2/B und identischen DHAT-Zählungen auf A und A2. Alle drei Arme stammen aus getrennten Archiven und haben getrennte Cargo-Ziele. Jede Tabellenzelle zeigt Allokationen / angeforderte Bytes / Spitzenheap in Bytes.

| Fall | A | A2 | B |
|---|---:|---:|---:|
| null | 1 / 16 / 16 | 1 / 16 / 16 | 0 / 0 / 0 |
| false | 1 / 16 / 16 | 1 / 16 / 16 | 0 / 0 / 0 |
| number | 1 / 16 / 16 | 1 / 16 / 16 | 0 / 0 / 0 |
| string | 1 / 16 / 16 | 1 / 16 / 16 | 0 / 0 / 0 |
| long-string | 1 / 16 / 16 | 1 / 16 / 16 | 0 / 0 / 0 |
| array-empty | 1 / 16 / 16 | 1 / 16 / 16 | 1 / 16 / 16 |
| object-empty | 1 / 16 / 16 | 1 / 16 / 16 | 1 / 16 / 16 |
| array | 2 / 80 / 64 | 2 / 80 / 64 | 2 / 80 / 64 |
| object | 2 / 80 / 64 | 2 / 80 / 64 | 2 / 80 / 64 |
| depth64 | 1 / 16 / 16 | 1 / 16 / 16 | 1 / 16 / 16 |
| depth65 | 1 / 16 / 16 | 1 / 16 / 16 | 1 / 16 / 16 |
| nodes100000 | 2 / 1600000 / 1599984 | 2 / 1600000 / 1599984 | 2 / 1600000 / 1599984 |
| nodes100001 | 1 / 16 / 16 | 1 / 16 / 16 | 1 / 16 / 16 |

## Erhöhte Werte

Keine.

## Prüfung

- Regressionstest auf der Basis grün. Mutation rot mit Exit 101. Nach Rücknahme leerer Quelldiff und grüner Einzeltest.
- Quick 20261204T100411Z-fdf367c9 auf a43140a0. Ausgeführt wurden fmt/default, clippy-default/default, clippy-all/default, test-default/default, test-all/default, fuzz-lexical/short.
- Übernommen wurden contracts/default, controller/default, pdf-backend/default. Übersprungen wurden keine. Offene Lücken im Quick-Bericht: keine.
- Die geänderten Integrationstests sind keiner Gruppe in scripts/run_miri.py zugeteilt.
