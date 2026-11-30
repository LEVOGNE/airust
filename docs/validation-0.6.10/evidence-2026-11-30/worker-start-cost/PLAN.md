# OPT04 Startkosten eines Workers: Messplan (Entwurf, nicht eingefroren)

Stand: work-0.6.10 (ee92569), 30.11.2026 16:45. Nichts gemessen.

## Befund am Code

- `ProcessReranker::load` legt je Worker ein privates Verzeichnis an; der Worker kopiert das Modell
  (470.883.696 Byte) über `model_assets::snapshot` hinein und lädt die Kopie.
- In `snapshot` läuft jeder Block zweimal durch SHA-256: `checksum.update(chunk)` für die erwartete
  Prüfsumme und über `consume` noch einmal `fingerprint.update(chunk)` in `read_model` (local.rs) für
  den Rezept-Fingerabdruck. Zwei volle Hash-Durchläufe je Start, dazu das Schreiben der Kopie.
- Der Fingerabdruck geht in die Rezeptkennung ein. Ihn auf die Prüfsumme statt auf die Bytes zu stützen
  würde die Kennung ändern: nicht erlaubt ohne Formatentscheidung. Erlaubt wäre: dieselben zwei Hashes,
  aber parallel (zwei Threads über denselben Block), oder ein Hash, dessen Ergebnis bytegleich bleibt.

## Phasen, die gemessen werden sollen

1. Kopie ohne Hash (Schreibkosten auf dem Snapshot-Laufwerk, Seitencache warm).
2. Ein SHA-256-Durchlauf über 470 MB mit derselben `sha2`-Version und denselben Features.
3. Start mit Snapshot (`FastEmbedReranker::multilingual_minilm_v2_from_snapshot`, öffentlich) gegen Start
   aus dem Speicher (`multilingual_minilm_v2`, öffentlich) im selben Prozess: Differenz = Kopie + zweiter Hash
   + Dateiladen statt Speicherladen.
4. Prozessstart gesamt (`ProcessReranker::...from_snapshot`) bis `Ready`.

## Entscheidungsregel (vor der ersten Probe festzulegen)

- 15 Prozesse je Arm, Reihenfolge rotierend, Seitencache warm (ein ungezählter Start vorweg), Last je Probe.
- Go für einen Kandidaten „zwei Hashes parallel“ nur, wenn Phase 2 mindestens 25 % von Phase 4 ausmacht.
- Der Kandidat muss Rezeptkennung und Prüfsummenprüfung bytegleich erhalten; Kosten: Start-p95 ≤ ×1,10
  in jeder Zelle, Gewinn: Median-Start kleiner in 13 von 15 Runden.
- Zeitmessung nur nach Absprache mit Rusterpret und dem Debugger.
