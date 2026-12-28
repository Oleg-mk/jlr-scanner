# ADR-0056: Which cylinder misfires: SDD's check, by the engine's own counts

- Status: **Accepted, 2026-12-28**, on the owner's «Так, будуй» to the drawing of the page
  «Пропуски запалювання» in ProwlOne DX.
- Refines: `ADR-0022`, whose rules for reading on the move and for the pace of repeated reads hold
  here; `ADR-0055`, whose page and whose run this check shares. Amends `ADR-0054` (decision 3: the
  causes of a code are those of the car's own engine), `ADR-0034` (so is its help screen) and
  `ADR-0053` (an advice leads to the checks this product makes itself). `ADR-0036` is not touched:
  nothing is written.
- Scope: how the core makes the check, what it takes from the library, how the counts are judged,
  and where ProwlOne DX shows it. The safety class is `READ_ONLY`.

## Context

An engine runs rough, and the first question is which cylinder it is. SDD answers it with a program
of its own, the second of those that only read: 36 of its 55 service menus have it, and it is what
SDD sends a person to for the complaint of a misfire. It shows two numbers for each cylinder, now
and on average, beside the engine's speed, warmth and load.

The numbers are not JLR's. They are the results of the engine's own misfire monitors, which the
standard has every petrol engine of these years keep: one monitor a cylinder, from `0xA2` on. A
scanner that follows the standard takes the second monitor for the second cylinder. On some of the
2.0 petrol turbo engines that is wrong: there the second cylinder is counted by the fourth monitor,
and SDD's list of cars says so.

## Decision

1. **What is asked is what SDD asks**, of the engine's module alone: the results of each cylinder's
   monitor (service `06`), one cylinder after another, and every third time the speed of the engine
   and of the car, the coolant and the load in one request (service `01`). One request at a time, no
   closer together than a live read. Nothing is written, no session is opened, no module unlocked.
2. **The cylinders are the car's own.** How many there are, whether they stand in one bank or in
   two, along the car or across it, how they are numbered and which monitor counts which of them is
   read from SDD's list of cars, by the car and its engine; 120 of its 292 entries have it. The
   library has had that list since the service procedures (`ADR-0051`): no new edition is needed.
   An engine without it - every diesel, and some of the petrol ones - has no such check, and the
   page is closed and says so. Data older than the list are told apart from that, and so is a year
   that the list leaves out while it has others of the same model: there is no such check for it.
3. **The engine is drawn from above**, the front of the car at the bottom, with each cylinder where
   a person with the bonnet open will find it.
4. **A cylinder is marked where it has misfired five times since the engine was started, or where
   its average over ten drives is above nought.** This rule is ours. SDD has no limit: it colours
   every number above nought, and one lone misfire is not a fault. Fewer than five are told as a few
   stray ones, with the cylinder and the number.
5. **The page says what the numbers do not.** With the engine at rest they are those of the last
   drive. Where the module has not finished its own check since its codes were cleared SDD refuses
   to begin; here the counts are read and it is said that there may be more. A cylinder the module
   keeps no count of is named. How many came while the check went on is counted, and goes on over
   a restart of the engine.
6. **Beside the cylinder stands what may be wrong**, the causes of its own code (`ADR-0054`),
   whether the module keeps that code or not, and the code where it does.
7. **The page runs the check while it is open, and leaving it ends it.** One repeated read goes on
   at a time: the live values, the stop-start check or this one. The battery's voltage is not asked
   for meanwhile, for the reason of `ADR-0055`, decision 7.
8. **It is recorded**: `prowlone.misfire-check`, operation `MISFIRE_CHECK`, with every answer that
   changed and when. The history and the printed report name the cylinders and their counts. That
   no cylinder misfires is said once every one of them has been counted, and never of those read so
   far; a check only broken off is not told, and takes nothing from the one before it. (So with the
   stop-start check, `ADR-0055`.)
9. **An advice of SDD's leads here** where this car has the check, and to the stop-start check the
   same way. Until now both stood under what this product does not do.

## What the engine decides besides

A help screen of SDD's, and the causes read from it, may be written for one engine of a model-year.
SDD chooses among them by the engine; this product gave the first, or put two engines' lists
together (`ADR-0054`, decision 3, which said that the data does not name the engine: it does). The
import makes SDD's choice now, for every car of its list, and each screen and list goes to the
engines it is for. Of the lists a car could be given one in four was not for its engine: for most of
those SDD has nothing to say of that engine at all, and nothing is said now (`ADR-0054`, amended).

ProwlOne's list of monitor results named the monitors by the standard's order. It names them by the
car's own cylinder now, and where the engine is not known it says that the cylinder depends on it.

## Consequences

- The causes and the help screens by engine came with an edition of the data that is on the server
  since 2026-12-28; a window released before this gives the right ones from it too. The check itself
  needs only the window.
- ProwlOne has the check in its core and does not show it.
- No car has answered these requests here yet: the testers' files hold none. The digital model has
  a scenario of its own in which one cylinder misfires (997).
- What the two read-outs share is settled: how a run is begun, followed and ended, the marks and
  the quarter that says what to do. A common form for SDD's tables is not made: this check has no
  table.
