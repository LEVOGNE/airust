import sys
from pathlib import Path


class Probe:
    CASES = {
        'claim': ('src/web/bots/db.rs', "            .map_err(|error| format!(\"Approve error: {error}\"))?;\n        Ok(rows == 1)\n", "            .map_err(|error| format!(\"Approve error: {error}\"))?;\n        let _ = rows;\n        Ok(true)\n"),
        'procstop': ('src/web/bots/processor.rs', "            for raw in pending.drain(..) {\n                if should_stop() {\n                    return Ok(RunOutcome::Stopped(items_found, items_added));\n                }\n", "            for raw in pending.drain(..) {\n"),
        'lock': ('src/web/bots/scheduler.rs', "            .is_some_and(|entry| entry.run_id == run_id)\n", "            .is_some_and(|entry| entry.run_id == run_id || true)\n"),
        'panic': ('src/web/bots/scheduler.rs', "            let outcome = tokio::spawn(async move { work(run_id, receiver).await })\n                .await\n                .unwrap_or_else(|_| Err(\"Task error: bot work did not complete\".to_owned()));\n", "            let outcome = work(run_id, receiver).await;\n"),
        'crawlstop': ('src/web/bots/crawler.rs', "            _ = stop.wait_for(|requested| *requested) => None,\n", "            _ = async { let _ = &stop; std::future::pending::<()>().await } => None,\n"),
    }

    def __init__(self, tree, case):
        self.path = Path(tree) / self.CASES[case][0]
        self.old, self.new = self.CASES[case][1:]

    def apply(self):
        text = self.path.read_text()
        if text.count(self.old) != 1:
            raise SystemExit(f'pattern count {text.count(self.old)} in {self.path}')
        self.path.write_text(text.replace(self.old, self.new))


Probe(sys.argv[1], sys.argv[2]).apply()
