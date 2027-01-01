# ADR-0050: the data by a code, one model at a time

- Status: **Accepted, 2026-12-26**, on the owner's word that the first tester of ProwlOne DX
  gets his data from the server at once, and his own proposal the same day: «дх … розуміє
  конфіг і бере лише потрібно бібліотеку для конкретної моделі авто а не грузить абсолютно
  всю бібліотеку».
- Amends: `ADR-0019` (the amendment of 2026-10-12, items 4 and 6), `ADR-0048` (decision 4: a
  third way a copy may lie) and `ADR-0049` (where ProwlOne DX's data come from).
- Scope: how ProwlOne DX is given its data. This is the first request either application
  makes of a network. Nothing about a car changes: no operation, no safety class, no word of
  an answer.

## Context

`ADR-0019` decided the service in October, one shared set of the data and a personal signed
card for each code, and left the application's side to a record of its own. Until today every
copy was cut, stamped, packed and sent by hand, 38 MB to a person, and had to be made again
with every edition and every month.

`ADR-0048` has laid the library out for it since: one file of pieces, each packed on its own
and named in the contents by its SHA-256, and a card that names the contents by theirs. A
piece can travel alone, and nothing about the signature has to change.

## Decision

1. **The window asks one address, of our own, by https, and no other.** The window carries
   bytes; the core judges them. No crate and no shell has a way to a network, and ProwlOne's
   window has none. The address stands in the build and in the window's security policy, and
   the asking is in one file (`cloud.ts`): `scripts/check-architecture.mjs` holds all four.
2. **What goes out is the code, the application's version and the hash of a part.** From the
   hash the service knows which model's part was asked for, and as any server it sees the
   network address it answers. No car's number, nothing read of a car, no session. The window
   says so on the page where the code is typed, before anything is asked.
3. **What comes back is the card, then the parts.** The card is that of `ADR-0019`, schema 2,
   signed with the service's own key. The contents, the overview, the global and the common
   pieces come with it, for every car needs them, and so do the models the code names. Any
   other model's piece is asked for when the car on the cable, or the person, has named the
   model, before its check. For one model it is 3.1 MB where the whole file is 38.
4. **The core takes only what the card and the contents name.** The card must be signed by a
   key it trusts and be within its dates, the contents must have the hash the card gives, and
   a part the hash the contents give. Each is written beside its place and moved into it, so
   that what broke off is not a part. The copy lies in the application's own folder on the
   computer: the card, the contents, and a folder of parts.
5. **A copy in parts opens as the whole file does** (`ADR-0048`, decision 4, amended). A part
   that has not come is not a fault of the copy: it is what the window asks for next.
6. **It works without the internet until its date**: thirty days, or the end of the code if
   that is sooner. At a start with the internet the card is asked for again in silence. A newer
   edition is gathered beside the one in use and opened as soon as it is whole, while no car and
   no model is in hand; where one is, at the next start; or at once where the service no longer
   has the older one's parts. (Amended 2026-12-27: it was once a day, and always the next start,
   so a computer that had asked already that day had the new pages of 2.2.2 empty till the day after.)
7. **A code is sixteen signs** of an alphabet of thirty-two without I, L, O and U, eighty bits
   made at random, read with small letters and spaces, and with the letters left out taken for
   the digits they look like. It opens the models named with it, or all of them, until its
   date. **The service keeps the hash of a code and not the code, and the card carries a short
   mark and not the code** (`ADR-0019`, item 4, amended): a session's file names its library's
   issue code, and the code would have gone out in it as a key does in a photograph.
8. **A refusal says what to do**: there is no such code; its time is over; the code opens these
   models and not this one; the server does not answer; the computer's date is wrong; the disk
   did not take it. What the computer has already keeps working through each of them.
9. **SDD's help screens are not served.** `ADR-0047` decided that ProwlOne DX speaks its own
   words, and it shows none of them. Since 2026-12-27 the possible causes of a code go with its
   model, as data and not as a screen (`ADR-0054`).
10. **Whether there is the internet is said beside the voltage** (the owner, the same day): a
    cloud ticked or struck through, with its word where there is room, and on it until when the
    data on this computer open. It is what the computer says of itself and whether our server
    answered when it was last asked; nothing is asked in order to know it. A sign and not a key:
    the data are renewed without being asked for, and a car is checked without the internet.
11. **A file still opens**, by the second key of the same page, for a copy already in
    somebody's hands. ProwlOne, the workshop, goes on with its file.

What this does not bring: an account, a sign-in, an update of the application, a count of who
uses what, or anything sent from a car. Each would be a decision of its own.

## Consequences

- A tester is sent a code in a letter. A new edition is one change on the service, and nobody
  is sent anything.
- A code handed on works for whoever holds it until it is withdrawn, and what a computer has
  received can be read there by other means: the card's signature says whose copy it is and
  that it is whole, and hides nothing. Accepted in October for the road ahead.
- What a code opens is the service's rule, not a check inside an open window: the piece of a
  model that is not opened is not given.
- The address is compiled in and is a name of our own, so the service can be moved without a
  new build. With the service gone, every copy goes on to the end of its month.
- The service itself, its codes and its key are not in this repository.

`IMPLEMENTED` / `FIXTURE_TESTED`: `diagnostic-session` (a library in parts; a copy taken part
by part; a card signed by the service's own code; a newer edition), the window (four tests of
its session, two of its page, those of `cloud.ts`), the service (five tests of its own). The
library whole and the same in parts, asked of all 58 cars of the list, say the same words over
1,896 modules. The built window took its data from the service run on the same computer: a
wrong code, a code for one model, another model refused, a start with the service off, a code
for every model. The same day the service was put on its address, and the window as it goes out
did the same there with a tester's code, a start with the internet off among it. No car yet.

## Amendment, 2026-12-31: the card says which edition it opens

The owner, of the report before buying (`ADR-0062`): «пропоную виключно про версію для користування цією функцією … але
тестерам дає доступ до всього функціоналу, згоден?», and «Так, будуємо». Until 2.2.7 the locks of Professional were shut
for everybody, a tester too, and the key beside them led to a table and no further. `ADR-0047` had said how an edition is
opened: by the server's permit.

- **The permit is the card** (item 3), and from schema 3 it has one line more, `edition=PROFESSIONAL` or `edition=FREE`,
  under the same signature. The service keeps the edition beside the code's hash; a code with none is Free. It lies on the
  computer with the data, so it works without the internet as long as they do.
- **The program says that it reads schema 3**, and that is all that is added to what goes out (item 2). One of 2.2.7 and
  before says nothing and is given a card of schema 2: it would refuse one it does not know. So the service goes first and
  the program after, and a tester who has not updated loses nothing.
- **A card that names no edition opens everything**: it was made for a tester or for the owner, as every one before this day
  was, by hand or by a code. A word the program does not know opens what is free.
- The window begins as the edition it was at its last start, and takes the card's word as soon as the card is read.
- **It is a lock and not a wall.** The program is open (`AGPL-3.0`), and whoever changes it can open what it shuts; what
  nobody has without a code is the data. Before anything is sold, what is sold has to be given by the service and not
  only opened by the window: decided together with the price and a lawyer's view, none of which is taken here.

`IMPLEMENTED` / `FIXTURE_TESTED`: `diagnostic-session` (a card with the edition is ours until the edition is changed; a stamp
of before opens everything), the service (six tests of its own), `cloud.ts` and the window. The service that answers testers
has not been changed yet: that goes with the next release.
