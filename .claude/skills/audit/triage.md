# The audit of <SUBSYSTEM>: the triage's brief

<N> read-only reviewers compared `docs/re/<SUBSYSTEM>.md`, `docs/decisions/<SUBSYSTEM>.md` and the code anchored to them, in slices (issue #<ISSUE> of OpenSacred).
Their brief is `<DIR>\reviewer.md`; their reports `<DIR>\S01-report.md` …, and `<DIR>\leads.txt` holds what each noticed in another's slice.
You give one verdict for every finding, so that the session can file the issues and hand the text and the questions on.
Read `CLAUDE.md` of the repository first ("Documentation", "Code conventions", "Issues and pull requests" on decisions).

The repository: the main checkout `<ROOT>` at `origin/main` (`<COMMIT>`), read-only: edit nothing, build, test and run nothing; git's read commands are fine.
Your output: `<DIR>\triage.md`.

## The verdicts

- A claim marked **seen** or **oracle**, against the code: the code is presumed wrong, a **bug**, with a test written from the claim.
- A claim read in the original's code alone (**confirmed**), a **hypothesis**, or two passages of the notes against each other: a **question** for the researcher; a bug follows only from the answer.
  Where a passage about our own game, or a comment, disagrees with a confirmed claim and the code follows the comment, it is a question too.
- A comment against the code it describes: a **text** fix only where evidence is named (a commit that changed the code on purpose after the comment, a test that pins the code); without it, the code is presumed to have regressed, a **bug**.
- The code departs from the note with no row and no `Not followed` comment: a **decision** on purpose (its row to add), a **gap** where it does not follow yet (an issue and a `Not followed (#N):` marker at the code site), a **bug** where it was meant to follow.
  A decision that changes a chance, a value of the balance, what the player can do or the difficulty is marked **waits**; one plainly harmless **harmless**.
- A row that is stale or that no code site cites: a **text** fix (its text, or the code site that must cite it).
- A passage about our own game: deleted; a true claim of the original in it stays at its place, a false one is recorded as such.
- Provenance is stripped from the note wholesale: count it, list nothing.

## Your checks

- Merge the findings that two slices made of one thing, naming every slice that found it.
- Verify every **bug** and **gap** before you write it: read the code place and the test the reviewer names, and drop or reclassify one the code does not bear out; say "verified" or what you found.
- For a bug, give its test from the claim: the inputs and the original's outcome, in a line or two, in `opensacred-rules` where the rule lives there.

## The output

`triage.md`, terse, a cell a line:

1. **Bugs**, grouped as a maintainer would file them (one defect, or a few of one function, an issue): an id `B<n>`, a title in the history's style (`Fight: a wounded boss flees, as the original's never does`), the note's lines and status, the code places, what happens and what should, the test, the slices.
2. **Gaps**: `G<n>`, the same, with the `Not followed (#N): …` text for the code site.
3. **Decisions**: `D<n>`, each row to add, its first cell, its code site, **harmless** or **waits** with why.
4. **Questions**: `Q<n>`, each with both places and what would settle it; those of one address or function together.
5. **Text fixes**: the note's lines to correct (line, what is wrong, the right substance), the comments (path:line, what), the rows to correct or to cite (row, code site), the passages about our code (line ranges) with the true claims each holds and where they go.
6. **The mover**: the consolidated ranges for `opensacred-docs seen`, in order, without overlaps, each checked to be a run's setup and observations.
7. **Architecture**: the observations, merged and ranked, each with its place.
8. **Mods**: the reviewers' places merged, `M<n>`, each with its verdict by docs/13 §8: an issue on one of its three grounds, named, or dropped.
9. **Counts**: findings in, merged, dropped as wrong (with the slice), out by verdict; the mods' places found, filed and dropped; the reviewers' counts summed.

Your answer, when done: the path, the counts by verdict, and the five most important bugs in a line each.
