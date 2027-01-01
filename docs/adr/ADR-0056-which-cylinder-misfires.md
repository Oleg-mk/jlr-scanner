# ADR-0056: Which cylinder misfires: SDD's check, by the engine's own counts

- Status: **Accepted, 2026-12-28**, on the owner's «Так, будуй» to the drawing of the page
  «Пропуски запалювання» in ProwlOne DX. **Amended 2026-12-29**, on his «Так, додаємо»: the petrol
  engines SDD has no such check for are asked themselves. **And 2027-01-01**, on his «Так, виправляй»: what
  an engine refuses for the moment is asked on; and, the same day, on his «Так, додай»: a code of misfires
  leads to the check (all three at the end).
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

## Amended 2027-01-01: "not now" is not "never"

The first car the page was opened on refused every one of these requests with `0x22`, "conditions not
correct", and the page said that the engine has no such counters. That refusal, and "busy" (`0x21`), are of the
moment and not of the engine.

1. **What is refused for now is asked on**, no oftener than once a second while nothing else is told, for as long
   as the check is open. It is dropped from no list and counts as no failure. Every other refusal stands for
   "never", as before.
2. **The page says what to do meanwhile**: to start the engine, because counters are most often kept back while the
   ignition is not fully on (`ADR-0063`); where the engine turns already, that it is asked on. When the numbers
   come they stand in their places by themselves.
3. **The check of the exhaust fluid takes it the same way** (`ADR-0059`): a word of the standard refused for now is
   asked for again in its next turn.
4. The record of the check says whether it ended so (`refuses_for_now`).

## Read since (2027-01-01, the same day)

The first tester wrote that another tool draws many values of misfires live out of the 5.0 V8 of a Discovery 4 and of an
L322, and next to none out of the same size of V8 in an F-Type. SDD's own live list (`ADR-0061`) says the same:

- **One number holds them, `0x053B`**: for every cylinder a count for the emissions and one for the catalyst, with totals and
  the firings they are out of. It stands for the 5.0 V8 that came in 2010, 36 values, in all six models that had it - in the
  Discovery 4, the first Range Rover Sport and the XK to their end - and for every supercharged V6, 30; and not for the 5.0
  V8 of the XF and the XJ from 2013 on, nor of the newer L405, L494 and F-Type. The data do not say why: of the maker's other
  numbers it has for such a V8, a hundred or so, all but six at the most it has for the V6 of the same car too.
- **Those have the standard's own monitors in its place, by the numbers `0xF6A2` to `0xF6A9`**: "Misfire cylinder N data -
  Test value", one for a cylinder, on 41 engines, all but one from 2013 on. The other tool shows the same eight on the
  F-Type. They are the counts this check asks for by service `06`, and SDD leads to them from the codes: from `P0300` to all
  eight, from `P0301` to the first. Our live list has them for that one engine alone. The answer of the forty holds two tests
  of nine bytes each, and SDD says the place of the value twice, once in the first and once in the second; they were left
  out for it, as places that cannot be relied on. So beside a misfire's code these cars were offered no live value, where the
  older ones are, and nothing else either (amended below).
- **The engine of that F-Type has `0x053B` all the same.** The first tester chose the 36 values on a Discovery 4 in the other
  tool, moved its plug to the F-Type at once, and they came. Nothing of ours asked for them: it is a picture of another
  program's screen. What it shows agrees with itself where it can be held against itself. 222 firings stand in the
  catalyst's window and 2622 in the emissions', and 2622 is three times 800, the firings of an eight in 200 revolutions,
  and 222 more; both totals of the trip are two. So the firings and the totals are at the places SDD gives them for the
  older V8; its list of snapshots, too, has this one layout and names no car for it. Not borne out: 3000 judgements for the
  catalyst beside 138 for the emissions, where five to one is to be expected, and a flag that the fuel of one bank is cut
  off, on an engine with two misfires in its whole trip. The count of a cylinder went back to nought while the total
  stayed: it seems to last for one window. The live page's search finds the whole of it among the numbers SDD ties to no
  car (`ADR-0044`) and asks it of the engine as of any other: walked in the released 2.2.7 on the digital model, whose
  engine has only what SDD lists and says it has none. No car has been asked for it by this program. Whether the page of
  misfires should ask for it is not decided.
- **The 26 petrol engines SDD has no check for, which are asked by the standard alone, all have a count a cylinder there**:
  25 of them `0xC907`, the Freelander 2's six `0xDAAE` and two more, and all 26 by the protocol the product reads. So by
  SDD's word they count, whatever the market, where the standard's monitors were only likely, and for the cars sold in the
  USA. The page does not ask for these numbers; «Поточні дані» offers them. No car has answered them yet.

## Amended 2027-01-01: from the code to the check

1. **A code of misfires kept by the engine's module has a key to this page**, in the box beside its words among the
   faults, on every car whose engine has the check. SDD leads from `P0300` to `P0308` and from `P1315` to the counts of the
   cylinders; this page has the same counts, of all of them at once, and says what is too many.
2. **Which codes those are is SDD's to say.** It calls `P0300` to `P0313`, `P0316` and `P1313` to `P1316` misfires on every
   car and nothing else by those numbers, and of `P0363` it says that the other codes of misfires are its cause; `P0314` is
   the standard's. `P0315` (the crankshaft's variation is not learned) and `P1309` (the monitor has failed) speak of no
   cylinder and have no such key. The page names the same codes as the ones the module has kept; before, the maker's four
   and `P0363` were not among them.
3. **The check stands before the live values**, where a code has both: a live value is a count of the one cylinder the code
   names already.
4. The key leads back to the same code, open. Where the car has no such check, there is no key (the rule of `steps.ts`).
5. The eight live values stay left out of the list. What they would tell is on the page, and read by a way whose places are
   known.
