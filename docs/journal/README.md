# The journal

What happened, and why, day by day: what was found, built, decided and
released, with its numbers. `CURRENT_STATE.md` is the short answer to "where
is the product"; this folder is the long one to "how did it get there".

| File | Holds |
| --- | --- |
| `2027-01.md`, `2026-12.md`, `2026-11.md`, `2026-10.md`, `2026-09.md` | The dated entries of the month, newest first. |
| `phases-to-2026-09-04.md` | The records of the phases F3 to F13 and of the break of 2026-09-04. Closed. |
| `status-lines.md` | The one-paragraph summary of each day that stood at the head of `CURRENT_STATE.md` until 2026-12-05. Closed. |
| `roadmap-to-2026-12-05.md` | `ROADMAP.md` as it stood until it was rewritten that day: the phases F9 to F26, the milestones M1 to M6, the gates' reasoning. Closed. |

Everything written before 2026-12-05 was moved here from `CURRENT_STATE.md`
and `ROADMAP.md` that day, word for word. Other documents — the ADRs, the
phase documents — cite it as "`CURRENT_STATE.md`, <date>" or as `ROADMAP.md`
with a phase or a milestone; that is the entry of that date, or the earlier
roadmap, here.

## Adding an entry

- At the top of the current month's file, under its header:
  `## YYYY-MM-DD[, part of the day] — what the day was`.
- A new month begins a new file, `YYYY-MM.md`, with the same header as the
  others.
- An entry says what was found and how it was verified, and states the
  validation that was earned in the project's own words — `IMPLEMENTED`,
  `FIXTURE_TESTED`, `HARDWARE_CONFIRMED`, `VEHICLE_CONFIRMED` — and nothing
  wider. A release's entry carries the installers' sizes and SHA-256.
- If the entry changes a state, the row of `CURRENT_STATE.md` is edited in
  the same commit. The table is not a second journal: it gets the state,
  the entry gets the story.
- An entry is not rewritten afterwards. What it got wrong is corrected by a
  later entry that says so.
