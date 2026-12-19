# G2 participant page: the complete reference application

**Do not hand this page out yet.** It may be given to a participant only when a published AIRust version contains the reference application as described here, and only with the tag of that published version filled in below. Until then the page is a draft. The installation commands on working branches name versions that are not yet on crates.io.

This page is for one independent participant. It is the procedure of gate G2 in the [independent-validation protocol](INDEPENDENT-VALIDATION.md#g2-complete-reference-application); that protocol decides where this page is silent. Your attempt is evidence to review, not a passed gate.

## What you receive

- The repository `https://github.com/LEVOGNE/airust` and the tag of the published version, `v<version>`, with the command `git clone --branch v<version> https://github.com/LEVOGNE/airust`.
- The guides of that tag: [STARTUP.md](../STARTUP.md) (section "Import a Markdown collection and connect MCP"), [REFERENCE-APPLICATION.md](REFERENCE-APPLICATION.md), [PILOT.md](PILOT.md) and [MCP.md](MCP.md).
- The [report form](https://github.com/LEVOGNE/airust/issues/new?template=independent_validation.yml). Reports are public: leave out private documents and questions.

## What you do without help

1. On a clean machine, clone the tag. Install Rust 1.89 or newer if needed and record that installation separately.
2. Choose a small collection of your own UTF-8 Markdown files (1 to 256 files) and record the SHA-256 of every file.
3. Import the collection with `build` into a new directory.
4. Ask your own technical question with `query`. For at least one returned passage, check with a tool of your choice that bytes `start_byte..end_byte` of the original file equal the returned text, and name the tool.
5. Start `serve` for this workspace and connect an MCP client of your choice, preferably a real LLM client. Run one search and one read through it.
6. Change one source file, build a second workspace in another new directory, and check that the first workspace still returns its original evidence.
7. Cause two failures: a malformed input file, and `build` into an existing directory. Afterwards check that the original files and the first workspace are unchanged.

A cancellation or recovery path is not part of this attempt: the reference commands offer no cancellation control. Record it as not attempted. If you interrupt a command anyway, [Interrupted `build` or `pilot init`](REFERENCE-APPLICATION.md#interrupted-build-or-pilot-init) says what can remain.

## What you record

- Start conditions: date, operating system, CPU, RAM, Rust, Cargo and Python versions, and whether Rust and network access were already available.
- Your role, your relation to the project, and whether you knew AIRust or its reference corpus before.
- Start and end time of every step.
- Every help you received or looked for.
- Every command verbatim with its complete output, and every error message verbatim, also for steps you abandoned.
- Name, version and configuration of the MCP client and the calls actually made.
- The SHA-256 of your original files before and after the attempt.

## What does not count

- A run by the authors, or by an automated agent, including a different one.
- A synthetic stdio client in place of a real MCP client: it is recorded separately and is not an external client.
- An attempt in which source code or a guide was changed by hand; record it as a failure with its finding.
- A corrected rerun replacing the first attempt: both are kept.
- A failure path that was not executed.

## Known limits of this procedure

- The complete path runs from a source checkout: the import, query and `serve` commands are an example in the repository and are not installed with the crate. The published `airust-mcp` executable reads knowledge or document snapshot files, not Markdown directories.
- `query` resolves every passage against its document revision itself and fails instead of returning stale text; step 4 is your own independent check of the bytes.
- Windows and Intel macOS have no validation claim ([support](SUPPORT.md)); an attempt there is recorded as an unsupported platform.
