# Tester guide

This is the hand-out for a named tester. `TESTER_GUIDE.uk.md` is the same
text in Ukrainian, the one the community receives. Keep the two in step.

**Since version 2.2.1 our testers use ProwlOne DX**, which finds the car and checks it by
itself: [its guide](https://prowlone.com/en/guide) is on our site. This guide is ProwlOne's, the workshop
over the same core.

## What this is

An independent diagnostic application for Jaguar and Land Rover of the SDD
era, built to reach what SDD reaches — every module on every bus — without
SDD's Windows 7, virtual machines and install misery. It talks to the car
through a MongoosePro JLR adapter, the same class of adapter SDD uses.

Out of the box the application **reads**. It sends the diagnostic requests
SDD sends to read fault codes, identification and live values, and it
records what the car answers. The capture function does not even send: it
listens to the bus for a few seconds and records the traffic.

Since version 1.2 it can also do three things that change what a module
holds — clear its fault codes, run its on-demand self test, and run a reset
of what it has learned or counted — but only in the **service mode**, which
is off every time the application starts; see "The service mode" below. Since
1.2.21 the same mode also reads the modules behind a gateway, which changes
nothing in them. Coding and programming it does not do.

One consequence you will see on the map: on most cars the modules on the
MOST ring and other sub-networks — audio, telematics, navigation — carry the
name of the module they sit behind, "Behind FCDIM" for one, and **Check all
modules** leaves them out. That module is a gateway and passes a request on
only after a command. Since 1.2.21 they are read from their own line on the
map, in the service mode: see **Read these modules** below. Two kinds of car
are exceptions, because SDD reaches those modules by their own address with no
command, and so **Check all modules** asks them with the rest: a Discovery 4
or Range Rover Sport of 2010–2011 and a Range Rover of 2010–2012, and, since
1.2.22, the audio amplifier and the infotainment slave controller of the cars
of 2016 and later that keep them on the network SDD calls NGI.

## What you need

- A 64-bit Windows 10 or Windows 11 PC, or a Mac (Apple silicon or Intel),
  with 4 GB of memory or more. From 1.2.19 the data library is one file,
  read for the car you describe, and takes a few hundred megabytes. An
  older copy, a folder of `.json.gz` files, still loads, but the full one
  needs about 4 GB while it does. A 32-bit Windows 10 PC works too; its
  installer is on the same Releases page.
  Windows 7 and 8 are not supported, 32-bit or 64-bit: the application's
  window is Microsoft's WebView2, the engine of Edge, which exists for
  Windows 10 and 11 only, and the toolchain it is built with supports
  Windows 10 and later as well. On a PC that also runs SDD the application
  installs no driver and touches nothing of SDD's — one folder and two
  shortcuts. But the cable belongs to one driver at a time. SDD's own
  package binds it to Drew Technologies' driver, which Device Manager
  lists as "MongoosePro JLR J2534 Interface" under "Vehicle PassThru
  Interfaces"; Windows's own serial driver lists it as "USB Serial Device
  (COMx)" under "Ports (COM & LPT)". Builds from 1.2.5 find the cable on
  either driver and say which one holds it; builds up to 1.2.4 find it
  only on Windows's serial driver, so on a PC where SDD's driver holds the
  cable they say "Adapter not detected" until the cable is handed over —
  the steps are under "If something goes wrong" — and SDD does not see
  the cable until it is handed back the same way. Whichever driver holds
  it, one program at a time can have the cable open: close SDD before
  connecting here, and the other way round.
- A MongoosePro JLR adapter, original or clone. If a clone does not appear
  in the application, say so: the USB identifiers from Device Manager
  (Hardware Ids, the `VID_` and `PID_` values) are what we need to add it.
- The installer, from the project's [Releases](https://github.com/Oleg-mk/jlr-scanner/releases) page on
  GitHub or from the maintainer.
- The data library, an archive received from the maintainer.
  It is derived from SDD's own diagnostic data and is not redistributed;
  keep it to yourself. Your copy is stamped with your name and a short
  code — the library panel shows it, and every report you send carries it.
- A car: Jaguar or Land Rover from 2005 to about 2016.

## Installing

Run the setup file. It is **not signed** with a code-signing certificate,
so Windows shows a prompt. What to expect:

- **Windows 10, and Windows 11 without Smart App Control:** SmartScreen
  shows "Windows protected your PC". Click "More info", then "Run anyway".
  Nothing is switched off; Windows asks once, for this file. Every later
  build is a new file, so it asks again. If there is no "More info" button:
  right-click the file, Properties, tick "Unblock" at the bottom, Apply,
  and run it again.
- **Windows 11 with Smart App Control on:** the application is blocked with
  no "Run anyway", and Microsoft provides no per-app exception. The
  uninstaller is blocked as well, so the application has to be removed by
  hand. Smart App Control is switched off in Windows Security under App &
  browser control, Smart App Control settings, and since the April 2026
  Windows update it can be switched back on in the same place, without
  reinstalling; before that it was a one-way decision. If the installer
  says the application is already installed and cannot remove it, or if
  you want it gone, write to us: it is one folder, two shortcuts and two
  registry entries, and we will send the exact lines. Your call: turn it
  off while you work with the application and put it back afterwards, or
  use another PC. We are not asking you to. The real answer is a signed
  installer, and that is planned.

Nothing else is asked of you. Do not disable Defender, do not add
exclusions.

## Installing on a Mac

Open the disk image and drag ProwlOne into Applications. The application
is **not signed or notarised** with Apple, so the first launch is refused
with "Apple could not verify … is free of malware". What to do:

- **macOS 14 and earlier:** right-click the application, choose "Open",
  then "Open" again in the dialog. Once.
- **macOS 15:** try to open it once, then open System Settings → Privacy &
  Security, scroll to the message about ProwlOne and click "Open
  Anyway". Once.
- **If the message says the application was not downloaded from the App
  Store**, the signature is not the point: Privacy & Security is set to allow
  App Store applications only, and macOS then offers no "Open Anyway" at all.
  Either set "Allow applications downloaded from" to "App Store and identified
  developers" and repeat the step above, or use the commands below, which work
  whatever that setting says.
- If macOS only says "cannot be opened" with an OK button and offers
  nothing else, the bundle's seal did not survive the download. Two
  commands in Terminal repair it on your Mac — the first removes the
  download quarantine mark, the second seals the application with an
  ad-hoc signature (no Apple account involved) — then open it again:

```bash
xattr -cr "/Applications/ProwlOne.app"
```

```bash
codesign --force --deep --sign - "/Applications/ProwlOne.app"
```

**If the application on a Mac says the data does not match the stamp of your
copy**, and you have just carried that copy on a stick or over a share, the
data is almost certainly fine. macOS writes a sidecar beside every file
(`._platform.json` next to `platform.json`), invisible in Finder and ending in
`.json` all the same, and the check counts them as files that should not be
there. In Terminal, in the library folder:

```bash
dot_clean .
```

Then choose the folder in the application again. If `dot_clean` does not do
it:

```bash
find . -name '._*' -delete
```

Builds after 0.9.6 ignore such files; this note is for 0.9.6 and earlier.

The MongoosePro JLR appears on a Mac as a USB modem port with no driver
to install; a clone with a different chip may need its maker's driver.
An Intel MacBook found it on 2026-10-01. macOS gives one adapter two
port names, `/dev/cu.usbmodem…` and `/dev/tty.usbmodem…`, and builds up
to 1.2.0 list both as if they were two adapters: choose the one that
begins `/dev/cu.`. Builds after 1.2.0 show the adapter once. Tell us in
your notes the macOS version and whether the adapter connected and read.

## First launch

1. The language switch is in the top right: English, Russian, Ukrainian. The
   small sun beside it turns the day look on, for bright light outdoors, and off
   again; the choice is remembered.
   SDD's own text — module names, fault-type wording — exists in English and
   Russian; Ukrainian gets the interface in Ukrainian and the car's data in
   English. The names of the codes are the exception: a library archive of
   2 January 2027 or later has them in Ukrainian too.
2. The library archive is your personal copy: it is issued in your name,
   signed, and valid for one month from the date inside it. The application loads no other library — an
   unstamped, altered or expired copy is refused with a plain message —
   and asks for a renewal a week before the date. A new copy takes us a
   minute; just ask. We hand it over on one request: keep it to yourself,
   do not copy or pass it on. Every report you send names your copy.
3. **Choose the library as it came: the zip itself, without unpacking it.**
   In **Data library**, click **Choose library…** and pick the archive. It
   opens at once, in a few seconds, and the panel then says whose copy it is
   and until when. **Leave the archive where it is:** the application reads it
   from there at every start. If you have moved or deleted it, the panel says
   that the library is not there; choose it again.

   A copy you have already unpacked keeps working. The file to choose is then
   `library.prowlone` in its folder; keep `issued_to.json` beside it, and leave
   both as they are: a changed file stops matching its stamp, and then you need
   a new copy.

   *In version 1.2.26 and earlier* the archive does have to be unpacked first:
   right-click it, "Extract All…", then **Choose folder…**, pick the unpacked
   folder and press **Load library**.
4. Plug the adapter into USB. In the adapter panel discover and connect; the
   panel shows the COM port and the device's identity.
5. Still without a car: run **Capture** on the high-speed bus once. It
   should finish in a few seconds with zero frames and no error — that
   proves the adapter takes our commands. The first operation after
   plugging in takes a moment longer: the adapter starts up in a small
   loader program and is switched to its working firmware before the bus
   is opened. Nothing is written to the adapter; unplugging it returns it
   to the loader.

## Try the bench first

Before the car — or without one — click **Connect the bench (virtual
vehicle)** in the adapter panel. No adapter is needed. A virtual vehicle,
built from the library for the programme and model year you choose,
answers the same commands the real path sends: survey it, check all
modules, read a module, listen to a bus, look at the report. While the
bench is connected a plate over the work says so — *Bench — not your car ·
scenario 1* — the badge in the header says it too, with the number in a
circle, every value is marked synthetic, and nothing from a bench
session can be saved: the report is shown on screen only. Bench data
proves the software, never a car; do not send us bench screenshots as
Beside the button is a **Scenario** number, which decides what the bench
reports. `0` is a vehicle in good order: every module answers and none has a
fault code. Any other number gives the modules codes drawn from the library's
own wording for them, so every code shown has a description. The same number
always paints the same picture, so «scenario 7» in an e-mail is enough for us
to see exactly what you saw. The report carries it too, as `bench_scenario`,
so there is nothing extra to send.

Click **Disconnect** to leave the bench; if you recorded anything
on it, the application asks for a new session before a real adapter is
connected.

## In the language you read

The names of the readings — "Total distance", "Engine coolant temperature" —
are translated into Ukrainian and Russian. They are this project's words and
not JLR's: SDD publishes its catalogue in twelve languages, Ukrainian is not
one of them, and its Russian is not used here.

A name that stays English is not a fault. It means our table has no row for
it, and the application would rather show you the original than guess. Tell
us the name and it gets one.

**A report keeps the English name** whatever language you are reading in. A
report is evidence, and evidence does not change language.

## Mileage from every module

In the "Module network" section, beside the button that checks every module,
there is **Read the mileage**. A car does not keep its mileage in one place:
the cluster, the engine, the gearbox, the brakes, the airbag module, the
parking brake, the tyre-pressure module, the doors, the gateway — each counts
for its own reasons. The button asks every module the data names a distance
for, once each, and puts the answers in a table.

The **Difference** column is how far that reading is from the highest on the
car. The highest, not the cluster's: the cluster is the first thing rewritten.
It is the subtraction of two numbers the application has just read, and
nothing more.

A second table, **Recorded at an event**, holds the odometer as it stood when
a module wrote something down — a gearbox stall, a failed gear selection, a
door opened. A reading above the highest running total is an event the car has
not driven to.

**The application draws no conclusion.** Modules disagree for honest reasons:
a replaced cluster, a gearbox or an airbag module fitted after a repair each
carry their own count. What a difference means is for a person to decide. And
a mileage rewritten carefully in every module will not show here; a careless
one will.

Nothing is written — not here, not anywhere.

## The module passport

Beside **Read the mileage** there is **Read the module passports**. Every
module carries, in its own memory, the numbers that say which one it is: the
part number of the unit fitted, the serial number, the software it runs, the
hardware level, the VIN it was told it belongs to. The data names, per
module, exactly which identifiers hold those texts; the button asks each of
them once and puts the answers in one table per module — the text as the
module holds it, nothing shortened and nothing interpreted.

Each row shows our own name for the identifier, SDD's name under it (that is
the name the report keeps), the address, and the text. A module that stayed
silent says **no answer**; a text that is not printable is shown as bytes,
with the reason.

The last column is **JLR's catalogue**. SDD carries JLR's own record of
which software and calibration part numbers belong to which assembly, and
each number a module reports is set against it. A row says one of four
things: *the same number*; *the catalogue names …*, with the number it names
and what kind of part it is; *the catalogue names no part here*, meaning the
catalogue has this assembly and says nothing about that identifier; or *the
catalogue does not carry this assembly*, which is ordinary — a replaced
unit, another market, a car the snapshot does not cover.

**A difference is a difference, not a fault.** The catalogue is SDD's own
snapshot, dated 17 October 2022, and the line under the table says so. A
unit replaced at a dealer, a car built for another market and a later update
all produce a different number, and this application ranks none of them. It
will never tell you a module is outdated or should be programmed: it
compares numbers and changes nothing, and it has no way to write software to
a module at all.

The list is long, some 650 rows of a car, so it waits closed: press **Show the
passports** when you want it. The report holds it either way.

Nothing is written — a part number is read, never set.

## The car's configuration (CCF)

Beside the passport button there is **Configuration (CCF)**. Every
SDD-era car carries a *car configuration file*: what it is fitted with and
how it is set — brand, market, engine, gearbox, driven axle, tyre size,
every optional system and its settings. One module keeps the master copy
(the rear junction box on an XF, the body or gateway module on others) and
some modules hold copies. The button reads the file block by block from
those modules and decodes it with the data's own description of every byte.

The table shows the rows SDD's own editor shows a technician — about sixty
on an XF — grouped as SDD groups them, each with its value as an option's
text, a number or a string. A switch below the heading shows the several
hundred rows SDD hides; they are in the report either way. Where a copy
differs from the master copy, both values are shown side by side. The table
waits closed until you press **Show the configuration**.

**The application does not judge a configuration.** It does not say a
value is wrong, a copy corrupt, or an option missing; it shows what the
modules hold. Since 1.2.24 the file is read on the cars of 2014 and later
too, where the gateway module gives all of it in one long answer.

Nothing is written — the configuration is read, never set.

## The battery

In the session column, under the steps, there is a **battery card**. Press
**Read the battery** once the adapter is connected and the car is chosen.
The card then shows the state of charge as a bar, with the voltage, the
current and the battery temperature beside it.

While an adapter is connected the key in the header shows the voltage it
measures at the connector. `— V` there means that your adapter does not
measure it: it answers with the end of its scale. Nothing else depends on it.

Everything else the car's battery monitor holds is in the **battery panel**,
in the working area beside the module passport: what the car draws while it
is parked, the estimated cold cranking voltage, how long the battery has
been in service, how many times the monitor was reset, the battery type, and
on a hybrid the traction battery as its own group. On a real car that is
thirty-odd rows, which is why they are a panel and not a card.

Two things worth knowing. First, the card always says when the reading was
taken: a battery reading five minutes into a session is a different fact
from a fresh one, because the session itself draws from that battery.
Second, **the application does not judge the battery**. It shows what the
modules hold, in the units the data states, and says nothing about whether
the battery is good, weak or due for replacement. Where a number is shown as
raw bytes, it is because the loaded data does not describe those bytes and
this application does not guess a scale.

Nothing is written: the battery is read, never registered or reset.

## What a module can be asked to do

A module's panel ends with **Self tests this module declares** when the
loaded data declares any. These are SDD's on-demand self tests: the pump
motor test on an ABS, a lamp check, an actuator cycle — things the module
runs on itself when a technician commands it. Each row gives SDD's own name
for the test, its identifier, the model-year markers the data qualifies it
by, how long it takes, and what SDD tells whoever runs it, line by line — in
English or in Russian, SDD's own text either way, by the same switch the
fault-code help has.

**Outside the service mode this section has no button.** A self test is a
routine, not a read: the module does something on itself. In the service
mode a test that both the module's own index and SDD's self-test pack name
gets one key, **Run the test**: one question naming the test and the
module, then the run, with **Stop the test** beside it. Since 1.2.22 it is run
the way SDD runs it on your car: in the session SDD uses, for the time SDD
gives it. Where SDD asks the module how the test went, so does the
application, and it says in words what came back: passed, failed, or broken
off. Where SDD asks for nothing more, the test has had its run when its time
is over. Either way the module's codes are read again afterwards, and what
the test logged is listed under it: that is where a fault shows. A test SDD
runs only after it has opened the module's security is listed with that
reason and has no key. For those, and outside the mode, the list is still
worth having: when you take the car somewhere else, you know the name of the
test to ask for.

Since 1.2.22 the list holds the tests SDD has for the year of your car and no
other, and a test of the engine module that SDD gives to some engines only
waits until the engine is chosen in the vehicle description.

## The service mode

The **Service mode** key in the header turns it on. It asks first, in the
language of the interface: what the mode lets the application do; that each
operation will ask again, one at a time, and is written into the session
report with what it changed; that the application undoes nothing by itself;
that the car stands still, the ignition on and the engine off unless a
procedure says otherwise — and that what follows is your decision for the
car in front of you. While the mode is on, its key in the header is red with
a white lamp lit in it. The mode is off again on every start and every new
session, and it is never remembered.

In the mode:

- **Clear the fault codes** is offered on a module whose codes were read in
  this session, so they are in the report before they are erased. One
  question; after a positive answer the module is read again at once, and a
  code that returns at once is shown as present, not as missed. A module
  that refuses says why.
- **Clear the codes of all N modules** does the same for every module that
  answered with codes, after one question, one module after another; each
  answer is recorded.
- **Run the test**, under a module's self tests, as described above.
- **Run the routine**, beside a reset the module declares: learned values the module then
  learns again as you drive, a service or use counter, a stored record. One
  question says what will be forgotten before anything is sent, and it cannot
  be undone. Since 1.2.22 a reset has its key only where SDD's own data says
  how it is run on your car and runs it without opening the module's
  security; every other one is listed with the reason. Since 1.2.23 it has
  its key only where SDD's own menu offers it as well. A reset SDD offers
  only with certain equipment waits until the car's configuration has been
  read: the check of all modules reads it first, and so does **Configuration
  (CCF)**. Since 1.2.24 the question also says when SDD considers the
  reset needed and what it has done around it: the ignition switched on
  before it, the selector in Park for a gearbox; then the ignition off and
  the codes of that module cleared. Those steps are yours; once the reset
  is done the application lists what is left. A reset SDD runs only as one
  step of a larger procedure - the seat's, which it always follows with the
  seat's calibration - is listed with that reason and has no key.
- **Read these modules**, on the line of a sub-network behind a gateway. The
  gateway is told to pass the requests on to one module, that module's part
  number and fault codes are read, and the gateway is told to stop; then the
  next module. One question first, which names the modules; nothing is
  written to them and no code is cleared. The answers join the map and the
  list of codes. Where the gateway did not pass a request on, or answered for
  itself, the line says so. Since 1.2.27 the gateway is first asked which
  modules it sees on its network, and those it does not see are not asked: the
  line says of each whether the car's configuration has it at all. While it
  runs, the other operations wait. With
  the service mode off the same button asks for the mode first.

Every operation carries the class `SERVICE_ROUTINE` and leaves its record in
the session report: what was asked, what the module answered, the codes
before and after.

**You use these operations at your own risk.** On your car they run for
the first time; they were tried end to end on the bench. If you use one,
say so in your message: which module, what it answered, and anything the
car did that you did not expect.

## If it says that your copy of the library is older

Since 1.2.22 a reset runs only as SDD itself runs it on that car, and since
1.2.23 only where SDD's own menu offers it. A copy of the library made for
1.2.22 or earlier does not hold what the menu offers, so with it the resets say
that the copy is older and are not run; a copy issued before 19 December 2026
says the same of the self tests. Everything else works with such a copy as
before. Ask for a new one; it keeps the same end date.

## The K-line modules of the older cars

A Range Rover L322 of 2006–2007 keeps its body electronics — light control,
seat and door modules, the climate control and others — on a single serial
wire, the *K-line*, not on CAN, and speaks BMW's DS2 protocol on it; a base
Defender L316 has its ABS and its VIM on the same kind of wire. The survey
lists these modules like every other, with their bus, the connector pin the
data states (7 or 8), the baud rate, the protocol and the module's one-byte
address. A protocol the data names and the application does not speak
(KWP2000\*, ROSCO) is shown with that reason.

Pick such a module and the operations are its own protocol's: *Fault
memory*, and on a DS2 module *Identification*. There is no identifier to
choose — a serial line has none. Since 1.2.22 the fault memory is read the way
SDD reads it, which is a way of its own for each of twelve modules and another
for the Defender's ABS, and each fault is shown with whether it is present now
and how often it was seen, where the module says so. No K-line module anywhere has answered this application
yet, so yours would be the first: the report of it is worth a great deal.

One thing is worth knowing if a DS2 module stays silent. The adapter was
asked on the bench, without a car, and it takes everything this read needs —
the line opens, the pin is selected, and it refuses a wrong pin with its own
words. The one command still unproven is the one that sets the line's byte
framing: both these protocols want even parity, and the adapter accepts that
request without saying whether it acted on it. So silence from a DS2 module
may be the module, or it may be that. Save the report either way: it is
exactly the evidence that settles it.

## What the data says about a code

Under every fault code there is a fold: **What the data says about this code**.
It is not our text. It is what SDD writes about that code — possible causes,
actions required, sometimes the conditions under which the module sets it and
the manufacturer's own limits ("voltage below 7.5 Volts for at least 200ms").
In English or in Russian — both are SDD's own, from the two language packs JLR
ships — with a switch under the fold that every such text shares and that is
remembered on your machine. There is no Ukrainian version: SDD never wrote one
and this application does not translate it. A library issued before
2026-09-13 carries no Russian and says so.

From 1.2.20 the text is read when you open the fold, so that a check does not
wait for it; on an older computer that can take some seconds.

The data writes different text for different model years, so the screen is
chosen for the car: by module, programme, model year and fault type. **If the
model year is not given and the data offers more than one, nothing is shown**
and the application says why — the neighbouring year's causes would send you
to the wrong part. Set the model year in the Vehicle section.

Two thirds of codes have text. The rest carry only a placeholder in the data,
and then there is no fold.

## Live readings

The key **Live readings** over the map of the modules leads to them, and so
does the step **Watch live readings** in the left column. (In 1.2.26 nothing
does: click step 5, "Listen to a bus", and scroll up some ten turns of the
wheel; the panel is called "The same reads, repeated" there.) They do what the
Read button does, but round after round: open a module, tick the parameters you
want — up to sixteen, from any modules the data describes — press Start, and the
application asks for each in turn until you stop it. (Start stands over the list
and stays in view from 1.2.28; up to 1.2.27 it is under the tiles of all the
modules, so scroll down past them.) The table shows the
current value with the catalogue's unit, the smallest and largest of the
run, how many readings there have been, and beside it **how long a round
actually takes**. That is a measurement, not a promise: if a round takes two
seconds, it says two seconds.

The limits are deliberate: no faster than ten requests a second, no longer
than ten minutes a run, one request at a time, and Stop gets through between
two requests. An entry that is silent or refused three rounds running is
dropped from the set, with its reason. All of it is read-only.

**Reading while driving is allowed on one condition: a passenger runs
the application.** The driver drives and never touches the laptop. Some
faults show only on the move — a shudder at a given speed, boost on a
climb — and a run of a few parameters, each read a few times a second,
catches them; the report keeps every value with its time. With the engine
running or not and the car standing, nothing changes.

The whole run joins the session report: every value with the milliseconds
since the run began, the raw bytes, and the library's own decode.

## Standard OBD-II

The "Listening and standard OBD-II" section has a **Standard OBD-II** panel:
what every OBD-II car answers at the same addresses, JLR or not, by SAE
J1979 rather than by the library — current data (engine speed, vehicle
speed, temperatures, fuel trims, voltage…), the three kinds of fault code,
the freeze frame, monitors, VIN, calibration, ECU name. Read-only: there is
no "clear codes" button here and there will not be.

**Read everything supported** asks the module which parameters it knows and
reads them six to a request; the table fills as the answers come. The
responder is one of the eight addresses ISO 15765-4 reserves. The standard
does not say which module sits at which: 0x7E0 is the engine controller by a
convention kept almost everywhere, 0x7E1 is usually the transmission, and the
other six are free and silent on most cars. Something answers at them on
hybrids, on diesels with AdBlue, sometimes on engines with two controllers.
Reading an empty address is a module saying nothing, not a fault in the
application. The engine controller too may leave a request unanswered, every
time, while it answers others: it does not have what is asked, and the panel
says **No answer**. A parameter
whose layout we do not carry is shown as raw bytes and labelled so — we do
not invent values. All of it works on the bench too, marked synthetic.

**Freeze frame** reads the whole frame: first the code that froze it, then
every parameter the frame carries. **Vehicle information** reads all of
mode 09 that is a read: VIN, calibrations and their verification numbers,
the in-use monitor counters, the ECU's name and serial number. Parameter
names are in the interface language where we carry a translation, else
the standard's English.

## In the car

Ignition on, engine off (position II). Plug the adapter into the diagnostic
socket. Then, in order:

1. **Capture both pairs.** The high-speed bus first (pins 6/14), then the
   medium-speed one (3/11), a few seconds each; save both files and send
   them. This is listen-only and cannot disturb anything, and it is the
   most valuable thing you can send us from a car we have not seen. We
   need the 3/11 pair in its own right: traffic on it confirms that this
   car brings its medium-speed bus to the connector. Silence is an answer
   too, so save that as well.
2. **VIN.** Enter the VIN; the application decodes it with SDD's tables and
   offers the matching programme and model year. Correct them if you know
   better, and choose the engine if it is not filled in: on some cars the
   engine module is not reached without it. From 1.2.20 the application says
   above the check which modules that leaves out, and you can choose there.
3. **Survey.** The network map shows the modules SDD expects on this car,
   by bus, with each one's reachability and why. Click **Check all
   modules**: the application asks every reachable module to identify
   itself and marks who answered. From 1.2.22 a window says when it is
   complete, how many modules answered and how many fault codes they hold,
   and leads to the list. If not one module on a pair of pins answers, it
   listens to that pair for three seconds by itself and says above the map
   what it heard; the report keeps it.
4. **Read** one module — the engine module is a good first choice — for its
   fault codes and identification.
5. **Save the session report** in the last section of the page. It is one file
   that holds everything above.
6. **The service mode** is optional. If you use it, do so after step 5, so
   a report of the car as you found it is already saved, and save the
   report again afterwards.
7. For the next car, or to start over, click **New session** at the foot of the left column:
   the report, survey and reads are dropped after you confirm; the adapter
   and the library stay. From 1.2.20 the cable can be moved to the next car
   while the application runs, and is found again by itself. With 1.2.19 and
   earlier, close the application first and start it again once the cable is
   in the other car.

If a step fails, save the report anyway and go on to the next step. A car
that stays silent is evidence too.

## The readable report

The session bundle is one JSON file, written for the intake, and it reads
like one. Beside it, at the foot of the report section, the application
builds the **same session as a document**: the car, the adapter, the data
library, the modules with the reason beside each one that could not be
read, and every read of the session in tables.

- **Print / save as PDF** opens your system's print dialog, where "Microsoft
  Print to PDF" (Windows) or "Save as PDF" (macOS) is a printer like any
  other.
- **Save as a web page** writes one file that carries its own styles. Any
  browser opens it and prints it; nothing else is needed to read it.
- **Mask the VIN and the adapter's serial** hides all but the last four
  characters, wherever in the document they stand. The bundle keeps them: the
  mask is a property of what you hand over, not of the evidence. Up to 1.2.24
  it left the VIN readable among the rows of the car's configuration: do not
  post in public a masked report made by an older version.

After saving, the application says where the file went and offers to show
it in the folder, so you can attach it to a message. It never sends
anything itself.

The document shows what the modules answered and draws no conclusion. On
the bench it carries a band across the head and the word `SYNTHETIC` on
every table.

## What to send

The build you run is written at the foot of the left column, for example `0.9.3 · a1b2c3d`; quote it in every message, and it is also inside the report file.


The session report file, the capture file, and a few lines: the car
(model, year, engine), the adapter (original or clone, and the clone's USB
identifiers if it was not found), your Windows version, and what did or did
not work — and, if you used the service mode, what you ran and what the car
did. Send it through the channel you received the build from.

The report contains the VIN, the adapter's serial number and what the
modules answered. It contains no personal data beyond that; say so if you
would like the VIN masked in what we publish. If the car is not yours, send
its report only with its owner's consent.

## If something goes wrong

- **The adapter is not found.** Open Device Manager with the adapter
  plugged in and look for it. If it is "MongoosePro JLR J2534 Interface"
  under "Vehicle PassThru Interfaces", SDD's driver holds the cable; a
  build from 1.2.5 lists it there, an earlier build cannot see it. To
  hand the cable to Windows's serial driver: right-click it, "Update driver", "Browse my computer for
  drivers", "Let me pick from a list of available drivers on my computer",
  choose "USB Serial Device", "Next". It moves to "Ports (COM & LPT)" as
  "USB Serial Device (COMx)"; press "Detect adapter" in the application.
  SDD will not see the cable until you hand it back the same way, choosing
  "MongoosePro JLR J2534 Interface". If the adapter is already a "USB
  Serial Device (COMx)" and the application still does not list it, or if
  it appears under any other name or as an unknown device, send us its
  Hardware Ids (right-click, "Properties", "Details", "Hardware Ids").
- **The library fails to load.** The panel says why: the archive is damaged
  or not whole, it holds no library, the copy has expired. Download the archive
  again or ask for a new one; if the words do not say what to do, send them.
- **A capture or read fails with "device status" and some words.** The
  words are the adapter's own answer; send them exactly. If the message
  says the adapter's firmware did not answer, unplug the adapter, plug it
  back in and try once more.
- **Modules do not answer.** Expected on some cars at this stage: the
  addressing of many modules is derived from SDD's data and is marked
  `UNVERIFIED` until a car confirms it. Your report is what confirms it.
- **A service operation was refused or not made.** The refusal is the
  module's own answer and the report holds it; send the report.
- **The application does not start.** Say which Windows version and what
  appeared, if anything.
