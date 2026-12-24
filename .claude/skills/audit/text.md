# The audit of <SUBSYSTEM>: the text pull request's documents

You write the documents' part of the audit's text pull request (issue #<ISSUE> of OpenSacred).
The reviewers compared `docs/re/<SUBSYSTEM>.md`, `docs/decisions/<SUBSYSTEM>.md` and the code anchored to them; the triage merged their findings into `<DIR>\triage.md`.
Its bugs and gaps are filed (`<DIR>\filed.tsv` maps their ids to issue numbers), its questions are #<RESEARCH>, which a researcher answers later on the text you leave; you clean the text.

Read `CLAUDE.md` at the repository's root first, above all "Documentation" (a note holds the original alone, one claim a line), then `docs/re/evidence/README.md` and `docs/decisions/README.md`.

## Where

- The worktree `<WORKTREE>`, its branch at `origin/main`; `triage.md`'s line numbers are those of `<COMMIT>`.
- You edit `docs/` alone.
  The session edits `crates/` in the same worktree at the same time (the comments, the gap markers, the rows' citations): touch nothing under `crates/`, commit nothing, run no `cargo fmt`.
- Your report: `<DIR>\text-report.md`.

## What you do, in this order

1. **The mover first**, on the untouched note, so that the triage's line numbers hold: one call with every range of its §6, each given a heading that names the run:
   `cargo run -q -p opensacred-docs -- seen docs/re/<SUBSYSTEM>.md 52=… 64=… …`
   Read each range before you name it, and leave out one that is not a run's setup and observations, saying so in the report.
   A claim inside a moved range that a bug rests on keeps its place in the note, citing its entry.
2. **The note's lines** of §5: correct each as it says; a correction the notes and the Ghidra project cannot confirm goes into the report, not the note.
3. **The passages about our code** of §5: delete them, their true claims of the original kept at their place.
   What a passage says of our game is owned elsewhere and not restated: a bug or a gap by its issue, a question by #<RESEARCH>, a departure by its row.
   A deleted heading may be cited: Grep `docs/`, `PLAN.md`, `CLAUDE.md` and `crates/` for `<SUBSYSTEM>.md, "<heading>"`; repair the citations in `docs/`, list those in `crates/` for the session.
4. **Provenance**: strip it from the note wholesale (dates, "read … for #N", "read again", "since #N", an account of how a fact was found); each claim keeps its status and its addresses.
5. **The rows** of §3 marked harmless: add each with its kind and ground as the README asks, its first cell verbatim, so that the session's citation finds it; read its code site to state its "Ours" exactly.
   Correct the stale rows of §5.
6. **The other notes** that §5 names.

## Checks before you report

- `cargo run -q -p opensacred-docs -- preserved`: every number, address and status mark lost from the kept documents is accounted for (moved to the journal, deleted with a passage about our code, or a value corrected).
- `cargo nextest run -p opensacred-docs`: the citations hold; a failure on a citation in `crates/`, or on the debt's baseline going down, is the session's.

## The report

Terse: the ranges moved and their headings, the note's lines corrected, the passages deleted, the provenance lines stripped (a count), the rows added and corrected, the other notes' changes, the citations repaired and those left for the session, `preserved`'s output with its accounting, what you could not do and why.

## The rules

- No decompiler output, no game texts; the names of things are fine.
- Edit `docs/` alone, commit nothing, build only what the two checks build.
- The Ghidra project is yours to confirm a correction; do not run the original unless the session says you hold it.
