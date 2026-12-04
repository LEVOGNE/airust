# PAIRHASH1

Zweig opt/PAIRHASH1, Commit 46fd3757c13ea8fac4373788ad1243e4ee2ab09a, Basis c1fd6e3f33156cdf4216519a6100883d51a05341.

Für jedes Paar erhält SHA-256 die UTF-8-Bytes der Eingabe, einen ASCII-Doppelpunkt und die UTF-8-Bytes der Ausgabe. Der prozessweite Regressionstest prüft einen festen alten Hash mit Doppelpunkten in beiden Texten, danach die Erkennung des zweiten Paars als Duplikat. DHAT umfasst den echten Hashpfad von der Initialisierung bis zum fertigen Hex-String.

DHAT je Fall, Zahlen als Allokationen / angeforderte Bytes / Spitzenheap in Bytes. A und A2 aus unabhängigen Archiven der Basis, B aus einem Archiv des Kandidaten, alle mit eigenem Zielordner. Die SQLite-C-Allokationen liegen außerhalb des Rust-Allokators.

| Fall | A | A2 | B |
| --- | ---: | ---: | ---: |
| short | 3 / 88 / 64 | 3 / 88 / 64 | 1 / 64 / 64 |
| long | 3 / 529 / 457 | 3 / 529 / 457 | 1 / 64 / 64 |

Rotprobe (zwei Trennbytes statt eines) im eigenen Target: processed_pair_keeps_legacy_hash_with_colons_in_both_fields rot. Nach Rücknahme kein Quelldiff, Einzeltest grün. Übergabevergleich der Ausgaben je Zählfall bytegleich. Keine Zeitmessung. Die geänderten Web-Tests liegen außerhalb der Miri-Gruppen.

Quick 20261204T124505Z-2586144e auf dem Kandidaten bestanden.
Ausgeführt: fmt/default, clippy-default/default, clippy-all/default, test-default/default (277 bestanden, 0 ignoriert), test-all/default (1083 bestanden, 3 ignoriert).
Übernommen: contracts/default, controller/default, pdf-backend/default.
Übersprungen: keine.
