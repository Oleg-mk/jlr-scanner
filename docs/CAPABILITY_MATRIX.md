# Capability matrix: SDD 169 against ProwlOne

Written 2026-09-12 at the owner's request, updated 2026-09-17 when the last row open inside stage 1 closed: what a person gets from SDD at its fullest, what ProwlOne does today in stage 1 (read-only), what the roadmap adds in stages 2 and 3, and what the product could reach if the goal were the most function possible. Rows are not only SDD's functions: some things only ProwlOne does. This is a planning matrix, not a promise; `ROADMAP.md` decides order, `SAFETY_BOUNDARIES.md` decides what never happens.

## How to read it

| word | meaning |
| --- | --- |
| `yes` | SDD does it (seen in the corpus or in SDD's own scripts) |
| `built` | ProwlOne does it today, `IMPLEMENTED / FIXTURE_TESTED` at least |
| `partly` | part of it exists; the note says which part |
| `stage 1, open` | inside the declared stage-1 scope, not built |
| `stage 2` | stage 2 of `ROADMAP.md` — service functions, its own ADR and safety class first |
| `stage 3` | stage 3 — configuration; `ADR-0005` still forbids firmware |
| `possible` | technically reachable with this adapter and this data; not decided |
| `other hardware` | needs hardware this product does not target (VMM, a scope) |
| `JLR online services` | lives in JLR's online services, not in SDD's own data |
| `excluded` | excluded by the safety rules; a decision, not a technical limit |
| `no` | does not do it |
| `likely` | SDD very likely does it; not verified in the corpus |
| `not found in the data` | not found in SDD 169's data; may still exist in its runtime |
| `—` | not applicable, or already answered by the column before |

**Counts.** 99 rows. SDD does 63 of them. ProwlOne today: 48 built, 5 partly, none open inside stage 1 — the graphs and gauges of F15 were built on 2026-09-17, on 2026-09-18 stage 2 began with the clear of the codes and the extended session around it, and since 2026-12-19 the self test and the reviewed resets are run where SDD's own menu offers them and as its data runs them. The roadmap: 18 in stage 2, 8 in stage 3. The ceiling: 42 already reached, 45 possible, 3 need other hardware, 8 excluded for good, 1 no. 10 rows are things SDD does not do and ProwlOne already does; 8 rows are things SDD does that ProwlOne will never do.

## Vehicle, modules, network

| Function | SDD 169 | ProwlOne now (stage 1) | Roadmap (stages 2–3) | Ceiling | Source |
| --- | --- | --- | --- | --- | --- |
| Vehicle chosen from a programme and model-year picker | **yes** — by VIN or by hand | **built** — 55 programme-years from the library | **—** | **possible** — filled from the VIN read off the car | PLATFORM_*.xml (55); F11 |
| VIN decoding with SDD's tables | **yes** | **built** — a typed VIN | **—** | **built** | CURRENT_JLR_VIN_DECODE_XML (33 decoders) |
| VIN read from the vehicle (J1979 mode 09) | **yes** | **built** | **—** | **built** | obd-j1979 vehicle_info |
| Network map: buses, modules, gateways | **yes** | **built** — drawn as SDD draws it; every state explained | **—** | **built** | PLATFORM_*.xml; F11 M1 |
| Module survey with the route and the reason when unreachable | **partly** — shows what it reaches | **built** | **—** | **built** | F10, ADR-0013/0014 |
| Network check: who answers, codes from every reachable module | **yes** | **built** | **—** | **built** | CANLinkMonitorData.xml; F11 |
| Module passport: part numbers, serial, software level (F111/F112/F113/F18C) | **yes** | **built** — ADR-0027, F19: one screen across all modules; 34,788 identification records, each set against JLR's own lineage (ADR-0033) | **—** | **built** | PLATFORM data_identifier_set NET/SWDL/PDI; ADR-0027; ADR-0033 |
| Software level checked against JLR's catalogue | **yes** — IVS part lineage, SOTA | **built** — ADR-0033: every passport number set against the lineage, four states, no verdict | **—** | **built** — numbers only; software is never downloaded | ADR-0033; COMMON_JLR_SMPACK_XML/IVS (15 documents, 67,755 assemblies) |
| CCF read (car configuration file) | **yes** | **built** — ADR-0028, F20: block by block from the keeper and the copies, SDD's layout; 47 programme-years; on seventeen of them, the cars of 2014 and later, one answer holds the whole of it (2026-12-19) | **—** | **possible** — + the 'digital car' from the CCF (which optional module is fitted: built, ADR-0046) | CCF_DATA_*.xml (48); PLATFORM car_configuration; ADR-0028 |
| Listen-only capture, nothing transmitted | **not found in the data** | **built** | **—** | **built** | F8/F10 capture |
| Mileage from every module in one click, differences, event stamps | **no** — one module at a time; and it can write one | **built** — 92 module families declare 0xDD01 | **—** | **possible** — + compared with earlier sessions | ADR-0024; SA_OdoWrite, F2_CAL_ODO on SDD's side |
| K-line and DS2: the early Range Rover, ABS/VIM on the Defender L316 | **yes** | **built** — ADR-0029, both slices: the buses, the protocols, the adapter's own K-line words confirmed on the bench, and the read in the module panel; no K-line module has answered yet | **—** | **built** | ADR-0029; CURRENT_JLR_KCODEC_RUNTIME; PLATFORM networks KW2000/DS2/ISO |
| SCP (J1850 PWM) and NVJCOM (JAGCAN) of the older Jaguars | **yes** | **no** — modules shown with the reason | **no** — not in the plan | **possible** — the adapter has the hardware; protocol stacks needed | PLATFORM_X100..X404 networks; F9 2026-09-07 |
| Modules behind a gateway (MOST, SUB_CAN1, NGI) | **yes** | **built** — fault codes and part number, one module at a time through the gateway, in the service mode (`ADR-0036`, 2026-12-17); no car yet. The modules on NGI of 2016 and later are opened as SDD opens them, and the MOST modules read by their own address (`ADR-0039`, amended 2026-12-19). The 29-bit layout of the older L319, L320 and L322: no | **stage 2** | **built** | PLATFORM gateway access_method; ADR-0036, amendment of 2026-12-17; ADR-0039 |
| Battery state during the session | **yes** | **built** — a card in the session column with the state of charge, voltage, current and temperature; the rest — parked drain, ageing, history, traction battery — in the battery panel (ADR-0030) | **—** | **possible** — the same card refreshed at a cadence, as live reading does | ADR-0030; PLATFORM NET sets, DID formatting; SDD keeps no state of health |

## Fault codes

| Function | SDD 169 | ProwlOne now (stage 1) | Roadmap (stages 2–3) | Ceiling | Source |
| --- | --- | --- | --- | --- | --- |
| DTC read from one module (UDS 0x19) | **yes** | **built** | **—** | **built** | uds 0x19 02; F10 |
| Code and failure-type descriptions | **yes** — 93,521 descriptions, 257 failure types | **built** — SDD's own text, English or Russian (ADR-0034); our own wording for the standard's codes in three languages (ADR-0025) | **—** | **built** | rdsDtcHelp*.xml; dtcDescriptions.xml (EN, RU); dtcFaultTypes.xml |
| DTC status byte | **yes** | **built** — status mask | **—** | **built** | uds dtc.rs |
| Occurrence counters, extended data (0x19 06) | **not found in the data** | **no** | **—** | **possible** | — |
| Freeze frame, legislated OBD (mode 02) | **not found in the data** | **built** | **—** | **built** | obd-j1979 modes |
| DTC snapshot records per module (0x19 04) | **not found in the data** | **no** | **—** | **possible** | — |
| Legislated OBD codes (modes 03, 07, 0A) | **not found in the data** | **built** — 04 and 08 deliberately absent | **—** | **built** | obd-j1979 |
| OBD readiness monitors (mode 01) | **not found in the data** | **built** | **—** | **built** | obd-j1979 current_data |
| Monitor test results (mode 06) | **not found in the data** | **built** | **—** | **built** | obd-j1979 |
| Clearing codes (UDS 0x14, mode 04) | **yes** | **built** — stage 2 step 1 (2026-09-18): in the service mode, after one confirmation, over UDS and K-line; the report keeps what was cleared and what came back | **—** | **built** | ADR-0036; ROADMAP F23 |
| Fault history across sessions | **not found in the data** | **no** | **—** | **possible** | — |

## Live data

| Function | SDD 169 | ProwlOne now (stage 1) | Roadmap (stages 2–3) | Ceiling | Source |
| --- | --- | --- | --- | --- | --- |
| Live parameters with units | **yes** — 15,281 definitions, 4,977 names | **built** | **—** | **built** | COMMON_SDD_DATA_SNAPSHOT catalogues |
| Parameter names in Ukrainian and Russian | **partly** — Russian yes, Ukrainian no | **built** — the product's own dictionary | **—** | **built** | ADR-0025 |
| Repeated reads at a stated cadence (16 pairs, 100 ms floor, 10 min cap) | **yes** — datalogger | **built** | **—** | **built** | ADR-0022 |
| Several modules in one live set | **likely** | **built** | **—** | **built** | ADR-0022 |
| Graphs and gauges | **yes** | **built** — F15 visual layer (2026-09-17): the table as the one list, tiles, one chart over time, the operator's own limits, an instrument panel after the cluster | **—** | **built** | ROADMAP F15; ADR-0022 amendment 2026-09-17 |
| Recording to a file, CSV export | **likely** | **built** — every sample in the session bundle; the series exports as CSV, every row saying what it is worth | **—** | **possible** — streamed to a file during the run itself | ADR-0022 §5, amended 2026-09-12 |
| Legislated live data (mode 01) | **likely** | **built** | **—** | **built** | obd-j1979 |
| Derived channels, triggers, two-signal compare | **likely** | **no** | **—** | **possible** | — |

## Knowledge and guidance

| Function | SDD 169 | ProwlOne now (stage 1) | Roadmap (stages 2–3) | Ceiling | Source |
| --- | --- | --- | --- | --- | --- |
| Help screen per code: causes, actions, set conditions | **yes** | **built** — SDD's own text, English or Russian, from JLR's two packs; no Ukrainian | **—** | **built** | ADR-0034; COMMON_SDD_DATA_DTC_HELP_LANG_EN, _RU |
| Help and names in Ukrainian | **no** | **built** | **—** | **built** | ADR-0025/0026 |
| Symptom-driven tree without a code, pinpoint tests | **yes** — RULES: 56 documents, 78 MB | **no** | **—** — needs its own ADR | **possible** | COMMON_SDD_DATA_RULES |
| Symptom help pages | **yes** — 15 pages | **no** | **—** | **possible** | COMMON_SDD_DATA_SYMPTOM_HELP |
| Code leads to a parameter ('watch this signal') | **partly** — named in the prose | **no** — 223 codes name an identifier | **—** | **possible** | F9 2026-09-10 |
| What tests and routines a module declares | **yes** | **built** — listed per module with SDD's name, timings and words, each with whether it is run from here and, where not, why (the rows of *Actuators and self tests* and the counted block below) | **—** | **built** | ADR-0032; COMMON_SDD_DATA_ODST (93 modules, 123 tests) |
| Bulletins, campaigns, recalls | **JLR online services** — TOPIx | **no** | **no** | **possible** — from open sources only | — |
| Wiring diagrams | **JLR online services** — TOPIx | **no** | **no** | **possible** — from open sources only | — |
| Reference documents (heated seats, oscilloscope…) | **yes** — 13 PDFs | **no** | **—** | **possible** — the product's own texts | COMMON_SDD_DATA_PDF |
| Every unsupported case shown with its reason | **no** | **built** | **—** | **built** | F10; DEVELOPMENT_PRINCIPLES |

## Service functions

| Function | SDD 169 | ProwlOne now (stage 1) | Roadmap (stages 2–3) | Ceiling | Source |
| --- | --- | --- | --- | --- | --- |
| Service interval reset | **yes** | **partly** — the oil-service reset the engine controller declares (`0x4024`), in the service mode, where SDD's menu has an item of its own for it and opens no security, with the steps SDD has around it: 31 of its 165 rows in the counted block below. SDD's own service-interval programs: no | **stage 2** | **possible** | SA_ServiceInt, FT_OILRESET; ADR-0036 |
| Brake bleed (ABS) | **yes** | **no** | **stage 2** | **possible** | CFG_BRAKEBLEED, SA_ArcAutoBleed, ABSBrakeBleedBridge |
| EPB service mode and release | **yes** | **no** | **stage 2** | **possible** | CFG_EPBRELEASE, SA_ParkBrkRelease, CFG_EPB_CLCHCAL |
| DPF regeneration, replacement, counters | **yes** | **no** | **stage 2** | **possible** | SA_DieselRegeneration, SA_DieselReplaceDPF, SF_DPFRESET, SA_DieselCounterReset |
| Adaptation resets: fuel trims, transmission | **yes** | **partly** — the clears of learned values of the reviewed table, in the service mode, where SDD's menu has an item of their own for them and opens no security: the gearbox's (`0x4013`, 91 of 183 rows and 45 more once the configuration is read), the fuel mass observer's (`0x402C`, 29 of 37). The seats' SDD runs only with the seat's calibration, and it waits for the whole procedure. SDD's own adaption programs: no | **stage 2** | **possible** | SA_FuelAdapt*, ZF_TCM_ADAPTION_LEARN, SA_GM5ECUResetAdaptions; ADR-0036 |
| Air suspension and ride-height calibration | **yes** | **no** | **stage 2** | **possible** | SA_AirCal, AIR_SETUP, SA_L405_AirCal, SA_SuspCalib |
| Steering angle and DSC sensor calibration | **yes** | **no** | **stage 2** | **possible** | SA_SteerColCalib, SA_ABSSASSENSORCALIB, SA_DSCYawSensorCalib |
| Seat, door-glass, headlamp sensor calibration | **yes** | **no** | **stage 2** | **possible** | SA_DriverSeatCalibration, SA_DrvDoorGlassCalib, SA_HeadlampAxleSensorCal |
| TPMS sensor learn | **yes** | **no** | **stage 2** | **possible** | CFG_TPMS, SA_TpmWheelSensorTest, SA_TyrePressureConfirmation |
| Idle speed, purge valve, fuel-pump inhibit tests | **yes** | **no** | **stage 2** | **possible** | CFG_IDLESPEED, CFG_PURGEVALVE, CFG_FUELPUMPINHIBIT |
| Fuel and EVAP leak checks | **yes** | **no** | **stage 2** | **possible** | LEAKCHECK, SA_FuelLeakCheck, DW_ECM_P0442..P0456 |
| ARC hydraulics, active exhaust, active driveline tests | **yes** | **no** | **stage 2** | **possible** | SA_Arc*, SA_ActiveExhaustValve, SA_ActiveDriveline |
| Stop-start diagnostic, battery check and registration | **yes** | **partly** — the reset of the battery monitor's data (`0x201A`), in the service mode, on the two programme-years where SDD's menu runs it without security. On sixteen more SDD's item for a replaced battery runs another routine, `0x040E` of the gateway, which the reviewed table has no line for. The stop-start diagnostic and SDD's battery check: no | **stage 2** | **possible** | SA_StopStartDiagnostic, BATTERYCHECK; ADR-0036 |
| Injector coding and grading | **yes** | **no** | **stage 3** | **possible** | CFG_INJDISPLAY, DDE4InjectorGraderBridge |
| Settings: Terrain optimisation, Servotronic curves, disc-wear level | **yes** | **no** | **stage 3** | **possible** | SA_TerrainOptimisation, SA_ServotronicCurves, SA_DiscWearProtectionLevel |
| Flight recorder: read, capture, clear | **yes** | **partly** — event reads with mileage in F16 | **stage 2** — capture and clear | **possible** | SA_FlightRec*, CFG_FLIGHTREC |
| Guided drive cycles | **yes** — 7 profiles | **no** | **—** | **possible** — reads while driving | DRVCYCLE, DRIVE_CYCLE_*.xml |

## Actuators and self tests

| Function | SDD 169 | ProwlOne now (stage 1) | Roadmap (stages 2–3) | Ceiling | Source |
| --- | --- | --- | --- | --- | --- |
| On-demand self test (ODST, routine 0x0202) | **yes** — 123 tests, 93 modules | **built** — run in the service mode as SDD's own data runs it on that car: the session, the time, whether the results are asked for and how they are judged (`ADR-0036`, 2026-12-19). 3,215 of 3,472 rows; the rest SDD opens the module's security for. `FIXTURE_TESTED`, no car yet | **stage 2** | **built** | ADR-0032; COMMON_SDD_DATA_ODST; MDX ROUTINE_IDENTIFIERS |
| Actuator control (0x2F) | **yes** — ≈120 controllable identifiers in the data | **no** | **stage 2** | **possible** | MDX_*.xml CONTROLLABLE |
| Routines (0x31): calibrations, resets, checks | **yes** | **partly** — the self test and the 23 resets of the reviewed table, each only where SDD's menu offers it by an item of its own, as SDD's data runs it and with the steps SDD has around it; calibrations and checks: no. The counted block below says what else SDD's menus run | **stage 2** | **possible** | MDX_*.xml ROUTINE; UMF scripts; ADR-0036 |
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

| Function | SDD 169 | ProwlOne now (stage 1) | Roadmap (stages 2–3) | Ceiling | Source |
| --- | --- | --- | --- | --- | --- |
| CCF editing: options, market, features | **yes** — 96 CCF descriptions | **no** | **stage 3** | **possible** | CCF_DATA_*.xml; config_model_support.xml |
| WriteDataByIdentifier (0x2E): module settings | **yes** — ≈2,300 writeable identifiers in the data | **no** | **stage 3** | **possible** | MDX_*.xml WRITEABLE |
| Legacy Jaguar configuration menus (X100…X400) | **yes** — 10 menus | **no** | **stage 3** | **possible** — after the SCP/NVJCOM stacks | CONFIG_MENU_*.xml; FEATUREPROG, RETROFIT |
| Set-up after a module replacement | **yes** | **no** | **stage 3** | **possible** | SA_*ECURenewal, SA_LcfToEcu, MODULE_SETUP |
| VIN write into a module | **yes** | **no** | **stage 3** — only as part of a module replacement | **possible** | SA_KVMVinLearn, CFG_VINLEARN |
| TPMS module or receiver replacement | **yes** | **no** | **stage 3** | **possible** | SA_TyrePressureModuleReplace, SA_TyrePressureReceiverReplace |
| Odometer write | **yes** | **excluded** | **excluded** | **excluded** — ADR-0024: never | SA_OdoWrite, F2_CAL_ODO |
| Navigation map activation (InControl, NGI) | **JLR online services** | **no** | **no** | **no** — needs JLR's services | ict-mapupdater.exe, SA_NGImapUpdate |

## Keys, security, programming

| Function | SDD 169 | ProwlOne now (stage 1) | Roadmap (stages 2–3) | Ceiling | Source |
| --- | --- | --- | --- | --- | --- |
| Key programming, passive entry | **yes** | **excluded** | **excluded** | **excluded** — safety rule, ADR-0005 | SA_KeyProg*, SA_PassiveKey*, PATS |
| Erase and recover keys, history | **yes** | **excluded** | **excluded** | **excluded** — safety rule, ADR-0005 | SA_EraseKeys, SA_RecoverKeys, SA_KeyProgHistory |
| Immobiliser target IDs, start authorisation | **yes** | **excluded** | **excluded** | **excluded** — safety rule, ADR-0005 | SA_Write*Sid, SA_StartAuthorisation, SA_PcmSecurityWrite |
| Legacy ECU coding (Omitec) | **yes** | **excluded** | **excluded** | **excluded** — safety rule, ADR-0005 | CURRENT_JLR_MCP_APP_OMITEC_* |
| Module reflashing (VBF), software update | **yes** | **excluded** | **excluded** | **excluded** — safety rule, ADR-0005 | COMMON_JLR_VBF_UPDATES_FLASH (479); SWDOWNLOAD, FLASH*, IVS |
| PDI programming, software service actions | **yes** | **excluded** | **excluded** | **excluded** — safety rule, ADR-0005 | SA_PDI; IVS VehicleServiceActions |
| Arbitrary CAN transmit | **yes** | **excluded** | **excluded** | **excluded** — safety rule, ADR-0005 | engineering tools |

## Measurement (separate hardware)

| Function | SDD 169 | ProwlOne now (stage 1) | Roadmap (stages 2–3) | Ceiling | Source |
| --- | --- | --- | --- | --- | --- |
| Oscilloscope and multimeter (VMM) | **yes** | **no** | **no** | **other hardware** — a USB scope; not in the plan | COMMON_VMM_SYSTEM; OSCILLOSCOPE.pdf |
| Vibration analyser (JVA), NVH tests, wheel balance | **yes** | **no** | **no** | **other hardware** | CURRENT_JLR_JVA_RUNTIME; idu_nvh_* |
| Sensor probe tester (UST), pipe tester | **yes** | **no** | **no** | **other hardware** | CURRENT_IDS_UST_UST (542 pages); PipeTester |

## Reports, history, evidence

| Function | SDD 169 | ProwlOne now (stage 1) | Roadmap (stages 2–3) | Ceiling | Source |
| --- | --- | --- | --- | --- | --- |
| Session report | **likely** | **built** — one bundle: survey, captures, reads, live runs, mileage; stamped. Since ADR-0031 the same session prints as a document, or saves as one web page a browser turns into a PDF | **—** | **built** | F11; ADR-0019; ADR-0031 |
| Evidence mark on every row (SYNTHETIC / SOURCE_BACKED / VEHICLE_CONFIRMED) | **no** | **built** | **—** | **built** | DEVELOPMENT_PRINCIPLES |
| A tester's report becomes evidence (intake) | **no** | **built** | **—** | **built** | F13; ADR-0016 |
| Unknown stays unknown: validation states | **no** | **built** | **—** | **built** | DEVELOPMENT_PRINCIPLES |
| Vehicle history across sessions, trends | **likely** — dealer database | **no** | **—** | **possible** | CURRENT_JLR_DEALER_DATABASE_RUNTIME |
| Print, PDF, sharing | **likely** | **built** — the session as a document: print, PDF through the system dialog, saved as one web page, VIN masking (ADR-0031) | **—** | **possible** — a workshop template with its own letterhead | ADR-0031 |

## Platform and ease of use

| Function | SDD 169 | ProwlOne now (stage 1) | Roadmap (stages 2–3) | Ceiling | Source |
| --- | --- | --- | --- | --- | --- |
| Windows 10/11 and macOS (Apple Silicon) without a virtual machine | **partly** — officially no; unofficial builds install | **built** | **—** | **built** | ROADMAP positioning 2026-09-05 |
| Automatic adapter discovery, no install ritual | **no** | **built** — inbox usbser driver | **—** | **built** | F3; F8 |
| MongoosePro clones | **likely** | **not found in the data** — USB ids unknown; first thing collected from a tester | **—** | **possible** | ROADMAP positioning |
| Interface languages | **partly** — 12 languages, no Ukrainian | **built** — English, Russian, Ukrainian | **—** | **built** | F11; F17/F18 |
| Bench: a virtual vehicle for practice and CI | **no** | **built** | **—** | **built** | ADR-0020 |
| One safety class per operation; unknown is unavailable | **no** | **built** | **—** | **built** | SAFETY_BOUNDARIES |
| No JLR subscription or account | **no** — a subscription to talk to a car | **built** | **—** | **built** | ROADMAP F9 access path |
| Works offline | **partly** — authentication and updates online | **built** | **—** | **built** | CURRENT_JLR_AUTHENTICATION_RUNTIME |
| Knowledge library separate from the app, stamped and dated | **—** | **built** | **—** | **built** | ADR-0019; G4 |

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
- `COMMON_SDD_DATA_*` — `SNAPSHOT` (15,281 parameter definitions), `DTC_HELP` (6,168 documents), `ODST` (93 modules, 123 tests), `RULES` (56 documents, 78 MB), `SYMPTOM_HELP` (15), `PDF` (13), `QUAL` (472);
- `COMMON_VMM_SYSTEM`, `CURRENT_JLR_JVA_RUNTIME`, `CURRENT_IDS_UST_UST` — the measurement hardware's software; `CURRENT_JLR_VIN_DECODE_XML` — 33 decoders; `CURRENT_JLR_ALGDATA_RUNTIME` — the seed/key algorithms; the text database `CURRENT_PAG_MCP_TEXT_XML` for the names SDD gives things.

What SDD's interface does at run time — printing, recording, history — is not in the data and is marked `likely` rather than asserted. The ProwlOne columns come from `CURRENT_STATE.md`, `ROADMAP.md`, `SAFETY_BOUNDARIES.md` and the code on 2026-09-12.
