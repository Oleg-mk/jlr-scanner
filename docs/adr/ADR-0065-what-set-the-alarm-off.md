# ADR-0065: What set the alarm off

- Status: **Accepted, 2027-01-01**, on the owner's «Так, будуємо» to the drawings of the view
  «Сигналізація» in ProwlOne DX.
- Refines: `ADR-0060`, whose page gets a third view and, with it, another name: «Пам'ять авто». Amends
  `ADR-0053` (one complaint has a first line of ours), `ADR-0061` (one value may be watched without a code)
  and `ADR-0049` (the digital model has two more troubles). `ADR-0036` is not touched: nothing is written.
- Scope: what is asked of the body's module, how its memory is understood and what is not claimed of it, and
  where ProwlOne DX shows it. The safety class is `READ_ONLY`.

## Context

An alarm that goes off at night leaves its owner guessing: a tester's did so for a whole night, and nothing among the
car's fault codes said why. The module of the car's body remembers the last eight times: what it was and when.
SDD has an item that reads them in 43 of its 55 service menus and shows them as a row of values one after
another; in its live data they are 56 numbers. None of its rules sends anybody there: for the complaint itself
it advises other things, or nothing at all.

## Decision

1. **What is asked is what SDD asks**, of one module: its fault codes, and one `ReadDataByIdentifier` for the
   whole memory. No session is opened, nothing is unlocked, nothing is written. What brought no answer is
   asked for once more.
2. **Three ways of it are taken**, those that are an ordinary request: 33 of the 43 menus. Two are of the
   body's module and of the fuse box's with the same eight times, the third is the second one's older number.
   Where a model-year has two and nothing says which is this car's, the second is tried once the module has
   refused the first. The ten older menus have programs of their own for it, which have not been read, and
   their cars have no such view.
3. **Which byte means what is SDD's**, and so is the meaning of each cause, twenty of them. A cause without a
   meaning is shown by its number, with a request to send us the file: it is not guessed at. This is
   `SOURCE_BACKED`, and not confirmed on a car.
4. **The time is the car's own clock's**, and the page says so. One of the ways keeps the hour without the day,
   and where that car's clock is set to twelve hours it does not say which half of the day it was; both are
   said. A day that is none, or that is older than any car with such a memory, is left out, and so is how
   long it all took where the newest of them does not come out as the latest.
5. **The page names a thing to look at, and no culprit.** A door goes with its lock, and all of the tailgate is
   one. What is said of it is what the module took for so: "the module took it that the bonnet was open". Where
   nothing stands out, that is said. The doors are cleared of it only where none of them is in the memory.
6. **"Not now" is not "nothing"** (`ADR-0063`): a refusal for the moment, a refusal for good, silence and an
   answer of another length are four different things on the page, and none of them is an empty memory. An
   empty memory has its own words: it is empty too after it was erased or the module replaced.
7. **The switch behind a cause can be tried by hand.** Where the module shows that switch live, a key leads from
   the page to that one value: open it and shut it, and see whether it changes both times. SDD has the same
   values in its list and does not join the two.
8. **The complaint has a first line of ours.** In «Пошук причини» the complaint of an alarm that goes off for no
   reason is offered whether SDD has advice for it or not, and the first thing to look at is this view. The line
   carries no number of SDD's, because it is not SDD's. The search finds the complaint by what a driver says of it,
   that the alarm howls at night, for SDD calls it "false trigger".
9. **It is the third view of one page.** The mileage, the crashes and the alarm are what a car remembers of its
   past, and the menu of the window has no room for another page. The page is named for all three. Where the
   car has no such memory the view is locked and says why. It is read when it is first opened, and again only on
   the person's key.
10. **Erasing it is not offered.** SDD asks for a key of the module for that, and security stays outside this
    product.
11. **It is recorded**: `prowlone.alarm-memory`, operation `ALARM_MEMORY`, with every request and answer. The
    history says in a line what it told, and the printed report has every time of it.

## Consequences

- It needs an edition of the data made since: with an older one the view is locked and says that the data are
  older than the program.
- The digital model has two troubles for it: a night of alarms (984) and two weeks of a bonnet's switch (983). Of
  any other model it says that its alarm was not set off.
- The three things of the page are asked for by one piece of the window's code, and so is the car's past for the
  report before buying.
- ProwlOne has the reading in its core and does not show it.
- No car has been asked yet. Whether the newest is at the top, as SDD says, and whether the module answers with
  the alarm armed or only with the ignition on, the first car will tell.
