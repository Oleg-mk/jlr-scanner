# Capability matrix: SDD 169 against ProwlOne

What a person gets from SDD at its fullest, and what of it is here. Written 2026-09-12 at the owner's request; gone through anew on 2026-12-26 from SDD's side - its own screens, its menus and its programs - where until then it had been made of the names of its parts, and two functions stood here as "not found" that SDD has a screen for.

**This is the measure of the product.** The owner, 2026-12-26: «ми знову будуємо додаток відштовхуючись від авто а не від сдд», and then «Так, від SDD». Work is chosen, planned and reported by the rows of this page: which function of SDD's is here, how much of it, what is left. `ROADMAP.md` decides the order, `SAFETY_BOUNDARIES.md` what never happens.

## How it is kept

- **A row is a function, never a car.** What differs between cars is in SDD's data, and one code reads it for all of them. Which way has answered on a car stands in `CURRENT_STATE.md`, by way; it neither adds to a count here nor takes from it.
- A piece of work that changes what the product does changes its row in the same commit.
- The numbers are counted from the rows by `node scripts/capability-map.mjs --write`, never typed; `scripts/check-architecture.mjs` fails when they disagree.
- Before a version goes out every row is gone through, and the version is named here: **gone through for 2.2.10**. The same check fails when the version has moved on and this line has not.
- What is added to a function SDD has too, and what SDD has nothing for, is told in `BEYOND_SDD.md`, line by line: what SDD does there and what is done here. The work that adds something writes its line there in the same commit.
- There are two applications over one core. A row says which of them shows a thing where it is only one.

| word | meaning |
| --- | --- |
| `yes` | SDD does it: seen in its data, its menus or its own screens |
| `built` | done here, `IMPLEMENTED / FIXTURE_TESTED` at least |
| `partly` | part of it is done; the note says which part. Words alone never make a row `partly` |
| `shown` | told in words, step by step, as SDD does it; nothing of it is run. *In part* where only some of it is told |
| `stage 2` | stage 2 of `ROADMAP.md` — service functions, its own ADR and safety class first |
| `stage 3` | stage 3 — configuration; `ADR-0005` still forbids firmware |
| `possible` | technically reachable with this adapter and this data; not decided |
| `other hardware` | needs hardware this product does not target (VMM, a scope, a measuring unit) |
| `JLR online services` | lives in JLR's online services, not in SDD's own data |
| `excluded` | excluded by the safety rules; a decision, not a technical limit |
| `no` | does not do it |
| `likely` | SDD very likely does it; not verified |
| `not found in the data` | not found in SDD 169's data; may still exist in its runtime |
| `—` | not applicable, or already answered by the column before |

## Where it stands

<!-- map:begin -->
What SDD does, in the order of its own program, and how much of it is here:

| Part of SDD | functions | built | partly | only shown | not here | excluded, or other hardware |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Vehicle, modules, network | 16 | 14 | 0 | 0 | 2 | 0 |
| Codes, complaint, causes | 16 | 15 | 0 | 0 | 1 | 0 |
| Live data | 8 | 6 | 1 | 0 | 1 | 0 |
| Knowledge and guidance | 5 | 2 | 0 | 0 | 3 | 0 |
| Service functions | 34 | 2 | 7 | 17 | 8 | 0 |
| Actuators and self tests | 6 | 2 | 1 | 0 | 3 | 0 |
| Vehicle configuration | 7 | 0 | 0 | 0 | 6 | 1 |
| Keys, security, programming | 7 | 0 | 0 | 0 | 0 | 7 |
| Measurement (separate hardware) | 3 | 0 | 0 | 0 | 0 | 3 |
| Sessions, reports, evidence | 7 | 4 | 0 | 0 | 3 | 0 |
| Platform and ease of use | 4 | 4 | 0 | 0 | 0 | 0 |
| **all of SDD** | 113 | 49 | 9 | 17 | 27 | 11 |

Of SDD's 113 functions **49 are built, 9 are done in part, 17 are only told in words, 27 are not here**, and 11 are excluded by the safety rules or need other hardware. 4 more live in JLR's online services. 17 rows are beyond SDD: they are what this product does and SDD does not, and they are not counted above.
<!-- map:end -->

## The way SDD goes

A session of SDD is one road, and the sections below follow it: the car names itself and every module is asked (*Vehicle, modules, network*); the person says what is wrong, the codes are set against that, and SDD lays out what to check in order of likelihood (*Codes, complaint, causes*); a page of advice or a test comes with each (*Knowledge and guidance*, *Live data*, *Actuators and self tests*); then what a workshop does after a repair (*Service functions*), what it changes in the car (*Vehicle configuration*, *Keys, security, programming*), what it measures with other instruments (*Measurement*), and the session kept, compared and printed (*Sessions, reports, evidence*). Its session types are six: diagnosis, service functions, service shortcuts, measurement applications, pre-delivery inspection and campaigns.

## Vehicle, modules, network

| Function | SDD 169 | Here | Roadmap (stages 2–3) | Ceiling | Source |
| --- | --- | --- | --- | --- | --- |
| Vehicle chosen from a programme and model-year picker | **yes** — by VIN or by hand | **built** — 55 programme-years from the library; in ProwlOne DX the car names itself and the picker is for the one that does not (`ADR-0049`) | **—** | **built** | PLATFORM_*.xml (55); F11; ADR-0049 |
| VIN decoding with SDD's tables | **yes** | **built** — a typed VIN | **—** | **built** | CURRENT_JLR_VIN_DECODE_XML (33 decoders) |
| VIN read from the vehicle | **yes** — at ten addresses in turn | **built** — by J1979 mode 09, and in ProwlOne DX at the ten addresses SDD asks | **—** | **built** | obd-j1979 vehicle_info; ADR-0049 |
| Network map: buses, modules, gateways | **yes** | **built** — drawn as SDD draws it; every state explained | **—** | **built** | PLATFORM_*.xml; F11 M1 |
| Module survey with the route and the reason when unreachable | **partly** — shows what it reaches | **built** | **—** | **built** | F10, ADR-0013/0014 |
| Network check: who answers, codes from every reachable module | **yes** | **built** | **—** | **built** | CANLinkMonitorData.xml; F11 |
| Module passport: part numbers, serial, software level (F111/F112/F113/F18C) | **yes** | **built** — ADR-0027, F19: one screen across all modules; 34,788 identification records, each set against JLR's own lineage (ADR-0033) | **—** | **built** | PLATFORM data_identifier_set NET/SWDL/PDI; ADR-0027; ADR-0033 |
| Software level checked against JLR's catalogue | **yes** — IVS part lineage, SOTA | **built** — ADR-0033: every passport number set against the lineage, four states, no verdict | **—** | **built** — numbers only; software is never downloaded | ADR-0033; COMMON_JLR_SMPACK_XML/IVS (15 documents, 67,755 assemblies) |
| CCF read (car configuration file) | **yes** | **built** — ADR-0028, F20: block by block from the keeper and the copies, SDD's layout; 47 programme-years; on seventeen of them, the cars of 2014 and later, one answer holds the whole of it (2026-12-19); which optional module is fitted is told from it (ADR-0046) | **—** | **built** | CCF_DATA_*.xml (48); PLATFORM car_configuration; ADR-0028; ADR-0046 |
| Listen-only capture, nothing transmitted | **not found in the data** | **built** | **—** | **built** | F8/F10 capture |
| Mileage from every module in one click, differences, event stamps | **no** — one module at a time; and it can write one | **built** — 92 module families declare 0xDD01; set against the last session in ProwlOne DX's history | **—** | **built** | ADR-0024; SA_OdoWrite, F2_CAL_ODO on SDD's side |
| K-line and DS2: the early Range Rover, ABS/VIM on the Defender L316 | **yes** | **built** — ADR-0029, both slices: the buses, the protocols, the adapter's own K-line words confirmed on the bench, and the read in the module panel | **—** | **built** | ADR-0029; CURRENT_JLR_KCODEC_RUNTIME; PLATFORM networks KW2000/DS2/ISO |
| NVJCOM, the older Jaguars' own protocol: over the fast CAN (JAGCAN), over SCP (J1850 PWM) and over a K-line | **yes** | **no** — modules shown with the reason | **no** — not in the plan | **possible** — over the fast CAN, 53 modules on ten model-years, by the line, the frames and the request the product has, with the answers' addresses put right first; over SCP and the K-line it needs stacks of its own, the adapter has the hardware | PLATFORM_X100..X404 networks and the modules' own files; F9 2026-09-07; read through 2026-12-31 |
| Modules behind a gateway (MOST, SUB_CAN1, NGI) | **yes** | **built** — fault codes and part number, one module at a time through the gateway, in the service mode (`ADR-0036`, 2026-12-17). The modules on NGI of 2016 and later are opened as SDD opens them, and the MOST modules read by their own address (`ADR-0039`, amended 2026-12-19). The 29-bit layout of the older L319, L320 and L322: no | **stage 2** | **built** | PLATFORM gateway access_method; ADR-0036, amendment of 2026-12-17; ADR-0039 |
| Battery state during the session | **yes** | **built** — charge, voltage, current and temperature beside the session, and a page of its own in ProwlOne DX: parked drain, ageing, history, traction battery (ADR-0030); no numbers where the car's configuration has no sensor | **—** | **built** | ADR-0030; PLATFORM NET sets, DID formatting; SDD keeps no state of health |
| Supply voltage watched through the session | **yes** — OK, a warning, danger | **built** — measured by the adapter itself; under 9 V ProwlOne DX asks the car nothing | **—** | **built** | SDD's own screens; ADR-0030; ADR-0049 |
| How the ignition stands, by the car's own word | **yes** — its stop-start program asks the engine's module; elsewhere the person is asked to switch it on | **built** — ProwlOne DX asks from the beginning of the check on, and says on, only partly on, or off | **—** | **built** | SDD's own program and catalogue; ADR-0063 |
| Ignition switched on and off by the tester itself | **yes** — where the car allows it, with a word that codes may be stored by it | **no** — the person is asked to turn the key | **—** | **possible** — it drives a module: a class of its own | SDD's own screens |

## Codes, complaint, causes

The heart of SDD, whose own name is *Symptom Driven Diagnostics*. What it does here is reading and knowledge: no row of this section needs a module's security, and none but the clear changes anything in a car.

| Function | SDD 169 | Here | Roadmap (stages 2–3) | Ceiling | Source |
| --- | --- | --- | --- | --- | --- |
| DTC read from one module (UDS 0x19) | **yes** | **built** | **—** | **built** | uds 0x19 02; F10 |
| Code and failure-type descriptions | **yes** — 93,521 descriptions, 257 failure types | **built** — SDD's own text, English or Russian, and in Ukrainian by reviewed words of ours, for the module of each car (ADR-0034); our own wording for the standard's codes in three languages (ADR-0025) | **—** | **built** | rdsDtcHelp*.xml; dtcDescriptions.xml (EN, RU); dtcFaultTypes.xml |
| DTC status: present, intermittent, historic, untested, the lamp | **yes** | **built** — status mask | **—** | **built** | uds dtc.rs; SDD's own screens |
| **When a code was set**: the snapshot the module keeps with it (0x19 04) | **yes** — asked for every code it reads, and a viewer of its own: mileage, time, supply voltage, temperature inside and outside, for the first and the last time, and whatever else the module kept; its counters, with a warning where they cannot go together | **built** — ProwlOne DX, for every code read over UDS: the last time beside the code, both moments with every reading in the opened one, in the report and in the history. The distance is the car's own; a date only where the pace of the module's clock was measured. Counters that cannot go together are said not to agree, by SDD's three rules. Behind a gateway: not asked yet | **—** | **built** | SDD's own screens; COMMON_SDD_DATA_SNAPSHOT; ADR-0052 |
| How often, and how many cycles ago: the counters of a code (0x19 06) | **yes** — three cycle counters beside the code | **built** — ProwlOne DX: the three, how many times it has come, and what the module's own test says now | **—** | **built** | SDD's own screens; ADR-0052 |
| Codes gathered into events on a line of distance or time | **yes** — which codes came together | **built** — ProwlOne DX, on the line of distance, by SDD's own rule: the codes by module or by the distance they came at | **—** | **built** | SDD's own screens; ADR-0052 |
| **From a code to the live values that concern it** | **yes** — a key beside the code in its list of codes, on 51 of 53 model-years: 2,365 pairs of module and code, 1,809 different codes, in 80 modules; three values for the middle one, eight at the most for seven in ten | **built** — ProwlOne DX: the names of the values beside the opened code and one key to them on the live page, where the code stays with its possible causes and when it came. 1,855 of the pairs have there all SDD looks at and one more a part of it; of the others 474 are of the older Jaguars, by a protocol not spoken here (the row of theirs above), 12 of the X-Type's seat module, whose line's name is not tied to the adapter, 8 of multimedia modules behind their gateway, and 15 SDD does not describe to the end itself. On 40 petrol engines, all from 2013 on, its values for the codes of misfires are the standard's count for each cylinder, whose place it says twice and not the same: here the codes of misfires lead to the page that has these counts, on those engines as on every other that has it (ADR-0056) | **—** | **built** | SDD's own screens; COMMON_JLR_RDSFF_DATA; ADR-0061 |
| Lost communication: whose signal is missing, and by which road it goes | **yes** — signal by signal, its senders and its receivers, for the codes of one module, the gateway of the newer cars, by a number the module keeps with the code | **no** — the code's own words alone; no gateway with such a code has been read yet, the F-Type's had none (2027-01-01) | **—** | **possible** | SDD's own screens; COMMON_SDD_DATA_RULES |
| **A complaint chosen from a list**, by search, by a warning lamp or by a code | **yes** — 2,008 complaints under chassis, powertrain, electrical and body, 124 of them lamps; 1,345 lead to an answer on some model-year; English and Russian | **built** — ProwlOne DX, on a page of its own: it opens with the complaints the car's own codes speak of, and finds any other in the list's words or in a driver's ("no power", "check engine light"); several at once; English, Ukrainian, Russian | **—** | **built** | COMMON_SDD_DATA_RULES; ADR-0053 |
| **What to check, in order of likelihood**, from the complaint and the codes together | **yes** — 223,020 rules, each with its weight, and 8,534 conditions they share lead to some 7,500 recommendations: a circuit or a part to test, a service function, software, a bulletin; 53 model-years have theirs. Of the answers 43% are the code alone, whose own help says the causes | **built** — ProwlOne DX, by SDD's own rules and weights, held against the codes, the configuration and the number of the car: a part to look at by its name, a service function, a self test and a code each with a key to its place here, and under a code what may be wrong (ADR-0054). What SDD does there and this product does not is named in a line. "Clear all codes" is left out on purpose: it takes away what the search goes by | **—** | **built** | COMMON_SDD_DATA_RULES; ADR-0053 |
| The pages of a pinpoint test | **JLR online services** — some 2,700 names are in the data, each page is fetched when it is opened | **no** | **no** | **possible** — the names, and the product's own texts | SDD's own screens; COMMON_SDD_DATA_RULES |
| Bulletins named beside a complaint or a code | **yes** — number and title of some 2,600 bulletins and 1,400 service messages; the text is online | **built** — ProwlOne DX, by number and title among what to check for a complaint; a bulletin a code alone leads to is named with a complaint that code concerns | **—** | **built** | COMMON_SDD_DATA_RULES; ADR-0053 |
| Freeze frame, legislated OBD (mode 02) | **not found in the data** | **built** — ProwlOne | **—** | **built** | obd-j1979 modes |
| Legislated OBD codes (modes 03, 07, 0A) | **not found in the data** | **built** — ProwlOne; 04 and 08 deliberately absent | **—** | **built** | obd-j1979 |
| OBD readiness monitors (mode 01) | **yes** — a program of its own | **built** — ProwlOne | **—** | **built** | obd-j1979 current_data; SA_OBDII_Readiness_Monitor |
| **Which cylinder misfires**: the engine's own counts for each cylinder | **yes** — a program of its own in 36 of the 55 service menus, for petrol engines: now and on average, beside the speeds, the warmth and the load, on a picture of the engine; no limit and no advice | **built** — ProwlOne DX: the same counts on the engine drawn from above, by the cylinders SDD's own list of cars gives it; which one misfires, how many came during the check, what may be wrong and the code; in the report and in the history. Beyond SDD: a petrol engine of before 2010, for which it has no such check, is asked itself which cylinders it counts, and they stand by their numbers where nothing tells their places. A car with neither is told so | **—** | **built** | SA_Misfire; ADR-0056 |
| Monitor test results (mode 06), the whole list of them | **not found in the data** — its misfire program asks for the cylinders' own and nothing else | **built** — ProwlOne; the cylinders under the numbers the car's own engine gives them | **—** | **built** | obd-j1979; ADR-0056 |
| Clearing codes (UDS 0x14, mode 04) | **yes** — one module, or the whole car | **built** — stage 2 step 1 (2026-09-18): in the service mode, after one confirmation, over UDS and K-line; the report keeps what was cleared and what came back | **—** | **built** | ADR-0036; ROADMAP F23 |
| What changed between two readings: new, unchanged and gone codes, modules that fell silent or answer again, values that moved | **yes** — a report of its own | **built** — ProwlOne DX, against the last session and after a clear: codes, mileage, charge; of the silent modules only their number | **—** | **built** | SDD's own screens; ADR-0049 |
| Fault history across sessions | **yes** — the sessions of a car are kept and opened again | **built** — ProwlOne DX; in its Professional edition every car's together, a code found among them all | **—** | **built** | SDD's own screens; ADR-0049 |

## Live data

| Function | SDD 169 | Here | Roadmap (stages 2–3) | Ceiling | Source |
| --- | --- | --- | --- | --- | --- |
| Live parameters with units | **yes** — a live list of its own: 16,075 values over all its cars, 12,079 of them asked by an identifier at 4,003 places, a place being a module and a number; most of the others belong to the older Jaguars and are asked by a number too, over their own protocol | **partly** — what it asks by an identifier, its live list and the catalogues of its snapshots together, for every one of its cars; its units set right where its files name a thousandth of what they mean. Not here: the older Jaguars' part, about a fifth of the list, nearly half of that on cars before 2001, and answers made of several fields | **—** | **built** | COMMON_SDD_DATA_SNAPSHOT catalogues; COMMON_JLR_RDSFF_DATA; ADR-0061 |
| Parameter names in Ukrainian and Russian | **partly** — Russian yes, Ukrainian no | **built** — the product's own dictionary | **—** | **built** | ADR-0025 |
| Repeated reads at a stated cadence (16 pairs, 100 ms floor, 10 min cap) | **yes** — datalogger | **built** | **—** | **built** | ADR-0022 |
| Several modules in one live set | **likely** | **built** | **—** | **built** | ADR-0022 |
| Graphs and gauges | **yes** | **built** — F15 visual layer (2026-09-17): the table as the one list, tiles, one chart over time, the operator's own limits, an instrument panel after the cluster | **—** | **built** | ROADMAP F15; ADR-0022 amendment 2026-09-17 |
| Recording to a file, CSV export | **likely** | **built** — every sample in the session bundle; the series exports as CSV, every row saying what it is worth | **—** | **possible** — streamed to a file during the run itself | ADR-0022 §5, amended 2026-09-12 |
| Legislated live data (mode 01) | **likely** | **built** | **—** | **built** | obd-j1979 |
| What a module knows beyond SDD's list for the car | **no** — it draws what the list has for the car; the same module in another car may have more there | **built** — in ProwlOne DX, at a press and once: 1,329 of 1,881 lists have something more to ask for, five numbers in the middle and 114 at the most; what comes of it only the module can say | **—** | **built** | COMMON_JLR_RDSFF_DATA; ADR-0064 |
| Derived channels, triggers, two-signal compare | **likely** | **no** | **—** | **possible** | — |

## Knowledge and guidance

| Function | SDD 169 | Here | Roadmap (stages 2–3) | Ceiling | Source |
| --- | --- | --- | --- | --- | --- |
| Help screen per code: causes, actions, set conditions | **yes** | **built** — ProwlOne: the whole screen in SDD's own text, English or Russian, from JLR's two packs. ProwlOne DX: the possible causes, by the same choice of the screen for the car, in Ukrainian too; the actions, which mostly say the causes over again, and the set conditions are not shown there | **—** | **built** | ADR-0034; ADR-0054; COMMON_SDD_DATA_DTC_HELP_LANG_EN, _RU |
| Help and names in Ukrainian | **no** | **built** | **—** | **built** | ADR-0025/0026 |
| Pages of advice on a complaint | **yes** — 15 pages, and 17 names of the service menu, on noises and the way a car rides, that set such a page round the reading of codes | **no** — named among what to check for a complaint; the pages themselves are not shown | **—** | **possible** | COMMON_SDD_DATA_SYMPTOM_HELP; CONFIG_MENU_*.xml |
| What tests and routines a module declares | **yes** | **built** — listed per module with SDD's name, timings and words, each with whether it is run from here and, where not, why (the rows of *Actuators and self tests* and the counted block below) | **—** | **built** | ADR-0032; COMMON_SDD_DATA_ODST (93 modules, 123 tests) |
| The text of bulletins, campaigns and recalls | **JLR online services** — TOPIx | **no** | **no** | **possible** — from open sources only | SDD's own screens |
| Workshop manual, wiring diagrams | **JLR online services** — TOPIx | **no** | **no** | **possible** — from open sources only | SDD's own screens |
| Connector views: pins, wires, where the plug sits | **yes** — 749 connectors, the S-Type of 2004 and its kin alone | **no** | **no** — not in the plan | **possible** | SDD's connector viewer |
| Reference documents (gearbox trouble shooting, alternators, telephones, the scope…) | **yes** — some fifty PDFs | **no** | **—** | **possible** — the product's own texts | COMMON_SDD_DATA_PDF |
| Every unsupported case shown with its reason | **no** | **built** | **—** | **built** | F10; DEVELOPMENT_PRINCIPLES |

## Service functions

SDD builds this part in two ways: a procedure written out in its data, step by step, and a program of its own. **Since 2026-12-26 the procedures of the first kind are told whole in ProwlOne DX** — 240 names of 245, `shown` below — and nothing yet of the second. What is run is the reviewed table of resets and nothing else. The block under the table counts both ways over SDD's whole service menu.

| Function | SDD 169 | Here | Roadmap (stages 2–3) | Ceiling | Source |
| --- | --- | --- | --- | --- | --- |
| Service interval and oil resets | **yes** | **partly** — run: the oil-service reset the engine controller declares (`0x4024`), in the service mode, where SDD's menu has an item of its own for it and opens no security, with the steps SDD has around it: 31 of its 165 rows in the counted block of the routines. Told: every oil reset of the menu, the gearbox's and the transfer case's among them. SDD's own programs for the interval: no | **stage 2** | **possible** | SA_ServiceInt, FT_OILRESET; ADR-0036; ADR-0051 |
| Brake bleed (ABS) | **yes** — a program of its own, built to open the module's security | **no** | **stage 2** | **possible** — behind the decision on security | CFG_BRAKEBLEED, SA_ArcAutoBleed, ABSBrakeBleedBridge |
| Parking brake: pads, release, latching, mounting, unjamming, its sensor | **yes** | **shown** — ten procedures; the older cars' own programs: no | **stage 2** | **possible** | CFG_EPBRELEASE, SA_ParkBrkRelease, CFG_EPB_CLCHCAL; ADR-0051 |
| Particulate filter: replacement, sensors, stored values, regeneration | **yes** | **shown** — where the menu has it as a procedure; SDD's own regeneration program: no | **stage 2** | **possible** | SA_DieselRegeneration, SA_DieselReplaceDPF, SF_DPFRESET, SA_DieselCounterReset; ADR-0051 |
| Learned values cleared: fuel, air, gearbox | **yes** | **partly** — run: the clears of the reviewed table, in the service mode, where SDD's menu has an item of their own for them and opens no security: the gearbox's (`0x4013`, 91 of 183 rows and 45 more once the configuration is read), the fuel mass observer's (`0x402C`, 29 of 37). Told: the rest. SDD's own adaption programs: no | **stage 2** | **possible** | SA_FuelAdapt*, ZF_TCM_ADAPTION_LEARN, SA_GM5ECUResetAdaptions; ADR-0036; ADR-0051 |
| An engine part replaced: throttle, exhaust recirculation, turbocharger, pumps, injectors, air mass, lambda | **yes** | **shown** — fourteen procedures; the turbocharger's dynamic test and the camshaft's measurement are programs of its own: no; the timing chain's has a row of its own below | **stage 2** | **possible** | CONFIG_MENU_*.xml; ADR-0051 |
| Gearbox: the adaptation drive, bite point, valve block, bush wear | **yes** — for the most part a program of its own, no security | **partly** — built, in ProwlOne DX: the drive that teaches the clutches of the eight- and the nine-speed gearbox, and of the older six-speed one in the nine menus that have the check of its wear beside it; that check, in all 11. Told: the bite point. The older one's drive in the four menus without the check, and the valve block: no | **stage 2** | **possible** | ZF_TCM_ADAPTION_LEARN, SA_TcmAdapt*; ADR-0051; ADR-0057 |
| Transfer case, all-wheel drive, rear differential: calibration, bleeding, venting, flushing, oil | **yes** | **shown** — eleven procedures; a sensor, a motor, a solenoid replaced: no | **stage 2** | **possible** | CONFIG_MENU_*.xml; ADR-0051 |
| Air suspension, damping, ride height | **yes** | **shown** — inflation, deflation, the geometry and transport modes, the damping module's learning; the calibration of the heights is a program of its own that opens security: no | **stage 2** | **possible** | SA_AirCal, AIR_SETUP, SA_L405_AirCal, SA_SuspCalib; ADR-0051 |
| Steering angle and stability sensors | **yes** | **shown** — angle, yaw, roll, sideways, lengthways, brake pressure and pedal; the older cars' own programs: no | **stage 2** | **possible** | SA_SteerColCalib, SA_ABSSASSENSORCALIB, SA_DSCYawSensorCalib; ADR-0051 |
| Seats, door glass, roof, blinds, tailgate, steering column | **yes** | **shown** — the older cars' own programs: no | **stage 2** | **possible** | SA_DriverSeatCalibration, SA_DrvDoorGlassCalib; ADR-0051 |
| Headlamps, high beam camera, rain sensor | **yes** | **shown** | **stage 2** | **possible** | SA_HeadlampAxleSensorCal; ADR-0051 |
| Driver assistance: speed control radar, cameras, side radars, parking aid, head-up display | **yes** | **shown** — the calibration of the image module's cameras is a program of its own: no | **stage 2** | **possible** | CONFIG_MENU_*.xml; ADR-0051 |
| TPMS sensor learn | **yes** — programs of its own, one of the five without security: it starts the module's own self test and then watches each wheel's sensor while the air is let out | **no** — told: the numbers of the sensors | **stage 2** | **possible** | CFG_TPMS, SA_TpmWheelSensorTest, SA_TyrePressureConfirmation; ADR-0051 |
| Climate and auxiliary heater: actuators, compressor, sensors, fuel priming | **yes** | **shown** — twenty-one procedures | **stage 2** | **possible** | CONFIG_MENU_*.xml; ADR-0051 |
| Battery replaced; a second battery; the quiet drain | **yes** | **partly** — run: the reset of the battery monitor's data (`0x201A`), in the service mode, on the two programme-years where SDD's menu runs it without security. Told: five procedures. On sixteen more programme-years SDD's item runs another routine, `0x040E` of the gateway, which the reviewed table has no line for. SDD's power supply mode, by its limits a test of the alternator, the battery and what drains it at rest, has the car's module run `0x2027`: no | **stage 2** | **possible** | BATTERYCHECK; ADR-0036; ADR-0051 |
| Restraints and crash state: belts, passenger switch, crash and pedestrian reset | **yes** — each behind security | **shown** | **stage 2** | **possible** — behind the decision on security | CONFIG_MENU_*.xml; ADR-0051 |
| Entertainment and telematics: resets, timers, the telematics unit's states and checks | **yes** | **shown** — updates and activations are software: no | **stage 2** | **possible** | CONFIG_MENU_*.xml; ADR-0051 |
| Hybrids and high voltage: modes, the coolant pump, taking the car out of use, insulation | **yes** | **shown** — in part: the modes and the pump; SDD's own high-voltage programs: no | **stage 2** | **possible** | SA_AVL_SAFETYAPP; ADR-0051 |
| Tow bar, side steps, running boards | **yes** — each behind security | **shown** | **stage 2** | **possible** — behind the decision on security | CONFIG_MENU_*.xml; ADR-0051 |
| Modes of the whole car: transport, build, stop-start off, speed limits, a reset of the car | **yes** | **shown** | **stage 2** | **possible** | CONFIG_MENU_*.xml; ADR-0051 |
| **Read-outs of SDD's own programs**: stop-start health, fuel trims, exhaust fluid, catalyst monitoring, camshaft, the gearbox's check, the bush wear of the older gearbox, the nine-speed's verification | **yes** — nine checks that only read, the misfires with a row of their own among them; the diesel's air path runs calibrations and the power supply mode a routine of the car's module, so neither is a read | **partly** — all of them but the camshaft, in ProwlOne DX: stop-start, with its conditions, the drive and what kept the engine running; the gearbox's check, with how far each clutch was corrected, SDD's limits and what to do past them; on the same page the bush wear of the older six-speed gearbox, for all 11 menus that have it, and the nine-speed's verification, for all 7: whether each of eight gears engages and stays in, and, beyond SDD, which one does not and by which clutch; the fuel trims, for all 41 menus that have them, with SDD's limits, which row of cylinders is off and where, and what may be the cause; the exhaust fluid and the catalyst on one page, for all 14 menus that have them: how much is in the tank and how much goes in, and the drive on which the engine tries its catalyst, with SDD's limits. Beyond SDD: the end of that drive is told by the engine, where SDD has the person watch the instruments. The camshaft: no | **—** | **possible** — reads, no security | SA_StopStartDiagnostic, SA_TcmAdaptDispScr_01, SA_ZFLeadFreeBushWear, SA_TCMFuncVal_01, SA_DEFLevelCheck_01, SA_SCRMonitor_01, SA_FuelAdapt*; ADR-0055; ADR-0057; ADR-0058; ADR-0059 |
| **The timing chain of the 2.0 diesel**: how far it has stretched, and whether a piston may meet a valve | **yes** — a program of its own in ten menus, and it only reads: with the engine running and warm, two angles the engine's module keeps in its memory, at places SDD has for 372 versions of that module's software, against SDD's limits. A person is told pass or fail, not the figure | **built** — for all ten menus, in ProwlOne DX, on the page «Двигун»: SDD's sum, its limits, its warmth and its advice. Beyond SDD: both angles are said in degrees, the stretch is set against that of the sessions before, and the codes of the shafts' timing lead there | **—** | **built** — a read, no security; of two places of one module's memory (`0x23`) | SA_ChainWearDetection; ADR-0067 |
| **What the car was driven in**: the hours and the kilometres in each terrain mode | **yes** — a program of its own in 17 menus, twelve ordinary reads; in 14 of them it then offers to wipe the figures | **built** — for all 17 menus, in ProwlOne DX, the fourth view of «Пам'ять авто»: every mode by its name, its kilometres and its hours. Beyond SDD: what part of the whole way that is, drawn ground by ground; the sum is set against the mileage; what to look at; a line in the report before buying. Told: the wiping. Among the live values the same figures stand, on more cars than SDD has the program for, as "mode 1" to "mode 5" | **—** — the wiping is a routine | **built** — reads, no security | SA_TerrainOptimisation; ADR-0068 |
| **Why the engine may not start**: who refuses it, step by step | **yes** — a program of its own in 29 menus: the brake or the clutch pedal, the start button, the key, the cluster, the steering lock, the engine's own answer. All of it is reading but one step, where the keyless module is made to look for the keys | **no** — the figures it reads stand among the live values | **stage 2** — the search for the keys | **possible** — no security | SA_StartAuthorisation |
| **What a module remembers of an event**: the crash and the pedestrian recorder, alarm triggers, the steering lock | **yes** — four programs: the two recorders ask without security; the alarm's triggers are an ordinary read in 33 menus and a program of their own in ten older ones, and only clearing them asks for security; the steering lock's is not read yet | **partly** — the crash recorder, for all 25 menus that have it, in ProwlOne DX: SDD hands the record on to the maker and shows a person nothing of it, and here it is drawn and said in words: the five seconds before the hit, how hard it was and from where, what fired and when, who was buckled, and whether the module is this car's own; and what set the alarm off, for the 33 menus that ask for it by an ordinary read, in ProwlOne DX too: each of the last times by its cause and its hour, where on the car it was, and the switch behind it to be tried live. The pedestrian recorder, the alarm's triggers in the ten older menus and the steering lock: no | **—** | **possible** — the pedestrian recorder without security | SA_EventDataRecorder, SA_Alarm_Trigger; ADR-0060; ADR-0065 |
| Flight recorder: read, capture, clear | **yes** — the two newest kinds, of the 3.0 petrol V6 and of the diesels, 14 menus each, only copy two raw records of the engine's module into a file for the maker; what stands in them SDD does not say | **partly** — event reads with mileage in F16; told: the erasing | **stage 2** — capture and clear | **possible** | SA_FlightRec*, CFG_FLIGHTREC; ADR-0051 |
| Idle speed, purge valve, fuel-pump inhibit tests | **yes** | **shown** — in part: the fuel pump's supply; idle speed and purge valve are programs of its own that open security: no | **stage 2** | **possible** | CFG_IDLESPEED, CFG_PURGEVALVE, CFG_FUELPUMPINHIBIT; ADR-0051 |
| Fuel and EVAP leak checks | **yes** — programs of its own, built to open security | **no** | **stage 2** | **possible** — behind the decision on security | LEAKCHECK, SA_FuelLeakCheck, DW_ECM_P0442..P0456 |
| ARC hydraulics, active exhaust, active driveline tests | **yes** — programs of its own | **no** | **stage 2** | **possible** | SA_Arc*, SA_ActiveExhaustValve, SA_ActiveDriveline |
| Injector coding and grading | **yes** | **no** — told: the display of the correction factors and the resets after a replacement | **stage 3** | **possible** | CFG_INJDISPLAY, DDE4InjectorGraderBridge; ADR-0051 |
| Settings: Servotronic curves, disc-wear level | **yes** | **shown** — in part: the steering curves and the disc-wear reset | **stage 3** | **possible** | SA_ServotronicCurves, SA_DiscWearProtectionLevel; ADR-0051 |
| Accessories added or removed | **yes** — software and configuration | **no** — told: the mirrors' personal settings, the passenger switch, the cluster's Russian | **stage 3** | **possible** | CONFIG_MENU_*.xml; ADR-0051 |
| Guided drive cycles | **yes** — 7 profiles | **no** | **—** | **possible** — reads while driving | DRVCYCLE, DRIVE_CYCLE_*.xml |

### SDD's service menu, counted

<!-- service:begin -->
Counted on 2026-12-26 over the 55 menus of SDD, and again as more of its programs were read through, last on 2027-01-02: of their 12,050 items that do something 5,350 are keys, software and new modules, and 6,700 are the service menu. An item stands in as many places as menus have it. A program is put where the strictest thing it is able to ask of a car puts it; that it asks it of every car is not said. The block is written by a script and never by hand.

**2,820 of the 6,700 places, 42%, stand behind a module's security**, 1,860 as a step of a whole procedure and 960 in a program of SDD's own.

| What an item of the service menu is | places | names | here |
| --- | ---: | ---: | --- |
| a whole procedure, no step of it behind security | 1,306 | 79 | `shown` |
| a whole procedure with a step behind security | 1,860 | 166 | `shown` |
| a program of SDD's own that only reads | 384 | 14 | twelve checks under fourteen names; ten `built`: stop-start, the misfires, the gearbox's check, the bush wear of the older gearbox, the gears of the nine-speed one, the fuel trims, the exhaust fluid, the catalyst, the timing chain, and in ProwlOne the standard's monitors; the camshaft and the older steering angle test: no |
| a program that runs or drives something, no security in it | 351 | 23 | `no` |
| a program that reads and clears codes round a page of advice | 33 | 17 | the terrain modes, by the half that only reads: `built`; the others: `no` |
| a program that writes to a module or restarts it | 22 | 6 | `no` |
| a program built to open a module's security | 960 | 83 | `no` |
| a program for SDD's own measuring unit | 799 | 29 | `other hardware` |
| a program whose requests are not read yet: `UNKNOWN` | 352 | 30 | `no` |
| software or configuration | 622 | 79 | `stage 3` |
| words alone | 11 | 5 | `no` |

Of the 245 names of whole procedures 240 are told; the five that are not unlock the engine's module, teach it the car's number, reset the owner's PIN and the valet mode, and turn a radar's signal round.

**The same by SDD's own headings** — names, those told in full first; `security` is what stands behind it

| heading | places | told: no security | told: security | programs: no security | programs: security | programs: other hardware or not read | software |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| powertrain | 2,037 | 14 | 41 | 19 | 19 | 9 | 4 |
| special applications | 1,080 | 7 | 7 | 4 | 2 | 31 | 10 |
| powertrain set-up | 497 | 13 | 5 | 3 | 10 | 5 | 1 |
| add/remove accessories | 337 | 0 | 4 | 0 | 1 | 1 | 29 |
| body systems | 288 | 7 | 13 | 3 | 4 | 0 | 2 |
| entertainment system | 199 | 7 | 7 | 0 | 2 | 3 | 11 |
| module information | 197 | 0 | 0 | 4 | 3 | 3 | 0 |
| telematics control module | 190 | 1 | 10 | 1 | 0 | 0 | 0 |
| seats | 183 | 5 | 10 | 0 | 7 | 0 | 0 |
| parking brake | 158 | 3 | 7 | 0 | 5 | 1 | 0 |
| heating and ventilation | 144 | 5 | 10 | 0 | 0 | 0 | 0 |
| suspension system | 133 | 0 | 6 | 0 | 16 | 0 | 0 |
| tire pressure monitor system | 125 | 1 | 0 | 1 | 4 | 0 | 0 |
| battery | 118 | 0 | 5 | 1 | 1 | 0 | 0 |
| brake system | 117 | 6 | 4 | 5 | 6 | 0 | 0 |
| car configuration management | 106 | 0 | 0 | 0 | 0 | 0 | 3 |
| auxiliary heater | 86 | 0 | 6 | 0 | 2 | 1 | 0 |
| transfer case | 86 | 1 | 4 | 1 | 0 | 7 | 0 |
| lighting | 72 | 4 | 1 | 0 | 1 | 0 | 2 |
| air suspension | 54 | 0 | 0 | 0 | 9 | 1 | 2 |
| dynamic response module | 45 | 0 | 0 | 0 | 2 | 6 | 1 |
| 26 more, under 40 places each | 448 | 10 | 28 | 24 | 8 | 3 | 15 |
<!-- service:end -->

## Actuators and self tests

| Function | SDD 169 | Here | Roadmap (stages 2–3) | Ceiling | Source |
| --- | --- | --- | --- | --- | --- |
| On-demand self test (ODST, routine 0x0202) | **yes** — 123 tests, 93 modules | **built** — run in the service mode as SDD's own data runs it on that car: the session, the time, whether the results are asked for and how they are judged (`ADR-0036`, 2026-12-19). 3,215 of 3,472 rows; the rest SDD opens the module's security for | **stage 2** | **built** | ADR-0032; COMMON_SDD_DATA_ODST; MDX ROUTINE_IDENTIFIERS |
| Actuator control (0x2F) | **yes** — ≈120 controllable identifiers in the data | **no** | **stage 2** | **possible** | MDX_*.xml CONTROLLABLE |
| Tests that are programs of SDD's own: wheel speed sensors, steering angle, pre-charge pump, brake assist, the brake module's end-of-line value, central locking, door and ignition switches, movement sensor | **yes** — ten items, none built to open security, read through on 2027-01-02: each stands in one to three of the 55 menus, of the two oldest kinds of car, and goes by a protocol of its own. The steering angle and the two switches only read; the tests of the brakes work them, most by a small program loaded into the brake module, and two of them write; the locks are worked | **no** | **stage 2** | **possible** — by protocols this product does not speak | CONFIG_MENU_*.xml |
| Routines (0x31): calibrations, resets, checks | **yes** | **partly** — the self test and the 23 resets of the reviewed table, each only where SDD's menu offers it by an item of its own, as SDD's data runs it and with the steps SDD has around it; calibrations and checks are told step by step (ADR-0051) and not run. The counted block below says what else SDD's menus run | **stage 2** | **possible** | MDX_*.xml ROUTINE; UMF scripts; ADR-0036 |
| Extended diagnostic session (0x10 03) | **yes** | **built** — opened for a service operation where the module asks for it, and left after it (2026-09-18); every read stays in the default session | **—** | **built** | ADR-0036 decision 4 |
| Security access (0x27, seed/key) | **yes** — AlgData.dll | **no** | **no** — not in the plan | **possible** — only with the algorithms, which are JLR's; without them, unavailable | MDX SECURITY_REFS; CURRENT_JLR_ALGDATA_RUNTIME |

## Routines: SDD's menus against this product, counted

The rows above are words. This block is numbers, and it is the answer to
"is everything of SDD's read?": what the items of SDD's own menus do, on how
many cars this product runs each routine it has reviewed and why not on the
rest, and what the menus run that this product has no line for yet.

<!-- counted:begin -->
Counted on 2026-12-19 over SDD's 55 menus (13317 items) and the answers of this product's own core for 55 programme-years, every engine of each stated in turn. The block is written by a script and never by hand; a number here that disagrees with the text above it is the text's fault.

**What the items of SDD's menus do**

| kind of job | jobs | items | programme-years |
| --- | ---: | ---: | ---: |
| runs a module's routine | 16,288 | 5,733 | 48 |
| reads a value of a module | 24,983 | 4,074 | 46 |
| sends a module a message | 4,138 | 1,611 | 45 |
| reads and clears fault codes | 10,944 | 9,368 | 50 |
| downloads software into a module | 10,312 | 3,992 | 46 |
| car configuration | 4,110 | 1,032 | 45 |
| keys, immobiliser, security | 6,040 | 1,252 | 39 |
| other programs of SDD's own | 5,431 | 4,019 | 53 |
| screens, checks and flow | 148,515 | 11,324 | 53 |

The menus name 424 programs of SDD's own. This product runs none of them: what one of them does is built here only as a reviewed operation of its own.

**The 23 resets of the reviewed table and the self test** - rows are a module of a programme-year with one engine

| routine | rows | run | wait for the configuration to be read | wait for the engine's variant | only a step of a larger procedure | not on SDD's menu | behind security | no procedure |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `0x0402` | 253 | 2 | 0 | 0 | 48 | 14 | 189 | 0 |
| `0x0403` | 139 | 0 | 0 | 0 | 0 | 0 | 85 | 54 |
| `0x0406` | 442 | 2 | 0 | 0 | 301 | 12 | 125 | 2 |
| `0x0413` | 24 | 2 | 0 | 0 | 1 | 0 | 0 | 21 |
| `0x201A` | 143 | 5 | 0 | 0 | 0 | 63 | 69 | 6 |
| `0x205E` | 64 | 64 | 0 | 0 | 0 | 0 | 0 | 0 |
| `0x304C` | 4 | 0 | 4 | 0 | 0 | 0 | 0 | 0 |
| `0x400D` | 11 | 4 | 0 | 0 | 0 | 6 | 0 | 1 |
| `0x400E` | 13 | 0 | 0 | 0 | 1 | 11 | 0 | 1 |
| `0x400F` | 8 | 1 | 0 | 0 | 0 | 6 | 0 | 1 |
| `0x4013` | 183 | 91 | 45 | 0 | 11 | 0 | 21 | 15 |
| `0x4024` | 165 | 31 | 2 | 4 | 8 | 4 | 112 | 4 |
| `0x4026` | 30 | 0 | 4 | 4 | 0 | 0 | 22 | 0 |
| `0x402C` | 37 | 29 | 1 | 4 | 1 | 0 | 0 | 2 |
| `0x4060` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `0x4064` | 45 | 35 | 1 | 7 | 0 | 0 | 0 | 2 |
| `0x40BA` | 3 | 0 | 0 | 0 | 0 | 0 | 3 | 0 |
| `0x900F` | 51 | 0 | 0 | 0 | 0 | 0 | 51 | 0 |
| `0xDC02` | 35 | 0 | 0 | 0 | 0 | 0 | 21 | 14 |
| `0xF002` | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 |
| `0xF003` | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 |
| `0xF011` | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 |
| `0xF026` | 3 | 0 | 0 | 0 | 0 | 0 | 3 | 0 |
| **all resets** | **1,662** | **266** | **57** | **19** | **380** | **116** | **701** | **123** |
| the self test `0x0202` | 3,472 | 3,215 | 0 | 0 | 0 | 0 | 257 | 0 |

**What SDD's menus run and the reviewed table has no line for.** The menus run 738 procedures by name. Beside the table's own, they are 164 routine numbers on 287 pairs of module and number; 174 of the pairs SDD runs without opening the module's security on at least one car. None is run by this product, and none is run until it has its line. The twenty that stand in the most menus, by the names SDD's data gives their procedures - the modules of the keys and the immobiliser are counted above and not listed:

| routine | module | menus | procedures |
| --- | --- | ---: | --- |
| `0x4027` | PCM | 36 | `4027_FUEL_LIFT_PUMP_RESET`, `4027_FUEL_LIFT_PUMP_RESET_16MY`, `4027_FUEL_LIFT_PUMP_RESET_3LT` and 7 more |
| `0x0407` | PCM | 35 | `0407_PCMP_FUEL_PRIME`, `0407_PCMP_FUEL_PRIME_13MY`, `0407_PCMP_FUEL_PRIME_14MY` and 7 more |
| `0x0404` | ABS | 34 | `ABS_0404` |
| `0x0404` | DDM | 34 | `DDM_0404` |
| `0x0404` | DSM | 34 | `DSM_0404` |
| `0x0404` | OCS | 34 | `OCS_0404` |
| `0x0404` | PCM | 34 | `PCMD_0404`, `PCMD_0404_16MY`, `PCMD_0404_AJ200` and 5 more |
| `0x0404` | PDM | 34 | `PDM_0404` |
| `0x4030` | PCM | 34 | `PCMD_4030`, `PCMD_4030_16MY`, `PCMD_4030_3LT` and 12 more |
| `0x4035` | PCM | 32 | `PCMD_4035`, `PCMD_4035_16MY`, `PCMD_4035_3LT` and 3 more |
| `0x0404` | GSM | 31 | `GSM_0404`, `GSM_0404_17MY` |
| `0x0404` | HVAC | 31 | `HVAC_0404` |
| `0x4050` | PCM | 31 | `PCMD_4050`, `PCMD_4050_16MY`, `PCMD_4050_3LT` and 13 more |
| `0x4051` | PCM | 31 | `PCMD_4051_01`, `PCMD_4051_01_16MY`, `PCMD_4051_01_3LT` and 15 more |
| `0x2036` | BCM | 29 | `BCM_2036_UPDATE` |
| `0x0404` | HCM | 28 | `HCM_0404` |
| `0x0404` | PAM | 28 | `PAM_0404` |
| `0x0404` | SODL | 28 | `SODL_0404` |
| `0x0404` | SODR | 28 | `SODR_0404` |
| `0x0404` | TCM | 28 | `TCM_0404` |
<!-- counted:end -->

## Vehicle configuration

| Function | SDD 169 | Here | Roadmap (stages 2–3) | Ceiling | Source |
| --- | --- | --- | --- | --- | --- |
| CCF editing: options, market, features | **yes** — 96 CCF descriptions | **no** — told: the steps of five of SDD's own changes, the tank and the tyres among them | **stage 3** | **possible** | CCF_DATA_*.xml; config_model_support.xml; ADR-0051 |
| WriteDataByIdentifier (0x2E): module settings | **yes** — ≈2,300 writeable identifiers in the data | **no** | **stage 3** | **possible** | MDX_*.xml WRITEABLE |
| Legacy Jaguar configuration menus (X100…X400) | **yes** — 10 menus | **no** | **stage 3** | **possible** — after the SCP/NVJCOM stacks | CONFIG_MENU_*.xml; FEATUREPROG, RETROFIT |
| Set-up after a module replacement | **yes** | **no** | **stage 3** | **possible** | SA_*ECURenewal, SA_LcfToEcu, MODULE_SETUP |
| VIN write into a module | **yes** | **no** | **stage 3** — only as part of a module replacement | **possible** | SA_KVMVinLearn, CFG_VINLEARN |
| TPMS module or receiver replacement | **yes** | **no** | **stage 3** | **possible** | SA_TyrePressureModuleReplace, SA_TyrePressureReceiverReplace |
| Odometer write | **yes** | **excluded** | **excluded** | **excluded** — ADR-0024: never | SA_OdoWrite, F2_CAL_ODO |
| Navigation map activation (InControl, NGI) | **JLR online services** | **no** | **no** | **no** — needs JLR's services | ict-mapupdater.exe, SA_NGImapUpdate |

## Keys, security, programming

| Function | SDD 169 | Here | Roadmap (stages 2–3) | Ceiling | Source |
| --- | --- | --- | --- | --- | --- |
| Key programming, passive entry | **yes** | **excluded** | **excluded** | **excluded** — safety rule, ADR-0005 | SA_KeyProg*, SA_PassiveKey*, PATS |
| Erase and recover keys; how many there are and the history of their programming | **yes** | **excluded** | **excluded** | **excluded** — safety rule, ADR-0005 | SA_EraseKeys, SA_RecoverKeys, SA_KeyProgHistory |
| Immobiliser target IDs, start authorisation | **yes** | **excluded** | **excluded** | **excluded** — safety rule, ADR-0005 | SA_Write*Sid, SA_StartAuthorisation, SA_PcmSecurityWrite |
| Legacy ECU coding (Omitec) | **yes** | **excluded** | **excluded** | **excluded** — safety rule, ADR-0005 | CURRENT_JLR_MCP_APP_OMITEC_* |
| Module reflashing (VBF), software update | **yes** | **excluded** | **excluded** | **excluded** — safety rule, ADR-0005 | COMMON_JLR_VBF_UPDATES_FLASH (479); SWDOWNLOAD, FLASH*, IVS |
| PDI programming, software service actions | **yes** | **excluded** | **excluded** | **excluded** — safety rule, ADR-0005 | SA_PDI; IVS VehicleServiceActions |
| Arbitrary CAN transmit | **yes** | **excluded** | **excluded** | **excluded** — safety rule, ADR-0005 | engineering tools |

## Measurement (separate hardware)

| Function | SDD 169 | Here | Roadmap (stages 2–3) | Ceiling | Source |
| --- | --- | --- | --- | --- | --- |
| Oscilloscope and multimeter (VMM) | **yes** | **no** | **no** | **other hardware** — a USB scope; not in the plan | COMMON_VMM_SYSTEM; OSCILLOSCOPE.pdf |
| Tests with SDD's own measuring unit: compression, fuel pressure, motors and latches, vibration, wheel balance | **yes** — 29 names of its service menu, 799 places | **no** | **no** | **other hardware** | CURRENT_JLR_JVA_RUNTIME; idu_nvh_*; SA_IDUDiagnosticsTest |
| Sensor probe tester (UST), pipe tester | **yes** | **no** | **no** | **other hardware** | CURRENT_IDS_UST_UST (542 pages); PipeTester |

## Sessions, reports, evidence

| Function | SDD 169 | Here | Roadmap (stages 2–3) | Ceiling | Source |
| --- | --- | --- | --- | --- | --- |
| Session report | **yes** — the codes, their snapshots, what changed since the first reading | **built** — one bundle: survey, captures, reads, live runs, mileage; stamped. Since ADR-0031 the same session prints as a document, or saves as one web page a browser turns into a PDF; ProwlOne DX has its own report of the check, each code in it with when it was set | **—** | **built** | SDD's own screens; F11; ADR-0019; ADR-0031 |
| **The report before buying a car**: what its modules remember of its past, put together for one who does not repair cars | **no** — most of the numbers are on its live screen, each by itself among some thousands | **built** — ProwlOne DX: the mileage of every module against the cluster's, a hit, how long ago the codes were cleared, the faults with the kilometres they came at, the car's number in every module, the overheats, the oil and the battery: what to ask about, what is without remarks, what the car does not tell, and all that happened by the kilometres. Two sheets on paper. No verdict | **—** | **built** | ADR-0062 |
| Evidence mark on every row (SYNTHETIC / SOURCE_BACKED / VEHICLE_CONFIRMED) | **no** | **built** | **—** | **built** | DEVELOPMENT_PRINCIPLES |
| A tester's report becomes evidence (intake) | **no** | **built** | **—** | **built** | F13; ADR-0016 |
| Unknown stays unknown: validation states | **no** | **built** | **—** | **built** | DEVELOPMENT_PRINCIPLES |
| The sessions of a car kept and opened again, trends | **yes** | **built** — ProwlOne DX: by the car's number, codes, mileage and charge side by side; in its Professional edition those of every car, opened with no car connected | **—** | **built** | SDD's own screens; ADR-0049 |
| A session of yesterday taken up where it stopped | **yes** — "continue last session" | **no** — it is opened to be read | **—** | **possible** | SDD's own screens |
| A session carried to another computer and opened there | **yes** — export and import | **built** — ProwlOne DX, its Professional edition: the file is saved where the person chooses and opened on another computer among its car's sessions; it is looked at, set side by side and printed, and is not written among those of that computer | **—** | **built** | SDD's own screens; ADR-0049 |
| Pictures and recordings of the screen, kept by car | **yes** | **no** | **no** — the computer's own tools do it | **possible** | SDD's own screens |
| Pre-delivery inspection and campaign sessions, warranty codes | **yes** — for JLR's dealers | **no** | **no** | **no** — nothing outside a dealer's work | SDD's own screens |
| Print, PDF, sharing | **yes** — print | **built** — the session as a document: print, PDF through the system dialog, saved as one web page, VIN masking (ADR-0031) | **—** | **possible** — a workshop template with its own letterhead | SDD's own screens; ADR-0031 |

## Platform and ease of use

| Function | SDD 169 | Here | Roadmap (stages 2–3) | Ceiling | Source |
| --- | --- | --- | --- | --- | --- |
| Windows 10/11 and macOS (Apple Silicon) without a virtual machine | **partly** — officially no; unofficial builds install | **built** | **—** | **built** | ROADMAP positioning 2026-09-05 |
| Automatic adapter discovery, no install ritual | **no** | **built** — inbox usbser driver | **—** | **built** | F3; F8 |
| MongoosePro clones | **likely** | **built** — found by the same USB identity; one answered on a tester's Mac (2026-11-28) | **—** | **built** | F3; CURRENT_STATE.md |
| Interface languages | **partly** — 12 languages, no Ukrainian | **built** — English, Russian, Ukrainian | **—** | **built** | F11; F17/F18 |
| Bench: a virtual vehicle for practice and CI | **no** | **built** | **—** | **built** | ADR-0020 |
| One safety class per operation; unknown is unavailable | **no** | **built** | **—** | **built** | SAFETY_BOUNDARIES |
| No JLR subscription or account | **no** — a subscription to talk to a car | **built** | **—** | **built** | ROADMAP F9 access path |
| Works offline | **partly** — authentication and updates online | **built** | **—** | **built** | CURRENT_JLR_AUTHENTICATION_RUNTIME |
| Knowledge library separate from the app, stamped and dated | **—** | **built** — ProwlOne DX takes it from our own server by a personal code, one model at a time (ADR-0050) | **—** | **built** | ADR-0019; ADR-0050; G4 |

## The theoretical ceiling — could the excluded rows be done at all?

Recorded 2026-09-12 from the owner's question, so the analysis is not run twice. Of the rows SDD does and ProwlOne will never do, what is a true technical wall and what is only a line this project draws? **For information; it decides nothing. `ADR-0005` and `ADR-0024` stand.**

The honest answer is that almost all of it is technically possible. The hardware transmits — the adapter already sends frames on the read path (`transmit_diagnostic_frame` in `mongoose-jlr`); the protocol is standard UDS, so a write is the same machinery with a different service (`0x2E` write, `0x31` routine, `0x34`/`0x36`/`0x37` download, `0x27` security access); and the data is mostly on disk — 371 `.vbf` firmware payloads, the DID access classes, the routine ids, even `AlgData.dll`. Three barriers stand, and only one is a true technical wall:

1. **Security access (`0x27`, seed→key) — the real wall.** Keys, immobiliser, most coding, reflashing, PDI and odometer write all sit behind it: the module issues a seed and the tool must return the correct key or is refused. That key is computed by JLR's secret algorithm. It exists physically on the owner's disk as `CURRENT_JLR_ALGDATA_RUNTIME/Runtime/AlgData.dll` (104 KB, a compiled JLR binary), but using it means reverse-engineering a proprietary secret — the exact *security programming* line `ADR-0005` draws. This project has never touched it. Without it, everything secured is unreachable no matter what is built.
2. **Arbitrary CAN transmit — no wall at all.** Technically trivial: the wire write already exists, and a `send_raw` would only expose it. It is blocked purely by this project's own architecture checker.
3. **Risk and policy — decisions, not limits.** A wrong or interrupted flash bricks a module (recovery is a bench or a tow); an odometer write is the fraud the mileage survey exists to expose (`ADR-0024`). These are chosen lines, not technical ceilings.

| Excluded capability | Technically possible? | What stands in the way |
| --- | --- | --- |
| Arbitrary CAN transmit | **trivial, now** | The wire write already exists (transmit_diagnostic_frame); send_raw would only expose it. Blocked solely by our own rule (check-architecture.mjs). |
| ECU coding (0x2E) | **partly now** | Unsecured writes are reachable now; secured ones sit behind security access. |
| Odometer write | **technically yes** | A simple write/routine protocol-wise (SDD's own SA_OdoWrite). It is the exact fraud the mileage feature exists to expose. |
| Keys | **yes, behind 0x27** | The protocol is simple (0x27 + routines/writes); the key computation is JLR's secret. |
| Immobiliser | **yes, behind 0x27** | The same target IDs and start authorisation, all behind security access. |
| VBF reflashing | **yes, behind 0x27** | 0x34/0x36/0x37 + routines; the .vbf format is known and 371 files sit on disk. An interrupted flash bricks the module irreversibly; recovery is a bench job. |
| PDI programming / software service actions | **yes, behind 0x27** | A superset of reflashing plus IVS orchestration (part lineage, SOTA). |

So the answer to *could we, in theory* is **yes — except for the secured operations, where a secret that is JLR's stands in the way**. The ceiling is not in the code and not in the hardware; it is in the three lines this project chooses not to cross.

## Where the SDD column comes from

Read on 2026-09-12 from the locally extracted SDD 169 corpus (never committed, see `research/sdd/PROVENANCE.md`), by component:

- `CURRENT_JLR_XCL_XML_DATA_XML/Xml/PLATFORM_*.xml` — 55 programme-year documents: buses, gateways with `access_method ROUTINE_CONTROL`, identifier sets `NET`, `SWDL`, `PDI`, `BATT`, the `ccf_source` of each car;
- `…/<PROGRAM>_<YEAR>/MDX_*.xml` and `<ECU>.xml` — per-module data indexes: over the CURRENT tree about 8,000 `READABLE`, 2,300 `WRITEABLE` and 120 `CONTROLLABLE` identifiers, routines, `SECURITY_REFS`, `swdl` properties, `securitymethods`;
- `CURRENT_JLR_MCP_APPS_DA_RUNTIME` (507 scripts) and `CURRENT_JLR_VCON_RUNTIME` (173) — SDD's applications by name: `SA_*` service actions, `CFG_*` procedures, `SF_*` service functions, `FLASH*`, `SWDOWNLOAD`, `MODULE_PROG`, `SA_KeyProg*`, `SA_OdoWrite`; `CURRENT_JLR_MCP_APP_OMITEC_*` (27) — brake bleed, injector grading, ECU renewal and coding; `CURRENT_IDU2_APPLICATIONS` (43) — NVH and component tests;
- `COMMON_JLR_SMPACK_XML/IVS` — 17 programme documents of part lineage and software levels; `SERVICE_RULES_*` (70);
- `CURRENT_JLR_MCP_XML_XML` — `CCF_DATA_*` (96 with the XCL tree), `CONFIG_MENU_*` (10), `DRIVE_CYCLE_*` (7);
- `COMMON_SDD_DATA_*` — `SNAPSHOT` (15,281 parameter definitions), `DTC_HELP` (6,168 documents), `ODST` (93 modules, 123 tests), `RULES` (the list of complaints, 920 maps of 223,020 rules, 8,534 conditions they share, one document for each of 53 model-years), `SYMPTOM_HELP` (15), `PDF` (some fifty), `QUAL` (472);
- `COMMON_VMM_SYSTEM`, `CURRENT_JLR_JVA_RUNTIME`, `CURRENT_IDS_UST_UST` — the measurement hardware's software; `CURRENT_JLR_VIN_DECODE_XML` — 33 decoders; `CURRENT_JLR_ALGDATA_RUNTIME` — the seed/key algorithms; the text database `CURRENT_PAG_MCP_TEXT_XML` for the names SDD gives things.

What SDD's interface offers — the snapshots of a code, the sessions kept, the comparison, printing — was marked `likely` or `not found` until its own screens were gone through on 2026-12-26; those rows say *SDD's own screens*. The column *Here* comes from `CURRENT_STATE.md`, `ROADMAP.md`, `SAFETY_BOUNDARIES.md` and the code.
