# G1 participant page: onboarding with the default library

**Do not hand this page out yet.** It may be given to a participant only when the version below is filled in, that version is listed on crates.io, and the link below points to the quickstart of its tag. Guides on working branches can name versions that are not published yet.

This page is the procedure of gate G1 in the [independent-validation protocol](INDEPENDENT-VALIDATION.md#g1-timed-default-library-onboarding); that protocol decides where this page is silent. Your attempt is evidence to review, not a passed gate.

## What you receive

- The published version `<version>`.
- The quickstart of its tag: `https://github.com/LEVOGNE/airust/blob/v<version>/docs/QUICKSTART.md`.
- The [report form](https://github.com/LEVOGNE/airust/issues/new?template=independent_validation.yml).

## What you do without help

1. Start your own clock when you begin reading the quickstart.
2. Follow steps 1 to 3 of the quickstart in a new, empty directory on your machine.
3. Add one record of your own and query it.
4. Stop your clock when a real query returns the record you expect.
5. Afterwards run `cargo run --locked` and keep `Cargo.lock`.

## What you record

- Start conditions: operating system, CPU, RAM, Rust and Cargo versions, and whether Rust and network access were already available. A Rust installation is counted separately.
- Your role, your relation to the project, and whether you knew AIRust before.
- Start and end time by your own clock.
- Every help you received, also from the authors and from AI tools; an answer by the authors is recorded as help.
- Every command verbatim with its output, and every error message verbatim.
- Every change you had to make that the quickstart does not mention.

## What does not count

- A run by the authors or by an automated agent.
- An attempt with source code corrected by hand; it is recorded as a failure with its finding.
- A corrected rerun replacing the first attempt: both are kept.
- A time above 15 minutes; the attempt is still recorded.
