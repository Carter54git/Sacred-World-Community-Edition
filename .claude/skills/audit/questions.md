# The audit of <SUBSYSTEM>: the open readings of the original (#<RESEARCH>)

You answer the questions of OpenSacred's issue #<RESEARCH> (`gh issue view <RESEARCH>`), which the audit of <SUBSYSTEM> (#<ISSUE>) left open: claims read in the original's code alone, hypotheses, or two passages of the notes against each other, where our code follows one side.

Read `CLAUDE.md` at the repository's root first ("Documentation": the claims' statuses, a note holds the original alone), and `<DIR>\triage.md` §4 for the slices' references.

## Where

- The repository: the main checkout `<ROOT>` at `origin/main`; the line numbers of #<RESEARCH> are those of `<COMMIT>` (`git show <COMMIT>:docs/re/<SUBSYSTEM>.md`).
- While the text pull request is open, edit no file of the repository: write your answers into `<DIR>\answers.md`; once it merges, the session asks you to write them into the notes on a fresh `main`.
- The Ghidra project through its MCP bridge, and the running original through the skill `original` where only play shows it (`--holder` your own name); you are the only researcher holding the original.

## What you do

For each question, settle which side holds in the original's code (or a run where only play shows it), and read the code place the question names to say what our code does against the answer.
Read the questions of one address or function together.

## The answers

`answers.md`, a section per question, `## Q<n>. <short title>`, each with:

- **Answer**: which passage holds, and the claim as it should stand, one claim a line, with its status and addresses, ready to replace the note's text (the note, its line at `<COMMIT>`, the passage to replace or delete).
- **Run** (only where you ran the original): the journal entry in the form of `docs/re/evidence/README.md`.
- **Our code**: agrees, or differs; where it differs, a bug ready to file (a title in the history's style, what happens, what the original does, the code places, the test from the claim), or the draft of a row where the departure is better kept.
- **Open**: what stays open, and why.

Close with a table: question, verdict (note right, note wrong, both partly, open), bug or row or nothing.

## The rules

- No decompiler output and no game texts: prose of the behaviour, addresses, values; the names of things are fine.
- Until the session asks, edit no file of the repository; commit nothing.
- Your answer, when done: the path, the table's counts, and the bugs in a line each.
