# The evidence journal

What a run of the original showed, a file per subsystem, named as its note of `docs/re/` is: `docs/re/evidence/<subsystem>.md` beside `docs/re/<subsystem>.md`.
The note holds the result, marked **seen**, and cites the entry; the entry keeps how it was seen, so that the observation can be staged again and a conformance test can be written from it (CLAUDE.md, "Documentation").

## An entry

- A heading of its own, unique in its file, by which the note cites it: `docs/re/evidence/<subsystem>.md, "<heading>"`.
- Its first line: the date, the issue it was made for, and what ran (the original under its driver, docs/03 §3.8; the oracle; the game beside it).
- The setup: the save or the new game, the place, the commands and the addresses traced.
- What was seen, with its numbers.
- The claims of the note it bears, as citations.

## The rules

- An entry is never edited after its pull request merges: a correction or a later run is a new entry, and the note's claim cites the newer one.
- An entry tells what was seen in our own words, as the notes do; the frames, logs and traces of the run stay local (docs/08 §3).
- The journal is read only when a claim's evidence is in question; a session that needs the original's behaviour reads the note.
