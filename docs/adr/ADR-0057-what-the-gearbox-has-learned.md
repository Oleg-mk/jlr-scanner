# ADR-0057: What the gearbox has learned: SDD's check of its clutches, and the drive that teaches them

- Status: **Accepted, 2026-12-28**, on the owner's «Так, будуємо» to the drawing of the page
  «Коробка передач» in ProwlOne DX.
- Refines: `ADR-0022`, whose rules for reading on the move and for the pace of repeated reads hold
  here; `ADR-0055`, whose run and whose way of being recorded this check shares. Amends `ADR-0053`
  (an advice of SDD's leads here too) and `ADR-0049` (the digital model has two more troubles).
  `ADR-0036` is not touched: nothing is written.
- Scope: how the core makes the check, what it takes from the library, how the numbers are judged,
  how a clutch is taught, and where ProwlOne DX shows it. The safety class is `READ_ONLY`.

## Context

An automatic gearbox jerks, and the question is whether a clutch of it is worn. The gearbox's own
module knows: it corrects how long and how hard it fills each clutch, and keeps the corrections
with how many times it has made each. SDD has a program that reads them, the third of those that
only read: 22 of its 55 service menus have it, for the eight-speed gearbox (nine programmes) and
for the nine-speed one (four). It shows a table and one verdict. Where a clutch has learned too few
times it says so, and the drive that teaches them is another item of the menu, with a page for
each clutch.

## Decision

1. **What is asked is what SDD asks**, of the gearbox's module alone: the corrections of the
   filling time and of the filling pressure and how many times each was learned, the number of the
   car the module keeps, and the fault codes it keeps. While a clutch is taught: the gear, the
   engine's speed, the torque at the gearbox's input, the oil. One request at a time, no closer
   together than a live read. Nothing is written, no session is opened, no module unlocked.
2. **The limits are SDD's**: −30 to +100 ms for the time, and for the pressure −400 to +400 mbar on
   the eight-speed gearbox. On the nine-speed one SDD shows the pressure and has no limit for it,
   and the page says so. What was learned fewer than three times is not judged.
3. **The order of the words is SDD's too.** A module with another car's number comes first: its
   numbers may be those of another gearbox. Then the time, and after it the pressure: whether every
   clutch has learned often enough, and whether it is within the limits.
4. **Four things are ours.** The drive belongs to the same check: the page says at every moment what
   the driver is to do, in one box, and what has still to learn is seen in the same table. A clutch
   that is slow to learn is noticed by the clock, and the drive goes on to the other gear SDD has for
   it. After the drive every number is read again before the word on the gearbox. And what the module
   does not tell is said to be untold: there is no verdict then.
5. **What to do is said in an order a person can go by.** With codes in the module: those first.
   Without: keep the report for a specialist, reset what was learned, teach it again; past the limit
   again, a specialist. For the eight-speed gearbox SDD sends its reader to the dealer's engineer at
   once. The page resets nothing: it leads to «Тести та сервіс».
6. **What a long filling time comes of is not SDD's word.** That it is wear or lost pressure stands
   in the trade press on these gearboxes. The page says it of a time above its upper limit, and of
   nothing else.
7. **The page runs the check while it is open, and leaving it ends it.** Where nothing has to be
   taught it ends by itself. One repeated read goes on at a time: the live values, the stop-start
   check, the misfires or this one. The battery's voltage is not asked for meanwhile (`ADR-0055`,
   decision 7). For the drive two people are in the car, the passenger with the laptop.
8. **It is recorded**: `prowlone.gearbox-check`, operation `GEARBOX_CHECK`, with every answer that
   changed and when. The history says how it ended; the printed report has the numbers of every
   clutch, for the one who is to judge of the gearbox by it. A check only broken off is not told,
   and takes nothing from the one before it.
9. **Which cars have it is decided as SDD's menus decide**: by the programme, the model-year and
   what the menu asks of the car, an automatic gearbox or a powertrain that is no hybrid. The
   library keeps the two kinds of gearbox once and names the kind for each of the 22 model-years.
   A car without the check has the page closed, and the page says so; so do data older than the
   check, and a gearbox's module that kept silent when the car was checked, each in its own words.

## Consequences

- The check needs an edition of the data made since: with an older one the page is closed and says
  that the data are older than the program.
- The older six-speed gearboxes have no such check in SDD. Their learned values can be reset
  (`ADR-0036`) and are not shown.
- ProwlOne has the check in its core and does not show it.
- No car has been asked yet: no session of the testers holds these identifiers. The digital model
  has two scenarios for it: a clutch past its limit (996), and a gearbox that is still learning and
  is driven until it has (995).
