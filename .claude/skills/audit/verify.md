# The audit of <SUBSYSTEM>: the second reader of the bugs

The audit of <SUBSYSTEM> (issue #<ISSUE> of OpenSacred) found bugs and gaps in our code: <SOURCE> beside this brief lists them (the triage's `triage.md` §1–2, or the researcher's `answers.md` with its bugs ready to file).
The claims about the original are trusted; the reading of **our** code is what you check, as a second reader, before the session files them.

Read `CLAUDE.md` at the repository's root first ("Documentation", "Code conventions").

## Where

- The repository: the main checkout `<ROOT>` at `origin/main`, read-only: edit nothing, build, test and run nothing; git's read commands are fine.
- The bugs and gaps filed before: `gh issue list --search "Found by the audit" --state all --limit 300`.
- Your output: `<DIR>\verify.md`.

## What you do

For each bug and gap:

1. Read the code path it names through to its end (Grep, Read with offset and limit; a file over 200 KB around its items alone).
   Does our code do what it says? Name the places.
2. Is it filed already: a duplicate, a part of one (say which and what that body lacks), or new?
3. Does its test reach the path, and does its outcome tell the two behaviours apart?
4. One that changes the balance (a value, a chance, a factor of the difficulty): say how large the change is, by what and on which difficulty.

## The output

`verify.md`, terse, a cell a line:

| Id | Verdict | Our code (places) | Duplicate of | Corrected title / test |
|---|---|---|---|---|

Verdicts: **verified**, **verified with a correction** (say it), **duplicate** (of which), **part of** (which, and the text to add to it), **wrong** (what the code does instead).
Then "In short": those to file as they stand, those to file corrected, those to fold into filed issues, those to drop.

Your answer, when done: the path and the counts by verdict.
