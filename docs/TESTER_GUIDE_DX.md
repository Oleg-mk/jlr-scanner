# ProwlOne DX: the tester's guide

The same text is in Ukrainian in `TESTER_GUIDE_DX.uk.md` and in Russian in `TESTER_GUIDE_DX.ru.md`. Keep the three in step.

ProwlOne DX is the application our testers use since version 2.2.1. It finds the
cable, asks the car who it is and checks the whole of it by itself. ProwlOne, which has
[a guide of its own](TESTER_GUIDE.md), is the workshop over the same core: single reads by
hand, listening to a bus, standard OBD-II. The two stand side by side on one computer.

## What you need

- A PC with Windows 10 or 11, 64-bit or 32-bit, or a Mac, Apple silicon or Intel. A
  screen of 1024 by 768 is enough.
- A MongoosePro JLR cable, original or a clone.
- Your code: sixteen letters and digits in our letter, for you alone. The application
  downloads your car's data by it, 2 to 5 MB.
- The internet for the first start. After it the car is checked without the internet too.
- A Jaguar or Land Rover of about 2005 to 2016.

## Installing

- **Windows:** run `ProwlOne-DX_<version>_x64-setup.exe`, or the `x86` one on a 32-bit
  Windows. It is not signed, so Windows asks before the first start: "More info", then "Run
  anyway". What else you may meet is in [the other guide](TESTER_GUIDE.md#installing).
  On a computer with an ARM processor and Windows 11 take the `x64` one: it opens there and reaches
  our server. The cable has not been tried on such a computer yet; if yours is one, tell us how it went.
- **Mac:** open `ProwlOne-DX_<version>_universal.dmg` and drag ProwlOne DX into Applications.
  macOS refuses the first start of an application that is not signed; what to do is in
  [the other guide](TESTER_GUIDE.md#installing-on-a-mac), and in its two commands the name is
  `/Applications/ProwlOne DX.app`. On macOS 12 take version 2.2.2 or later: 2.2.1 opens there
  and gets no data.
- **A newer version** goes over the one you have, and your code stays. What is new in the data
  comes by itself at a start with the internet and opens as soon as it is here, or, where a car is
  being checked at that moment, at the next start.

## The first start

1. Type the code from our letter and press **Download the data**. Small letters, spaces or
   none, it makes no difference. The code is asked for once.
2. The language is at the top right, English, Ukrainian or Russian. The sun beside it turns
   the day look on, for bright light.
3. No car at hand? **Digital model**, the last line of the menu, plays any car your code opens:
   choose it, its years and engine and what is wrong with it, and press **Switch the ignition
   on**. The window says all the time that it is a model, and nothing of it is saved.

The data are yours for a month, and ProwlOne DX renews them by itself at a start with the
internet. Take the computer to a car without the internet for longer than that, and it will
ask for it once. The cloud at the top right says whether there is the internet, struck through
where there is none; point at it to see until when your data open. Only the code, the car's
model and the application's version go to our server: not the car's number, and nothing read of
the car.

If the window says that your code opens other models, write to us which car you have.
**Choose the file** is for a data archive we sent you before; one made on 25 December 2026 or
later opens as it came.

## With the car

1. Close SDD and ProwlOne: one program at a time can hold the cable.
2. Put the cable into the computer and into the car's diagnostic connector, and switch the
   ignition on. The engine need not run. The top line of the window says how the ignition
   stands, where the car tells it: on, only partly on, or off. Partly on is not enough: some
   modules keep silent then.
3. ProwlOne DX reads the car's number and begins by itself: the configuration, the fault
   codes of every module and when each was set, the mileage, the battery. It takes from ten
   seconds to two minutes, by the car. If the car gives no number, choose its model from the
   list at the left. If the number does not say which engine the car has, the application asks at
   once and begins when you have chosen it: the size and the fuel are in the car's papers.
4. Look through the pages. A page that has nothing to show yet has a lock in the menu: press it
   and see what to do first; it opens by itself.
   In **Faults** click on a code: where the module wrote down when it
   was set, you see the mileage, the date and the readings of the first time and the last.
   Beside the code stands **Watch it live**, where there is something to look at: it opens the live
   values that concern this very code, and one key leads back to it.
   In **Finding the cause** tick what is wrong with the car, or type it in your own words, and
   see what to check first because of it and of the codes; nothing is sent to the car.
   **Live data** reads as soon as you open it. Over the list there is a second half, **What else
   does it know?**: press it, and the module is asked once for what the same one tells in
   other cars and the list for yours has not. What it answers stands there with its values; tick
   what you want to follow. **Configuration** also reads the part and software numbers of the
   modules, about half a minute.
   **Mileage and crashes** has a second view, **Crashes**: what the airbag module wrote down of a
   hit, the five seconds before it, how hard it was and what fired. Not every model has such a
   record, and an empty one is no proof of a clean past; the page says so.
   **Report of the check**, on the **Overview**, has a second paper, **Before buying**, for one who
   looks at a used car: what its modules remember of its past, what to ask the seller about, what
   is without remarks and what this car does not tell. When it is first opened it asks the modules
   once more, so leave the ignition on. It can be printed, or kept as a PDF.
   **Session history** opens with no cable too, once this computer has kept a session: **All cars**
   there finds any of them by its model, year, number (VIN) or by a code.
5. The menu's last pages are checks of one thing each. They begin when you open them, end when
   you leave them, and change nothing in the car. Have the engine running for them.
   - **Stop-start**: why the engine does not stop at the lights.
   - **Misfires**: which cylinder of a petrol engine misfires. An old engine may not count
     them by cylinder; the page says so then. A key beside a code of misfires in **Faults**
     leads here too.
   - **Gearbox**: whether a clutch of an automatic gearbox with eight or nine speeds is past
     its limit; whether every gear of the one with nine engages; whether a bush inside the older
     one with six speeds is worn; and how to teach a gearbox that has still to learn.
   - **Fuel mixture**: whether a petrol engine sucks in air or is short of fuel.
   - **AdBlue**: how much of this fluid is in a diesel's tank and how much to add. Where there is
     enough of it and the warning stays, the page leads the drive on which the engine tests its
     catalyst.

   Where one of them needs a drive, the page says what to do at every moment. Go with two
   people: the passenger holds the computer. A car for which there is no such check has the
   lock there, and a press on it says so.

If you switched the ignition on only after the check, press **Check again**: modules that kept
silent are not asked a second time by themselves.

## What to send

One file. On the **Overview** press **Report of the check**, then **Save the session file**.
Everything read in the session is in it, the car's number (VIN) and the cable's serial number
too: send it by e-mail, not into a public issue on GitHub. A crash record goes into it only when
you tick it yourself, each time anew.

Where the car does not answer, or is none that your data hold, the same key stands on the
Overview itself. That file helps us most.

Add a few lines: what looked wrong, what you expected, which computer it is. The version you
run stands at the foot of the left column, and in the file.

## What can change something in the car

Two things, each only after you have confirmed it, and at your own risk: clearing the fault
codes, and the **Self tests and resets** of the page **Tests and service**. The other list of
that page, **Calibration and service**, shows the service procedures of your car step by step
and runs none of them. Everything else only reads.

## What ProwlOne DX does not do

It reads no single value by hand, does not record the traffic of a bus and has no page for
standard OBD-II: ProwlOne does these. Coding and programming neither of them does.
