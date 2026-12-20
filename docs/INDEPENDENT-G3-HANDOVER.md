# G3 participant page: independently reviewed search questions

**Do not hand this page out yet.** It may be given to participants only when all of these conditions are met:

1. A private handover channel for questions, quotes, documents and pilot exports has been decided by the owner, or the collection is restricted to documents and questions that the participants explicitly allow to be published.
2. A published AIRust version is fixed and its tag is filled in below.
3. The procedure that anchors the freeze manifest outside the frozen directory (step 5 of "Handover and freeze" below) is in place.
4. The origin of every case is checked outside the pilot tools before freezing: the tools record declarations and cannot tell a declared role or origin from a real one.
5. A tool that evaluates a frozen reference-v2 dataset completely exists. Since 0.6.25 `pilot evaluate` covers the lexical profile, one part per call, without timings and resources; until the profile selection and the measured budgets are covered as well, questions can be collected and frozen, but gate G3 cannot be completed.

This page is the procedure of gate G3 in the [independent-validation protocol](INDEPENDENT-VALIDATION.md#g3-genuine-independently-reviewed-search-cases); that protocol decides where this page is silent. A collection is evidence to review, not a passed gate.

## Two roles, two different people

The **question author** asks questions from their own work. The **source reviewer** checks the answers in the sources. They are two different people. Neither has written or reviewed AIRust, and neither is an automated agent.

## What the question author receives

- The tag of the published version, `v<version>`, and the command `git clone --branch v<version> https://github.com/LEVOGNE/airust`.
- [PILOT.md](PILOT.md), sections "Run the pilot" and "Capture one search case".
- A pilot directory over their own document collection, created with `pilot init`.

The question author receives no list of possible questions and no questions from `tests/fixtures/reference-v1`.

## What the question author does without help

- Capture their own questions with `pilot capture`, with `origin: user_supplied` and a true statement in `origin_evidence`, including questions they expect the collection cannot answer.
- Do not change an answer and do not repeat a question to get a better result.

## What the source reviewer receives

- The pilot directory with the captured cases.
- [PILOT.md](PILOT.md), section "Attach a review without replacing the capture".
- Read access to the original files of the collection.

## What the source reviewer does without help

- Create one review per case with `pilot review`: `supported` with the exact source ranges, `unsupported` without sources, or `uncertain`. Uncertain cases do not count.
- Declare `reviewer_kind: human` and `independence: independent` only when that is true.
- Keep every original capture; a review is a new file.

## What both record

- Name or identifier, role, relation to the project, and earlier knowledge of AIRust or its reference corpus.
- Help received, date and duration.
- Operating system and versions.
- Every command verbatim with its output, error messages included.
- The SHA-256 of the original files before and after.
- The reviewer additionally records how they checked that the relevant sources are complete.

## Handover and freeze

1. Export with `pilot export` and run `scripts/pilot_dataset.py` on the export.
2. Hand over the export, the original captures and the validator output through the channel of condition 1. The public [report form](https://github.com/LEVOGNE/airust/issues/new?template=independent_validation.yml) describes the procedure only and holds no questions, quotes or documents.
3. Record the origin check of every case (condition 4).
4. Freeze with `scripts/pilot_dataset.py --freeze-plan PLAN --output NEW_DATASET EXPORT`.
5. Before any candidate configuration runs, publish the SHA-256 of the frozen `manifest.json` in a signed Git tag or in the public validation issue, with its date. Before every evaluation, run `scripts/pilot_dataset.py --check-frozen NEW_DATASET --expect-manifest-sha256 <published hash>` and keep its output.
6. A frozen dataset whose manifest hash was not published before the first candidate run does not count.

## What does not count

- The 150 reference-v1 cases and any question derived from them.
- Replayed historical questions.
- Questions or reviews by the authors or by an automated agent.
- Cases in which the question author and the source reviewer are the same person.
- Declared roles without the origin check of condition 4.
- `uncertain` cases.
- Questions pasted into the public form.
- A freeze without a manifest hash published beforehand.

## Known limits

- The tools check bytes, revisions, ranges, counts and declared fields; they do not authenticate people or origins.
- An export does not prove which original capture a review belongs to unless the original captures are handed over too.
- The freeze plan has no fields for complete-request budgets yet.

## Privacy

An export contains the complete text of every document of the collection and every question. None of it belongs in the public form unless the collection and the questions are explicitly cleared for publication. No credentials and no personal data of third parties.
