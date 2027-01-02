# ADR-0068: On what ground the car was driven

- Status: **Accepted, 2027-01-02**, on the owner's «Так, будуємо» to the drawings of the view «Бездоріжжя» in
  ProwlOne DX.
- Refines: `ADR-0060` and `ADR-0065`, whose page «Пам'ять авто» gets a fourth view. Amends `ADR-0062` (the report
  before buying has one topic more for these cars, reads their counters by itself, and doubts the cluster where they
  have gone past it) and `ADR-0049` (the digital model has two more troubles). `ADR-0036` is not touched: nothing is
  written.
- Scope: what is asked of the module that counts the driving modes, in what its times are counted, what is made of its
  numbers and what is not claimed of them, and where ProwlOne DX shows it. The safety class is `READ_ONLY`.

## Context

A Land Rover or a Range Rover with the Terrain Response switch counts the kilometres and the hours it was driven in
each of its modes. For whoever owns the car, or is about to buy it, that is a part of its past that nothing else
tells: whether it has been through mud, sand and rocks, and how far. SDD has a program for it in 17 of its 55 service
menus. It shows twelve numbers in a column, the time in seconds, and in 14 of the menus it then offers to wipe them.
The same numbers stand in its live data as "mode 1" to "mode 5", and here as well: nobody can tell from those names
which is which.

## Decision

1. **What is asked is what SDD asks**, of one module: that of Terrain Response, or on the latest cars the gateway. Its
   fault codes, and `ReadDataByIdentifier` for the distance and the time of each mode: twelve numbers at most. No
   session is opened, nothing is unlocked, nothing is written. What brought no answer is asked for once more.
2. **Which car has it SDD's menus say**, by the model, the years and the fitment; which of the modes, the module's own
   list for that car. What is not known of the fitment closes nothing: the module answers for itself.
3. **The distances come first, the road's before all.** Without one of them the sum of the rest says nothing, and there
   the reading ends, so that a car without such a module is not waited for a dozen times. A mode the module refuses is
   one this car has not.
4. **In what a time is counted the car tells.** SDD has two words for it: its list says seconds, its program tenths of
   them. By the one the car was driven on its roads as cars are, between 12 and 100 km/h with all the standing at
   lights; by the other ten times as fast or as slow. Where neither holds, or there are fewer than 20 kilometres to
   judge by, no hours are told. The bounds are ours.
5. **The sum is set against the mileage**, which SDD does not do. Within one part in twenty, or a thousand kilometres,
   the two agree: a module that keeps whole kilometres loses a few each time it is switched off, and wheels that spin
   add some. Past that, fewer is said and no more made of it; where a fifth of the way is missing the counters were
   begun anew; where they have more than the cluster, that is said, with what to look at. The bounds are ours. Nobody is
   accused: a module may be replaced, and a cluster too.
6. **Grass, gravel and snow is no rough ground by itself.** The same mode is switched on for a winter road, and the
   page says so. What to look at under the car is said where mud, sand or rocks were driven through, and not for a
   mode somebody has only tried out, under ten kilometres of it, which is ours.
7. **What the counters do not know is said**: a driver who never turned the switch was counted on the road, wherever
   they went.
8. **"Not now" is not "nothing"** (`ADR-0063`): a refusal for the moment, a refusal for good, silence, half an answer
   and an answer that makes no sense are different things on the page, and none of them is a car that stayed on roads.
   Of a silent module it is said that a car without the switch has no such module.
9. **It is the fourth view of one page.** Where the car counts nothing of the kind the view is locked and says why. It
   is read when it is first opened, and again only on the person's key.
10. **The report before buying reads it without being asked**, as it does the crashes: whoever buys a car does not know
    that there is something to open first. It says what was driven, and what to look at or to ask about. The
    topic of the mileage counts the same numbers: a cluster that shows less than they come to is asked about.
11. **Erasing is not offered**, though SDD has it. Noughts are therefore no proof, and the page does not call them one.
12. **The live values are left as they are.** They are told by the list's seconds. If a car shows that the program is
    right, the time of these modes stands there ten times too large, and is mended then.
13. **It is recorded**: `prowlone.terrain-modes`, operation `TERRAIN_MODES`, with every request and answer, and with
    what the time was taken to be counted in. The history has it in a line, and the printed report every mode.
14. **ProwlOne DX's shell has three commands for it**: `terrain_modes_offer`, `start_terrain_modes_read` and
    `get_terrain_modes_state`. None of them takes a number or an address.
15. **The digital model is asked for its checks as it stands** (`ADR-0049`). Until its configuration had been read the
    core knew of it what it knows of any car of its year, and what is not known closes nothing: the page of the model
    offered of a Discovery 4 of 2014 a crash, and after its check the crashes were locked, for SDD has that record on
    cars of 2015 and later. The model is put on first now, and its checks, all of them and not this one alone, go by
    what it is equipped with. Of a real car nothing is taken for known that has not been read of it.

## Consequences

- It needs an edition of the data made since. With an older one the view is locked and says that the data are older
  than the program.
- The digital model was driven off the road (981), or has had its counters erased (980); every other model has gone on
  roads alone. One dressed for a sale counts what it has truly gone, and its cluster does not.
- ProwlOne has the reading in its core and does not show it.
- On seven more models the same numbers stand in the modules' lists and SDD has no program for them. They have no such
  view: that the modes are the same there nobody has said.
- No car has been asked. Whether these counters run from the day the car was made, on which the comparison with the
  mileage rests, and in what the time is counted, the first car will tell.
