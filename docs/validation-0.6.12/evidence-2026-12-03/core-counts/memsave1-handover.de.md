# MEMSAVE1

Basis 7e56e9062e1d5b6a159f20e1d7a1c3cacfaa0a22, Kandidat bcddc07d785fb21e4963bc4480a2b62a00217b7b.
quick --candidate 20261202T230350Z-6b011b0e: 8 Bereiche ausgeführt, 0 übernommen, 0 übersprungen; Lücken []. Zielordner <host>
Clippy default und all-features bestanden. Basis und Kandidat grün: snapshot_writers_match_owned_wire_bytes_with_supersession_and_floats. Gegenprobe im eigenen Target rot, siehe rot.diff, rot-quelle.sha256 und rot.log.
Fuzz fuzz-memory/short: {'seed': 1787280336, 'seconds': 61.1, 'executed_units': 55700, 'peak_rss_mb': 479, 'corpus_files_before': 0, 'corpus_files_after': 873, 'artifacts': [], 'verdict': 'no crash found within the search budget (not a correctness proof)'}.

- fmt/default: passed, 
- clippy-default/default: passed, 
- clippy-all/default: passed, 
- test-default/default: passed, {'failed': 0, 'ignored': 0, 'passed': 271}
- test-all/default: passed, {'failed': 0, 'ignored': 3, 'passed': 1017}
- contracts/default: passed, 
- controller/default: passed, 
- pdf-backend/default: passed, {'failed': 0, 'ignored': 0, 'passed': 14}

Speicher beim Schreiben: je Aufruf ein frischer Bestand mit 2.048 Einträgen. Die Zählung beginnt nach dem Aufbau. Basis/A2/B schreiben je Fall bytegleich; beide Schreibmethoden ebenfalls.

- 0-plain: A=A2 {"additional_peak_bytes": 1960329, "allocated_bytes": 4089993, "allocations": 8414, "claims": 0, "json_bytes": 790036, "rows": 2048, "writer": "plain"}, B {"additional_peak_bytes": 1572864, "allocated_bytes": 3211008, "allocations": 29, "claims": 0, "json_bytes": 790036, "rows": 2048, "writer": "plain"}
- 0-bounded: A=A2 {"additional_peak_bytes": 1960329, "allocated_bytes": 4090233, "allocations": 8422, "claims": 0, "json_bytes": 790036, "rows": 2048, "writer": "bounded"}, B {"additional_peak_bytes": 1572864, "allocated_bytes": 3211248, "allocations": 37, "claims": 0, "json_bytes": 790036, "rows": 2048, "writer": "bounded"}
- 4-plain: A=A2 {"additional_peak_bytes": 3827542, "allocated_bytes": 7005782, "allocations": 36063, "claims": 4, "json_bytes": 1430497, "rows": 2048, "writer": "plain"}, B {"additional_peak_bytes": 2621440, "allocated_bytes": 5308160, "allocations": 30, "claims": 4, "json_bytes": 1430497, "rows": 2048, "writer": "plain"}
- 4-bounded: A=A2 {"additional_peak_bytes": 3827542, "allocated_bytes": 7006022, "allocations": 36071, "claims": 4, "json_bytes": 1430497, "rows": 2048, "writer": "bounded"}, B {"additional_peak_bytes": 2621440, "allocated_bytes": 5308400, "allocations": 38, "claims": 4, "json_bytes": 1430497, "rows": 2048, "writer": "bounded"}
