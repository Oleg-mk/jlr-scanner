# ADR-0060: What the airbags' module remembers of a crash

- Status: **Accepted, 2026-12-30**, on the owner's «Так, будуємо» to the drawings of the page «Пробіг і
  аварії» in ProwlOne DX.
- Refines: `ADR-0024`, whose page of the car's mileage gets a second view. Amends `ADR-0049` (the digital
  model has four more troubles) and the session's file as a tester sends it: until now it held everything
  that was read. `ADR-0036` is not touched: nothing is written.
- Scope: what is asked of the module, how its record is understood and what is not claimed of it, who gets
  to see it, and where ProwlOne DX shows it. The safety class is `READ_ONLY`.

## Context

The module that fires the airbags writes down the hits a car lives through: how hard and from where, what
was fired and when, who was buckled, and the speed, the accelerator and the brake for five seconds before.
It keeps two of them. SDD reads that record in 25 of its 55 service menus and shows a person nothing of it:
its own screen says that the report is for the maker, and that no data will be displayed. A person who buys
a used car, or who wants to know what happened to their own, is not told that the answer is in the car.

## Decision

1. **What is asked is what SDD asks**, of the airbags' module alone: two records by `ReadDataByIdentifier`,
   4,092 bytes each, and up to a quarter of a minute is waited for either, as SDD waits. Before them the
   number of the car the module keeps and its fault codes. No session is opened, nothing is unlocked,
   nothing is written. A module silent to the first two is not asked for the records.
2. **The refusal SDD takes for "nothing recorded" is taken so**: conditions not correct, for these two
   records alone. Any other refusal is a refusal, and says nothing of the car.
3. **Which byte means what is SDD's.** Its data describe the record for every one of the 25 menus, in five
   kinds. In the kind that serves most of them the speed, the accelerator and the brake have no unit. They
   have one in the same record of a model that SDD describes and gives no menu item, Freelander 2 of 2013:
   the same fields in the same order, an older edition of it. The unit of the speed is also that of another
   maker's record. This is `SOURCE_BACKED`, and not confirmed on a car.
4. **The record itself has to bear it out.** Where it begins, and which of its moments is the first, are
   told by its own marks: words that can only be certain values, how full the round of samples is, the clock
   beside them. A record that does not agree with itself is said to be not understood. It is never read
   as nearly right.
5. **The side of the hit is named where two witnesses agree.** The signs of the two changes of speed are
   read by the rule for such records in the United States (49 CFR 563.5): forward and to the right are plus.
   SDD's data do not say it. So a side is named only where the module's own sensors, or what it fired, name
   it too, and otherwise the page says that it is not stated.
6. **What was fired is told where the record's word and its times agree.** Where the word says less than the
   times do, neither is told.
7. **An event is not called a crash with airbags unless it was one.** The module also writes down a hit it
   judged not to need them. Two hits with the ignition not switched on between them are two hits of one trip,
   and it is said that they may be one crash.
8. **When it was is told as the record tells it**: how many times the ignition has been switched on since.
   There is no date in it, and none is reckoned from it. The mileage at the hit stands in one of the kinds.
9. **Whose the module is stands beside it.** The number of the car it keeps is compared with the car's own.
   From another car, the record is of that car's crashes, and of this one's it knows nothing: that is said
   first.
10. **An empty memory is not a clean past.** It is empty after a light knock too, and in a new module fitted
    after a crash. The page says so, and what to look at and to ask about.
11. **How somebody drove belongs to the person at the computer.** The session's own copy, on their disk,
    has the record whole. The file they save to be sent to us has it only where they tick it, each time; the
    tick is off until then, and the file says how many records were left out. A record that was not
    understood counts as one with a crash.
12. **It is the second view of the page of the mileage**, «Пробіг і аварії» («Пам'ять авто» since the alarm's memory
    has joined them, `ADR-0065`). Both tell of the car's past, and
    the menu of the window has no room for a sixteenth check. Where the car has no such record the view is
    locked and says why. It is read when it is first opened, and again only on the person's key.
13. **It is recorded**: `prowlone.crash-record`, operation `CRASH_RECORD`, with every request and answer. The
    history says in a line what it told, and the printed report has each hit in a column.

## Consequences

- It needs an edition of the data made since: with an older one the view is locked and says that the data are
  older than the program.
- Not read yet: the record of a hit on a pedestrian, which five of the models have beside it.
- An answer of 4,092 bytes is some six hundred frames, the longest this program has asked for. It has been
  read over the imitated cable; whether the real one keeps up is not known.
- SDD describes the same record for one more model-year and gives it no menu item, Freelander 2 of 2013. It is
  not offered there.
- The digital model has four troubles for it: airbags fired (989), a hit without them (988), two crashes (987),
  a module from another car (986).
- ProwlOne has the reading in its core and does not show it.
- No car has been asked yet. The first real record will show whether every number comes out right.
