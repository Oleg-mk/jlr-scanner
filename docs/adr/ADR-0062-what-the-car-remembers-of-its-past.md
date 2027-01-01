# ADR-0062: What the car remembers of its past, for one who is about to buy it

- Status: **Accepted, 2026-12-31**, on the owner's «Так, будуємо» to the drawings of the report «Перед
  купівлею» in ProwlOne DX.
- Refines: `ADR-0024` (the car's mileage: that nothing said of it is a verdict stands, and holds for the whole
  of this report) and `ADR-0060` (the record of a crash: what it says of the file that is sent holds for any
  module's word on a crash). Amends `ADR-0049`: the digital model has one more trouble. `ADR-0036` is not
  touched: nothing is written.
- Scope: what a car is asked of its past, what is made of the answers and what is not, when it is asked, and
  where ProwlOne DX shows it. The safety class is `READ_ONLY`.

## Context

One who buys a used car wants to know whether its mileage is its own, whether it was hit, whether somebody
has just cleared its faults, whether its modules are of this car, whether the engine was cooked. Much of it
was in ProwlOne DX already, each thing on a page of its own: the mileage, the record of a crash, the codes with
the kilometres they came at, the battery. The rest nobody asked for. SDD has most of these numbers on its live
screen, each by itself among some thousands, and puts none of them together.

## Decision

1. **What tells of the past is found by the names SDD gives its values**, for every car of the library and
   not for a chosen few: how far the car has gone since its codes were cleared, and how often the engine has
   been warmed up since; how far with the engine lamp lit; whether a module holds a crash, and how many; how
   far since the oil was changed and how far to the service; how often the coolant, the engine's oil and the
   gearbox got too hot; how far since the particulate filter was cleaned.
2. **It is one run.** Every module that answered the check is asked for the car's number it holds, and then for
   those of the numbers above it has. A module silent to the first is not asked for the rest. No session is
   opened, nothing is unlocked, nothing is written.
3. **Where no module tells how long ago the codes were cleared, the engine is asked once by the standard**
   (SAE J1979, service 01): which of its own tests it has not finished, and the same three counters. That is
   one request, at the address the standard has for the engine.
4. **What cannot be told is not told.** The months since the oil was changed have a number and no unit that is
   known, and are not read. A crash status whose states SDD does not name is not read. A module that says it
   holds no crash proves nothing: what becomes of its word after a repair is not known, so only a yes is told,
   as that module's word. A number of nothing but ones is no number, except in the standard's counters, where it
   is the most they can tell. A service farther than 50,000 km away is not believed.
5. **There is no verdict.** What was found stands in three groups: what to ask about, what is without remarks,
   and what this car does not tell. To each question goes what to do because of it. No mark is given to the
   car and no word on whether to buy it: a module that was replaced has nothing to tell of what was before it,
   and what a number comes from the seller may explain. The paper says so at its foot.
6. **A number is ahead of the instrument cluster from 100 km on.** The limit is ours: on the cars that were read
   counts that agree are equal to the kilometre. What was written down farther on than the cluster shows is
   told in the same way as a module that counts farther.
7. **The events stand by the car's distance.** Over the line of what the cluster shows stands what happened
   farther on than it. Where nothing does, a clearing or an oil change is told by the kilometres the cluster
   showed at that hour. Where something does, only by how long ago it was: what the cluster showed then
   nobody knows.
8. **A module's number is compared with the car's own**, and where the car has given none, with the one most of
   its modules hold. Where two are held by as many, neither is called the car's.
9. **The car is asked when the report is first opened, once a check**, and before it the airbags' module, where
   it keeps a record that was not read yet. The check itself is no longer for it. Nothing of the report is shown
   before all of it is here; where the car is not on the cable the window says what to do, and the reading then
   begins by itself.
10. **How somebody drove belongs to the person at the computer** (`ADR-0060`): a module's word on a crash is left
    out of the file that is sent unless the person ticks it, and the file says how many were left out.
11. **It is the second paper of the report's window**, beside the report of the check. The window's head and keys
    stand while the paper is read. On paper it is two sheets: the first for the talk, with a place for a name,
    the second with what it rests on. The margins are the sheets' own, on every page a long list runs on to.
12. **It is recorded**: `prowlone.car-past`, operation `CAR_PAST`, with every request and answer.

## Consequences

- Of the 58 model-years of the library 46 have a module that counts since the last clearing; the engine is
  asked by the standard on the rest. A module's word on a crash is there on 47, a count of the hits on 6, the
  oil's kilometres on 31, those to the service on 36, the three overheats on 32, the filter's on 24. The car's
  number may be asked of every module of every one.
- The digital model has one more trouble, «Скручений пробіг» (985): its cluster shows less than its gearbox
  and its body count, over a crash farther on, and its codes were cleared 14 km ago. The list of its faults
  ends one earlier.
- ProwlOne has the reading in its core and does not show it.
- On a Mac the key that prints did nothing, in either application, in every version so far: there the window has
  to ask the framework for it, and had no permission. It has one now. On a Mac itself this was not tried.
- No car has been asked yet. How long the reading takes on one is not known, nor what a module says of a crash
  after a repair.
- **The report is Professional's** (the owner, 2026-12-31, the same evening: «пропоную виключно про версію для користування
  цією функцією»), and every tester has that (`ADR-0050`, amended). On the digital model it is open to everybody, so that one
  sees what it is. What it is made of stays free where it was: the mileage and the crashes, the battery, the codes. To one who
  has what is free the car is asked nothing for it. A day's access for one who buys one car was spoken of and is for later: it
  would count from the first check of a car and be tied to no number.
