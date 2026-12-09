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
