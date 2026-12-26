# ADR-0024: The odometer, read from every module

Status: accepted, 2026-09-11. The owner's idea, taken after the catalogue was
read for whether the data supports it.

## Context

A car's mileage is not kept in one place. It is written by the instrument
cluster, and it is also written, independently, by modules that have no
business displaying it: the engine and gearbox controllers, the anti-lock
brakes, the airbag module, the parking-brake module, the tyre-pressure
module, the steering-angle sensor, the doors, the gateway, the telematics
unit. Each keeps its own count because each needs to know how far the car has
gone — for service intervals, for wear models, for its own fault histories.

Mileage fraud works because a tool rewrites the places the tool can reach.
The cluster always; the engine controller often; the other forty modules
almost never, because writing them is slow, model-specific, and pointless for
the seller. The disagreement is then the record of what happened.

**The catalogue was read before this was decided.** Of 15,281 identifier
parameters SDD describes:

| what | where |
| --- | --- |
| `0xDD01` **Total distance**, km | declared for **92 module families** over 21 vehicle programmes — ABS, PCM, TCM, RCM, IPC, PBM, TPM, SASM, AWDCM, GWM, TCU, the door modules, HVAC, the parking-aid module, and on down |
| `0x61BB` **Odometer store**, km | the instrument cluster, 23 records |
| `0xD018` / `0xD019` first and latest CAN-signal-timeout event log | each stamps the total distance at the moment of the event |
| `0x1EC2`, `0x1ED0`, `0x1EC9`, `0x1ECF` | gearbox stall, failed drive-gear selection, delayed park engagement, driver's door auto-park — each records **the odometer at the time of the incident** |
| `0xD91C` Revised Jaguar flight recorder data | carries an odometer field |
| SAE J1979 PID `0xA6` | the legislated odometer; already decoded by `obd-j1979`, rarely supported on SDD-era cars, free to try |

The event histories are the sharper instrument. A gearbox-stall record at
250,000 km on a car whose cluster reads 120,000 is not a disagreement between
counters; it is a reading from a future the car has not reached.

This is also the first capability the product would have that serves someone
who does not own the car yet. A cheap dongle reaches the engine controller at
a standard address and nothing else — it cannot ask forty modules anything.
Reaching every module on every bus is the whole reason this project exists.

## Decision

1. **One new operation, `MILEAGE_SURVEY`, of class `READ_ONLY`.** It reads
   identifiers the product is already permitted to read, from modules the
   survey already knows how to reach, with the same `prepare` step every
   single read passes. No new service, no new addressing, nothing written.
   It is the network check of F10 with one identifier instead of fault codes.

2. **Every module the survey can reach is asked.** The set is not chosen by
   hand: the point is breadth. For each surveyed module the loaded library
   lists `0xDD01` (or the cluster's `0x61BB`) for, a read is prepared and
   executed. Modules the data does not describe are not asked and are not
   counted against anything.

3. **The table reports, with the arithmetic done.** One row per module:
   its acronym, the identifier asked, what came back with the catalogue's
   own unit, and **the difference from the highest reading found on the
   car**. The difference is arithmetic over two numbers this product read
   itself — it is a fact about readings, not a claim about a person, and
   hiding it would only make a human subtract six-digit numbers in their
   head. The highest reading is the reference rather than the cluster's,
   because the cluster is precisely what gets rewritten; the cluster's row
   is marked as the number on the dashboard.

4. **Event stamps are shown as what they are.** A recorded incident carries
   a mileage and is not a current odometer, so those rows sit apart, each
   with its event named and its own difference: *mileage at the event minus
   the current highest reading*. A positive number there is an event the car
   has not yet driven to.

5. **No verdict is printed, ever.** The word for what a difference might mean
   does not appear in the product: not "tampered", not "rolled back", not
   "suspicious". A number in a column is the whole of what is claimed.
   One line under the table states the honest causes of disagreement — a
   replaced module is the common one, and a used cluster, a replacement
   gearbox or an airbag module fitted after a crash all disagree lawfully.
   Whoever reads the table draws the conclusion; the product does not.

6. **Silence is silence.** A module that does not answer is recorded as not
   answering, and a module that declines is recorded with its refusal. A
   zero in a mileage column would be a lie about a car, so nothing that did
   not answer gets a number.

7. **What must not be mistaken for an odometer.** `0xF421` *Distance
   travelled since the malfunction indicator lamp was activated* is a
   legislated counter that resets with the codes; it says nothing about a
   car's life and is excluded by name, not by pattern. Any parameter whose
   name carries *since*, *trip*, or *lamp* is excluded the same way. A
   feature that confuses those with an odometer would deserve the distrust
   it earned.

8. **The readings are evidence of exactly what a read is evidence of.** Each
   row goes to the session report with its module, route, identifier, raw
   bytes and decoded value, carrying the marks any single read carries. On
   the bench everything is `SYNTHETIC` and the intake refuses the bundle, as
   it refuses any bench bundle. A mileage survey from a car proves the
   modules answered as recorded; it does not make anything
   `VEHICLE_CONFIRMED` on its own.

9. **Where it lives.** The shell composes what exists: the survey for the
   module list and routes, `ModuleReadService::prepare` per module, the
   adapter service per request, the catalogue for the decode. The
   `JLR KNOWLEDGE != PROTOCOL != TRANSPORT != UI` line holds unchanged, and
   no new crate is needed.

## Consequences

- A careful forger who writes every common identifier in every module still
  passes. Ninety-two modules and the event histories make a complete job
  expensive and an incomplete one visible; that is the honest limit and both
  tester guides will say it in the same change that ships the feature.
- The product acquires a use before ownership: a person going to look at a
  car has a reason to install it. That widens who the tester programme can
  reach, which is the constraint the roadmap names first.
- Every report tells us which modules actually answered on which programme —
  something SDD does not record and only cars can teach.
- The run puts one request per module on the bus, once. It is the network
  check's traffic, not a live read's.

## Built, 2026-09-11; read by the intake since 2026-09-12

The survey keeps, per read, the record a single module read leaves, and the
intake reads it as `mileage_surveys[i].reads[j]` through the builder a
module read goes through — so a survey of forty modules is forty pieces of
evidence that those modules answered at those addresses on those routes,
and nothing about mileage, which was never evidence of anything. Two
faults of the first build were found by the review of 2026-09-12 and are
in `CURRENT_STATE`: the reference mixed units, and the report's rows were
not marked on the bench.

## What this does not decide

- **Writing a mileage anywhere.** Not now, not in stage 2, not with a
  confirmation dialog. Correcting an odometer is the fraud this feature
  exists to expose, and the product will not gain the ability to commit it.
- **A judgement, a score, or a flag.** No traffic light, no "risk", no
  percentage. If a later version wants to say something about a set of
  readings, that needs its own ADR and its own evidence.
- **Units.** The catalogue's unit is shown as the catalogue gives it, and a
  record without scaling shows raw counts labelled raw. Converting between
  kilometres and miles, and deciding which a given market's module means, is
  a separate question that needs a source better than an assumption.
- **A vehicle history.** One reading is one moment. Nothing here builds a
  timeline, and the report carries readings, not a story.

## Amendment, 2026-12-05: the readings are set against the car's own counts

### What a car showed

The first mileage survey from a car — the first tester's L319 of MY10,
2026-11-15, 46 reads — gave 20 running totals. Eighteen modules answered
`0xDD01` with the same three bytes, `02 4A 76`, 150,134. Two rows stood
apart, and neither was the car's doing:

- **The ABS: 15,013.4 km**, a difference of −135,120.6. The module sent the
  same `02 4A 76` as the others. SDD's data gives the ABS's `0xDD01` another
  converter than theirs, `CVT_N_DIST_FLR_ODOMETER`, whose multiplier in
  SDD's own definition is 0.1; the others have `CVT_N_KM_OFF_0_RES_1`. The
  export is faithful and the decoder did what the data says. The data is
  wrong for this module of this car. It gives that converter to the ABS's
  `0xDD01` in sixteen programmes, and to a few other modules besides;
  whether it is wrong there too is not known.
- **The parking brake: 19,062 km**, a difference of −131,072. It answered
  `00 4A 76`: the lower sixteen bits of the others' count, which is what a
  counter that begins again after 65,535 holds.

Under decision 3 both read as a module a hundred thousand kilometres
behind the car — on a car whose every other module agrees.

### Decision 10 — a count several modules hold alike is one odometer

Accepted by the owner on 2026-12-05, after the question whose division it
was had been answered from SDD's own definition: not this product's, so
not simply undone. Within one survey of one car, and from nothing but that
survey's own answers:

1. The count that the most modules hold — at least two, and more than any
   other count — is the car's.
2. A running total whose module holds that same count under another scale
   is shown as most of those modules read it. Its note says how many they
   are and what the catalogue's scale would have made of it. The count and
   the answer's bytes stay in the row as they came.
3. A running total whose count is the lower sixteen bits of the car's is
   not compared: it carries no difference, and its note says what it is.
4. A count no other module shares is left exactly as the catalogue scales
   it, and its difference is decision 3's. Nothing is inferred from a
   number that stands alone; that is the case the survey exists for.
5. The highest reading is named after a module that reads it so itself,
   never after one shown as the others read it.
6. The mileage at an event is not looked at: it is another day's number.

No verdict is printed, as before: the notes say what the numbers are, not
what anyone did. The catalogue is not corrected and the library is not
re-exported; the same parameter read elsewhere — in the live read — is
still scaled as SDD's data says. A correction of the data itself, for the
modules a car has shown, is a question for the knowledge base and is not
decided here.

### Built, 2026-12-05 — `IMPLEMENTED` / `FIXTURE_TESTED`

`mileage_service.rs`: each reading is kept as the catalogue scaled it, and
the rule is worked out afresh from those after every read, so a reading
that arrives late changes the outcome and no note is ever stacked on a
rewritten row. Five tests on the car's own numbers: the same count read as
the others read it; the lower part not compared; a lone count, two counts
with no lead and one count split one to one all left alone; an event never
touched; the differences followed read by read. The interface says both
notes in English, Ukrainian and Russian, and the printed report carries
them beside the value. Run once over the whole survey of 2026-11-15: two
rows of 46 change, the ABS and the parking brake; nineteen of twenty
running totals stand at the highest.

## Amendment, 2026-12-19: the odometer the cluster keeps, on every car whose cluster declares it

The table above counts 23 records of `0x61BB`, the cluster's own odometer,
because that is how many the catalogue holds. SDD itself reads it from more
cars: the cluster's own module index declares the identifier on **41 of the
44 programme-years** that have one, every time in the same way - three bytes,
kilometres, readable in the default session - and on nineteen of them the
catalogue does not name it. Those are the Discovery 4 and the Range Rover
Sport of 2010 and later, every Range Rover of the L322 and the L405, the XK,
the XF of 2010 and later and the XJ: on them the survey asked forty modules
and not the one the driver looks at.

### Decision 11 - the module's own index gives it where the catalogue does not

The module index reader takes this one identifier from the readable half,
for the instrument cluster alone, in the catalogue's form. Where the
catalogue names it for the programme-year, its record stands alone. Nothing
else of the readable half comes with it.

### Decision 12 - an empty store is not a mileage

SDD takes the cluster's odometer for empty when it reads all zeros or all
ones. The survey does the same, and takes all ones for empty in any module:
it is the largest count three bytes hold, 16,777,215 km. Such a reading has
no value and no part in the comparison, its note says that nothing is stored,
and its bytes stay in the record. A zero in another module is left as a zero:
a module replaced by a new one counts from nothing.

The cluster's row carries the name of what it is; a running total, which
nearly every module keeps, carries none.

`IMPLEMENTED` / `FIXTURE_TESTED`; no car has been asked by a build that
holds these records.

## Amendment, 2026-12-20: the cluster's own store, whichever way round it is written

The first car asked for `0x61BB`, an X152 of MY14, answered `DD 9D 00` where 26
modules, the cluster among them, answered `0xDD01` with `00 9D DD`. The survey
read the store as it reads every count, first byte first, found 14,523,648 km,
named it the highest reading of the car and set every module fourteen million
behind it.

SDD's module index says three bytes and no order. Its procedure for a newly
fitted cluster says more: the count it takes from the BCM, where it cannot take
the old cluster's, has its first byte and its third exchanged before it is
written there, on 29 programme-years, the L319 of 2010 and later among them. On
the four older ones that reckon with the store at all it is used as it stands.

### Decision 13 - the car says which way round

The cluster's store is read both ways and set against the car's own count
(decision 10): the way that gives that count is the right one, the row is shown
as the others read it, and its note says that the bytes stand the other way
round. Where neither way does - a cluster from another car, or one that was
written - the row has no value and no difference, its note names both figures,
and it is never the highest. With no count of other modules to ask, the same.

The highest reading is never one that is not compared, whatever the reason.
Which order a programme-year has could be carried by the library, from that
procedure, so that a store that stands alone gets its value too; that is for the
next export and no copy is issued for it.

`IMPLEMENTED` / `FIXTURE_TESTED`, on the numbers the car gave.

## Amendment, 2026-12-26: who kept silent to the check is not asked again

In six runs on three cars not one module that was silent to the check answered a mileage
or a passport asked after it, and not one that had answered was silent to them. Each silent
one costs its time-out for every value asked of it: 40 of the 41 seconds of a mileage, 323
of the 333 of the passports, on a Discovery 4 of 2010.

### Decision 14 - the check says who is there

1. The core remembers which modules answered and which kept silent, for the connection it
   heard them on. A refusal is an answer. The last read of the fault codes has the last word;
   any other read marks only a module nobody has asked yet.
2. The mileage, the passports (`ADR-0027`) and the battery (`ADR-0030`) pass a silent
   module over and say so: the mileage and the battery by a row with the reason, the
   passports by a list. A read not made is not counted among the planned.
3. A new check asks every module again; a new session or a new connection forgets. Where no
   module of the car has answered on the connection, all are asked: the ignition was off,
   and the silence says nothing of them.
4. A module read by itself, by hand, is always asked.

What this leaves: after a check with the ignition off to which some modules did answer, the
others count as silent until the next check, though the ignition be switched on.

`IMPLEMENTED` / `FIXTURE_TESTED`.
