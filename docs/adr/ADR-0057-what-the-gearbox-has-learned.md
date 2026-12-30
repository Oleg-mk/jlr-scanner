# ADR-0057: What the gearbox has learned: SDD's check of its clutches, and the drive that teaches them

- Status: **Accepted, 2026-12-28**, on the owner's «Так, будуємо» to the drawing of the page
  «Коробка передач» in ProwlOne DX. Amended 2026-12-29: the older six-speed gearbox; and
  2026-12-30: whether every gear of the nine-speed one engages.
- Refines: `ADR-0022`, whose rules for reading on the move and for the pace of repeated reads hold
  here; `ADR-0055`, whose run and whose way of being recorded this check shares. Amends `ADR-0053`
  (an advice of SDD's leads here too) and `ADR-0049` (the digital model has two more troubles).
  `ADR-0036` is not touched: nothing is written.
- Scope: how the core makes the check, what it takes from the library, how the numbers are judged,
  how a clutch is taught, and where ProwlOne DX shows it. The safety class is `READ_ONLY`.

## Context

An automatic gearbox jerks, and the question is whether a clutch of it is worn. The gearbox's own
module knows: it corrects how long and how hard it fills each clutch, and keeps the corrections
with how many times it has made each. SDD has a program that reads them, the third of those that
only read: 22 of its 55 service menus have it, for the eight-speed gearbox (nine programmes) and
for the nine-speed one (four). It shows a table and one verdict. Where a clutch has learned too few
times it says so, and the drive that teaches them is another item of the menu, with a page for
each clutch.

## Decision

1. **What is asked is what SDD asks**, of the gearbox's module alone: the corrections of the
   filling time and of the filling pressure and how many times each was learned, the number of the
   car the module keeps, and the fault codes it keeps. While a clutch is taught: the gear, the
   engine's speed, the torque at the gearbox's input, the oil. One request at a time, no closer
   together than a live read. Nothing is written, no session is opened, no module unlocked.
2. **The limits are SDD's**: −30 to +100 ms for the time, and for the pressure −400 to +400 mbar on
   the eight-speed gearbox. On the nine-speed one SDD shows the pressure and has no limit for it,
   and the page says so. What was learned fewer than three times is not judged.
3. **The order of the words is SDD's too.** A module with another car's number comes first: its
   numbers may be those of another gearbox. Then the time, and after it the pressure: whether every
   clutch has learned often enough, and whether it is within the limits.
4. **Four things are ours.** The drive belongs to the same check: the page says at every moment what
   the driver is to do, in one box, and what has still to learn is seen in the same table. A clutch
   that is slow to learn is noticed by the clock, and the drive goes on to the other gear SDD has for
   it. After the drive every number is read again before the word on the gearbox. And what the module
   does not tell is said to be untold: there is no verdict then.
5. **What to do is said in an order a person can go by.** With codes in the module: those first.
   Without: keep the report for a specialist, reset what was learned, teach it again; past the limit
   again, a specialist. For the eight-speed gearbox SDD sends its reader to the dealer's engineer at
   once. The page resets nothing: it leads to «Тести та сервіс».
6. **What a long filling time comes of is not SDD's word.** That it is wear or lost pressure stands
   in the trade press on these gearboxes. The page says it of a time above its upper limit, and of
   nothing else.
7. **The page runs the check while it is open, and leaving it ends it.** Where nothing has to be
   taught it ends by itself. One repeated read goes on at a time: the live values, the stop-start
   check, the misfires or this one. The battery's voltage is not asked for meanwhile (`ADR-0055`,
   decision 7). For the drive two people are in the car, the passenger with the laptop.
8. **It is recorded**: `prowlone.gearbox-check`, operation `GEARBOX_CHECK`, with every answer that
   changed and when. The history says how it ended; the printed report has the numbers of every
   clutch, for the one who is to judge of the gearbox by it. A check only broken off is not told,
   and takes nothing from the one before it.
9. **Which cars have it is decided as SDD's menus decide**: by the programme, the model-year and
   what the menu asks of the car, an automatic gearbox or a powertrain that is no hybrid. The
   library keeps the two kinds of gearbox once and names the kind for each of the 22 model-years.
   A car without the check has the page closed, and the page says so; so do data older than the
   check, and a gearbox's module that kept silent when the car was checked, each in its own words.

## Consequences

- The check needs an edition of the data made since: with an older one the page is closed and says
  that the data are older than the program.
- The older six-speed gearboxes have no such check in SDD. Their learned values can be reset
  (`ADR-0036`) and are not shown. **2026-12-29**: SDD has a check of their own for them, and it is
  here since: the amendment below.
- ProwlOne has the check in its core and does not show it.
- No car has been asked yet: no session of the testers holds these identifiers. The digital model
  has two scenarios for it: a clutch past its limit (996), and a gearbox that is still learning and
  is driven until it has (995).

## Amendment, 2026-12-29: the older six-speed gearbox, and the wear of one of its bushes

The owner, to the proposal of it: «мені здається це повинна бути не окрема сторінка а логічний
розвиток існуючої»; and to the drawing: «Так, будуємо».

SDD has one more check of an automatic gearbox that only reads, in 11 more of its 55 service menus,
those of the older six-speed gearbox. The oil of its clutch E comes through a bush, and the bush
wears: the pressure falls, and the gearbox's module corrects it more and more. SDD reads that
correction. Under 450 it calls the gearbox satisfactory; from 450 on it says to replace it. Before
the module has learned anything it asks for a drive, which is another item of the menu; and where
the module does not give the numbers, for its software to be updated.

10. **It stands on the same page.** The page is about the gearbox of the car in hand and shows what
    SDD has for that gearbox. One run, one record and one place in the history serve all three
    kinds. The newer two are asked, judged and drawn as before.
11. **What is asked** is the corrections of the pressure and how many times each was learned, the
    fault codes and the number of the car; while a clutch is taught, the gear, the torque and the
    oil too. This gearbox's module has no correction of the time, and it does not tell the engine's
    speed: that one number is asked of the engine's module, in the same turn and by the same rules.
    Where the library cannot ask it, or it keeps silent, the check goes on without it.
12. **One clutch is judged, by SDD's one limit.** The others have none in SDD: they stand beside it
    with their numbers and without a mark. A pressure past the limit is said at once, whatever the
    others have still to learn, for nothing they learn takes the wear away. That a gearbox is in
    order is said only when all five have learned.
13. **Three learnings are asked for, where SDD is content with one.** Its own drive for this gearbox
    ends at three, and a number learned once may be a chance. Ours.
14. **The drive is SDD's**: the shifts up from first to fourth, the pedal let go from fifth to
    fourth, and a stop with the brake held for ten seconds, each at SDD's oil temperature and, where
    it differs by the engine, SDD's torque. Two of the eleven menus, both of Jaguars before 2010,
    have the check and not the drive: there the page says that the gearbox learns by itself on the
    road and is to be asked again. Four more menus have the drive and not the check: there the page
    stays closed, for it has nothing to judge by.
15. **What the wear means is the maker's word.** That the gearbox is then replaced whole, and which
    fault codes come of the same wear, P0729 to P0735, P0783 and P2702 to P2704, stand in the
    maker's bulletins of April 2015 (LTB00514NAS1, JTB00305NAS1). A code of these in the module is
    named beside the result. Not to reset the learned values is our advice: the number goes, and
    the wear stays.
16. **An engine of another gearbox is left out.** One of the eleven menus serves a diesel with the
    eight-speed gearbox as well. SDD offers the check for it all the same; its drive for that engine
    is the eight-speed one's, and the page stays closed.
17. **A round of the drive that would teach nothing more is ended.** This is of every gearbox taught
    by its shifts, the eight-speed one too. After the roll the page sent the driver up again from the
    gear the car had rolled to, and a clutch that a lower shift teaches never got its turn: who did
    only what the page said went round without an end. The page now says to stop and begin again as
    long as a lower shift has still to teach. The fault is in 2.2.4. By a test that failed before.
18. **The data keep it apart from the newer two**, in records of its own, so that the programs that
    are out already read the next edition as they read this one. SDD's advice to look at this wear,
    met on the way from a complaint, opens the page (`ADR-0053`). The two troubles of the digital
    model, a worn clutch and a gearbox that is still learning, are there for this gearbox too.

It needs an edition of the data made since, as the check itself did. No car has been asked.

## Amendment, 2026-12-30: whether every gear of the nine-speed gearbox engages and stays in

The owner: «потім 9 ступенева кпп»; and to the drawing: «Так, будуємо».

SDD has a second check of the nine-speed gearbox that only reads, in seven of its 55 service menus,
the seven that have the check of what its clutches have learned. Standing, with the engine running
and the brake held, the lever goes to P, N and R; then the car is driven in the gearbox's S mode
through the first five gears by the paddles, at 1,000 to 3,000 revs. Each of the eight has to stay
in for ten seconds without a break, with the oil warm all the while. At its end SDD says that the
gearbox works, or that not every condition was met.

19. **It is the other view of the same page.** Where the car has it, two keys stand in the head of
    the panel, the clutches and the gears, and between them nothing of the page's frame moves. Each
    view makes its own check while it is open, and to go to the other ends it (decision 7). After a
    good first check, where nothing was found and the gearbox jerks still, the page leads on to the
    second and has a way back.
20. **What is asked is what SDD asks**: of the gearbox's module the gear it asks its clutches for,
    the gear that is in and the warmth of the oil; of the engine's module the revs; of the lever's
    module the mode. Besides these the fault codes of the first two. One request at a time, no closer
    together than a live read; no session is opened, no module unlocked, and nothing is written. The
    person moves the lever and drives, and the gearbox shifts by itself and by nothing of ours.
21. **What counts is SDD's**: the gear asked for is the one that is in, for ten seconds without a
    break, and the oil, the mode and the revs are right. A break begins the ten anew.
22. **Four things are ours.** A gear that is asked for five seconds in vain is said not to engage,
    with how long and what stayed in, where SDD says at the end that something was not met; after ten
    in vain it is not waited for, so the check ends by itself. The page says at every moment what the
    driver is to do. The engine's being off is told. And what a module does not tell is gone without
    and said to be untold; where the gears themselves are not told there is no result.
23. **Which clutch engages a gear is not SDD's word.** It is the public table of this gearbox
    ([ZF 9HP transmission](https://en.wikipedia.org/wiki/ZF_9HP_transmission)), and it agrees with the
    gears in which SDD's own drive teaches each clutch. It stands beside every gear. Of several that
    do not engage the clutch they share is named, and where they share none nothing is guessed.
24. **The oil goes by the degrees.** SDD's program sets 50 and 110 against the number as the module
    sends it, while its own description of that number takes 40 degrees off it. The words in its
    window say 50 to 110 °C, and so does the drive that teaches the clutches; so does this page. A
    car will show which of the two is meant.
25. **That the gears are well is said only of all eight.** Ended before, the check says how many of
    them were gone through. Codes in the gearbox's module come before a good word on it, as before.
26. **It is recorded**: `prowlone.gears-check`, operation `GEARS_CHECK`, with every change of the
    gear and when. The history has a line of its own for it beside the clutches', and the printed
    report every gear with its clutches and its seconds.
27. **The data keep it in records of their own**, so that the programs that are out read the next
    edition as they read this one. The digital model has one trouble for it, a gearbox whose fourth
    gear does not engage (990). SDD's advice to make this check, met on the way from a complaint,
    opens the page (`ADR-0053`).

It needs an edition of the data made since, as the check itself did. No car has been asked.
