# ADR-0061: From a fault code to its own live values

- Status: **Accepted, 2026-12-31**, on the owner's «Так, будуємо» to the drawings of the way from a code on
  «Несправності» to «Поточні дані» in ProwlOne DX, with the whole of SDD's live list behind it. **Amended
  2027-01-01**, on his «Так, виправляй»: the state of the fuel system was told the wrong way round (at the end).
- Refines: `ADR-0044` and `ADR-0022` (what a module is read by, and how it is read live: neither the limits
  nor the pace change), `ADR-0025` (the names in our own words), `ADR-0054` (what stands beside a code).
  `ADR-0036` is not touched: nothing is written.
- Scope: where the live values come from, which of them go with a code, in what units they are told, what is
  not offered, and where the two applications show it. The safety class is `READ_ONLY`.

## Context

Beside a fault code SDD has a key that opens the live values that concern it: the air flow for a code of the
air flow, the count of each cylinder for a misfire, the switch and the motors of the parking brake for one of
the brake's. It has such lists on 51 of its 53 model-years: 2,365 pairs of module and code. Here a person had
the code, its possible causes and when it came, and to see the thing itself had to know which of a few
hundred parameters to look for.

The lists could not simply be taken over. They are made of the values of SDD's live screen, and that screen
has a store of its own, wider than the catalogues the library was made from: 16,075 values, 12,079 of them
asked for by an identifier, in 4,003 places, of which the library had a definition for 1,905. With those
alone 1,098 of the pairs would have had anything to show, and 696 all of it.

On the way two units turned out to be wrong, and with them numbers below nought.

## Decision

1. **SDD's live list is taken whole, where it is asked for by an identifier**, for every one of its cars, and
   stands beside the catalogue. Where both tell the same bits, the catalogue's word stays: it is older here,
   and has been read on cars.
2. **A value is offered where one of its places is this car's.** SDD ties a place to a car by the same kind
   of condition as everything else. A condition that turns on what is not known leaves the place open, and
   the module itself says whether it has it. Of two open places that are not the same nobody can say which is
   right, and the value is not offered.
3. **What cannot be read is not shown as if it could be.** A number on a scale that says nothing of it, or
   that no file is of, is left out. So are the values SDD asks for in another way, about a quarter of its
   list, until that way has been read.
4. **The units are set right, by a public standard and not by guess.** SDD's files call a kilopascal a pascal
   and a milliampere a microampere. For the numbers that SAE J1979 defines as well, the step is exactly the
   standard's in the larger unit. Each scale was sorted by itself: one that does count in pascals stays so.
   A step too fine or too coarse for a person is told in the unit people use: a rail's pressure in bar, an
   injection in milliseconds.
5. **A number that can be below nought is told below nought.** Its scale has points there, the upper half of
   the counts going back to the lowest number. What the points are is not the same everywhere, so nothing is
   made of them alone: the step stands in the scale's name, and is taken where the points say the same digits.
   Until now such a number was told as its bare count, one below nought as 65,208.
6. **Which values go with a code is SDD's**, in its order, the numbers first and then what is one of a few
   states. A value of a module that is not in this car, or kept silent, is not among them.
7. **What is chosen belongs to an engine.** The lists and the possible causes are asked for once for a car and
   an engine. When another engine is chosen after they were read, they are dropped and asked for anew. Until
   now the possible causes of the engine before stayed, which was a fault of ours.
8. **The names are in the window's language.** Russian is SDD's own, but for nine states it words as something
   else ("True" as "Верный"). The Ukrainian is ours: it goes with the library, not into the public repository,
   as the other words made from SDD's do (`ADR-0051`, `ADR-0053`). One thing has one name: the older table of
   4,977 names was brought to the words the pages use.
9. **In ProwlOne DX a code leads there by one key, and there is a way back.** Beside the opened code stand the
   names of what will be read and «Дивитися наживо»; where SDD has nothing for the code there is no box. The
   page of the live data opens with these values and is read at once: four main ones in large figures, all of
   them in the table, the states gathered under what they are states of, and at the right the code with its
   possible causes and when it came. Engine speed and road speed stay in the table, and the dials are put
   away: with them two rows of seven would be seen on a laptop. «← Повернутися до несправностей» leads back
   to the code, still open; the cross at the code brings the usual page back.
10. **A code's list is read within the limit there is**, sixteen identifiers at a time. One code of SDD's has
    more, and the page says that not all of them are read together.
11. **The digital model answers all of it**, so that a person can walk the whole way without a car: of the
    faults it has, one leads both from a complaint (`ADR-0053`) and to live values, where the car's rules and
    lists have such a code, and otherwise one does the first and another the second.
12. **ProwlOne gets the wider list and the right units** through the core. The way from a code stays with
    ProwlOne DX.

## Consequences

- It needs an edition of the data made since. With an older one the faults have no such box, and the live page
  has the parameters it had.
- No value of the new list has been asked of a car. The places, the names and the scales are SDD's
  (`SOURCE_BACKED`); a first real answer will show whether the units are now right on a car as well.
- On two models SDD's list calls 0xDD02, which is every module's own supply voltage, the gearbox's "Ambient
  air temperature". It is a slip of theirs, and left out.
- What is still to be read: answers with several fields.

## Read since (2026-12-31, the same day)

- **A value whose byte no file names is at the first byte here as well**, as the reader has it. The joining of the
  two lists took the last one, and left out 684 values without a word. A test holds the two together now.
- **The other way of asking is the older Jaguars'** (X-Type, S-Type, XJ of 2003 to 2009, XK up to 2006): a number of
  two bytes too, over a protocol of their own and three lines. It stays out of this decision. Over the fast CAN it
  is the request, the frames and the line the product has already; what differs is where the answer is listened
  for, where a refusal keeps its reason, and how the codes are asked. The journal of the day has it in full; to
  build it is the owner's decision, with a record of its own.

## Amended 2027-01-01: the state of the fuel system

Among the conditions of a code a car said "closed loop: no" where the same answer says that the control is active.
SDD gives the ten bits of `0xF403` a scale on which nought is "yes". It is the right one for the two numbers of
the standard's own readiness, `0xF401` and `0xF441`, where nought is "completed", and the wrong one for this: the
standard the number is taken from (SAE J1979, PID `0x03`) sets a bit where its state is so.

1. **The ten bits of `0xF403` are read with one for "yes"**, in the snapshot of a code and in the live list alike, and
   nothing else on that scale is touched: three more numbers stand on it, and nothing tells whether it is right there.
2. **Seven of the ten stood under the names of other numbers** - "calculated load value", "fuel trim" - each with the
   words of a fuel system's state behind it. They go under the name of the fuel system's state now, and the words for
   the old names say the same, for a library made before.
3. It is mended where the data are made, so it comes with an edition of them and to both programs.

## Amended 2027-01-01: a sensor that is tried by hand (`ADR-0065`)

What stands in place of the usual values may be of a code or of the sensor behind a cause of the alarm. A sensor stands
alone, without the engine's speed and the car's, and beside it is how it is tried: opened and shut, its value has to change
both times. The way back leads to where the person came from, and putting it away brings the usual values back.
