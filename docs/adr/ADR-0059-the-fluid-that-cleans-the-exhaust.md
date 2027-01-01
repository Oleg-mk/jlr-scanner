# ADR-0059: AdBlue: how much is in the tank, and the drive on which the engine tries its catalyst

- Status: **Accepted, 2026-12-29**, on the owner's «Так, будуємо» to the drawings of the page «AdBlue»
  in ProwlOne DX.
- Refines: `ADR-0022`, whose rules for reading on the move and for the pace of repeated reads hold
  here; `ADR-0055`, whose run and whose way of being recorded this check shares. Amends `ADR-0053`
  (an advice of SDD's leads here too) and `ADR-0049` (the digital model has two more troubles, and its
  page is the sixteenth). `ADR-0036` is not touched: nothing is written.
- Scope: how the core makes the two checks, what they take from the library, how the end of the drive
  is told, and where ProwlOne DX shows it. The safety class is `READ_ONLY`.

## Context

A diesel of 2015 and later cleans its exhaust with a fluid the filling stations call AdBlue. When it
runs low, or when the engine is not satisfied with what it does, the car warns first and then says in
how many kilometres it will not start any more. The person asks how much is to be poured in; and where
there is enough of it, why the warning does not go. SDD answers with two programs, both in the same 14
of its 55 service menus. One reads how high the fluid stands and says how many litres are missing. The
other is a drive: the engine tries its catalyst only on the road and only while that is warm enough and
holds enough ammonia, and the program shows the two numbers with their limits, second by second, until
the person sees the warning go out on the instruments.

## Decision

1. **Both are one page and one check.** Standing, it says how much is in the tank and how much may be
   added; and where the car warns though there is enough, it offers the drive. A person does not have to
   know that there are two programs, nor which of them is theirs.
2. **What is asked is what SDD asks**, of the engine's module alone: the height of the fluid and its
   warmth; and for the drive one answer that has the warmth of the catalyst, the ammonia it holds, the
   pressure of the fluid, whether the sensors of the exhaust are warm and whether ammonia is being taken
   in, and another that says whether the engine is in its usual way of running. Its fault codes are read
   beside them. One request at a time, no closer together than a live read. Nothing is written, no
   session is opened, no module unlocked.
3. **The litres are SDD's**: a table of 16 heights for each tank, and what a full one holds, from 9.1 to
   18.7 litres. The sensor is believed half a minute after the ignition was switched on. Up to half a
   litre short is full, and more than 0.3 over the brim is to be drained. The limits of the drive are
   SDD's too: 205 to 300 °C, and in each part of that how much ammonia is right.
4. **The end of the drive is told by the engine, and that is ours.** SDD has the person watch the
   instruments. By the standard's own request every engine tells whether each of its trials is complete,
   since its codes were cleared and in this drive; and its codes tell whether the warning is still in
   force. The drive is over when one of these that was open in its course has closed: what was closed
   before it began proves nothing. Where the engine tells none of them the page says so, and asks the
   person to look at the instruments as SDD does.
5. **After the trial the warning is looked for once more.** If it is gone the catalyst is in order. If it
   stays for half a minute, the page says that the cause remains and leads to the codes, and does not
   call the drive a success.
6. **A sensor that sees nothing is said to see nothing.** It reads nought in a tank that is all but empty
   and in one that is filled too far, and only the person knows whether it was just filled: the page asks,
   and says what to do in either case. Where the warmth reads nought too, the sensor is not connected.
7. **The codes come before the drive.** SDD's table of codes tells three kinds apart: a warning the drive
   is for, a tank that is low, and a fault of the system. With a fault in force neither the fluid nor the
   drive will help, and the page leads to the codes first.
8. **Whether the car has it is asked of the car.** The menus and the table of tanks go by the programme,
   the model-year and the engine, and in part by the configuration. An engine without the tank refuses the
   one request the check is about: the page says so then, and closes.
9. **Where a car may have either of two tanks** both are named. The smaller is gone by, for that one is
   not filled over its brim so; and with more in it than the smaller one holds it is the larger.
10. **What the driver is told is one thing at a time**, the first that is off in the order it can be put
    right in: start the engine, let it finish what it is doing, let the catalyst warm up, a little more
    gas or a little less, wait for the pressure and the sensors, go on just so. At what speed to begin,
    65 to 80 km/h, is from the maker's public bulletins for this warning, which also say that it goes out
    by itself after such a drive. The person who looks at the page is not the one who drives.
11. **The page runs the check while it is open, and leaving it ends it.** The drive begins only by a key.
    One repeated read goes on at a time, and the battery's voltage is not asked for meanwhile
    (`ADR-0055`, decision 7).
12. **It is recorded**: `prowlone.adblue-check`, operation `ADBLUE_CHECK`, with every number, its limits
    and every answer. The history says how it ended, and the printed report has the level, the drive and
    the codes. A check only broken off is not told, and takes nothing from the one before it.

## Consequences

- The check needs an edition of the data made since: with an older one the page is closed and says that
  the data are older than the program.
- SDD has the level, and not the drive, for the cars of two programmes sold in North America: the page
  shows the tank there, and leads by a warning to its code.
- The menu of the window has fifteen names over the digital model's. They stand closer in a laptop's
  window, 24 px each, and a sixteenth will not go in: `DX_LOOK.md`.
- ProwlOne has the check in its core and does not show it.
- No car has been asked yet: none of the testers has one with this tank. The digital model has two
  troubles for it, a warning that wants the drive (991) and a tank that is filled too far (992).
- What the engine refuses the standard "for now" is asked for again (`ADR-0056`, amended 2027-01-01).
