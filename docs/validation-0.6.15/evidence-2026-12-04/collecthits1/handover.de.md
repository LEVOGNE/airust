# COLLECTHITS1

Basis 024377d6529af1eb118f4640c7b180ad9389bb28. Kandidat dcdf15829d4f96f3135633018eff06167fd96eaa.

A und A2 verwenden die alte Paarliste mit unzip. B führt Treffer und die angeforderten Details direkt in getrennten Vektoren. Die Rohdateien *.out enthalten die vollständigen Antwortbytes oder Fehler und die beobachtete Fortschrittsfolge. Der Regressionstest kontrolliert fehlende und leere Details, die Synchronität nach Duplikatauswahl und nach Kürzung sowie den Vorrang von Quellvalidierung vor Ausschnittfehler vor Ausgabelimit. Die Mutation unterlässt das Entfernen des letzten Details bei Kürzung. Im Fehlerfall am zweiten Kandidaten benötigen die zwei getrennten Vektoren nach dem ersten gültigen Treffer zusammen eine Allokation mehr als die alte Paarliste. Angeforderte Bytes und Spitze sind in beiden gemessenen Fehlergrößen gleich. Die verworfene Erstfassung in erstfassung reservierte vor der ersten Ausschnittprüfung und behielt freie Kapazität während der JSON-Ausgabe. Die Endfassung wächst beim Anhängen und gibt die Reserve vor finish frei. Die Zahl belegter Zwischenplätze beim Eintritt in finish ist aus dem dort emittierten Fortschrittswert abgeleitet und steht in zwischenplaetze.tsv. Fehler vor finish haben dort keinen Eintrag.

24 Fälle mit bytegleichen Ausgaben auf A/A2/B und identischen DHAT-Zählungen auf A und A2. Alle drei Arme stammen aus getrennten Archiven und haben getrennte Cargo-Ziele. Jede Tabellenzelle zeigt Allokationen / angeforderte Bytes / Spitzenheap in Bytes.

| Fall | A | A2 | B |
|---|---:|---:|---:|
| 0-prefix | 7 / 512 / 264 | 7 / 512 / 264 | 7 / 512 / 264 |
| 0-details | 7 / 512 / 264 | 7 / 512 / 264 | 7 / 512 / 264 |
| 1-prefix | 15 / 3780 / 2764 | 15 / 3780 / 2764 | 14 / 2564 / 1292 |
| 1-details | 43 / 7399 / 2964 | 43 / 7399 / 2964 | 43 / 6239 / 1804 |
| 10-prefix | 38 / 21712 / 9784 | 38 / 21712 / 9784 | 37 / 19584 / 8328 |
| 10-details | 302 / 55182 / 15320 | 302 / 55182 / 15320 | 302 / 53614 / 14984 |
| 100-prefix | 240 / 258628 / 108876 | 240 / 258628 / 108876 | 239 / 238916 / 108876 |
| 100-details | 2936 / 512900 / 136134 | 2936 / 512900 / 136134 | 2936 / 498788 / 134566 |
| 10-prefix-distinct | 36 / 11064 / 5628 | 36 / 11064 / 5628 | 35 / 10112 / 4900 |
| 10-details-distinct | 299 / 39542 / 8396 | 299 / 39542 / 8396 | 299 / 38870 / 8228 |
| 10-prefix-rerank | 49 / 23391 / 9797 | 49 / 23391 / 9797 | 48 / 21263 / 8341 |
| 10-details-rerank | 313 / 56861 / 15333 | 313 / 56861 / 15333 | 313 / 55293 / 14997 |
| 10-details-distinct-rerank | 310 / 41221 / 8409 | 310 / 41221 / 8409 | 310 / 40549 / 8241 |
| 10-prefix-trim | 132 / 32872 / 9784 | 132 / 32872 / 9784 | 131 / 30744 / 5768 |
| 10-details-trim | 407 / 60313 / 11784 | 407 / 60313 / 11784 | 407 / 58745 / 9295 |
| 10-details-distinct-trim | 345 / 42050 / 6628 | 345 / 42050 / 6628 | 345 / 41378 / 5919 |
| 10-error | 3 / 1472 / 1472 | 3 / 1472 / 1472 | 3 / 1472 / 1472 |
| 10-prefix-distinct-unique | 38 / 21712 / 9784 | 38 / 21712 / 9784 | 37 / 19584 / 8328 |
| 10-details-distinct-single | 295 / 30142 / 4188 | 295 / 30142 / 4188 | 295 / 28982 / 3791 |
| 10-details-distinct-unique | 302 / 55182 / 15320 | 302 / 55182 / 15320 | 302 / 53614 / 14984 |
| 10-details-zero | 42 / 31352 / 13200 | 42 / 31352 / 13200 | 42 / 29784 / 12864 |
| 10-details-distinct-zero | 9 / 1976 / 1728 | 9 / 1976 / 1728 | 9 / 1976 / 1728 |
| 10-late | 32 / 5111 / 2940 | 32 / 5111 / 2940 | 33 / 5111 / 2940 |
| 100-late | 47 / 19199 / 17028 | 47 / 19199 / 17028 | 48 / 19199 / 17028 |

## Erhöhte Werte

- 10-late, Allokationen 32 → 33
- 100-late, Allokationen 47 → 48

## Prüfung

- Regressionstest auf der Basis grün. Mutation rot mit Exit 101. Nach Rücknahme leerer Quelldiff und grüner Einzeltest.
- Quick 20261204T095517Z-1d78ca9f auf dcdf1582. Ausgeführt wurden fmt/default, clippy-default/default, clippy-all/default, test-default/default, test-all/default, fuzz-lexical/short.
- Übernommen wurden contracts/default, controller/default, pdf-backend/default. Übersprungen wurden keine. Offene Lücken im Quick-Bericht: keine.
- Die geänderten Integrationstests sind keiner Gruppe in scripts/run_miri.py zugeteilt.
