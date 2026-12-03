# MEMLOADSET1

Basis 7e56e9062e1d5b6a159f20e1d7a1c3cacfaa0a22, Kandidat c89c33222470ad56aaed6332de8e62262b090d48.
quick --candidate 20261202T233043Z-eec60ff6: 8 Bereiche ausgeführt, 0 übernommen, 0 übersprungen; Lücken []. Zielordner <host>
Clippy default und all-features bestanden. Basis und Kandidat grün: restore_requires_exact_live_ids_before_enforcing_record_limits. Gegenprobe im eigenen Target rot, siehe rot.diff, rot-quelle.sha256 und rot.log.
Fuzz fuzz-memory/short: {'seed': 276279995, 'seconds': 61.1, 'executed_units': 59558, 'peak_rss_mb': 481, 'corpus_files_before': 0, 'corpus_files_after': 875, 'artifacts': [], 'verdict': 'no crash found within the search budget (not a correctness proof)'}.

- fmt/default: passed, 
- clippy-default/default: passed, 
- clippy-all/default: passed, 
- test-default/default: passed, {'failed': 0, 'ignored': 0, 'passed': 271}
- test-all/default: passed, {'failed': 0, 'ignored': 3, 'passed': 1017}
- contracts/default: passed, 
- controller/default: passed, 
- pdf-backend/default: passed, {'failed': 0, 'ignored': 0, 'passed': 14}

Speicher beim Laden: pro Prozess derselbe Basis-Snapshot, Aufbau außerhalb der DHAT-Zählung. Jeder wieder geschriebene Snapshot wurde byteweise mit der Eingabe verglichen.

- 0: A=A2 {"allocated_bytes": 9026422, "allocations": 48025, "entries": 2048, "peak_bytes": 6042846, "snapshot_bytes": 790036}, B {"allocated_bytes": 8922870, "allocations": 47834, "entries": 2048, "peak_bytes": 6042846, "snapshot_bytes": 790036}
- 4: A=A2 {"allocated_bytes": 13978607, "allocations": 120059, "entries": 2048, "peak_bytes": 9403690, "snapshot_bytes": 1430497}, B {"allocated_bytes": 13875055, "allocations": 119868, "entries": 2048, "peak_bytes": 9365674, "snapshot_bytes": 1430497}

Je Zählung liest das Programm einen Referenzsnapshot aus ../opt-MEMSAVE1/dhat/A/{0,4}-plain.snapshot. A und A2 verwenden getrennte Basiskopien von 7e56e90. Bei null und vier Claims entfallen jeweils 191 Allokationen und 103.552 insgesamt angeforderte Byte. Ohne Claims beträgt der Spitzenheap in beiden Armen 6.042.846 B. Mit vier Claims sinkt er um 38.016 B.

Miri (memory-Einzeltest): test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 21 filtered out; finished in 11.45s
