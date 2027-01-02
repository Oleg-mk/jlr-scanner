# ProwlOne

**Multi-platform vehicle diagnostics** for Jaguar and Land Rover of the SDD
era, roughly 2005–2016 — on an ordinary Windows PC or a Mac, with a
MongoosePro JLR cable, without SDD's Windows 7, virtual machine and install
misery.

It is not a generic OBD-II scanner, and not an SDD clone or front end: it is
an independent application that reads every module it can reach on every
bus, with the manufacturer's own identifiers and fault-code wording.

## Two applications, one core

- **ProwlOne DX** is the one to take. It finds the cable, asks the car for its number and
  checks the whole of it by itself: every module's fault codes, the mileage, the battery,
  the configuration, live data, the tests and the service.
- **ProwlOne** is the workshop over the same core: single reads by hand, listening to a
  bus, standard OBD-II.

They stand side by side on one computer.

## What it does

- Reads fault codes with their help text, part numbers and software levels,
  live values, the battery and the car's configuration, from every module
  it can reach.
- Reads the mileage from every module that keeps one and lays the figures
  side by side, with the difference from the highest. It draws no
  conclusions — modules can differ for honest reasons — but it is a quick
  cross-check before buying a used car.
- Puts together for one who is about to buy a car what its modules remember of its past, on two
  sheets: what to ask the seller about, what is without remarks, and what this car does not tell
  (ProwlOne DX).
- Checks one thing at a time as SDD's own programs do, reading only (ProwlOne DX): why the
  engine does not stop at the lights, which cylinder misfires, whether a clutch of the
  automatic gearbox is past its limit or a bush inside it is worn, whether every gear of the
  nine-speed one engages, whether the engine sucks in air or is short of fuel, how far the
  timing chain of the 2.0 diesel has stretched, and how much AdBlue is in the tank and why
  its warning stays on.
- Leads from a fault code to the live values that concern it, and back to the code
  (ProwlOne DX).
- Asks a module, at a press, for what SDD reads of the same module in other cars like it and its
  own list for this car leaves out (ProwlOne DX).
- Shows a person what the airbag module wrote down of a crash: the five seconds before the
  hit, how hard it was and from where, and what fired (ProwlOne DX, on the models whose
  module keeps such a record).
- Tells what set the alarm off the last times, when, and where on the car, and lets the
  switch behind it be tried by hand (ProwlOne DX, on the models that remember it).
- Tells how far and how long the car was driven in each mode of Terrain Response, and what part
  of its whole way that is (ProwlOne DX, on the Land Rovers and Range Rovers that count it).
- Listens to a bus without sending anything, and saves the traffic (ProwlOne).
- Saves the whole session as one report, readable on screen, printable or
  saved as PDF.
- Clears fault codes, runs a module's on-demand self test and the resets of
  SDD's own service menu that need no security access: each only after you
  have confirmed it, and at your own risk. Everything else only reads.
- Speaks English, Ukrainian and Russian.

What SDD itself does at each of these and what is added to it here stand side by side in
[Beside SDD](docs/BEYOND_SDD.md), with what SDD does and this does not.

Flashing modules and programming keys are not planned — that is a
deliberate choice.

## What you need

- A MongoosePro JLR cable, original or a faithful clone. No extra drivers
  or J2534 software: Windows and macOS see the original cable with their
  own built-in drivers; some clones need their maker's driver. On a PC that
  also runs SDD the cable is usually held by SDD's own driver: builds from
  1.2.5 read it there too, earlier builds need it handed to Windows's
  serial driver, and the
  [tester guide](docs/TESTER_GUIDE.md#if-something-goes-wrong) shows how.
  ELM327-type dongles cannot reach these modules and are not supported.
- Windows 10 or 11, or a Mac with Apple silicon or Intel. Windows 11 on an ARM
  processor opens the `x64` build; the cable has not been tried there yet. Windows 7 and 8
  are not supported: the application's window is Microsoft's WebView2, which
  exists for Windows 10 and 11 only. 4 GB of memory is enough.
- A Jaguar or Land Rover from about 2005 to 2016.
- A personal code for the data library. The library is not in this repository and
  not on the Releases page: it is derived from SDD's own data and is given to each
  tester by name. ProwlOne DX downloads your car's part of it by the code in our
  letter, 2 to 5 MB, and then works without the internet for a month at a time.
  Without it ProwlOne DX goes no further than its first page. ProwlOne opens the
  library as a file; without one it connects to the cable and listens to a bus, but
  cannot survey the car or word its fault codes.

## Download

Installers are on the [Releases](https://github.com/Oleg-mk/jlr-scanner/releases)
page: `ProwlOne-DX_…` and `ProwlOne_…`, each for 64-bit Windows (`x64`), 32-bit Windows
(`x86`) and any Mac (`universal`). They are not signed yet, so Windows and macOS warn before
the first start; the guides, [ProwlOne DX's](https://prowlone.com/en/guide) and
[ProwlOne's](docs/TESTER_GUIDE.md), say what you will see and what to do.

## Status

An early build for testers. ProwlOne has read four real cars of two testers, two Discovery 4,
an F-Type and an XE: fault codes and their clearing, live values, the configuration, part and
software numbers, and a mileage that agrees with the dashboard. ProwlOne DX, on the same core,
read its first on 1 January 2027, a Jaguar F-Type V8 of 2014: the car named itself, 28 of the
31 modules asked answered with their fault codes, every code with the date and the kilometres
it was set at where its module keeps them, one mileage in all 26 modules that count it, the
configuration and live values. Its separate checks - the gearbox, misfires, the fuel mixture,
the timing chain, stop-start, AdBlue, the record of a crash, what set the alarm off, the terrain
modes - have brought no car's values yet, only those of the digital model. What is confirmed and
what is not is listed in [docs/CURRENT_STATE.md](docs/CURRENT_STATE.md). Every report from a car
helps: [what to send](https://prowlone.com/en/guide#send).

## Contributing

Issues and pull requests are welcome, in English or Ukrainian. Please do not
send SDD files, nor the capture of a vehicle that is not yours without its
owner's consent. How the application
is built, and why, is in [docs/](docs/), starting with
[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## License

Copyright © 2026 Oleg-mk. Licensed under the GNU Affero General Public
License, version 3 ([LICENSE](LICENSE)): use, study, change and share
freely; a changed version that others use, including over a network, must
be shared under the same terms with its source. The name "ProwlOne" and the
project's marks are not covered by the license. Jaguar, Land Rover, Range
Rover and SDD are trademarks of Jaguar Land Rover Limited; this project is
not affiliated with or endorsed by it.

Written by Oleg-mk with Claude (Anthropic) as the coding assistant.
