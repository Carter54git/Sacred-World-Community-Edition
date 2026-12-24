---
name: audit
description: The audit of one subsystem of OpenSacred - its note of docs/re/, its decisions' table and the code anchored to them read against each other by read-only reviewers, their findings triaged into bugs, gaps, questions for the researcher, rows and text fixes, the bugs checked by a second reader and filed, and the text set right in a pull request titled "Audit: <subsystem>". Use when the earliest milestone's queue is empty (the top row of `opensacred-docs audit`), or when asked to audit a subsystem.
---

# The audit of a subsystem

The rules are `CLAUDE.md`'s, "Documentation", "Code conventions" and "Issues and pull requests"; the mechanism of the commands is docs/03 §3.4.
An audit reads the notes against the code to find wrong code as much as wrong text: a stale fact an agent acts on is a future defect.
The briefs beside this file are templates: copy each into the scratchpad with its `<…>` filled.

## Choose

```bash
cargo run -p opensacred-docs -- audit        # the subsystems by the lines changed since their last audit
```

Take the top row.
A subsystem's churn counts its note, its decisions' table and the sources that cite the note, since the last commit of `main` whose subject begins `Audit: <subsystem>`.
File its issue (the type `Docs`, the earliest open milestone) and take it as the skill `pr` says.

## Slice

```bash
cargo run -p opensacred-docs -- audit <subsystem> <scratch>/audit-<subsystem>   # [BYTES], 40,000 by default
```

It writes, for each slice `Snn` of the note, `Snn.md` (its lines and headings) and `Snn-anchored.md` (the code that names its addresses or cites its sections), and `D.md` and `D-anchored.md` for the decisions' table.
Append to an `Snn.md` what is special to its slice: a disagreement known before, a passage of another note that tells the same thing.
Give `D` to a reviewer of its own, or to the smallest slice's.

## The passes

| Pass | Who | Brief | Writes |
|---|---|---|---|
| Review, a slice each | a subagent, read-only | `reviewer.md` | `Snn-report.md`, `leads.txt` |
| Triage | a subagent, read-only | `triage.md` | `triage.md` |
| Second reader of the bugs and gaps | a subagent, read-only | `verify.md` | `verify.md` |
| The notes' text | `researcher` | `text.md` | the documents of the branch |
| The questions | `researcher`, holding the original | `questions.md` | `answers.md`, then the notes |

- Start the reviewers ten at a time at most; resume one stopped by a usage limit by `SendMessage`.
- Read the triage's bugs and gaps against the second reader's verdicts before filing: a false bug costs a fix that breaks the game.
- The session writes the code's part of the text pull request itself, in the same worktree as the researcher: the comments the triage corrects, the gap markers, the rows' citations from their code sites.
- The second reader reads the bugs that the answers make too, before they are filed.

## The verdicts

| Finding | Verdict |
|---|---|
| A claim **seen** or **oracle** against the code | a bug, its test written from the claim |
| A claim **confirmed** by reading alone, a **hypothesis**, or two passages against each other | a question for the researcher; a bug only from the answer |
| A comment against the code it describes | a text fix where evidence shows the code changed on purpose (a commit, a test); else a bug |
| The code departs with no row and no gap marker | a row (on purpose, harmless), a gap (not followed yet), or a bug (meant to follow) |
| A row stale, or cited by no code | a text fix: the row, or its code site's citation |
| A passage of a note about our game | deleted; its true claims of the original kept at their place |
| Provenance in a note (dates, "read … for #N", "since #N") | stripped wholesale |
| A place of the mods' kinds (docs/13 §8) | an issue only on one of §8's three grounds; else counted and dropped |

A row whose harm to the play cannot be ruled out at a glance waits for the maintainer (`CLAUDE.md`, "Issues and pull requests"); the others are added.

## File

- Each bug and gap an issue of its own in the earliest open milestone, a sub-issue of the audit's issue; a gap's body asks for its `// Not followed (#N):` marker, which the text pull request puts at the code site.
- The questions one issue of the type `Research`, a sub-issue too, numbered as the triage numbers them.
- Each unassigned, with its priority (`CLAUDE.md`, "Issues and pull requests"), and blocked by the issue whose change it needs first (an architecture issue that reshapes its code).
- Bodies as an earlier audit's (`gh issue list --search "Found by the audit"`): what happens, what the original does, the notes' citation, where, the test, the line "Found by the audit of <subsystem> (#N)", and the rules' section.
- Write each body to a file and file them by a script in the scratchpad; never a closing keyword before a number.

## The pull requests

The text pull request closes the audit's issue, the answers' pull request the research issue; each title begins `Audit: <subsystem>`, so that the next ranking counts from it.
`cargo run -p opensacred-docs -- seen` moves the runs into the evidence journal first, on the untouched note, so that the triage's line numbers hold; `preserved` then accounts for every number and status mark lost.
The body follows the template, and holds after "What and why" the audit's counts, the same rows in every audit so that the trend shows:

| Count | |
|---|---|
| Slices | |
| Claims read; followed by code; checked; disagreeing | |
| Findings in; merged; dropped as wrong | |
| Bugs; gaps; questions; rows added; text fixes | |
| Lines of provenance; lines about our code | |
| Bugs the second reader corrected | |
| Mods' places found; filed; dropped | |
| The note's bytes before and after | |

The answers' pull request adds its verdicts: the note right, wrong, partly, open; and the bugs, gaps and rows they made.

## Cost

A reviewer reads a slice of 40 KB with its anchored code in 10 to 20 minutes and about 3 M tokens; the triage, the second reader, the text and the questions each about 0.15 to 0.5 M (**estimate** from the fight's pilot, #4344).
A note of 340 KB made 285 findings, about one in four a bug.
