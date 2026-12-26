# ProwlOne DX: the tester's guide

`TESTER_GUIDE_DX.uk.md` is the same text in Ukrainian. Keep the two in step.

ProwlOne DX is the application our testers use since version 1.2.29. It finds the
cable, asks the car who it is and checks the whole of it by itself. ProwlOne, which has
[a guide of its own](TESTER_GUIDE.md), is the workshop over the same core: single reads by
hand, listening to a bus, standard OBD-II. The two stand side by side on one computer and
open the same data file.

## What you need

- A PC with Windows 10 or 11, 64-bit or 32-bit, or a Mac, Apple silicon or Intel. A
  screen of 1024 by 768 is enough.
- A MongoosePro JLR cable, original or a clone.
- Your data file: the archive we sent you, issued in your name. One made on 25 December
  2026 or later serves both applications.
- A Jaguar or Land Rover of about 2005 to 2016.

## Installing

- **Windows:** run `ProwlOne-DX_<version>_x64-setup.exe`, or the `x86` one on a 32-bit
  Windows. It is not signed, so Windows asks before the first start: "More info", then "Run
  anyway". What else you may meet is in [the other guide](TESTER_GUIDE.md#installing).
- **Mac:** open `ProwlOne-DX_<version>_universal.dmg` and drag ProwlOne DX into Applications.
  macOS refuses the first start of an application that is not signed; what to do is in
  [the other guide](TESTER_GUIDE.md#installing-on-a-mac), and in its two commands the name is
  `/Applications/ProwlOne DX.app`. Nobody has opened ProwlOne DX on a Mac yet, so tell us
  what you see.

## The first start

1. Press **Choose the file** and pick the archive with your data as it came, without
   unpacking it. Leave it where it is: ProwlOne DX reads it from there at every start.
2. The language is at the top right, English, Ukrainian or Russian. The sun beside it turns
   the day look on, for bright light.
3. No car at hand? **Connect the model** at the bottom left plays the car you choose. The
   window says all the time that it is a model, and nothing of it is saved.

## With the car

1. Close SDD and ProwlOne: one program at a time can hold the cable.
2. Put the cable into the computer and into the car's diagnostic connector, and switch the
   ignition on. The engine need not run.
3. ProwlOne DX reads the car's number and begins by itself: the configuration, the fault
   codes of every module, the mileage, the battery. It takes from ten seconds to two
   minutes, by the car. If the car gives no number, choose its model from the list at the
   left.
4. Look through the pages. **Live data** reads as soon as you open it; **Configuration** also
   reads the part and software numbers of the modules, about half a minute.

If you switched the ignition on only after the check, press **Check again**: modules that kept
silent are not asked a second time by themselves.

## What to send

One file. On the **Overview** press **Report of the check**, then **Save the session file**.
Everything read in the session is in it, the car's number (VIN) and the cable's serial number
too: send it by e-mail, not into a public issue on GitHub.

Where the car does not answer, or is none that your data hold, the same key stands on the
Overview itself. That file helps us most.

Add a few lines: what looked wrong, what you expected, which computer it is.

## What can change something in the car

Two things, each only after you have confirmed it, and at your own risk: clearing the fault
codes, and the procedures of **Tests and service**. Everything else only reads.

## What ProwlOne DX does not do

It reads no single value by hand, does not record the traffic of a bus and has no page for
standard OBD-II: ProwlOne does these. Coding and programming neither of them does.
