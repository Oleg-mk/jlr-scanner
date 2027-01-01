# ADR-0063: How the ignition stands, by the car's own word

- Status: **Accepted, 2027-01-01**, on the owner's «Так, виправляй» to the five faults that the first car
  ProwlOne DX was connected to had shown.
- Refines: `ADR-0049` (what the window of ProwlOne DX says of the car in hand). `ADR-0055` used the same number
  already, to tell an engine the system has stopped from one the key has.
- Scope: whom the car is asked through, when, and what is said of the answer. The safety class is `READ_ONLY`.

## Context

The window said "Ignition on" of every car that had answered anything. The first car it met stood at "Accessory", by
all signs: 28 of its 31 modules answered, and the engine's module kept to itself what it is asked for by the standard.
The snapshots that four of its modules had written down beside their codes held the word the car itself has for it,
`0xDD06`, and the one of the climate's module said `Accessory` of that very morning. SDD asks the person to switch the
ignition on and looks no further, but for its stop-start program, which reads this number of the engine's module.

## Decision

1. **The car is asked, and the window says what it was told**: on, only partly on, off; and a dash where nobody of this
   car tells it, or it has not been asked. That a module has answered proves no ignition.
2. **The number is `0xDD06`, and its meaning is SDD's catalogue's**: the lower five bits of its first byte, from
   `Key out` to a start in progress. Four is `Accessory`, six is `Running` with the engine at rest, from seven on the
   engine runs. The bits above them tell how sure the module is, and are not judged: on that car they did not go with
   the word.
3. **The engine's module is asked first, as SDD does**, and where it does not tell, the next of those the data have this
   number of: the body's, the restraints', the gearbox's, the climate's, the transfer box's. Whoever told it last is
   asked first the next time. One that says it has no such number is not asked again, and after two that say nothing
   nobody is: the car sleeps, or is not there.
4. **It waits for nobody.** It is one short request between two others, never over a link that has moved, and where
   something else is being read of the car the last word stands until the next asking.
5. **It is asked as the check begins, and then with the voltage, every five seconds, for as long as the ignition is
   on.** One that is off, or that nobody tells, is asked about for two minutes, as long as a car that says nothing is, and
   then left alone until the person has the car read again: a request wakes a sleeping car, and one kept awake all
   evening empties its battery.
6. **At "only partly on" the person is told what to do**, in the strip where a low battery and a silent line are told of:
   some modules may keep silent or refuse, so switch it fully on and check again. Nothing is closed for it: most of the
   car answers there.
7. **The digital model is asked the same way**; where its modules have no word for it, its ignition is as the person
   switched it.
8. **It is recorded** where the word is another than the one before: `prowlone.ignition`, operation `IGNITION`.

## Consequences

- On a car whose data have this number of no module, most of those of before 2010, the window says a dash where it
  said "on". That is what is known.
- ProwlOne has the core's part of it and no place on its screen: the workshop's look is not worked on.

## Validation

`FIXTURE_TESTED`. What the byte says was seen in the snapshots of one car, by four of its modules; no car has been asked
for it live yet.
