# Beside SDD: what it does, and what this product adds

SDD is the measure of this product: every function of it, and how much of each is here, is counted in
`CAPABILITY_MATRIX.md`. This page is the other half. It is kept since 2026-12-29, on the owner's
word: «нам потрібно вести, для себе і для користувачів, реєстр наших доробок, тобто що робить
оригінальна сдд і що робимо ми».

## How it is kept

- It stands here in English and, for the owner and whoever reads it so, in Ukrainian: [BEYOND_SDD.uk.md](BEYOND_SDD.uk.md).
  A line goes into both.
- A line stands here when three things are known: what SDD does there, read in SDD and never supposed;
  what is done here besides; and where it is seen. Where it is not known what SDD does, there is no line.
- The work that adds something adds its line in the same commit, and the line names the decision that
  tells the whole of it.
- Before a version goes out it is gone through together with the map, and the version is named here:
  **gone through for 2.2.10**. `scripts/check-architecture.mjs` fails when the version has moved on and
  this line has not, and when the map has more or fewer rows beyond SDD than are said below.
- It is said of what is built, and never of what is planned. No line says "better": it says what each
  does, and the reader compares.
- **Tried** has one of three words. *Car*: it has answered on a car. *Model*: by tests and on the
  digital model, and no car has been asked yet. *In use*: it is about the program itself, no car is needed
  for it, and people work with it. What exactly was earned stands in `CURRENT_STATE.md`.
- What users read is chosen from this page: at prowlone.com, in its three languages, shown to the owner
  first, and only what is in a released version. The last table goes with it: what is not here is told
  beside what is.

## What SDD has not got

The map has **17 rows** beyond SDD, by its data and its own screens; every one of them is in this table or in the one on
how one comes to it.

| What | SDD | Here | Seen in | Tried |
| --- | --- | --- | --- | --- |
| **A digital model of the car** | a training mode that explains its tools, and no car to try them on | a car of the list with an engine, a mileage and a trouble of the person's choice answers as a real one does, so every page can be tried and learned with no car and no cable; one such car can be pressed through in a browser, with nothing to install (`ADR-0020`, `ADR-0049`, `ADR-0066`) | ProwlOne DX | in use |
| **The mileage of every block in one reading** | one module at a time; and it is able to write one | all of them at once and side by side, what differs, and what has changed since the last session; nothing is ever written (`ADR-0024`) | both | car |
| **A report for one who is about to buy a car** | the numbers it is made of stand on its live screen, each by itself among some thousands; nothing puts them together | what the car's modules remember of its past, on two sheets: what to ask the seller about and what to do because of it, what is without remarks, what this car does not tell; and what happened, by the kilometres, with what lies beyond the cluster's number over the line. No mark for the car and no word on whether to buy it (`ADR-0062`) | ProwlOne DX, Professional | model |
| **Which cylinder misfires, for the petrol engines of before 2010** | no check for any engine so old | the engine is asked itself which cylinders it counts: ten service menus more than SDD's own check serves (`ADR-0056`) | ProwlOne DX | model |
| **What a module knows beyond SDD's list for the car** | draws what its list has for the car, and does not ask the module for more | at a press the module is asked once for all that SDD reads of the same module in other cars like it; what it answers stands beside the list with its values, and can be followed live (`ADR-0064`) | ProwlOne DX | model |
| **The standard's own readings**: the freeze frame, the codes as the standard keeps them, the results of every monitor | not found in its data | read by the standard's requests, and named in words | ProwlOne | model |
| **What cannot be read or done says why** | no | a silent block, a check this car has not got, a page that has nothing to show yet: each with its reason, and with what is to be done first (`ADR-0049`) | both | car |
| **Ukrainian** | twelve languages, and not this one | the window, the names of codes and readings, the causes, the complaints and the procedures (`ADR-0025`, `ADR-0026`, `ADR-0034`, `ADR-0051`, `ADR-0053`, `ADR-0054`) | both | in use |
| **How well each thing is known** | no | a mark on every row: confirmed on a car, told by the data alone, or not known; and a tester's report becomes evidence for it | ProwlOne | in use |
| **What an operation may do to the car** | no | each has one class of safety, and what is not known to be safe is not offered (`SAFETY_BOUNDARIES.md`) | both | in use |
| **Listening alone** | not found in its data | the bus is heard, and nothing is sent to it | ProwlOne | car |

## What SDD does, and what is added to it

| Function | SDD | Added here | Seen in | Tried |
| --- | --- | --- | --- | --- |
| **When a code was set** | what the module wrote down the first time and the last: mileage, time, voltage, temperatures | a mileage brought to the car's own where the block was fitted later; a date only where the block's clock was found to keep its pace on this very car (`ADR-0052`) | ProwlOne DX | car |
| **From a complaint to its cause** | a list of complaints, found by search, by a lamp or by a code; what to check, by the weight of its rules | a complaint is found in a driver's words too, "no power", "check engine light"; what the configuration leaves open the car's number settles; every advice has a key to its place here and a way back; a code no advice speaks of is said. "Clear all codes" is not among the advice: it takes away what the search goes by (`ADR-0053`) | ProwlOne DX | model |
| **What may be behind a code** | in the help screen of the code | the causes alone, beside the code, for the car's own engine; where SDD's list only names another code, that code's causes (`ADR-0054`) | ProwlOne DX | model |
| **From a code to its live values** | a key beside the code opens the values that go with it | the code stays beside them with its possible causes and when it came; the main ones stand in large figures and the states under what they are states of; one key leads back to the code (`ADR-0061`) | ProwlOne DX | model |
| **Why the engine does not stop at the lights** | leads by keys through a drive; of an engine that ran on it says to look at the codes | the drive leads by itself, nobody presses anything on the way; and it is said what kept the engine running at that moment, and what to do about it (`ADR-0055`) | ProwlOne DX | model |
| **Which cylinder misfires** | two numbers for each cylinder, every one above nought in colour; does not begin until the module has finished its own check | says which cylinder it is, from five misfires on, how many came during the check, what may be wrong, and whether its code is kept; begins at once and says that there may be more; one key leads there from any code of misfires (`ADR-0056`) | ProwlOne DX | model |
| **What the gearbox has learned**, eight and nine speeds | a table and a verdict; the drive that teaches a clutch is another item of the menu | the drive is part of the check and tells the driver one thing at a time; a clutch slow to learn is noticed, and the other gear is taken; at the end every number is read again (`ADR-0057`) | ProwlOne DX | model |
| **The wear of the older six-speed gearbox** | one number against one limit | three learnings are asked for where SDD is content with one; the codes the maker's bulletins give to the same wear are named beside the result (`ADR-0057`) | ProwlOne DX | model |
| **Whether every gear of the nine-speed gearbox engages** | eight of them, each to stay in for ten seconds; at the end one word for all, that the gearbox works or that something was not met | which gear does not engage, for how long it was asked for and what stayed in; which clutch engages it; one thing at a time for the driver; the codes of the gearbox and the engine beside it; kept in the history, and in the report gear by gear (`ADR-0057`) | ProwlOne DX | model |
| **How much fuel the engine adds or takes away** | the numbers, in colour past their limits, and a page of help to read them by; the engines that are asked while they run, at idle alone | in words: which row of cylinders, where, by how much, and how much is usual; at idle and at 2,000 revs; what may be the cause, what fits the place first (`ADR-0058`) | ProwlOne DX | model |
| **How far the timing chain has stretched**, the 2.0 diesel | passed or failed, and not the figure; neither a code nor a complaint leads a person to it | both angles in degrees against SDD's limits; how the stretch has grown from session to session, and when to look again; the codes of the shafts' timing lead there by a key; an engine whose software is unknown is told so before anybody warms it up; a line in the report before buying (`ADR-0067`) | ProwlOne DX | model |
| **AdBlue** | two programs, the level and a drive; for the end of the drive the person watches the instruments | one page; the drive is offered where the warning asks for it; the engine itself is asked whether it has tried its catalyst; a sensor that sees nothing is said to see nothing (`ADR-0059`) | ProwlOne DX | model |
| **What the airbags' module remembers of a crash** | reads the record and hands it on to the maker; a person is shown nothing of it | shown to the person: the five seconds before the hit, how hard it was and from where, what fired and when, who was buckled, on a chart and on the car from above; whether the module is this car's own; an empty memory is not called a clean past; and it goes into no file that is sent without their tick (`ADR-0060`) | ProwlOne DX | model |
| **What set the alarm off** | an item of the menu shows the last eight times as values one after another; for the complaint of an alarm that goes off for no reason nothing sends a person there | in words: what it was, when, and where on the car; what to look at first; the switch behind it can be tried by hand and watched; the complaint begins with it; a module that will not tell now is not said to remember nothing (`ADR-0065`) | ProwlOne DX | model |
| **On what ground the car was driven**, with Terrain Response | twelve numbers in a column, the time in seconds; then it offers to wipe them | what part of the whole way each mode is, drawn on what was under the wheels; the sum set against the mileage, which shows counters that were begun anew and a cluster that shows too little; what to look at under the car; a winter road is not called rough ground; a line in the report before buying, which reads them by itself (`ADR-0068`) | ProwlOne DX | model |
| **The battery** | its state during the session | a page of its own: charge, voltage, current, warmth, what is drawn at rest, the counters of its age, and what they were in the sessions before (`ADR-0030`) | ProwlOne DX | car |
| **How the ignition stands** | the person is asked to switch it on; one program of its own, that of stop-start, asks the car | the car's own modules are asked from the check's beginning on, and the window says on, only partly on, or off; at "only partly on", where some modules keep silent, it says what to do; a car whose ignition is off is soon left alone, so that it may sleep (`ADR-0063`) | ProwlOne DX | model |
| **Service procedures** | runs them, a screen after a screen | told whole before anything is begun: every step, who does it, how long it takes, what has to be ready, and whether a step needs protected access. They are not run from here (`ADR-0051`) | ProwlOne DX | in use |
| **The fault memory of the oldest blocks** | of two faults in one byte it shows one | both (`ADR-0029`) | both | model |
| **The report** | the codes, what each module kept with them and what has changed since the first reading; printed | printed too, or kept as a PDF or as one page any browser opens, with the car's number hidden where the person wants it so (`ADR-0031`) | ProwlOne | in use |

## How one comes to it

| What | SDD | Here |
| --- | --- | --- |
| **The computer** | Windows 7 by its maker's word; newer ones by builds that are not the maker's, or by a virtual machine; no Mac | Windows 10 and 11, and macOS on either kind of its processors, with no virtual machine |
| **The cable's driver** | its own, to be installed | none: the systems' own one. Where SDD stands on the same computer its driver is used beside it (`ADR-0041`) |
| **The right to use it** | a subscription of the maker's, to talk to a car | none of it: a personal code, free for testers (`ADR-0050`) |
| **The data** | every model's, installed at once; the right to work and the updates over the internet | the car's own model alone, some megabytes, and after that no internet for up to 30 days at a time (`ADR-0050`) |

## What SDD does, and this product does not

Counted row by row in `CAPABILITY_MATRIX.md`, where each has its note. In kind:

| What | Here |
| --- | --- |
| Service work done by the program: calibrations, bleeding, what follows a new part | told step by step, and not run; the self tests and a reviewed table of resets are run |
| Driving a part of the car to try it | not yet: the next step of stage 2 |
| Changing the car's configuration and the settings of its blocks | stage 3 |
| The procedures behind a module's protected access | not opened; a decision of its own |
| Keys, the immobiliser, software of the blocks | excluded by the rules of safety: a decision, and not a want of skill |
| The workshop manual, the wiring diagrams, the pages of its pinpoint tests | in the maker's online service |
| Measuring with SDD's own unit, the oscilloscope | another kind of hardware |
| The oldest Jaguars' lines, before their CAN buses | not in the plan |
