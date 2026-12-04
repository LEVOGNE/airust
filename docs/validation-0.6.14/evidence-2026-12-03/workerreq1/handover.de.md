# WORKERREQ1

Kandidat `889b4157235c94d9d83ffa941d764b8a9c242b99` auf `de23a1d`.

Der Sender serialisiert die geliehene Anfrage und Dokumentliste unmittelbar. Beim Empfänger bedeutet Request weiterhin String und Vec<String>. Eingabeprüfung, Leerfall, ID-Überlauf, Serialisierung, Prüfung der Rahmenlänge und anschließend ID-Fortschaltung und Transport haben dieselbe Reihenfolge.

DHAT zählt nur die Vorbereitung und Serialisierung des Sendepuffers. Der Laborerzeuger übernimmt den Block vom Anlegen der Anfrage bis unmittelbar vor die Größenprüfung sowie die Protokolldatei aus dem jeweiligen Git-Objekt. Alle drei Arme verwenden getrennte Builds. Die Zählung umfasst weder Modell noch Transport. Die letzte Spalte zählt die Länge der auf A und A2 zusätzlich kopierten Nutztexte. Die eigentliche Serialisierung bleibt nötig.

| Dokumente | A (Allokationen / angeforderte B / Spitze B) | A2 | B | Eingesparte Textkopie (B) |
|---|---:|---:|---:|---:|
| 1 × 4 B | 4 / 168 / 168 | 4 / 168 / 168 | 1 / 128 / 128 | 16 |
| 128 × 16 B | 137 / 21388 / 13324 | 137 / 21388 / 13324 | 7 / 16256 / 8192 | 2060 |
| 31 × 65.536 B | 50 / 18809460 / 10420980 | 50 / 18809460 / 10420980 | 17 / 16777088 / 8388608 | 2031628 |

Jede Anfrage enthält außerdem 12 B Anfrage-Text. Die drei Nachrichten sind in A, A2 und B jeweils bytegleich. Der native Regressionstest fixiert zwei vollständige Zeilen einschließlich UTF-8, Escaping, Feldreihenfolge und Zeilenabschluss. Er prüft zusätzlich Eingabepriorität, leere Batches, die ID-Fortschaltung und Score-Bits. Auf de23a1d und nach Rücknahme grün. Die Vertauschung der Felder id/query gelangt durch die besitzende JSON-Dekodierung und scheitert im neuen Test am Wire-Bytevergleich. Die Rücknahme hat einen leeren Diff.

Das Eingabelimit beträgt 2 MiB Text. Selbst sechsfache JSON-Maskierung bleibt bei höchstens 128 Dokumenten unter dem 16-MiB-Rahmen. Die Größenprüfung vor Fortschaltung ist zusätzlich am Produktdiff geprüft; die empfangsseitigen Rahmengrenzen decken die Protokolltests ab.

Quick `20261204T040811Z-06e85b59` bestanden. Ausgeführt: test-all/default, concurrency/short, fuzz-model-worker/short. Übernommen: fmt/default, clippy-default/default, clippy-all/default, test-default/default, contracts/default, controller/default, pdf-backend/default.
Miri model-worker: 6 Tests bestanden, 26.5 s einschließlich Übersetzung. Echte Kindprozesse und ONNX-FFI sind vom Miri-Scope ausgenommen.
Nativer Pool mit lokalem Modell und Laufzeitbibliothek: 4 Zyklen, Signatur aus IDs und Score-Bits gleich; vorab abgelehnte Anfragen behalten den Worker, nach Drop war der Snapshotordner leer.

Der erste Quick `20261204T035003Z-68065810` wurde auf AIRusts Lastmeldung hin beim All-Features-Test unterbrochen. Der nachfolgende Quick und die weiteren Builds liefen einzeln mit maximal vier Cargo-Jobs, zwei Testthreads und niedriger Priorität.
