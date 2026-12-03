use std::cell::Cell;

#[derive(Clone, Copy)]
struct State {
    start: usize,
    end: usize,
    limit: usize,
    spent: usize,
    stopped: bool,
}

thread_local! {
    static ACTIVE: Cell<Option<State>> = const { Cell::new(None) };
}

pub(crate) struct ScanBudget(Option<State>);

impl ScanBudget {
    pub(crate) fn enter(data: &[u8]) -> Self {
        let start = data.as_ptr() as usize;
        Self(ACTIVE.replace(Some(State {
            start,
            end: start.saturating_add(data.len()),
            spent: 0,
            limit: data.len().saturating_mul(16).saturating_add(65_536),
            stopped: false,
        })))
    }

    pub(crate) fn failed(input: &[u8], steps: usize) {
        let Some(mut state) = ACTIVE.get() else {
            return;
        };
        let start = input.as_ptr() as usize;
        if start < state.start || start.saturating_add(input.len()) > state.end || state.stopped {
            return;
        }
        state.stopped = state.spent >= state.limit;
        state.spent = state.spent.saturating_add(steps);
        ACTIVE.set(Some(state));
    }

    pub(crate) fn stopped() -> bool {
        ACTIVE.get().is_some_and(|state| state.stopped)
    }
}

impl Drop for ScanBudget {
    fn drop(&mut self) {
        if let Some(state) = ACTIVE.replace(self.0) {
            log::trace!(target: "airust_pdf_backend::scan_budget",
                "stream_bytes={} failed_steps={} stopped={}",
                state.end - state.start, state.spent, state.stopped);
        }
    }
}
