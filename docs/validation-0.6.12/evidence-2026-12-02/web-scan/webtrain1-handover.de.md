# WEBTRAIN1

Zweig opt/WEBTRAIN1, f73f324689863581b66b707aae4885c45f47ce72 auf 3c56989ee038ada31cb03045018df5757a712242. Vollständiges Training mit der geliehenen Beispielreihenfolge an allen neun Aufrufstellen. Die öffentliche Methode train_all nimmt weiterhin einen externen Slice an.

Bei 512 festen Beispielen und vier trainierten Agenten im Entwicklungsprofil beträgt der Spitzen-Live-Heap im Aufruf add_to_kb bei leerer Warteschlange 6.140.378 Byte (A und A2) und 5.475.802 Byte (B). Vor dem Aufruf je 4.811.226 Byte, danach je 4.811.875 Byte. Der Zusatzbedarf am höchsten Punkt sinkt von 1.329.152 auf 664.576 Byte. Die SQLite-Verbindung und die Tokio-Runtime wurden vor dem Profiler gestartet. Keine Zeitnahme.

Die getrennt gebauten Programme erzeugten identische Routentranskripte, SHA-256 8a9b8aba3fd04368e8106b8584b13c0f14411400d074718cfe5c3af775df0b09. Erfasst sind Wissen, Antworten der vier Agenten mit Konfidenzbits und Metadaten, erste Chatantwort, doppelte Frage mit unterschiedlichen Gewichten, der Teilfehler beim Übernehmen einer Bot-Zeile, Wiederaufnahme, Löschen und Neustart. Das bisherige Verhalten ist das Orakel, die Basis besteht.

quick --candidate 20261202T203154Z-430fffb7 bestand alle acht ausgeführten Bereiche, einschließlich Clippy Standard und alle Features. Standard 271 bestanden, alle Features 1.015 bestanden und drei planmäßig ignoriert, PDF-Backend 14 bestanden. Keine Lücke im quick-Bericht. Die Routentests sind in kandidaten-routen.txt benannt. Programme, Zählregel, Rohdaten und Prüfsummen liegen unter dhat/ und belege.sha256.

Die getrennte Basisprüfung bestand alle fünf Persistenz- und Bot-Fehlertests. Die Gegenprobe ohne das erneute Training im Bot-Weg wurde neu übersetzt und scheitert am Teilfehler (agents_match=false). Da der erste quick-Lauf noch keine Vergleichsrevision im eigenen Zustandsordner hatte, liefen beide Befehle für concurrency/short zusätzlich auf dem Kandidaten: 102 bestanden, zwei planmäßig ignoriert.
