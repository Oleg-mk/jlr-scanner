# ADR-0064: What a module knows beyond its own list

- Status: **Accepted, 2027-01-01**, on the owner's «робимо до випуску» to the three drawings of it on «Поточні дані» in
  ProwlOne DX.
- Refines: `ADR-0061` (what a module may be read by on this car) and `ADR-0044` (SDD's general list behind the search).
  The limits and the pace of a live read (`ADR-0022`) do not change. `ADR-0036` is not touched: nothing is written.
- Scope: what a module is asked for beyond what SDD lists for the car, when, how an answer is judged and what is told of
  it. The safety class is `READ_ONLY`.

## Context

SDD draws live what its list has for the car and the module, and does not ask whether the module has more. The first
tester found that it may: the 36 counts of misfires that SDD lists for the engine of a Discovery 4, and for no F-Type,
came out of an F-Type's when another tool was brought to ask it for them (`ADR-0056`, "Read since").

Our live page could be asked for such numbers already, by the search in SDD's general list. But a person has to know the
word to search by, and nothing tells which of some thousands this module is likely to have. To ask a module for the whole
of that list was tried and dropped in November 2026: it took minutes, and a module has few of them.

SDD knows more than it says of one car. The same module stands in its lists of other cars, and most of what it is read by
there is the same.

## Decision

1. **A module is asked, at a person's press and once, for what SDD reads of the same module in other cars like this one
   and does not list for this one.** Nothing is asked of itself.
2. **The like of it are its kin: the same module in another car, where more than sixty of a hundred numbers of each of the
   two lists stand in the other.** Cars are told apart by their model year, their engine and its size, as far as the
   module's own list names them.
3. **A number is taken only where SDD tells of it in one way wherever it stands in that module**: one length of the answer,
   and every value in one place under one name. Of 3,889 numbers of 92 modules 3,611 are such.
4. **What the answer holds is the word of a car with the same engine, where one has the number, kin or not**, and
   otherwise of the nearest kin. The nearest kin of an eight may be a six, and would tell of six cylinders. A part the
   engine has not is not told of: the seventh cylinder of a six, the second bank of a four.
5. **An answer is told where it is exactly as long as SDD says.** One of another length is no answer to what was asked:
   what stands in it is not known. It is counted and kept in the session's file, and the page is silent of it.
6. **A refusal is an answer.** "Out of range" and its like say that the module has no such number; `0x22` and `0x21` say
   "not now", and then the page advises to ask again when the engine runs.
7. **Each number is asked once, for two seconds at most, and three silences in a row end it.** A live reading goes on
   meanwhile, in turn with it. A check that goes by the second takes the cable from both; what was answered stays.
8. **In ProwlOne DX it is the second half of the list on «Поточні дані»**: a switch «Перелік» and «Що ще знає блок?», then
   «Блок знає ще 74», with every answer and the value it gave, three and more of one thing under its name. What is ticked
   goes into the table as any other. What the list has under the same words is not told a second time. A module that has
   nothing more to be asked for says so, and is not asked.
9. **The page says what it is**: that the module answered, at what hour, and that the list for this car has none of it.
10. **The digital model answers something over half of it and refuses the rest**, so that a person can walk the way without
    a car. Which, is made up.
11. **It is recorded**: `prowlone.beyond-read`, operation `BEYOND_READ`, every question with its answer.
12. **ProwlOne gets the core's part and no place on its screen**: the workshop's look is not worked on.

## Consequences

- What each byte means is SDD's word for other cars. That it means the same here is likely, and is not proved by an answer
  of the right length: among the 36 values of that F-Type's engine one flag made no sense beside the rest.
- It needs an edition of the data made since. With an older one every module says that there is nothing more to ask.
- Of 1,881 lists, each of one module in cars of one year, engine and size, 1,329 have something more to be asked for: five
  numbers in the middle of them, eleven on average, 114 at the most. At the 126 ms an answer took on the first car they are
  asked within a quarter of a minute where they are the most, and within a second in the middle.
- What the cars answer stands in their sessions' files. That it goes into the data, so that the next owner of such a car
  has it in the list, is a step of its own and not decided.

## Validation

`FIXTURE_TESTED`. The rule was worked out a second way and compared, place by place. No car has been asked by our programs;
of fifteen such numbers that blocks of the first tester's F-Type had been asked in earlier sessions, for other reasons,
three were answered.
