# CTLTOOL1 – Exit-Abweichung

Der Wrapper erfasst den Status des Controllers unmittelbar nach dem Aufruf als `exit_code=0`. Der Quick-Bericht `20261218T143655Z-387ec943` meldet `overall: passed` ohne `termination`. Exit 1 stammt aus der Antwort der Sitzungsverwaltung nach einem beendeten Warteaufruf. Seine Ursache ist nicht belegt. Er wird nicht als Controller-Status gewertet.

```bash
code=0
nice -n 10 ionice -c2 -n7 uv run --offline --no-project scripts/testctl.py --state "$proof/quick-state" quick --candidate >> "$proof/quick.log" 2>&1 || code=$?
printf 'exit_code=%s\nwall_seconds=%s\n' "$code" "$((SECONDS - start))" >> "$proof/quick.log"
tail -25 "$proof/quick.log"
exit "$code"
```
