# PDF2KBONE1

Commit ea32ad46ee0b0bb14b26253f9c3f732c4fa6a2ee auf e1ecc0dc40372eeedd7038b8f090e727858d6055.

Dateiöffnungen und tatsächlich gelesene Eingabebytes per strace. sentences.pdf, begrenzt und unbegrenzt, A/A2 je 2/1828 und B 1/914. blank.pdf: 2/1150 auf 1/575, weiterhin Fehler. Ungültiger Seitenbaum: alle 1/908, weiterhin Fehler. Rückgabecode, stdout, stderr und vorhandene Zieldateien unmittelbar zwischen den Armen verglichen. Ein neuer unter cli verfügbarer PdfLoader-Einstieg übergibt die Rohvorschau per Callback; die Konvertierung arbeitet weiter auf demselben geöffneten Dokument.

Basis, Basiskopie und Kandidat im Verhaltenstest grün. Die Fehlervariante öffnet nach dem Vorschau-Callback den inzwischen ersetzten Pfad erneut. Rot an replacing_pdf_after_raw_preview_preserves_open_document.

Quick-Kandidat 20261203T063434Z-2b96943d, 8 Bereiche ausgeführt, 0 übernommen, 0 übersprungen, 0 Lücken. Zielordner <host> Beide Clippy-Konfigurationen mit -D warnings bestanden. Die neuen Integrationstests fallen in keine der konfigurierten Miri-Gruppen.

Zusätzlicher Risikolauf fuzz-pdf/short, 20261203T065026Z-63e468b9, im Budget bestanden.

Quelldifferenzen der Laborarme mit prepare-run.py reproduzierbar. Geänderte Quelldateien und Hashes in A/A2/B/rot unter sources.json. Counts und Lauf-IDs in result.json, vollständiger quick-Beleg in quick.json. nice 19, höchstens vier Baujobs.
