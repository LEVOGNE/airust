# BOTSTOP1 Quell-Latenz

Genau ein manueller Lauf des ignorierten Lib-Tests
`web::bots::processor::pair_tests::processor_stop_source_latency` von
`f2f8d47`. Der vollständige Commit und der Digest der Quelldatei stehen in
`quelle.sha256`. Der Test wird als einzelner Prozess mit `--exact --ignored
--nocapture --test-threads=1` aus dem Quick-Testprogramm gestartet.

Die synthetischen Quellen haben 2, 64 und 256 Satzpaare. Jede Größe läuft
siebenmal, in aufsteigender Größenfolge, mit einer neuen temporären
SQLite-Datei pro Wiederholung und ohne Netz. Der Worker wartet unmittelbar
nach dem Claim. Die Zeit beginnt vor dem Senden des Stop-Signals und endet,
wenn der Processor zurückkehrt. Der Test prüft die vollständige Verarbeitung
und den Status der Folgequelle. Die Zeit enthält die Freigabe der
Testbarriere, die Auswertung und die Speicherung der Quelle. Der abschließende
Eintrag des Supervisors in der Lauftabelle liegt außerhalb des Intervalls.

Berichtet werden alle Einzelwerte in Mikrosekunden sowie Median und Maximum
je Größe. Es handelt sich um eine auf dem Tower beobachtete Messung. Ein
Abbruch verbraucht die Freigabe.
