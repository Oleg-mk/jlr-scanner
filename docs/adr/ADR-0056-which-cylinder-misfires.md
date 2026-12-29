# ADR-0056: Which cylinder misfires: SDD's check, by the engine's own counts

- Status: **Accepted, 2026-12-28**, on the owner's «Так, будуй» to the drawing of the page
  «Пропуски запалювання» in ProwlOne DX. **Amended 2026-12-29**, on his «Так, додаємо»: the petrol
  engines SDD has no such check for are asked themselves (at the end).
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
   An engine without it has no such check in SDD: every diesel, whose page is closed and says so,
   and the petrol ones of before 2010, of which the amendment below speaks. Data older than the list are told apart from that, and so is a year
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

## Amended 2026-12-29: the petrol engines SDD has no check for

SDD has the check for no engine of before 2010: not for the V8 of 4.2 litres in an XF of 2008 and
2009, which it checks in the same car a year later. The owner asked why the page is closed there, and
said «Так, додаємо» to what follows. The numbers are the standard's, and a module that counts
misfires by cylinder can say so itself.

1. **Such an engine is asked first which cylinders it counts**: for the standard's list of its
   monitors (service `06`, item `A0`), once. The last monitor of a single cylinder is the last
   cylinder's, and from there on everything is as above. One that refuses the list, or answers other
   requests and is twice silent to this one, has no such counts, and the page says so. One that has
   not answered anything is told as it is: the cable and the ignition first, and if those are in
   order, there are no such counts here.
2. **That it is a petrol engine is SDD's own word.** Its list of cars names the fuel of every diesel
   and sets the hybrids apart. An engine it has no name for is not taken for a petrol one.
3. **How the cylinders stand is said only where it is known**: where the list has the same engine in
   another year of the same model, by its name and its capacity, both stated, and the engine counts as
   many. A name alone does not tell: the supercharged V8 of an XK is one of 4.2 litres in 2007 and one
   of 5 in 2010, and the list gives neither a capacity. Otherwise they are listed by their numbers, a row for each, with nothing in it that could be taken
   for a bank, and the page says that it is not known where each of them stands.
4. **The module is asked at its own address, where that is one of the standard's.** The Land Rovers of
   before 2010 go by its 29-bit identifiers: the engine is asked at `0x18DA10F1` and answers at
   `0x18DAF110`. A standard request is prepared for either kind now, and the adapter's side holds the
   kind against the addressing the plan names; what may be asked has not changed. An engine at any other
   address is not asked: those of the oldest Jaguars, whose page stays closed.

Of SDD's 55 service menus the page serves 44 so, where SDD's own check has an engine to run on in
34. No new edition of the data is needed: the list was in it already. What may be wrong is told in full
only from one made since: until then the Land Rovers' own list sends to another code (`ADR-0054`,
decision 5, amended). The digital model answers for
such an engine too, at either address. ProwlOne's list of monitor results asks the eight 11-bit
addresses alone, as before, and does not reach these Land Rovers.

No car has been asked. That the maker had these counters in cars of before 2010 is likely for those
sold in the USA, where the rules asked for them by then, and for no other is it known.
