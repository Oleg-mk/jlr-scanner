# ADR-0055: Why the engine does not stop at the lights: SDD's stop-start check

- Status: **Accepted, 2026-12-27**, on the owner's «Так, будуємо» to the drawing of the page
  «Стоп-старт» in ProwlOne DX.
- Refines: `ADR-0022`, whose rules for reading on the move and for the pace of repeated reads hold
  here; `ADR-0050` and `ADR-0051`, by which SDD's knowledge travels with the library and its words
  are the product's own. `ADR-0036` is not touched: nothing is written.
- Scope: what the library holds of the check, how the core makes it, and where ProwlOne DX shows
  it. The safety class is `READ_ONLY`.

## Context

SDD's menu starts programs of its own, and eleven of them only read the car and explain it. The
product had none of the eleven. This is the first: a driver says that the engine no longer stops at
the lights, and most often nothing is broken - the battery is not charged enough, the engine is
burning the soot out of its filter, the climate control asks for the engine to run. A list of fault
codes does not answer that question, and a scanner has no other list.

SDD's program asks for two things: that everything the system waits for is in order while the car
stands, and then a short drive that shows whether the engine stops and starts by itself.

## Decision

1. **The check is SDD's own.** What is asked of the modules, the limits, the flags that keep the
   engine running, which of them a car has and in what order, the speed to pass, the seconds to
   wait: all of it is read from SDD's two tables and none of it is set here. The library keeps the
   conditions and the reasons once for all cars, and beside them, by programme and model-year, which
   of them a car has - 96 such lists for thirteen programmes of the model-years 2011 to 2017, each
   for an engine and a gearbox.
2. **A car is given its own list or is told why not.** Which list it is, is decided as SDD's menus
   are: by the engine and by the gearbox. What neither the car nor its configuration says is asked
   of the person. A car SDD has no such check for is told so. Data older than the check are told
   apart from that: of the car itself they say nothing.
3. **It reads and does nothing else.** `ReadDataByIdentifier` alone, one request at a time, no
   closer together than the live read allows itself; one identifier that answers for many flags is
   asked for once. While the car moves its speed and the engine's go every other time. An engine
   module that is silent for ten seconds ends the check, and so does half an hour.
4. **The steps follow the car.** SDD's program is led by keys: ready, I am driving, I have stopped.
   Here the drive leads: 16 km/h passed is step 3, the engine at rest is step 4. Nobody presses
   anything on the way, and the passenger holds the laptop.
5. **An engine that ran on is told by what kept it running at that moment.** SDD says then only
   that the codes are to be looked at. The flags are being read all the while, so what stood in the
   way while the car stood is known, and that is said, with what to do about it. Where the car named
   nothing the person is sent to the codes, as SDD sends them.
6. **The words are the product's own in three languages**, reviewed, and kept with the library and
   not in the public tree: the name of every condition, what each flag means to a driver, and what
   to do about it. Several flags of one system stand in one line. An advice belongs to a condition
   or to a flag and is said once, however many of them it is about.
7. **The page runs the check while it is open, and leaving it ends it**, as the live values do.
   While it runs the window does not read the battery's voltage: the starter's dip at the engine's
   own restart is what a cable out of the car looks like, and the core would end its link to the car
   (2026-12-22).
8. **It is recorded.** The session's file has the check with every answer that changed and when, the
   steps and the verdict (`prowlone.stop-start`, operation `STOP_START_CHECK`). The history and the
   printed report say how it ended and what was in the way; a check that was only stopped is not a
   result and is not told.

## Consequences

- An edition of the library made before this has no check, and the page says that the data are
  older. The first edition with it is on the server since 2026-12-28; the page comes with 2.2.4.
- ProwlOne has the check in its core and does not show it.
- A check that needs the car to be driven cannot be proved on a bench. The digital model drives a
  round of its own, so that a person can see the whole check with no car: 38 km/h, a stop, about
  nine seconds with the engine at rest. With a low battery its engine does not stop, and the page says
  why.
- Ten of SDD's eleven read-outs are still missing. What they share with this one - a table of what
  is asked, limits, words of their own - is not a common form yet: that is decided when the second
  is built. **It was, 2026-12-28** (`ADR-0056`): the two share how a run is begun, followed and
  ended, and nothing of SDD's tables. The count was of the menus' items and not of the programs read
  through: the misfire check was missing in it, and the diesel's air path runs calibrations.
  **2026-12-29**: nor is the power supply mode a read, it has the car's module run a routine; two of
  the names are one program, and a third is the camshaft's under a wrong name. Read through, the
  checks that only read are nine, and four of them are here.
