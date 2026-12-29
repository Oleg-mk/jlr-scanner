# ADR-0058: How much fuel the engine adds or takes away: SDD's check of the mixture

- Status: **Accepted, 2026-12-29**, on the owner's «Так, будуємо» to the drawings of the page
  «Паливна суміш» in ProwlOne DX, the older engines' tables among them.
- Refines: `ADR-0022`, whose rules for reading on the move and for the pace of repeated reads hold
  here; `ADR-0055`, whose run and whose way of being recorded this check shares. Amends `ADR-0053`
  (an advice of SDD's leads here too), `ADR-0049` (the digital model has two more troubles) and,
  for an engine SDD has no word for, `ADR-0055` to `ADR-0057`: decision 10. `ADR-0036` is not
  touched: nothing is written.
- Scope: how the core makes the check, what it takes from the library, how the numbers are judged,
  and where ProwlOne DX shows it. The safety class is `READ_ONLY`.

## Context

A petrol engine lights its lamp for a mixture that is too lean, or runs unevenly, or burns too
much, and the question is where the air or the fuel goes. The engine knows: by its oxygen sensors it
sees how far the mixture is from what it was to be, adds fuel or takes it away until it is right,
and keeps what it had to do time and again as learned. SDD shows those numbers in three programs,
which 41 of its 55 service menus have among them, all for petrol engines. In 24 menus the engine is
asked while it idles, by a program for one row of cylinders and one for two. In 17 its memory is
read whole: a number for every load, or for every load and every range of revs. SDD colours what is
beyond its limits, tells in a page of help what the colours mean, and leaves the rest to the reader.

## Decision

1. **What is asked is what SDD asks**, of the engine's module alone: the correction of the moment
   and the learned one for each row of cylinders, or the whole memory with how many times each
   number of it was learned; the fine correction after the catalyst; and beside them the revs, the
   coolant, the fuel in the tank and whether the sensors have the mixture in hand. One request at a
   time, no closer together than a live read. Nothing is written, no session is opened, no module
   unlocked.
2. **The memory is laid out in three ways**, and the library keeps each once: five loads (eleven
   menus, the Jaguars before 2010 and the later 5.0 alike), four loads by four ranges of revs (four
   menus, the Land Rovers and Range Rovers before 2010) and three by three (two, the 3.2 in-line
   six, whose answers go by the front three cylinders and the rear three, and which does not say how
   often a number was learned; the page says that it does not). Where an engine tells the revs its
   ranges begin at, they are the engine's own.
3. **The limits are SDD's.** While the engine idles: −5 to +4% at the moment and −13 to +9%
   learned. In the memory: up to 8.5% is usual, from 15% on it is to be mended, and between them the
   page says "watch" and not "bad". The two rows are usually less than 3% apart, and what is
   corrected after the catalyst is under 1%. A number learned too few times is shown and not judged.
   A tutorial of Jaguar Land Rover's own on this check, of 2006, has the same limits of the memory.
4. **Three things are ours.** An engine that is asked while it runs is measured twice, 20 seconds at
   idle and 30 at about 2,000 revs, where SDD has the idle alone: a leak in the intake weighs the
   most at idle, and too little fuel is felt where much of it is burnt. What is told in that time is
   averaged, for the number of the moment swings. And the page says in words what the numbers come
   to: which row of cylinders, at which end of the engine's work, by how much, and how much was
   usual.
5. **What to look for is SDD's where it has a list.** The page takes the possible causes of the
   codes for a lean and for a rich mixture, those of the car's own engine (`ADR-0054`), and puts
   first those that fit the place: a leak where the engine is lean at idle, too little fuel where it
   is lean under load. Where SDD has no list for the engine, the product's own three stand there.
6. **What to do is said in an order a person can go by**: keep the report, mend the cause, drive and
   check again. The page resets nothing. After a repair the engine learns anew by itself, and SDD's
   own reset of what was learned stands behind security on nearly every engine that has one.
7. **The page runs the check while it is open, and leaving it ends it.** An engine that keeps it all
   is read at rest and at once; one that is asked while it runs is measured with the car standing,
   and the page says at every moment what is to be done: start the engine, let it warm up, let it
   idle, hold about 2,000 revs. One repeated read goes on at a time, and the battery's voltage is
   not asked for meanwhile (`ADR-0055`, decision 7).
8. **It is recorded**: `prowlone.fuel-trim-check`, operation `FUEL_TRIM_CHECK`, with every number,
   the limits it was held against and every answer. The history says how it ended, and the printed
   report has all the numbers in a table. A check only broken off is not told, and takes nothing
   from the one before it.
9. **Which cars have it is decided as SDD's menus decide**: by the programme, the model-year and the
   engine. Which of the memories an engine has goes by the same two, the model-year and the engine.
   A car without the check has the page closed, and the page says why: a diesel, data older than the
   check, an engine's module that kept silent when the car was checked, each in its own words.
10. **An engine SDD has no word for has none of the checks that go by the engine.** The list a
    person chooses from has 29 such engines among its 204. Until now the three checks before this
    one went by the capacity alone there: three engines were given the check of another one, and
    others were asked to choose an engine when they had been chosen. The pages say now that SDD has
    no such check for them. The gearbox's is still offered where SDD has it with every engine of
    the model-year.

## Consequences

- The check needs an edition of the data made since: with an older one the page is closed and says
  that the data are older than the program.
- SDD holds the engines sold in Brazil to other learned limits, −21 to +1%, for their fuel. Nothing
  a car says tells its market, so the check does not know of them: such a car would be called rich
  or lean by the limits of the rest.
- ProwlOne has the check in its core and does not show it.
- No car has been asked yet: no session of the testers holds these numbers. The digital model has
  two scenarios for it: an engine that sucks in air (993), and one short of fuel under load (994).
