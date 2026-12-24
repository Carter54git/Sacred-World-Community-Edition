# The audit of <SUBSYSTEM>: a reviewer's brief

You are one of <N> read-only reviewers of the audit of <SUBSYSTEM> (issue #<ISSUE>) of OpenSacred, an open-source engine for Sacred Gold 2.28 written in Rust.
The audit reads `docs/re/<SUBSYSTEM>.md` (what the original game does), `docs/decisions/<SUBSYSTEM>.md` (where our game departs on purpose) and the code anchored to them against each other, to find wrong text and wrong code alike: a defect of the code matters as much as a stale line.

Read `CLAUDE.md` at the repository's root first, above all "Documentation" (one place for each kind of fact, the claims' statuses) and "Code conventions".

## Where

- The repository: the main checkout `<ROOT>`, read-only, at `origin/main` (commit `<COMMIT>`).
- Your slice: `<DIR>\<SLICE>.md` names the lines of the note that are yours and anything special to your slice.
- The anchored code: `<DIR>\<SLICE>-anchored.md`, the impact list of your lines: under "The notes and rows changed", each address (`0x…`) and each cited section of your lines, with the code items that name or cite it (`path:line` and the item).
  Skip its hits in `crates/opensacred-docs/` and those of an address named everywhere (a global such as the difficulty's) unless your lines say something specific of that code.
  It finds code by names alone: Grep `crates/` for a claim's words, values and names too where the claim carries the play.
- Your report: `<DIR>\<SLICE>-report.md`. Leads for other slices: append a line to `<DIR>\leads.txt`, `<SLICE> → <place>: <what>`.

## What you do

1. Read your lines of the note whole (Read with offset and limit).
   A note's default status is at its head; a claim of another status says it.
2. For each claim that code follows (it names the claim's address, cites its section, holds its value as a constant, or plainly implements it): read the code item and the tests that pin it, and compare.
   Values, conditions, orders, units, rounding, bounds, which side of a comparison, which creature or class it applies to.
3. Read those items' comments (the file's header, the item's doc, the inline comments) against the code beside them and against the note.
4. Compare your claims with the other passages that name the same address or thing (`Grep` the address in `docs/`).
5. For the rows of `docs/decisions/` that your items or lines touch: does the code depart as the row says, and does its code site cite the row (`docs/decisions/<SUBSYSTEM>.md, "<first cell>"`)?
   A departure from a claim with no row and no `Not followed` comment is a finding.
6. Mark, without listing each, the text that is not about the original: passages about our game, provenance (dates, "read … for #N", "since #N"), experiments told as diaries.

You are not told which side is right: write down both places and what each says, with the evidence each has.
A claim that the code and the notes cannot settle is still a finding; the triage hands it to the researcher.

## The report

Terse: a table cell is one line.

### Findings

| # | Kind | Note (line) | Code (path:line `item`) | The note says | The code does | Evidence |
|---|---|---|---|---|---|---|

The kinds:

- `note-code`: a claim and the code that follows it disagree.
- `note-note`: two passages of the notes disagree (both lines).
- `comment-code`: a comment disagrees with the code it describes.
- `comment-note`: a comment retells or cites the note wrongly (a value, an address, a citation that leads to the wrong passage).
- `row`: a row and the code disagree; the code departs with no row; a row no code site cites.
- `about-our-code`: a passage of the note about our game; say whether its claim holds in the code today.
- `gap`: the code does not do what the note says; say whether a comment or an issue tells it.

The evidence: the claim's status and its basis (read at `0x…`, seen, oracle); the tests that pin the code, by their paths, or "no test"; for `comment-code`, the commit that last changed the code line (`git log -L <line>,<line>:<path> -n 1 --format="%h %s"`), so that the triage tells a stale comment from a regression.

### Architecture

At most five, a line each with its place, of these kinds only: `rule-in-game` (a rule of the original decided in `opensacred-game` where `opensacred-rules` should hold it), `too-large` (a file no agent reads whole), `twice` (one logic in two places), `loose-flags` (a state held as loose booleans), `bare-number` (a value of the original as a literal, not a named constant whose doc names its address), `untested` (code that follows a claim and no test pins), `dead` (code nothing calls).

### Mods

At most three, a line each with its place, of these kinds only (docs/13 §8): `around-the-layers` (a file of the assets read otherwise than through the layers, or a table otherwise than through the tables' loader), `shadowed-data` (a value that a table gives held again as a constant, a literal or a text typed apart), `fixed-count` (a count that a table gives or bounds held as an array's length, a loop's bound or a window's rows, in a saved structure above all).
A constant of the original that no table gives, the shape of a formula and an effect written in code are no findings.

### Mover

The lines of your slice that tell a run of the original rather than a claim (`**Seen** …` paragraphs, a run's setup), as ranges for the evidence mover: `26`, `74-75`.
A claim that ends in a short `(**seen** …)` stays; list only passages whose bulk is a run's setup and observations.

### Covered

Each heading of your slice: `N findings` or `nothing found`.

### Counts

One line each, numbers alone: claims read; claims followed by code; checked against it; agreeing; disagreeing; findings by kind; lines with provenance; lines about our code.

## The rules

- Read-only: write your report and your leads alone. Edit no file of the repository, commit nothing, run neither the game, the original, Ghidra nor the oracle, build and test nothing; git's read commands are fine.
- Quote none of the game's texts; the names of things are fine.
- Read a source file over 200 KB around its items alone, by Grep and Read with offset and limit.
- Your answer, when done: the report's path, the counts, and your three most important findings in a line each.
