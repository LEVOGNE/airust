# PDFCLEAN1

Basis 7e56e9062e1d5b6a159f20e1d7a1c3cacfaa0a22, Kandidat 7b676f62515d486865be35ace789d77f5d1c5569.
quick --candidate 20261202T231416Z-d95dfe3b: 8 Bereiche ausgeführt, 0 übernommen, 0 übersprungen; Lücken []. Zielordner <host>
Clippy default und all-features bestanden. Basis und Kandidat grün: cleaned_pages_and_chunked_examples_preserve_whitespace_boundaries. Gegenprobe im eigenen Target rot, siehe rot.diff, rot-quelle.sha256 und rot.log.
Fuzz fuzz-pdf/short: {'seed': 522956275, 'seconds': 184.0, 'executed_units': 1517, 'peak_rss_mb': 641, 'corpus_files_before': 0, 'corpus_files_after': 0, 'artifacts': [], 'verdict': 'no crash found within the search budget (not a correctness proof)'}.

- fmt/default: passed, 
- clippy-default/default: passed, 
- clippy-all/default: passed, 
- test-default/default: passed, {'failed': 0, 'ignored': 0, 'passed': 271}
- test-all/default: passed, {'failed': 0, 'ignored': 3, 'passed': 1017}
- contracts/default: passed, 
- controller/default: passed, 
- pdf-backend/default: passed, {'failed': 0, 'ignored': 0, 'passed': 14}

PDF: frischer Prozess und eingeübte Regex; eine Seite je Zählung. Der Wert für kopierte Bytes ist die Summe der beiden bekannten Ergebnislängen bei der Übergabe. Die DHAT-Differenz prüft diese Zahl unabhängig.

- none: A=A2 {"additional_peak_bytes": 16896, "allocated_bytes": 63160, "allocations": 26, "bytes_at_two_handoffs": 8704, "page": "none", "result_bytes": 4352}, B {"additional_peak_bytes": 16896, "allocated_bytes": 54456, "allocations": 24, "bytes_at_two_handoffs": 8704, "page": "none", "result_bytes": 4352}
- spaces: A=A2 {"additional_peak_bytes": 17920, "allocated_bytes": 69560, "allocations": 27, "bytes_at_two_handoffs": 8704, "page": "spaces", "result_bytes": 4352}, B {"additional_peak_bytes": 17920, "allocated_bytes": 60856, "allocations": 25, "bytes_at_two_handoffs": 8704, "page": "spaces", "result_bytes": 4352}
- newlines: A=A2 {"additional_peak_bytes": 25600, "allocated_bytes": 87224, "allocations": 28, "bytes_at_two_handoffs": 9472, "page": "newlines", "result_bytes": 4608}, B {"additional_peak_bytes": 25856, "allocated_bytes": 77752, "allocations": 26, "bytes_at_two_handoffs": 9472, "page": "newlines", "result_bytes": 4608}
- both: A=A2 {"additional_peak_bytes": 25600, "allocated_bytes": 94136, "allocations": 29, "bytes_at_two_handoffs": 9472, "page": "both", "result_bytes": 4608}, B {"additional_peak_bytes": 25856, "allocated_bytes": 84664, "allocations": 27, "bytes_at_two_handoffs": 9472, "page": "both", "result_bytes": 4608}

Alle vier bereinigten Seiten und die serialisierten Trainingsbeispiele aus sentences.pdf sind über A, A2 und B bytegleich. Bei Treffern des Zeilenumbruchmusters steigt der zusätzliche Spitzenheap je Seite um 256 B (25.600 auf 25.856 B). In den zwei anderen Fällen ist der Spitzenwert gleich.
