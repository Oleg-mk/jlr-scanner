# ADR-0054: What may be wrong where a module keeps a code

- Status: **Accepted, 2026-12-27**, on the owner's «Так, беремося» to the proposal to show the
  possible causes of every fault code in ProwlOne DX. **Amended 2026-12-28** (`ADR-0056`): the
  causes are those of the car's own engine, decision 3. **Amended 2026-12-29:** a code that SDD sends
  to another one's causes has them, decision 5.
- Refines: `ADR-0047`, decision 5, by which ProwlOne DX speaks its own words and not SDD's help
  screens, and `ADR-0050`, item 9, by which those screens are not served. Both hold: it is the
  causes alone that are taken, as data, and said in the product's own words. `ADR-0034` stays as it
  is, and so do ProwlOne's help screens. This is what `ADR-0053` left for a separate decision.
- Scope: what the library holds of the causes, which list a car is given, and where ProwlOne DX
  shows it. **Nothing is asked of a car**, so no safety class is touched.

## Context

The page «Пошук причини» follows a complaint to what is to be checked, and 43 answers of SDD's
hundred end there with a code and nothing else. What to make of such a code SDD says on the code's
own help screen: what may be wrong, and what to do. ProwlOne shows that screen whole, in English or
Russian. ProwlOne DX, which the testers use, had a description of the code and no more.

A screen's two halves are not worth the same. The causes are short: a wire broken, a sensor that
has failed, the wrong part fitted. The actions are nearly twice as long and mostly say the causes
over again: check that same circuit by the wiring diagram, replace the part, clear the code.

## Decision

1. **The causes are taken, and not the actions.** Nor the conditions under which a module sets the
   code, which stay with ProwlOne.
2. **A list belongs to a programme, a model-year, a module, a code and its failure type**, as in
   SDD. The library holds one record for each programme, model-year and module: every line said
   once, and for every code the lines under it in SDD's order. They travel in the pieces of the
   library that exist already.
3. **A car is given its own list or none.** The failure type's own list goes before the one of the
   code whatever its type, and the name the module has in this product before the second one SDD
   knows it by. Where the model-years the car may be of have different lists, none is given.
   **Amended 2026-12-28:** where SDD has a screen for each of two engines of a model-year, each
   engine is given its own. Until then both lists were given as one, and this decision said that the
   data does not tell which engine a screen is of. It does: beside every screen stand the conditions
   it is for, and SDD's own list of cars answers them. The import makes that choice for each car of
   the list and writes the engine into the record:
   - a condition met is a point, one that fails puts the screen out, one the list does not speak of
     counts for nothing; the most points win, first for whose code it is and then for the screen;
   - a screen whose own name says the engine is that engine's;
   - among equals the first that says anything is taken, and where equals differ by something no car
     of the list says of itself, none is given.
4. **The words are the product's own in Ukrainian, and SDD's in English and Russian**, as with the
   procedures and the complaints. They are kept with the library and not in the public tree.
   A wording a person finds clumsy is mended when it is met in use, and not by a reading of all of
   them; it goes out with the next edition of the data, which needs no new build.
5. **A line that is no cause is left out in every language**: a step of the repair that strayed into
   the list, the name of a text in place of the text, "no help available". Two lines that say the
   same are said once. **Amended 2026-12-29:** a line that names a code in place of a cause, "refer
   to P0300-00 possible sources", has that code's own causes in its stead. SDD writes so under the
   misfire of each single cylinder of the petrol Land Rovers of before 2010, and of the V6 of the year
   after: 77 lists of nine engines, whose reader had been sent to a code the car may not have.
6. **They are shown in two places.** In the details of a code, under «Можливі причини», the whole
   list; and in «Пошук причини», under an advice that ends with a code, four lines at the most, with
   the number of those left and the key to the code's details.
7. **A code without a list says nothing of it.** No empty heading, and no word that there are no
   causes: that the data is silent is not something known of the car.

## Consequences

- An edition of the library made before this has no causes, and the window shows a code as it did.
  The first edition with them went up with 2.2.2 (2026-12-27).
- ProwlOne has the lists in its core and does not show them: it has the screens they come from.
  ProwlOne DX's shell offers one command more, `fault_causes`: a car and its codes in, their lists
  out, by the library alone.
- Most codes of the model-years after 2013 have no list, for SDD's own data has none: it fetches
  their help from the maker's service.
- The help screens and the causes are read from the same documents by one choice of the screen a car
  is given, so that the two applications cannot tell a person of two different screens.
- **2026-12-28.** Counted over every car of SDD's list, with every code: of the 266,561 lists a car
  could be given until now 202,679 were its own. In place of 5,071 SDD gives that engine another
  one, and for 58,811 there is none now: SDD has none for that engine, but for 93 where its choice
  hangs on what nobody says of the car. So one in four was not for the car's engine, nearly all of
  them of the engine's own module. 3,535 lists come where there was none. The edition of the
  data with this went up on the server the same day, before any new build: the windows of 2.2.2 and
  2.2.3 give the right lists from it as they are.
