# ADR-0048: the library as one file in pieces - read by the car, served by the same pieces

- Status: **Accepted, 2026-12-09**, on the owner's word: «приймаю і робимо»,
  after the design and its numbers were put to him the same day; reading by
  the car on his «робимо» the same evening. All six decisions are built; the
  file is not yet issued to anyone.
- Amends: `ADR-0040` (the library read one manifest at a time) - the folder
  stays readable; `ADR-0019` is unchanged: the card is the same, and a file
  is named in it by the SHA-256 of its contents.
- Scope: how the library is stored, issued, loaded and, for ProwlOne DX,
  served (`ADR-0047`). Nothing it holds changes, and nothing it answers.

## Context

Measured on the owner's copy (2026-12-05 and 2026-12-09): 35 MB on disk in
thirteen files, 846 MB as JSON, 536,108 records. The application read all of
it: 46 s on a performance core, 97 s on an efficiency core, memory at 4.2 GB
for a moment and 2.3 GB after; hence the separate 32-bit build and the copies
cut by hand (`ADR-0040`). SDD's fault-code help is 502 MB of the 846 and is
tied to no programme, which is why a copy cut to programmes stayed large.
For one car - its programme, its model year, its 37 to 59 module families,
one language - the library holds 23 to 37 MB without the help (1.1 to 1.7 MB
packed) and about 130 MB of help (about 6 MB packed). ProwlOne DX is to
receive one car's part from the owner's server (`ADR-0047`, decision 5).

Two fifths of the 46 s was one line: every manifest copied the whole source
registry so that a refused manifest could drop the copy.

## Decision

1. **The registry is not copied.** A manifest's source goes into the
   registry first and comes out again if the manifest is refused; nothing a
   refused manifest brought stays.
2. **One file, a table of contents, pieces packed each on its own**
   (`library.prowlone`): `global` (the VIN tables), `common` (what is tied to
   no programme), one piece per programme (a record naming two programmes is
   in both), and SDD's fault-code help screens per language and per code -
   the codes whose first two hex digits are the same - because the Russian
   help names no module. A piece is a bundle as the exporter writes one. The
   contents name each piece's place, what it covers and the SHA-256 of its
   packed bytes.
3. **The card names the file by the SHA-256 of its contents.** A piece is
   checked against the contents before anything of it is read in. The card is
   the one of `ADR-0019`, schema 2: the file is listed as a bundle is.
4. **A folder holding a library file is loaded from it.** A folder of
   bundles loads as before, whole, so the copies in testers' hands keep
   working; a copy is issued as a file from the next re-issue on, and then
   every tester's copy is re-issued once.
5. **The application reads by the car.** At load, the overview, the global
   and the common pieces. The overview is worked out by the packer from the
   whole library and stands in for what only every programme together gives:
   the model choice, the module names, and the codes' wording, which a folder
   takes from whichever programme names a code. The car's programme piece is
   read when the car is described - a survey, a VIN decoded, any operation on
   the car - and a code's help pieces when the code is shown; the help is
   indexed as the store's help is, and not put in the store. A piece read at
   load that is not the contents' own leaves nothing of the file loaded; a
   later one is left out and said. The server holds the same pieces as files
   and hands a car's pieces out (`ADR-0047`).
6. **Our own container, not a database.** The same pieces serve the
   application from disk and ProwlOne DX from the server, and the knowledge
   layer keeps no database (the architecture guard).

## Consequences

- Measured on the owner's copy, release builds in one container, a folder
  and a file each in a process of its own: the folder loads in 16 s and holds
  3.97 GB (44 to 45 s before decision 1); the file loads in 0.7 s and holds
  227 MB; after the survey of an L319 of MY10, 362 MB; after describing 780 of
  its codes with their help, 458 MB (an X250 of 2008: 405 and 477 MB). What
  the survey and the 780 descriptions say is the same, byte for byte, as from
  the folder (the SHA-256 of all of it compared), for both cars.
- On that copy the file has 74 pieces in 38 MB: the overview (0.26 MB), the
  global piece (0.03 MB), the common one (1.6 MB), 39 programmes (19.8 MB),
  16 help pieces in English (8.3 MB) and 16 in Russian (7.9 MB).
- The 32-bit build and the copies cut by hand are needed for a folder only;
  a tester with a small machine is issued a file.
- `pack_library` makes the file from an export and needs the memory of a
  whole load to work out the overview; `stamp_library` issues it with a card;
  `library_memory` measures a library phase by phase.

## Amendment, 2026-12-16: a code's help is read when the code is opened

From the first tester's session of 2026-12-15, the first on a library in one
file (1.2.19). His check of 39 modules took 310 s, of which 89 s were the
adapter's and the car's. Of the rest 81 s went in one place: the first module
that had a fault code. Two causes, both in decisions 2 and 5:

- The packer filed the help by a code's first byte where the code is written
  as a number (`DTC-0x1A2B`). SDD's bundle writes nearly all of them as the
  standard does (`DTC-U0241`), and 3,613 manifests of the 3,719, 146 MB of
  JSON, went into the one piece kept for what is no code.
- The first code shown had its piece read whole, under the session's lock, and
  every screen in it kept. On the owner's computer that is 1.2 s; on a laptop
  of 4 GB it was the 81.

Two more silences, 35 s at a later module with two codes and 27 s at one with
none, have no proved cause. All of the help was in memory by then, and a
computer short of it is the likelier place.

**Decision 2, amended.** The help pieces go by how the code begins: `U02` for
`U0241`, and the first byte for a code written as a number. The same three
programmes packed anew make 121 pieces instead of 22, in 11.0 MB instead of
10.9.

**Decision 5, amended.** Saying what a code is reads nothing. The code says
that its help is unread, and the help is read when a person opens it: only the
manifests that name the code, with nothing of the session held, and kept by
code. A check never waits for it. A file packed before is read the same way
from its one large piece, so no copy has to be issued again.

Measured on the owner's computer, release builds. A code said in a check:
0.4 ms for the first and 5 to 12 microseconds after it, where the first took
1.2 s. A code's help opened: 0.9 s from the tester's file, 3 to 57 ms from the
same library packed anew. What is said is the same: 47,795 answers asked the
old way and the new of the tester's own file, over 121 codes, 79 modules and
five failure types, none different; and the nine codes his car gave, from both
files. How long his laptop takes to open one is not known.

With it, the programmes' codes are read in capitals. Two of SDD's files write
one car's in small letters, `x152`, and the list of models offered that car
twice. The exporter writes them in capitals from now on.

`IMPLEMENTED` / `FIXTURE_TESTED`.

## Amendment, 2026-12-20: a library is opened in the archive it was sent in

The owner could not open his own copy in 1.2.26. It lay on his desktop as it is
sent to everyone, packed, and the application asked for a folder in a window
that shows folders only. Every tester meets the same with every new copy.

**Decision 4, amended.** What is chosen is a file: the archive as it came, or
the library's own file with its card beside it. It is opened at once, without a
second key. A folder still opens by its path, as the one an earlier version
remembered does.

- Nothing is unpacked to the disk. A copy stays where the person put it and
  there is no second one (`ADR-0019`). A packed file cannot be read from the
  middle, so the library's file is unpacked into memory once, 38 MB for the
  whole of what is issued, and read there by the piece as it is from the disk.
- The card is asked the same: it lies beside the library's file in the archive,
  is signed, has not expired, and names the file by its contents.
- An archive that is cut short, changed, under a password, with two libraries,
  with an older copy or with none says which of these it is, in the window's
  language; so does a place where the archive no longer is, for it is read from
  there at every start.
- The reader of the archive is our own, over the inflate the product already
  has: two files in a known layout are not worth a new dependency.

In the built window, on the owner's copy of 36 MB: under a second from the
choice to the library open, and as soon by itself at the next start; the same
car answers with the same modules as from the folder.

`IMPLEMENTED` / `FIXTURE_TESTED`.

## Amendment, 2026-12-21: only the car in hand stays in

A car's piece, once read, stayed until the window closed. In ProwlOne DX,
measured on the digital model: 417 MB with one car, each further model 75 to
175 MB more, 1,330 MB after ten and 1.8 GB after all 54 of the list. A
workshop that meets many cars in a day without closing the window would carry
them all, and a weak or 32-bit computer could run out of memory.

**Decision 5, amended** (the owner, «Так, лише поточне»). When a car is
described for a session - a survey - the pieces other programmes brought are
let go: the store is made again from the built-in data and the global and
common pieces, and the car's own piece is read into it. Between two surveys a
piece is still read in when something asks for it, a VIN decoded for one, and
goes at the next survey. A folder's library has everything in and lets nothing
go.

Measured the same way: 407 to 501 MB through eleven models in turn, and 506 MB
after all 54 cars of the list, where it had been 1,777 MB; the live page gave
the same answers on every car as before the change. A car described again costs
what its first description did, about 2 s on this computer, a quarter of a
second of it the base read again. The library after the change is what a fresh
opening with that car alone gives, which a test holds.

`IMPLEMENTED` / `FIXTURE_TESTED`.

## Amendment, 2026-12-26: a copy may lie in parts

**Decision 4, amended** (`ADR-0050`). A third way a copy may lie: the library's file ends after
its contents, and its pieces are files of their own beside it, each named by its SHA-256. That
is how a copy comes from the server, a piece at a time. It opens as the whole file does; a piece
that is not there yet is asked for and not taken for a fault of the copy.

`IMPLEMENTED` / `FIXTURE_TESTED`.
