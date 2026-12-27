# ADR-0051: SDD's service procedures, whole, to be read

- Status: **Accepted, 2026-12-26**, on the owner's «Так, роби», after he had seen the page
  drawn with two procedures of an F-Type.
- Amends: `ADR-0049` (the page «Тести та сервіс» has a second list). Follows `ADR-0036`: a
  reset that is a step of a larger procedure is not run by itself; now the procedure is there
  to be seen.
- Scope: what the library keeps of SDD's service menu, and how ProwlOne DX shows it. **Nothing
  is run.** No operation, no safety class, no request and no rule of the guard on what may be
  sent changes.

## Context

An item of SDD's service menu is one of three things. Of 53 model-years with such a menu, 47%
of the service items stand whole in SDD's data: a list of jobs with branches, each a screen, a
state of the car to ask for, a routine of a module, a clear of its codes. 43% start a program
of SDD's own, and its steps are not in the data. The rest is software and configuration.

Until now the library held of all that the single routines, and the product said of 380 resets
that each was a step of a larger procedure, without being able to say which.

## Decision

1. **A procedure is told whole or not at all.** An item that starts a program of SDD's own,
   does work that no told step speaks of, or holds a sentence nobody has reviewed is left out,
   and the export names it. Keys, the unlocking of a module, and the fitting of new modules are
   left out by their names.
2. **The library keeps what a person reads, not what SDD runs.** A record has the steps in
   their order: who does each — the person, a module, the program — in what words, how long at
   the longest, the least voltage, whether the module is unlocked for it first. A routine's
   number stands in it so that the list of resets can point at the procedure. There is no
   request in it, no level of access and nothing of how a module is unlocked, so a record
   cannot be sent.
3. **The words travel with the data.** English and Russian are SDD's own, put otherwise only
   where they speak of SDD's window and not of the car, where SDD has no Russian, and where its
   screen and its data contradict each other. The Ukrainian is the product's, written sentence
   by sentence. They are kept with the library, come to the window with it, and none of them
   stands in this tree.
4. **Which procedures are the car's is decided as for its resets**, by the conditions SDD's
   menu names. One the car fails is not listed. One the engine decides, while the engine is not
   stated, is counted, and the list asks for the engine. One the configuration decides, while
   it has not been read, is listed, and the page says that some may be for equipment the car
   does not have. Several of one name are told apart by a number, and why is said.
5. **The list stands by the car's systems, in SDD's order**, and beside it the chosen procedure
   from its first step to its last: what it is for, the numbered steps, each with who does it,
   the ways on from a question, what to do where it did not go well. The number of the last
   step is the number the list gives. In a window of 1600 points and more this list and the one
   of self tests and resets stand in the same half, with the same columns, so that the switch
   between them moves nothing; on a laptop the self tests keep their three quarters, for their
   rows would break there, and the switch stands at the left of either (2026-12-27).
6. **What needs protected access is shown too, and says so**: which steps, and that ProwlOne DX
   does not open it. More than half of the procedures have such a step, and their order and
   conditions are worth knowing where the work is done with another tool.
7. **A reset that is not run leads to its procedure**, and in the section after maintenance a
   whole procedure stands where the car's modules have no reset of their own.
8. **A released build is not disturbed.** The records are a claim it does not know, so it takes
   the edition from the server and passes them by. A later step of a kind the program does not
   know drops its one procedure, never a part of it.

## Consequences

- To run one is a decision of its own, with its own amendment to `ADR-0036`, once a routine has
  answered on a car. The page says that running is planned.
- SDD's own programs — bleeding the brakes among them — are not on the page.
- The core has the list for both applications; ProwlOne's window does not show it.
- 45 modules that the data had only by their letters have names in both applications.
- `FIXTURE_TESTED`. Nothing here is asked of a car: what a car can show is whether the list is
  the right one for it.
