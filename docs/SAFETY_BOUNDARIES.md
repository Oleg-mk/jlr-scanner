# Safety Boundaries

Every diagnostic operation must have one explicit safety class. If classification, applicability, or procedure validation is absent, the operation is unavailable: the system fails closed.

## Operation classes

### `READ_ONLY`

Identification, DTC read, live data, configuration read, and passive CAN monitoring.

The operations the product has today, every one of this class, by what its
record in the session bundle is called:

| bundle field | record schema | what it is | decided |
| --- | --- | --- | --- |
| `captures` | — | a listen on one bus for a stated time; nothing is transmitted | F8 |
| `car_identifications` | `prowlone.car-identification`, operation `CAR_IDENTIFICATION` | the search for the number of a car nobody has described: one `ReadDataByIdentifier` of `0xF190` to one module after another, at the ten addresses the data name and in their order, until one gives a VIN. Only ProwlOne DX has it | `ADR-0049` |
| `calibration_reads` | — | SAE J1979 mode 09 calibration identification | F4–F7 |
| `module_reads` | — | one `ReadDataByIdentifier` or `ReadDTCInformation` to one module | F10, `ADR-0012` |
| `standard_obd_reads` | `prowlone.standard-obd-read` | the legislated J1979 services | `ADR-0022` §7 |
| `live_read_runs` | `prowlone.live-read-run`, operation `LIVE_READ` | a module read repeated at a stated cadence, floor and cap in the shell; the same series can be exported as a spreadsheet, which is a rendering of the record and not a second one, and on the bench nothing is written to disk | `ADR-0022`, amended 2026-09-12 |
| `mileage_surveys` | `prowlone.mileage-survey`, operation `MILEAGE_SURVEY` | one `ReadDataByIdentifier` per module the data names a distance for | `ADR-0024` |
| `module_passports` | `prowlone.module-passport`, operation `MODULE_PASSPORT` | one `ReadDataByIdentifier` per identification identifier the platform declares for a module — part numbers, serial, software and hardware levels, shown as the text they are | `ADR-0027` |
| `battery_reads` | `prowlone.battery-state`, operation `BATTERY_STATE` | one `ReadDataByIdentifier` per module and battery identifier the loaded data names — state of charge, current, estimated temperature, quiescent current, cumulative charge and discharge, time in service, monitor resets, cold cranking voltage, battery type, and the traction battery of a hybrid — each value the number the data describes or the bytes it does not; no threshold of this product is applied and nothing is written: battery registration and monitor reset stay out of stage 1, and `0x4020` is read as a count of them | `ADR-0030` |
| `ccf_reads` | `prowlone.ccf-read`, operation `CCF_READ` | one `ReadDataByIdentifier` per module and identifier holding a block of the car configuration file, sync module first and then each copy - on the cars of 2014 and later one answer holds every block behind a list of them, and they are taken out of it by that list and by the numbers of their rows - decoded with SDD's own layout; every value the type it is, a copy's difference two readings side by side, nothing judged; the write service SDD names beside every block is not recorded | `ADR-0028`, amended 2026-12-19 |
| `fault_records` | `prowlone.fault-records`, operation `FAULT_RECORDS` | what the modules keep with the fault codes the check has read: for each code of a module on a CAN bus one `ReadDTCInformation` with the subfunction `0x04`, the readings written down when it was set, and one with `0x06`, its counters, every record of that one code; beside them one `ReadDataByIdentifier` of the module's distance and two of its clock. No session is opened, no module unlocked. Only ProwlOne DX has it | `ADR-0052` |
| `stop_start_checks` | `prowlone.stop-start`, operation `STOP_START_CHECK` | SDD's own check of the stop-start system: one `ReadDataByIdentifier` at a time per condition and flag its table names for the car's engine and gearbox, repeated no faster than a live read while the car stands, is driven once above the speed SDD names and stands again; the engine is stopped and started by the car itself and by nothing of ours; the steps, the verdict and every answer that changed are recorded. No session is opened, no module unlocked. Only ProwlOne DX shows it | `ADR-0055` |
| `misfire_checks` | `prowlone.misfire-check`, operation `MISFIRE_CHECK` | SDD's own check of which cylinder misfires, asked of the engine's module alone: whether the module has finished its own misfire check (service `0x01`, PID `0x01`), at first and after every round until it has, then one request at a time for the results of each cylinder's misfire monitor (service `0x06`, the monitors SDD's list of cars names for the engine), and every third time the speeds, the coolant and the load (service `0x01`), repeated no faster than a live read; every answer that changed is recorded. A petrol engine SDD has no such check for is asked first which of these monitors it has (service `0x06`, item `0xA0`), at its module's own address where that is one of the standard's: `0x7E0`, or `0x18DA10F1` by 29-bit identifiers. No session is opened, no module unlocked. Only ProwlOne DX shows it | `ADR-0056` |
| `gearbox_checks` | `prowlone.gearbox-check`, operation `GEARBOX_CHECK` | SDD's own check of what the automatic gearbox has learned, for the older six-speed one of the wear of a bush, asked of the gearbox's module: one `ReadDataByIdentifier` at a time for the corrections of its clutches and how many times each was learned, and for the number of the car the module keeps, and one `ReadDTCInformation` for its fault codes; the gear, the engine's speed, the torque and the oil besides, repeated no faster than a live read while, where a clutch has still to learn, a person drives the car as SDD's lesson for that clutch asks; the older gearbox's module does not tell the engine's speed, and for that one number the engine's module is asked, in the same turn; the gearbox learns by itself and by nothing of ours, and what it has learned is not reset here; the verdict and every answer that changed are recorded. No session is opened, no module unlocked. Only ProwlOne DX shows it | `ADR-0057` |
| `gears_checks` | `prowlone.gears-check`, operation `GEARS_CHECK` | SDD's own check of whether every gear of the nine-speed gearbox engages and stays in: one `ReadDataByIdentifier` at a time, to the gearbox's module for the gear it asks its clutches for, the gear that is in and the warmth of the oil, to the engine's module for its speed and to the lever's module for the gearbox's mode, and one `ReadDTCInformation` for the fault codes of the first two, repeated no faster than a live read while a person stands with the lever in P, N and R and then drives the first five gears as SDD asks, with another at the laptop; the person moves the lever and the gearbox shifts by itself, and by nothing of ours; every change of the gear is recorded with its moment. No session is opened, no module unlocked. Only ProwlOne DX shows it | `ADR-0057`, amended |
| `fuel_trim_checks` | `prowlone.fuel-trim-check`, operation `FUEL_TRIM_CHECK` | SDD's own check of the mixture a petrol engine burns, asked of the engine's module alone: one `ReadDataByIdentifier` at a time for what the engine adds to its fuel or takes away, at the moment and as learned, or for its whole memory of that, for the fine correction after the catalyst, and for the revs, the coolant, the fuel in the tank and the state of the oxygen sensors; an engine that keeps it all is read once and at rest, and one that is asked while it runs is asked no faster than a live read while a person lets it idle and then holds the revs, the car standing; what the engine has learned is not reset here; every number, its limits and every answer are recorded. No session is opened, no module unlocked. Only ProwlOne DX shows it | `ADR-0058` |
| `adblue_checks` | `prowlone.adblue-check`, operation `ADBLUE_CHECK` | SDD's own two checks of the fluid a diesel's exhaust is cleaned with, asked of the engine's module alone: one `ReadDataByIdentifier` at a time for how high the fluid stands in its tank and how warm it is, for the warmth of the catalyst, the ammonia it holds and whether the fluid is under pressure, and for the engine's way of running; one `ReadDTCInformation` for its fault codes; and, where the module is at one of the standard's own addresses for the engine, whether the engine has completed its trial of the catalyst, with its speed (service `0x01`, PIDs `0x01`, `0x0C` and `0x41`). Standing it ends by itself within a minute. On the drive, which begins by a key of its own and is made by a person on the road with another at the laptop, the same is repeated no faster than a live read; the engine tries its catalyst by itself and by nothing of ours, and neither its counters nor its codes are reset here; every number, its limits and every answer are recorded. No session is opened, no module unlocked. Only ProwlOne DX shows it | `ADR-0059` |
| `crash_records` | `prowlone.crash-record`, operation `CRASH_RECORD` | what the airbags' module remembers of a crash, asked of that module alone as SDD asks it: one `ReadDTCInformation` for its fault codes, then one `ReadDataByIdentifier` at a time for the number of the car it keeps and for its two records, `0x5817` and `0x5818`, each waited for up to fifteen seconds and asked once more only where its answer came broken. It is read when a person opens the view, and again on their key. The record is not cleared, and the crash state of the module is not reset. It tells how somebody drove: the session's own copy on their disk has it whole, and the file they save to be sent has it only where they tick it, or says how many were left out. No session is opened, no module unlocked. Only ProwlOne DX shows it | `ADR-0060` |
| `car_pasts` | `prowlone.car-past`, operation `CAR_PAST` | what the car's modules remember of its past, for one who is about to buy it: one `ReadDataByIdentifier` at a time, to every module that answered the check, for the number of the car it keeps (`0xF190`) and then for those of these counters that SDD's data give it: how far since its codes were cleared and how many warm-ups, how far with the engine lamp lit, whether it holds a crash and how many, how far since the oil was changed and how far to the service, how often the coolant, the oil and the gearbox got too hot, and how far since the particulate filter was cleaned. Where no module has told how long ago the codes were cleared, the engine's module is asked once by the standard (service `0x01`, PIDs `0x01`, `0x21`, `0x30` and `0x31`). It is read when a person first opens the report before buying, once a check, and again on their key where nothing answered. No counter is reset. A module's word on a crash is in the session's own copy whole, and in the file that is sent only where the person ticks it. No session is opened, no module unlocked. Only ProwlOne DX shows it | `ADR-0062` |
| `ignition_reads` | `prowlone.ignition`, operation `IGNITION` | how the car's ignition stands, by its own word: one `ReadDataByIdentifier` of `0xDD06` to the engine's module, and where it does not tell, to the next of those the data have this number of, until one does; as the check of a car begins and then every five seconds while the ignition is on, between two other requests and never over a link that has moved; one that is off is asked about for two minutes and no longer. It is recorded where the word is another than the one before. No session is opened, no module unlocked. Only ProwlOne DX asks it | `ADR-0063` |
| `beyond_reads` | `prowlone.beyond-read`, operation `BEYOND_READ` | what a module knows beyond SDD's list for this car: one `ReadDataByIdentifier` at a time, to the one module the person chose, for each of those numbers SDD reads of the same module in other cars like this one and does not list for this one, 114 at the most; each is asked once and waited for up to two seconds, and three silences in a row end it. It begins by a key of its own and by nothing else, and takes turns with a live reading that goes on. A refusal is kept as the module's answer, and an answer of another length than SDD says is kept and not told. No session is opened, no module unlocked. Only ProwlOne DX shows it | `ADR-0064` |
| `alarm_memories` | `prowlone.alarm-memory`, operation `ALARM_MEMORY` | what set the alarm off, asked of the one module that remembers it, that of the car's body or of its fuse box: one `ReadDTCInformation` for its fault codes, then one `ReadDataByIdentifier` for the last eight times, `0xC00B`, `0xC009` or `0x4146`, each asked once more only where no answer came. It is read when a person opens the view, and again on their key. The memory is not erased: for that SDD asks a module for its key. No session is opened, no module unlocked. Only ProwlOne DX shows it | `ADR-0065` |
| `terrain_modes` | `prowlone.terrain-modes`, operation `TERRAIN_MODES` | on what ground the car was driven, asked of the one module that counts it, that of Terrain Response or on the latest cars the gateway: one `ReadDTCInformation` for its fault codes, then one `ReadDataByIdentifier` for the distance of each mode this car has (`0x2A36` to `0x2A3A`, `0x2A3C`), the road's first, and one for the time in each (`0x2A31` to `0x2A35`, `0x2A3B`), each asked once more only where no answer came. A distance that is not told ends it. It is read when a person opens the view or the report before buying, and again on their key. The counters are not erased, though SDD has a routine for that. No session is opened, no module unlocked. Only ProwlOne DX shows it | `ADR-0068` |
| `timing_chain_checks` | `prowlone.timing-chain-check`, operation `TIMING_CHAIN_CHECK` | SDD's own check of how far the timing chain of the 2.0 diesel has stretched, asked of the engine's module alone: one `ReadDataByIdentifier` for the name of its software (`0xF188`, and `0xF124` where the data do not know that name), then its speed and its coolant (`0xF40C`, `0xF405`) one at a time and no faster than a live read, until the engine has run for ten seconds and is at 60 °C; and then, once, two places of two bytes each in the module's memory (`ReadMemoryByAddress`, service `0x23`), which the data declare for exactly that software. For these two the module is taken into its extended session (`0x10 0x03`), as SDD does it, and put back into its ordinary one (`0x10 0x01`) right after, whether they came or not. It is the only check here that reads a module's memory and the only one that opens a session. No address comes from anywhere but the data, and none is guessed at; nothing is unlocked, started or written. A person starts the engine and lets it run with the car standing. Only ProwlOne DX shows it | `ADR-0067` |

An operation not in this table does not exist in the product. Adding one
means adding it here, with its class, in the same change. The first three
carry no schema of their own inside the bundle; that is a gap this table
makes visible rather than a decision.

### `VOLATILE_CONTROL`

Actuator commands whose effects end with the session or power cycle.

### `SERVICE_ROUTINE`

Explicit, validated service procedures. SDD's on-demand self tests are
classified here: `ADR-0032` **lists** them per module, with SDD's own name,
timings and instructions, and `ADR-0036` runs the one self test `0x0202`.
Listing is knowledge, running is a routine, and the class is what keeps the
two apart.

So it is with SDD's service procedures told whole (`ADR-0051`): ProwlOne DX
shows them step by step and runs none. Their record says that a routine of a
module is a step; it holds no request, no level of access and nothing of how
a module is unlocked.

The operations of this class the product has, since stage 2 began
(`ADR-0036`, 2026-09-18). Each exists in the interface only inside the
service mode the person switched on for the session, asks its own
confirmation, and is recorded with what it changed:

| bundle field | record schema | what it is | decided |
| --- | --- | --- | --- |
| `dtc_clears` | `prowlone.dtc-clear`, operation `DTC_CLEAR` | one `ClearDiagnosticInformation` (UDS `0x14`, every group; DS2 `0x05`; KWP2000 `0x14`) to one module whose fault codes were read in this session, on the link to the car the clear goes over, by a read that brought them and not a refusal (`ADR-0036`, amended 2026-12-22); since that night sent once, over the link of the read it was confirmed on, compared under the lock it is sent under, never again after the cable was taken up again, one operation on the car at a time, and a clear that may have reached the module unanswered is `UNKNOWN` and the module is read again; since 2026-12-25 that read goes over the same link or is not made, and a clear or a routine that reached the module, or may have, ends the ground the read before it gave — the read that found them and the read made after the clear travel with the record, so what was erased is kept; over UDS the clear is tried in the default session and, where the module asks, in the extended session opened for it and left after it | `ADR-0036`, step 1 |
| `routine_runs` | `prowlone.routine-run`, operation `ROUTINE_RUN` | one run of a routine of the reviewed table of `ADR-0036` (the self test `0x0202` and twenty-three resets of learned values, counters and records, each matched by identifier and by the name the module's own index writes), on a module whose index declares it without a security level, and since 2026-12-19 only in the way SDD's own data runs it there: the session it names - the default one asked for, or the extended one opened and held with `TesterPresent` - `RoutineControl` start with nothing after the number or with the one byte the table's line covers, and the time it gives. A reset is sent only where an item of SDD's own menu for that car runs it and does nothing else to the car: one no item runs, one SDD runs only as a step of a larger procedure, one whose conditions the car does not meet, and one whose conditions wait for the car's configuration to be read are listed with that as the reason and never sent. What SDD has done around a reset - the ignition, the gear, the clearing of the codes - is said to the person and not done for them. A routine SDD opens the module's security for is listed with that as the reason and never sent. Where SDD asks for results they are asked for until the module has them or the time has passed, and their first byte is read as SDD reads it; where it asks for none the run is over when its time is. The way back to the default session is a step of its own after the run, whatever ended it; every exchange is in the record, and once the run has ended the module's codes are read again - both reads in the record. Since 2026-12-22 the start goes over the link of the read it was confirmed on and every later step over the same link, once, or not at all; one operation on the car at a time; a start that may have reached the module unanswered is `UNKNOWN` | `ADR-0036`, step 2, amended 2026-11-28, 2026-12-15, three times on 2026-12-19 and on 2026-12-22 |
| `sub_network_reads` | `prowlone.sub-network-read`, operation `SUB_NETWORK_READ` | the fault codes and the part number of the modules behind a gateway the data opens with a routine command, one module at a time: the extended session on the gateway, the gateway mode `0x0300` started with the module's own address, two ordinary reads answered through the gateway, the mode stopped and the default session back whatever was answered; no second start over a gateway that has not let go, and no clear or routine beside it; since 2026-12-22 every module over the link the run began on, once, and the run ends where that link has moved; the gateway and the address are the data's, nothing is written to any module | `ADR-0036`, amendment of 2026-12-17 and of 2026-12-22 |

Validation of these, as earned: the clear is `VEHICLE_CONFIRMED` since
2026-12-03 — over UDS `0x14`, in the default session, on the instrument
cluster of a Discovery 4 MY10 over `hs-can`, witnessed by a second tool
before and after (`ADR-0036`, amendment of 2026-12-03) — and
`IMPLEMENTED` / `FIXTURE_TESTED` over DS2 and KWP2000 and for the
extended-session retry; the routine run and the reading behind a gateway are
`IMPLEMENTED` / `FIXTURE_TESTED`, no car yet.

### `PERSISTENT_CHANGE`

Adaptations or configuration changes. These are allowed only in the future Engineering level, with explicit user confirmation and a validated procedure.

### `FORBIDDEN_PROGRAMMING`

ECU firmware/VBF programming, bootloader or recovery flashing, immobilizer/key programming, and security programming. These operations are outside the product scope.

Since `ADR-0033` the library carries JLR's own IVS part lineage — which
software part number belongs to which assembly — and a passport read is
compared with it. That is a comparison of numbers and changes nothing: the
product downloads no software, writes nothing to a module, and proposes no
programming action. The programming material in that same component, its
service actions and coordinated flash lists, is refused by the ingest rather
than filtered, and the attributes that exist only to drive programming
(`SOTAEnabled`, `CertificationRequired`, `ProgInSvc`, `ConfigurationMethod`)
never enter the library.

## Non-negotiable rules

- No diagnostic write operation exists without an explicit safety classification.
- No automatic vehicle-changing action occurs on app startup, device discovery, transport connection, or vehicle identification.
- Discovery and connection are never authorization to write.
- Unknown or unvalidated procedures fail closed.
- Live Mongoose execution accepts only a validated READ_ONLY transaction —
  a `PreparedDiagnosticTransaction` on the J1979 path, a
  `PreparedUdsTransaction` on the UDS path (`ADR-0012`, `ADR-0015`); the
  frontend cannot provide CAN IDs, raw bytes, service numbers, DIDs, routes,
  or bitrates.
- Automatic adapter detection, USB connection, and board-info never authorize
  or trigger vehicle CAN transmission - with one exception, ProwlOne DX, the
  application for the car's owner (`ADR-0049`, 2026-12-20): once its cable is
  in a car - it sees the car's battery, 9 V or more (`ADR-0030`, amended
  2026-12-22) - it asks the car for its number, and of the car that has named itself it
  reads the configuration, every module's codes and the kilometres; whenever the
  link to the car has moved - the cable taken up again, or one reading under 9 V -
  it asks for the number again before anything else (2026-12-25). All of it is
  `READ_ONLY`, by the ordinary prepared reads; a car that says nothing is asked
  for two minutes and then only when the person asks; nothing that changes a car
  follows from a connection there either. ProwlOne's own shell does not offer the
  request, and the architecture check holds it to that.
- In ProwlOne DX the service mode below is the person's confirmation of one
  operation: it is on from that confirmation to the end of that operation
  (`ADR-0049`, decision 5).
- The K-line protocols (`ADR-0029`) carry the same rule as UDS: beside the
  clear of `ADR-0036`, the `ds2` and `kwp2000` crates have no
  `StartDiagnosticSession`, no `SecurityAccess`, no routine, no write, no
  download or upload; the frame encoders are private and the architecture
  check names every request they can make. `StartCommunication 0x81` is the
  link handshake ISO 14230 requires, not a diagnostic session. Of a KWP2000
  module's data only the two blocks SDD reads its faults by can be asked for
  (2026-12-19).
