# ADR-0053: From a complaint to its cause, by SDD's own rules

- Status: **Accepted, 2026-12-26**, on the owner's «Так, роби» to the drawn page «Пошук причини»,
  the second piece of work chosen from the map of SDD's functions (`CAPABILITY_MATRIX.md`).
  **Amended 2026-12-28** (`ADR-0056`): an advice leads to the checks this product makes, decision 10.
- Amends: `ADR-0049` (ProwlOne DX has one page more). Beside `ADR-0051`, whose procedures some of
  the advice opens and whose way of holding a condition against the car it shares.
- Scope: what the library holds of SDD's complaints and rules, how the core answers them, and how
  ProwlOne DX shows the answer. **Nothing is asked of a car**, so no safety class is touched.

## Context

A session of SDD begins with the person. They say what is wrong with the car, from one list for
every model; SDD sets that against the codes the car's modules hold and lays out what to look at,
the likeliest first: a part or a circuit, a bulletin, a function of the service menu, a self test.
It is the road SDD was built round, and this product had none of it: it read the codes and left the
person with them.

What the answer is made of is data, not a program: a list of complaints, and for every model-year
the maps of rules it goes by. A rule names complaints, codes, and conditions on the car, and gives
its advice a weight.

## Decision

1. **The library holds the rules the other way round**: for a programme, every advice with all the
   ways that lead to it, once for as many model-years as have them the same. The list of complaints
   is one record for all cars. They travel in the pieces of the library that exist already.
2. **A rule holds when each of its conditions does.** One that is false settles it. One nobody can
   answer - the car's configuration was not read, a part number was not asked - leaves it open, and
   an open advice is shown: the person is told of what may be, never kept from it.
3. **The order is SDD's**: three groups by the weight of the heaviest rule that leads to the advice,
   above 75, above 50, and the rest. The same advice stands once.
4. **A complaint is offered where a rule of this car answers it.** The page opens with those the
   car's own codes speak of; the whole list is a press away, and is searched in the words of the
   list or in a driver's: «не тягне», «горить чек». Choosing a complaint counts for the lines above
   it and under it in SDD's tree, as there. A system SDD names in several places of its tree heads
   the list once (2026-12-27).
5. **What is known of the car is used to the end.** Where the configuration and the list of cars
   leave a question open, the car's number answers it: the market, the side of the wheel, the
   gearbox, the year, the capacity of the engine. Nothing is guessed: what the number does not say
   stays open.
6. **An advice that hangs on the engine waits for it.** Its number is said, with the field to state
   the engine in, and the advice comes when it is stated.
7. **A code no advice came through is said itself**, at the end of the first group, so that every
   code that concerns the complaint has a row.
8. **What SDD does and this product does not is told in one line**, by its name, and is no row with
   a dead end: programming, tools of its own, a self test this car's modules do not have or this
   product does not run.
9. **A part is shown by its name and a document by its number.** How the part is tested, and what
   the bulletin says, is in the maker's online service and not in the data; the page says where.
10. **An advice leads to where it is seen or done in this product**: to the code among the faults,
    to the procedure step by step, to the module's own test. Leading there starts nothing, and a key
    with the name of this page leads back to it as it was left. That is so of every key inside a
    page that leads to another one (2026-12-27, the owner). **Since 2026-12-28** it leads to the
    checks of this product too: SDD's advice to find the misfiring cylinder opens «Пропуски
    запалювання», its advice to check the stop-start system opens «Стоп-старт», and its advice to see
    what the gearbox has learned opens «Коробка передач» (`ADR-0057`), on a car that has that check.
    Since 2026-12-29 its advice to look at the fuel trims opens «Паливна суміш» so (`ADR-0058`), and
    its advice on the wear of the older six-speed gearbox opens «Коробка передач» (`ADR-0057`, amended),
    and since 2026-12-30 so does its advice to see whether the gears of the nine-speed one engage;
    its advice to look at the level of the exhaust fluid and to drive for the catalyst opens «AdBlue»
    (`ADR-0059`).
    On any other car it stays among what is told in one line (decision 8).

## Where it differs from SDD, on purpose

- "Clear all codes" and "Read the codes again", which SDD lists among its advice, are left out: to
  clear the codes is to lose what the search goes by, and both have their keys on the page of faults.
- SDD shows an advice that a code alone leads to, whatever the complaint. Here it is shown with a
  complaint that the code concerns; without one it would stand on the page beside things it has
  nothing to do with.
- Where a rule asks which market's workshop SDD runs in, the answer is the ordinary one, unless the
  car's number says its country.

## Consequences

- The names are the product's own in Ukrainian, and in Russian where SDD has none; the English is
  SDD's. Like the procedures' words they are kept with the library and not in the public tree.
- An edition of the library made before this has no complaints in it, and the page says that the
  data has none. The first edition with them went up with 2.2.2 (2026-12-27).
- ProwlOne has the answers in its core and does not show them.
- A digital model with an ordinary car's faults draws them from the codes its model-year's rules
  go by, where the library has any. Codes drawn from the wording alone hardly ever met a rule, and
  the page had nothing to show on a digital model.
- The causes and the actions that belong to a single code are not part of this. They are a separate
  decision of the owner's, taken on 2026-12-27 for the causes: `ADR-0054`. An advice that ends with
  a code has them under it since.

## Amended 2027-01-01: one first line that is not SDD's (`ADR-0065`)

The complaint of an alarm that goes off for no reason is offered for every car whose module remembers what set it off,
whether SDD has advice for it there or not, and the first thing to look at is that memory. SDD's own advice, where it has any,
follows in its order. The line has no number of SDD's and says why it is there in words of ours. It is the only one.
