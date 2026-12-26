# ADR-0030: The battery, read and shown as a standing indicator

- Status: Accepted, 2026-09-12 (the owner took the next row from the
  capability matrix and set the shape: "не просто виводимо інфу, це
  критичний показник особливо при роботі зі сканером… виводимо все що нам
  доступно", shown as a card in the session's own column)
- Decision: the vehicle battery becomes a first-class read of its own —
  operation `BATTERY_STATE`, class `READ_ONLY` — and a standing card in the
  session column rather than a row lost among two thousand parameters. What
  the battery monitor holds is read from the modules SDD says hold it, each
  value shown as the type it is where the data describes its bytes and as
  the bytes themselves where it does not, grouped by what a person actually
  asks: how full, what it is doing now, what it leaks when parked, how it
  has aged, and what the car remembers about it. The traction battery of a
  hybrid is its own group, from its own module.
- Reason: a diagnostic session runs on the car's own battery, and a session
  is exactly when it is weakest — ignition on, engine off, a tester drawing
  from the same rail. Every module read this product makes can fail for one
  reason that has nothing to do with the module: the battery sagged. A
  scanner that shows a module's silence without showing the rail behind it
  makes the person guess. This is also where SDD-derived knowledge earns
  its place: a cheap dongle reads one voltage, while the platform documents
  name, per car and per module, the whole battery-monitor dataset — state of
  charge, estimated temperature, quiescent current, cumulative charge and
  discharge, time in service, monitor resets, cold cranking voltage.
- Consequence: a rule in the knowledge layer says which identifiers are
  battery parameters and what each is for; the platform ingest records them
  per module, joining SDD's own byte description where it has one; the
  library gains a battery query; the shell gains a stepping service and the
  session bundle a `battery_reads` block the intake reads; the interface
  gains a card in the session column. Nothing is written: battery
  registration and monitor reset stay forbidden, and the reset **counter**
  is read, never set.

## What SDD says, measured

Read from the 45 platform documents on 2026-09-12, and from the DID
formatting document the catalogue is built from:

| | |
| --- | --- |
| identifiers a first word match found | 61 |
| of those, the battery: the curated table | 59 |
| module-identifier pairs, after the rule | 106 |
| programmes | 17 |
| modules that serve them, after the rule | `GWM`, `BCM`, `RSJB`, `BECM`, `FSJB`, `IPC`, `PSCM` |
| set type they arrive under | `NET` (the module's own set, under its "Additional PIDS") |
| a dedicated `type="BATT"` set exists | yes, and it holds **one** identifier — battery current — for `BCM`, `GWM` and `RSJB` in 30 documents |
| identifiers the DID formatting document also describes byte by byte | 18 |

The dataset itself, as SDD names it: state of charge (`0x4028`) and the
lowest it has been (`0x4035`, `0x41C3`); estimated temperature (`0x4029`);
current (`0x4090`, `0x402B`); quiescent current, low and high range and the
previous 15 minutes and 24 hours (`0x4025`, `0x41D0`, `0x401D`); cumulative
charge and discharge with the ignition on, off, and after shutdown
(`0x401E`, `0x4021`, `0x4026`, `0x401C`, `0x409E`); amp-hour charge loss
(`0x402E`) and the lowest calculated amp-hour value (`0x4047`); time in
service in days (`0x4027`); the number of battery replacement or monitor
resets (`0x4020`); estimated cold cranking voltage at the present state of
charge (`0x41EA`); battery type (`0x4058`, `0xEF19`); the generator's voltage
set point (`0x0304`); statistics blocks for charge balance, state of charge
and quiescent current (`0x41E4`, `0x41E5`, `0x41E6`, `0x414B`, `0x414C`,
`0xEEB0`, `0xEEB1`, `0xEEBB`, `0x40D7`, `0x4094`, `0x40A2`); monitor sensor
and alternator fault counters (`0x40FC`, `0x414D`); the quiescent relay box
and its event counters (`0x41EF`–`0x41FB`); the odometer at the last five
battery power shutdowns (`0x422C`); the second battery of a dual-battery car
(`0x41CD`, `0x41DA`); and, on the `BECM` of a hybrid, the traction battery —
temperature, state of charge, pack voltage, minimum and average module
voltage, variation in both, leakage resistance with the contacts open,
charge and discharge power limits, maintenance mode (`0x4800`, `0x4801`,
`0x480D`, `0x4814`–`0x4818`, `0x483E`, `0x483F`, `0x4840`, `0x4841`).

The two the word match found and the rule refuses are the turbocharger's
valve offset values, whose name contains "charge", and a parameter of the
`PCM` that shares a number with a battery one elsewhere. `PCM` is therefore
not in the list above at all: its only match was the turbocharger. That is
the double check of decision 1 doing exactly what it is for.

**What is not there.** SDD's 12-volt dataset names no *state of health* and
no *internal resistance*: the nearest thing it keeps is the estimated cold
cranking voltage at the present state of charge, beside the amp-hour charge
loss and the lowest calculated amp-hour value. Leakage resistance exists
only for the traction battery. This product will not compute a health
percentage out of parts SDD did not put together, and will not present one.
(Corrected 2026-12-15: neither of those two amp-hour values tells of wear.
See the last amendment below.)

**SDD's own voltage bands** live in its `BatteryMonitor.ini`: below 11.6 V
low, 11.5–13.0 V medium, above 12.8 V high (the overlaps are SDD's own).
They are a fact about SDD, not a measurement of a battery.

## Decisions

1. **What counts as a battery parameter is a rule, and it lives in the
   knowledge layer.** `knowledge::battery` holds the curated table:
   identifier, the role it plays, and whether it belongs on the card's face.
   A parameter is admitted only when the identifier is in the table **and**
   the name SDD gives it on that module names the battery or the charging
   system — the double check that keeps `0xDE05 Turbocharger valve offset
   values` out, which a word match on "charge" would have let in. An
   identifier outside the table is not a battery parameter, however it is
   named. The precedent is `ADR-0024`: the rule that tells a mileage from a
   counter lives beside the catalogue, not in the shell that draws the table.

2. **The ingest records them per module, as the platform document scopes
   them.** The DID formatting document describes the bytes of 18 of these
   identifiers but names no module for any of them, so its rows resolve as
   *insufficient evidence* and reach nothing. The platform document names the
   module, the programme and the breakpoint marker but not the bytes. Joined,
   they make a readable parameter: the platform ingest writes one
   `ParameterDefinition` per module and battery identifier, scoped to that
   module and that car, carrying the formatting document's own encoding and
   unit where it has them and the platform's own name and nothing else where
   it does not. The join is described in the record's own locator and
   description, as `ADR-0028` did when it pulled the configuration's titles
   from the text database.

3. **A value without a description of its bytes is shown as bytes.** 18
   identifiers decode into a number with a unit — state of charge in per
   cent, temperature in degrees with SDD's own −40 offset, current in amperes
   at 0.0625 per bit, time in service in days, cold cranking voltage,
   generator set point, and the dual-battery bits. The rest are shown as the
   bytes they are, under SDD's own name for them, which usually carries the
   unit in its text. Nothing is scaled by guess, and no unit is inferred from
   a word in a name.

4. **One operation, the stepping shape the product already has.**
   `BATTERY_STATE`, schema `prowlone.battery-state`, class `READ_ONLY`: one
   `ReadDataByIdentifier` per module and battery identifier, planned through
   the same resolver, executed through the same prepared transaction, each
   read leaving the record a single module read leaves, so the intake turns a
   tester's battery read into evidence exactly as it turns a passport read
   into evidence. The shell owns the plan and the rules; the interface owns
   the timer.

5. **The card judges nothing, and says whose words it uses.** The state of
   charge is drawn as a bar with its number; the groups sit in the battery
   panel, in the working area, because thirty-odd rows are a panel's worth
   of reading and not a rail's (the owner, the same evening: "картку між
   кроками і автомобілем зробити лише таку, а всі параметри вивести в
   основне поле"); a module that answers nothing says so;
   a module that answers nothing says so; a car whose data names no battery
   parameter gets the card with that sentence and no empty gauges. Where a
   band is shown behind the voltage, it is SDD's own band from its battery
   monitor's configuration, named as SDD's — this product does not invent a
   threshold, does not colour a battery red, and does not say a battery is
   bad. What it does say is when a reading was taken, because a battery
   reading five minutes old during a diagnostic session is a different fact
   from a fresh one.

6. **Nothing is written, and the word *reset* appears only as a count.**
   Registering a new battery, resetting the monitor, clearing the statistics
   and setting the battery type are writes; they are out of stage 1 and out
   of this ADR. `0x4020` is read as *how many times this was done*, and the
   architecture check keeps a write constructor out of the battery path as it
   does everywhere else.

## What this does not decide

- A health percentage of any kind, and any arithmetic that would produce one.
- Live repetition of the battery read at a cadence: `ADR-0022`'s live read
  already repeats identifiers, and whether the card should drive it is a
  separate decision, taken when a car has been seen.
- The legislated `0x42` control-module voltage of `ADR-0022` §7, which the
  standard-OBD panel already reads, joining the card.
- Anything about the traction battery beyond showing what `BECM` answers:
  no cell balancing, no capacity estimate, no range arithmetic.

## Built

**2026-09-12 — `IMPLEMENTED / FIXTURE_TESTED`.** Nothing has met a car.

- *The rule.* `knowledge::battery`: 59 identifiers with their roles
  and whether each belongs on the card's face, admitted only when the
  identifier is in the table **and** the name names the battery or the
  charging system. SDD's own voltage bands are recorded beside it as
  constants, named as SDD's, and no code applies them to a verdict.
- *The ingest.* `PlatformAdapter::add_battery` writes one parameter
  definition per module and battery parameter, scoped to the module, the
  programme and the marker. The exporter builds `BatteryFormatting` from the
  DID formatting document in its first pass and hands it over in the second,
  so 18 identifiers carry SDD's own encoding and unit and the rest
  carry the platform's own name and no encoding. Real source:
  1,486 battery records, 106 module-identifier pairs over
  17 programmes; the library re-exported to 355,112
  records (from 353,626), nothing rejected; the owner's copy re-stamped
  (code D9C9-6B50, valid to 2026-10-12).
- *The resolver.* Nothing new: the platform records are catalogue parameters,
  so the readable-identifier gate of `ADR-0012` admits a battery read exactly
  as it admits a passport read. `f10_uds_execution`'s list of what a module
  exposes now names the battery identifiers, which is the gate saying so.
- *The read.* `BatteryService`, operation `BATTERY_STATE`, class `READ_ONLY`:
  one request per module and identifier, every parameter of that identifier
  decoded from the one answer, `asked` and `answered` both counting reads
  (the mileage survey's lesson), every read leaving the record a single read
  leaves. The session bundle carries `battery_reads`; the intake reads them
  under `battery_reads[i].reads[j]` and records no value of the battery.
- *The card and the panel.* The card sits in the session column between
  the steps and the vehicle and carries only what a glance needs: a level
  bar with the state of charge, three tiles for voltage, current and
  temperature, the time the reading was taken, and the button that starts a
  run. Everything else — every group the rule names, SDD's own name for each
  row in the user's language where the dictionary has it, a switch for the
  rows that answered nothing, the modules the run could not plan — is the
  battery panel in the working area, beside the passport and the
  configuration. A refusal says why rather than hiding the button.
- *The bench.* Believable values for the identifiers the data can decode —
  78 % charged, 21 °C, 1.5 A into the battery, 10.9 V of cold cranking, 1287
  days in service, two monitor resets, 23 mA parked — every row marked
  `SYNTHETIC`, and the end-to-end run fails if the report ever says *good*,
  *bad*, *poor*, *healthy*, *replace* or *failing*.
- *Tests:* the rule's four, two platform goldens, the readable-identifier
  list, the shell's end-to-end bench run, the intake's own, and 7 interface
  tests (95 in all).

**Departures from the text above.** Decision 1 said the rule would be
curated from the identifiers measured on 2026-09-12; it is, minus the
quiescent relay box's four event counters being called `Drain` rather than a
group of their own, which would have been a group of one on most cars. And
decision 5 originally put the groups on the card itself; the owner saw the
first drawing and moved them to a panel, which is what is built — the card
is the indicator, the panel is the reading. Where that panel finally lives,
and whether it becomes a dashboard of its own, is his to settle in a later
pass.

See `CURRENT_STATE.md` for the state and `F9_SDD_KNOWLEDGE_INGESTION.md` for
the ingest slice's real-source numbers.

## Amendment, 2026-09-19: a low battery is a precondition of the session

- Status: **Accepted, 2026-09-19** — drafted on the owner's question of the
  same morning ("чи повинні ми виводити попередження при напрузі
  акумулятора менше порогової і пропозицію підʼєднати зовнішній блок
  живлення, так як робе це СДД") and accepted on his word the same hour
  («ок, потім за потреби поправимо візуальні рішення»): the mechanism is
  decided here, the look is his to adjust once seen.

### What changes

Decision 5 stands: the card judges nothing, the battery is never called
good or bad, nothing is coloured red for its health. What this amendment
adds is a sentence about the **session**, not about the battery — the same
kind of sentence as *the car stands still, the ignition is on and the engine
is off* in the consent of `ADR-0036`. A reading of the rail is also a fact
about whether the next read or write is safe to make, and SDD says so
before it starts a session; this product says it in the same place and for
the same reason.

1. **The line.** When the voltage the battery card holds — the headline
   `VOLTAGE` reading of the last `BATTERY_STATE` run, the one the card
   already shows and dates — lies in SDD's own *low* band, one line stands
   under the card: the voltage, the band named as SDD's, how old the reading
   is, and the request to connect an external supply before reading modules.
   In the reader's own interface language; the number and the band are
   SDD's.

2. **The number is SDD's, and it is already here.** The band is the one
   this record measured on 2026-09-12 from SDD's `BatteryMonitor.ini` and
   `knowledge::battery` has carried as a constant since:
   `SDD_VOLTAGE_LOW_MAX_MV`, 11.6 V. This product still invents no
   threshold. (On 2026-09-18 the assistant proposed the threshold as "ours,
   marked ours", not having reread this record; the record already held the
   right source, and the proposal is corrected here.) Only the low band is
   used: the medium and high bands and their overlaps are SDD's own and are
   not drawn as a scale.

3. **The same line stands in every stage-2 confirmation** while the
   condition holds. `ADR-0036`, decision 3, already puts the preconditions
   of an operation in front of the person before anything is sent, in SDD's
   own words where the data has them; this one joins them, sourced from
   SDD's configuration rather than from the module's data, because a clear
   or a routine on a sagging rail can leave a module halfway.

4. **Nothing is blocked.** The person decides, as SDD lets them decide.
   Failing closed is for procedures this product does not know
   (`DEVELOPMENT_PRINCIPLES.md`), not for a car whose battery is low. The
   line goes when a fresh reading is above the band, and says nothing while
   there is no reading at all: no reading is not a low reading.

5. **On the bench** the line appears when the synthetic reading is below the
   band, marked synthetic like everything else the bench answers, so the
   mechanism is run in without a car. The bench's voltage is chosen by its
   scenario, so both states are shown on every commit.

6. **The record needs nothing new.** `battery_reads` already carries the
   reading and the time it was taken, so a report already says at what
   voltage a session's reads were made; the line is the interface's and is
   not written anywhere.

### What this does not decide

- Joining the legislated `0x42` control-module voltage, or the live read's
  battery voltage, to this line: those keep their own rule — the person's
  limits of `ADR-0022` and F15 — and the question of one voltage for the
  whole screen stays where the record above left it.
- Any automatic re-read of the battery to keep the line current: a
  reading's age is shown, and refreshing it is the person's click, as
  before.
- Anything SDD does beyond the warning — it does not stop a session either.

### To build, on acceptance

The interface: one line under the battery card, and the same line in the
clear's confirmation (`ModuleDetails`), both from the card's own reading
and the constant the knowledge crate exports; three languages. The bench:
a scenario whose voltage is in the low band. Tests: the line with a low
reading, no line with a healthy one, no line with no reading, and the
confirmation carrying it. `SAFETY_BOUNDARIES.md` gains nothing: no
operation is added. `CURRENT_STATE.md` records it as built.

### Built, 2026-09-19 — `IMPLEMENTED / FIXTURE_TESTED`

Built the hour it was accepted; nothing has met a car.

- *The number.* `BatteryReadSnapshot` carries `sdd_low_voltage_max_mv`,
  filled by the shell from `SDD_VOLTAGE_LOW_MAX_MV` through
  `diagnostic-session`, which re-exports it: the interface holds no
  number of its own, and a snapshot without one says nothing.
- *The line.* `batteryPreconditionText` beside the rest of the battery's
  formatting; `BatteryPrecondition` under the header; the same text handed
  to the module panel and shown in the clear's confirmation beside the
  other preconditions. Amber, one sentence, three languages; a bench
  reading says *synthetic* on the end. Nothing is disabled by it.
- *The bench.* Every scenario ending in nine answers 11.2 V for `0x402A`,
  inside SDD's low band; every other scenario keeps 12.6 V. Scenario 0
  stays the vehicle in good order.
- *Tests.* The line with a low reading, none with a healthy one, none with
  no reading, none with no band; the synthetic mark; the clear's
  confirmation carrying it with the confirming control still enabled; the
  bench's two voltages (4 interface tests, 1 bench test).

## Amendment, 2026-09-19, later: the voltage comes from whatever read it

- Status: **Accepted, 2026-09-19** — on the owner's word («роби»), after the
  morning's amendment met his own car.

### What the car said

The precondition line above stands on the battery read's headline
voltage, `0x402A`. Asked on 2026-09-19, the owner's library declares
thirteen battery parameters for the X250's `RSJB` and `0x402A` is not
among them: the car's battery monitor, as SDD documents it, does not
report the rail's voltage. So on the owner's own car the card never showed
a voltage and the line could never appear, on the bench or on a road. The
synthetic fixture had the same gap, which is why the bench never noticed;
it now declares the voltage, and the bench's two voltages, 12.60 V and
11.20 V on a scenario ending in nine, are read through the whole stack in
a test.

What the X250 does answer with a voltage: the legislated OBD read, PID
`0x42` *control module voltage* (`ADR-0022` §7), and the live read of a
module's supply voltage, which the owner read himself the day before —
`PCM 0xDD02`, 13.50 V.

### What changes

1. **The voltage is the freshest of three readings**, each with the time
   it was taken: the battery read's headline voltage; the legislated
   `0x42`; and a live-read value in volts whose name is the battery's or a
   control module's voltage, the same words the live limits' starter
   suggestion recognises (F15). A reading without a known time is older
   than any reading with one. The adapter itself measures nothing: the
   Mongoose stack has no such read, and this record does not invent one.

2. **The precondition line stands on that reading**, in SDD's low band as
   before, and says which read it came from and how old it is.

3. **The battery key on the plate shows that reading** once there is one —
   "13.50 V" beside the cell — the owner's own words the same morning: «і
   виводити напругу на значок акумулятора після зчитування». Which read it
   came from is on the key's tooltip and in the line; the key itself keeps
   to the number. It judges nothing, as decision 5 says.

4. **Nothing else moves.** The card's state of charge still comes from the
   battery read alone; the live tiles keep the person's limits; the report
   already carries every one of the three reads with its time, so the
   line writes nothing.

### What this does not decide

- A voltage measured by the adapter at the connector: not available in
  this stack today. If the firmware is found to offer one, it joins as a
  fourth source, first in freshness because it is always current.
- Any automatic re-read to keep the line current: the person's click, as
  before, for all three.

### Built, 2026-09-19, the same day — `IMPLEMENTED / FIXTURE_TESTED`

- *The three sources.* `voltage.ts` chooses the freshest of the battery
  read's headline, the legislated `0x42` and a live supply voltage, each
  with its time; the OBD and live controllers keep the time of their last
  answer; the line and the key stand on the choice. Unit-tested on the
  three, on the tie and on the reading without a time.
- *The bench's rail follows the scenario on every read, not on the battery
  read alone.* On a scenario ending in nine PID `0x42` answers 11.2 V and a
  live read of a module's supply answers 11.2 V, as `0x402A` does: one rail,
  one number, so the line appears on the bench for a car whose battery
  monitor declares no voltage of its own — the owner's X250 among them,
  which is what the amendment was written for. A sensor channel keeps its
  band; every other PID its value. Tested in the bench crate on the three
  reads, and through the whole stack in the shell: `0x402A` and `0x42` on
  scenario 9 and on the default, 11.2 against 12.6 and 14.0 V.
- *Decision 3, amended at the screen the same afternoon* («перенести в
  батарейку, жирним шрифтом і при наведені мишкою на батарейку міняти на
  прочитать»): the voltage is carried on the cell, in bold, not beside it,
  and gives way to the cell's word — *Read*, or *Stop* while a read runs —
  while the pointer is over the cell or the focus is on it, so the key
  still says what it does. A cell that cannot read keeps the voltage.
  Where the reading came from stays on the cell's tooltip.

## Amendment, 2026-11-15: the voltage at the connector, from the adapter, always on

- Status: **Accepted, 2026-11-15** — written at the owner's word («Так,
  пиши») after the research he ordered («Так, починай»), accepted the same
  afternoon («Приймаю, будуй»).

### What the tester asked, and what this record had got wrong

The first tester, after his second session on build 1.2.9 (2026-11-15),
asked for "a battery voltage indicator similar to SDD". The product has one
— the battery key of this record — and in his session it stayed empty: it
fills only from a battery read, the legislated `0x42` or a live supply
voltage, and his session ran none of them. Two lines of this record made
that so, and neither was analysed when it was written:

- "The adapter itself measures nothing: the Mongoose stack has no such
  read, and this record does not invent one" (2026-09-19, later). Nobody
  had looked. The vendor library reads the voltage at the connector with
  one value command (`docs/evidence/MONGOOSE_VBATT_2026-11-15.md`).
- "Any automatic re-read to keep the line current: the person's click, as
  before" — written under *What this does not decide*, an open question,
  and later read back as a rule. It was never weighed against what SDD does
  or against the owner's own word that opens this record: the battery is a
  critical reading, especially while working with a scanner.

### The analysis

- **What SDD does.** It shows the voltage at the connector the whole time
  the adapter is on the car, without asking a module. That is the J2534
  `READ_VBATT` the adapter answers from its own measurement of pin 16.
- **What the goal needs.** The product replaces SDD; every read it makes
  depends on the rail, and a module that falls silent because the battery
  sagged looks, without the rail beside it, like a module that is not
  there — the tester's own reason for asking, on a day he had run the
  engine because the battery was low.
- **What it costs.** One value command, `cGetValue` with value id 3, on
  the device route: no channel, nothing on the bus, nothing asked of a
  module. A read of a value the adapter already holds.
- **What could go wrong.** The record is read from the library's code, not
  seen on a wire; a wrong record draws the firmware's refusal in words, as
  every wrong record has (`ADR-0043`). A command that is answered late on a
  busy link (the tester's engine-running minutes, 2026-11-15) must not hold
  up a read: the voltage is asked between operations, never inside one.

### Decision

1. **A fourth source, the adapter, first in freshness.** While the adapter
   is connected the product asks it for value id 3 (`cGetValue`, route
   `01 00`/`00 00`, body `03 00 00 00`) and shows the answer, in volts to
   one decimal as the library rounds it, on the battery key, with the time
   it was read. The three sources of the amendment of 2026-09-19 stay; the
   freshest still wins, and the adapter's is the freshest whenever there is
   one. The tooltip and the precondition line say "measured by the adapter
   at the connector".
2. **Always on, between operations.** Once after the connect, then every
   five seconds while no operation holds the adapter, and once after every
   operation ends. Never inside an operation, never during a capture or a
   live run (the live run's own supply voltage is the reading then). The
   person does nothing to keep it current.
3. **Read only, one value.** The command is built in one function, its
   value id a constant `3`. No constructor names `cSetValue` (`0x000B`),
   value id 2 (the programming voltage) or any other value id. The
   architecture guard gets that rule in the commit that adds the command.
4. **Refusal and silence are said, not guessed.** A status other than 0 is
   shown as the firmware's words with its name from the status table, the
   key keeps the last good reading with its age, and the source is dropped
   for the session after the firmware says the parameter is not supported.
   A wait that times out leaves the reading as it was, with its age.
5. **The record carries it.** Each adapter reading goes into the session
   bundle with its time and status, like the other three sources; the
   report intake ignores it as it ignores the battery read (the state of
   one car on one day).
6. **The bench answers as the firmware is read to.** 12.6 V by default,
   11.2 V on a scenario ending in nine, as the other sources do; "not
   supported" on a scenario the tests choose.

### Validation

- `IMPLEMENTED` / `FIXTURE_TESTED`: the record byte for byte against the
  evidence, the answer's status and value, the rounding, the cadence and
  its pauses, the refusal and the timeout, the guard's rule shown failing
  on a `cSetValue` put in its place.
- `HARDWARE_CONFIRMED` — **the gate before a tester gets the build**, on
  the owner's adapter in USB, nothing on the OBD side, when he says so: the
  command answered with status 0, and a value at or near zero with no
  voltage on pin 16. Body +8 of the answer recorded, whatever it is.
  *Measured 2026-11-15 and 2026-11-27, 128 reads over two sessions:*
  *status 0 every time, body +8 always `0x00000003` (the value id, as*
  *guessed above — now an observation, still not a meaning), and the value*
  *not near zero but wandering 0–7.9 V, every raw value a whole multiple of*
  *35.44 mV. The exchange is confirmed; the value on a bare adapter is*
  *noise, and nothing was proven about its scale either way. The owner's*
  *decision (2026-11-27): shown as the firmware gives it, no hedging note;*
  *the tester's car session decides.*
- `VEHICLE_CONFIRMED`: a tester's session — the key showing a voltage from
  the connect on, and the same rail within a few tenths of a volt as the
  legislated `0x42`, read in the same session.

### What this does not decide

- The other voltages the library names (`READ_CH1_VOLTAGE`…,
  `DT_READ_V_VEHICLE`, `READ_V_J1962PIN1`): not needed for this, not read.
- A warning sound, a colour beyond the precondition line's: the key judges
  nothing, as decision 5 of this record says.

### Built, 2026-11-15 — `IMPLEMENTED` / `FIXTURE_TESTED`

Accepted the same afternoon on the owner's word («Приймаю, будуй») and built
in one change:

- *The command.* `passive.rs` builds the one value read,
  `connector_voltage_request`, its value id the constant 3, and reads the
  answer where the library reads it (status at body +0, the word at +8, the
  value at +12); a golden test holds the request byte for byte against the
  evidence. `read_connector_voltage` asks it on the device route, refuses
  while a channel is open, and leaves the last operation's trace as it
  found it.
- *Between operations by construction.* The shell's `read_adapter_voltage`
  takes the adapter only with `try_lock`: while an operation holds it the
  answer is `BUSY` at once and nothing is asked. A status of 1 — the
  library's "not supported" — ends the asking for the connection.
- *The interface.* `useConnectorVoltage` asks on the connect, every five
  seconds, and again when a recorded operation ends; not during a live run
  or a capture. The reading is the fourth source of `voltage.ts`, said as
  "measured by the adapter at the connector" in the three languages; a
  refusal or a silence keeps the last good reading with its age, a
  disconnect forgets it.
- *The record.* Every answer the adapter gave joins the session bundle as
  `adapter_voltage_reads` (the last 5,000), which never makes a report
  available by itself; the intake ignores it.
- *The bench.* `BenchBus::connector_millivolts`: zero for an empty bench —
  an adapter with nothing on its OBD side — and, for the vehicle, the rail
  PID `0x42` reads on the same bench, 14.0 V or 11.2 V on a scenario ending
  in nine. Decision 6 above said 12.6 V; the bench's `0x42` is 14.0 V, and
  one rail is one number, so the bench follows `0x42`.
- *The guard.* `cGetValue` built once, in `passive.rs`, with value id 3; no
  `cSetValue`, no `0x000B`, no programming voltage, no other value id — the
  rule shown failing on value id 2 and on a `cSetValue` constant.

Building it found a defect older than this record: the guard's rule that
keeps protocol, transport and programming code out of `sdd-ingest` had
every pattern wrapped in a backspace character instead of a word boundary
since the first public snapshot (2026-09-06), so it matched nothing. The
same tool escaping did it to this rule's first draft. Both corrected; the
revived rule tests code, not comments (the two comments it found say VBF
names and flash lists are *not* read), and was shown failing on a forbidden
word put in the crate's code. No other tracked file carries a control
character.

What the bench cannot show is the adapter's own answer: the gate on the
owner's adapter, USB only, comes next.

## Amendment, 2026-12-15: the bytes the module's own index describes

On the owner's word («Так, роби»), after the second tester asked why twelve
of the fourteen battery values his L322 of 2012 answered had no layout.

The decision above joins the platform document, which names the module, with
the DID formatting documents, which describe the bytes. For most battery
identifiers of the BCM and the GWM those documents say nothing. The module's
own index does: `MDX_BCM.xml` of the same programme-year gives each
identifier's size, its field, its step, offset and unit, or the names of its
values. The export had read those documents for what a module accepts
(`ADR-0035`) and passed the rest by, on the note that the readable half was
already in the library. For the battery it was not.

1. A battery parameter nothing else describes takes its bytes from the index
   of the same module, the same programme and the same model-year marker, and
   keeps the platform document's name. From another year or module nothing is
   borrowed: the quiescent current's offset is -250 mA on one car and
   -1000 mA on another.
2. The value is the count times `RESOLUTION` plus `OFFSET`. That is the
   documents' own arithmetic: `RANGE_LOW` is the offset, and `RANGE_HIGH` is
   the largest count so scaled.
3. Only a layout with one reading is taken: one field that is the whole
   answer, an unsigned number or a list of named values. Where a field lies
   inside a longer answer, a signed number and a `DATA_REVERT` are not
   established, and such an identifier is shown as bytes, as before. Two
   documents of one module that disagree leave none.

`IMPLEMENTED` / `FIXTURE_TESTED`. No car's value has been set against a meter
or another tool with it.

## Amendment, 2026-12-15, later: what a value is, in JLR's own words

The owner's second application was given a page for the battery the same day,
and a grade of its own to put on it. Before `Amp Hour Charge Loss` was taken
for wear there, its description was read, and it says something else. This
record had taken it for wear since 2026-09-12.

### What the documents say

A module's own document gives each identifier a `NAME`, a `DESCRIPTION` and a
unit. This product had read the name, and since the amendment above the unit.
All three were set against each other in every document that holds a battery
identifier of decision 1:

- `0x402E`, *Vehicle Battery - Amp Hour Charge Loss*, is described as *Battery
  Charge Input - Pre PDI (Ah)* in 55 of its 56 documents, and the 56th has the
  two the other way round: the charge the battery took before the car's
  pre-delivery inspection. SDD says as much elsewhere. It keeps the value as
  `AMP_HR_COUNT`, and the ampere-hour count it can switch off (`0x4062`) it
  calls the *manufacturing battery ampere hour counter*.
- `0x4047`, *Lowest Calculated Amp Hour Value*: the description repeats the
  name. What it is the lowest of is `UNKNOWN`.
- `0x4027`, the time in service, is in days in the unit field of all 58. The
  library's record comes from the DID formatting document, which gives it
  SDD's word for no unit.
- `0x401C`, `0x401E`, `0x4021` and `0x4026`, the cumulative charge and
  discharge, are `(AH/90)` in the words of all 57. Their unit field says `%`
  in 34 (the BCM and the RSJB), `Cn` in 22 (the GWM) and nothing in one, at
  the same step in all of them.

### Decision

1. **The description decides what a value is for and what it counts in; the
   name stays SDD's.** `0x402E` and `0x4047` leave the group of ageing for
   what the car remembers. Ageing keeps the cold cranking voltage and the
   fault counters, and no ampere-hours.
2. **`0x402E` is shown as what it is**, in the three languages: *Battery
   charge input before the pre-delivery inspection (PDI)*. SDD's name stands
   beside it on the battery panel and on paper, because that is what a person
   finds in SDD; every record keeps it as the row's name.
3. **The time in service is in days, and the four counters in multiples of
   90 A·h**: `41.3 × 90 A·h`. The number is left as SDD shows it, so that the
   two can be set side by side, and the unit says what it multiplies.
4. **The rule lives in the knowledge layer and is applied where every read
   takes its list of values**, so a single read, a live read, its spreadsheet
   and the bench say the same. The library's record keeps what its document
   says. Nothing is exported anew, and a library already issued reads right.

### How sure the 90 A·h are

By the documents, not by a car. For them: the description; `Cn`, which JLR
uses in one other place, for a battery capacity that runs from 0 to 1, in
whole capacities and not in per cent; SDD's own names for the four values,
which end in `_CN`; and the BCM's record `0x41C3`, which repeats the four at
the same step with no unit, beside a state of charge in per cent. Against
them: the `%` of 34 documents, and of SDD's own battery screen for the X250.
By the per cent each value would be a hundred times smaller. One car decides
it: 20 mA over a year is 175 A·h, which `0x401C` would show as 1.9 by the
description and as 195 by the per cent. A battery read that holds `0x401C`,
`0x4025` and `0x4027` is enough.

### Names that say less than the description, listed and left as they are

- `0x401D` and `0x41D0`, *Quiesent Current - High Range*: the average of the
  last 15 minutes, in amperes.
- `0x4025`, *Quiesent Current - Low Range*: the average of the last 24 hours,
  in milliamperes.
- `0x4020`, *Number Of Vehicle Battery Replacement Resets*: the number of
  battery monitor resets, whatever each was done for.
- `0x41C3`: the platform documents of the L319 of MY10 and MY12 call it
  *Lowest state of charge*, and that car's BCM document does not hold it. The
  BCM documents of 18 later programme-years describe a record of 17 bytes and
  ten values under the number. What an L319 answers is `UNKNOWN`.

`IMPLEMENTED` / `FIXTURE_TESTED`. No car's value has been set against a meter
or another tool with it.

## Amendment, 2026-12-19: the end of the adapter's scale is not a voltage

Status: accepted on the owner's word («Так, робимо», 2026-12-19), with the
five faults a third tester had found.

That tester's adapter answered the connector voltage 777 times in five
sessions, 36,264 mV every time, status `eSuccess`, while the car's own modules
said 13.5 to 13.9 V. The window showed it as the battery.

The 75 other different values that two other adapters have given, in every
session at hand, are whole steps of 35.4487 mV, none further than 0.026 of a
step from one: the adapter counts in ten bits. 36,264 is the 1,023rd step, the
last there is. An adapter that answers it has said that its scale ended, not
what stands at the connector. Why this one's does is `UNKNOWN`.

1. **The last step, or anything above it, is not a measurement**, on any
   adapter. The answer has a state of its own, `OFF_SCALE`, beside `REFUSED`
   and `UNSUPPORTED`, and carries no number: a reader of the snapshot that
   does not look at the state finds none to take for the battery's. What the
   adapter answered is in the message, and in the session's record.
2. **It is asked again as before**, every few seconds: one command, and the
   first measurement that comes is taken.
3. **The key on the plate says `— V`** while no read has brought a voltage, and
   its tooltip why. A voltage from the battery read, the legislated OBD read or
   a live read stands there as it always did.

The rule is in the core, so both applications have it (`ADR-0047`).
`IMPLEMENTED` / `FIXTURE_TESTED`: the bench answers with the last step and
with the one before it. The answer itself is a car's, of 2026-12-17.

## Amendment, 2026-12-22: under 9 V the cable is in no car

Status: accepted on the owner's word («Так, роби», 2026-12-22), the day ProwlOne DX
met a real cable for the first time (journal, 2026-12-22, afternoon).

His MongoosePro JLR in a computer, nothing at its other end: every answer of the
connector voltage was `eSuccess`, and the window showed 130 of them in turn,
between 0 and 7.9 V, half at 1.1 V or under. The pin the adapter measures stands
open there, and what it reads is noise. The window took it for the battery's,
asked for the ignition and warned of a low battery. A car's battery reads about
12 V: 11.7 V with the engine off on the tester's car of 2026-11-30.

1. **Under 9,000 mV there is no battery at the connector**, on any adapter. The
   answer has a state of its own, `NO_BATTERY`, beside `OFF_SCALE`, and carries no
   number; what was measured is in the message and in the session's record.
2. **9 V stands between the two with room on both sides**: 1.1 V above the highest
   noise seen, about 3 V under a flat battery. A battery flat to under 9 V is said
   the same way, and the words say both.
3. **ProwlOne's key says `— V`** while no other read has brought a voltage, and its
   tooltip why. ProwlOne DX says that the cable is in no car and asks the car
   nothing until a battery is seen (`ADR-0049`, amended the same day).

SDD too tells the person to put the cable into the car's connector; the voltage at
which it does so was not found in its data, so the number is this measurement's.

`IMPLEMENTED` / `FIXTURE_TESTED`: the bench at 7.9 V, at 0 and at 9 V.
`HARDWARE_CONFIRMED` with the same cable in no car the same day: every answer
`NO_BATTERY`, between 35 and 5,671 mV, and no number handed on.

## Amendment, 2026-12-26: a car without the battery's sensor measures nothing

Status: accepted on the owner's word («так, виправляємо всі три», 2026-12-26).

The BCM of a Discovery 4 of 2010 answered 13 of its 19 battery values: a charge of 90 %,
no current, no day of service, a drain whose raw zero scales to -250 mA, byte for byte the
same twelve minutes later and with the engine running (2026-12-24). Its configuration holds
the row of the battery monitor's sensor and says: without. On the X152 whose values were
alive on 2026-12-20 the same row says: with. SDD's data gives it to 40 of the 47
programme-years that have a configuration. Shown as measured, these numbers made a battery
nobody measures look drained.

1. **The car's own configuration says whether the sensor is there.** Where it says that
   there is none, a value the sensor measures, or one counted from what it measures, has no
   value and no name, and its note says why. What the module answered stays in the record as
   the bytes it is.
2. **The answer has a field of its own**, `sensor`: yes, no, or nothing, where no
   configuration has been read or it has no such row. Nothing is taken from silence: then
   the values are shown as before.
3. **It belongs to the connection the configuration was read on**, as the configuration
   itself does. A configuration read after the battery puts the battery's read of the same
   connection right, in the window and in the session's record.
4. **What no sensor measures stays**: the type and the capacity the car was told of, the
   generator's set point and its faults, a second battery's faults, what the relay box
   counts, the odometer at the last shutdowns, a hybrid's traction battery.
5. **`0x402A` goes with the sensor's values.** The documents call it the vehicle battery
   voltage and no more; no car without the sensor has answered it. The connector voltage is
   the adapter's and is not touched.
6. **No grade without a measurement**: ProwlOne DX gives such a battery none (`ADR-0049`)
   and says that the car has no sensor for it.

`IMPLEMENTED` / `FIXTURE_TESTED`. The bench always has the sensor, so that a whole battery
can be seen on it. Set against that car's recorded session, eleven values lose their number
and the declared type stays.
