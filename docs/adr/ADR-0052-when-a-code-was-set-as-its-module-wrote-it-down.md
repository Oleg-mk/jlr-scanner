# ADR-0052: When a code was set, as its module wrote it down

- Status: **Accepted, 2026-12-26**, on the owner's «Так, починаємо» to the first piece of work
  chosen from the map of SDD's functions (`CAPABILITY_MATRIX.md`). **Amended 2027-01-01**, on his
  «Так, виправляй»: counters that cannot go together are said to be so (at the end).
- Amends: `ADR-0049` (the page of faults, the report and the history). Beside `ADR-0024`, whose
  distances it is set against.
- Scope: two requests after a reading of the codes, what is told of their answers, and how
  ProwlOne DX shows it. Class `READ_ONLY`; no module is unlocked and nothing in it changes.

## Context

A module that sets a fault code writes down what it read at that moment: its clock, the
distance travelled, the supply voltage, the temperatures inside and outside, and whatever else
its maker chose. It keeps that for the first time and for the last, and counts how often the
fault has come and how many operation cycles have gone since. SDD asks for all of it, for every
code it reads, has a viewer for it, and puts together the codes that came at one distance.

This product read the codes and asked for none of that, so a person could not tell a fault of
last week from one of three years ago. The readings are described by the same definitions as
live data, and the library has held them all along.

## Decision

1. **Every code of every module that answers on a CAN bus of the car is asked about**, right
   after the codes, by `ReadDTCInformation` (`0x19`) with the subfunctions `0x04` (the snapshot)
   and `0x06` (the counters), all records of one code at a time, as SDD asks. The module's
   distance is read once and its clock twice beside them. Modules on the K-line have neither
   request. **Modules behind a gateway are not asked yet**: they are read one at a time through
   the gateway's own procedure, and this is not part of it.
2. **It goes on beside the mileage and the battery**, a request at a time, and the page shows
   the codes meanwhile. A check ends when all three have ended. A module that is silent twice
   running to one of the two requests is not asked for the rest of that kind.
3. **The moments are SDD's**: the first and the last time a fault was seen, and where a module
   has only the confirmed ones, those.
4. **A distance is the car's.** What a module counted is set against what it counts now and
   against the car's own mileage. One fitted later is behind the car, and what it wrote down is
   behind by as much. A distance the module, or the car, has not reached is not shown.
5. **A date is shown only where the clock's pace was measured on this car.** SDD's data gives
   one clock more than one pace, so none is taken from it: the clock is read twice, four seconds
   apart, and has to agree with one of SDD's paces and with no other. A time the clock has not
   reached - it began again since, as after a battery change - has no date. The distance does
   not depend on it.
6. **What was not written down is not said.** All zeros or all ones is no reading, as SDD has
   it. A reading that no definition describes ends the record it stands in; the next record is
   taken up again where its clock and distance stand side by side.
7. **Codes that came together are SDD's events**: by the first time's distance, each within a
   kilometre of the one before it.
8. **A clear ends what was known.** The module forgets it, so the page does too; the report
   keeps what stood there before. After a clear, a procedure or a new reading of the codes the
   module is asked anew.
9. **On the page of faults** two columns say when each code came first and when it was there last, in
   kilometres ago; the opened code has both moments side by side with every reading, then the
   counters. A switch gathers the codes by module or by the distance they came at. Both ways have
   the same columns of the same widths, and only the first two change places, so that nothing
   else moves under the switch (2026-12-27, the owner). Where a car keeps nothing with
   its codes there is neither column nor switch, and no word on what is missing. The report and
   the history have both moments of a code beside it.

## Consequences

- A check asks two requests more for every code. On the digital model it ends up to a second
  later for it; how much later on a car is not known yet.
- The session's file has the answers as they came, so a rule that turns out wrong can be mended
  on them.
- ProwlOne has the same through the core; its window does not show it.
- `FIXTURE_TESTED` when it was decided: no session of a car held an answer to either request, since
  none was ever asked. `VEHICLE_CONFIRMED` since 2027-01-01, when one car answered all 37 questions.

## Amended 2027-01-01: counters that cannot go together

For both its codes the engine of that car said nine cycles since the last time and one since the first. The
page showed the numbers and no word on them. SDD warns of such numbers, by three rules, and so does the page
now, under the table of the counters: that they do not agree, and should not be relied on.

- More cycles passed without the fault since the last time than there were cycles since then.
- The first time is fewer cycles ago than the last.
- It came more times than there are cycles from the first time to the last.

A count of 255 has come to its end and says only "so many or more": nothing is concluded from a first time
that stands there. The numbers themselves stay as the module gave them.
