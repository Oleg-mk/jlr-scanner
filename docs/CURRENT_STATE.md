Status: **2026-12-05, later — a session a car answered is a test now, and it corrected the bench.** The first tester's session of 2026-12-03 (1.2.14: a read, the clear, the read after, the pass over 39 modules), its identity removed and with his consent, is `fixtures/captured/l319_my10_fault_code_pass_and_clear_2026-12-03.json`; `crates/mongoose-jlr/tests/captured_session_replay.rs` sends the same 42 requests through the adapter stack over the bench transport to a vehicle that answers with the car's bytes, and requires every answer, every code and every count of the adapter's trace to come out as on the car. Its first run found one difference, in the bench: the indication after a transmit carried status zero where the adapter has said `0x106` on every transmit since 2026-11-14 — corrected, the replay green. `FIXTURE_TESTED`, the answers `captured`; the adapter's own bytes are not in a session report and are still the bench's model.**

Earlier — **2026-12-05 — the loop of every stepped operation moved from the window into the shell; pushed as be1e58c, not released.** The live read, the mileage survey, the passport, the configuration read, the battery read and the routine run were each paced by a timer in the interface; the shell now drives each to its end on a thread of its own (`run_driver.rs`), at the same pace, and the interface only reads the state. The driver is `FIXTURE_TESTED` (three tests); its wiring into the six start commands was run the same day in the built application on the bench, each run reaching its end with nothing asked from the window, two of them with the window minimised — `FIXTURE_TESTED`, synthetic answers, no adapter and no car yet.**

Earlier — **2026-12-03, afternoon — build 1.2.15 released: the session keeps its own copy, and the flow names the service operation.** After the first tester lost a whole session to a laptop that shut down instead of hibernating, the shell now writes the session report by itself after every recorded operation — `Downloads\ProwlOne`, one file per session, replaced on every write through a temporary file; the report panel says where, the save button stays for a copy elsewhere, the bench still writes nothing — and, while the service mode is on, the session's list of steps has "Run a service operation" after the read, with the save step done once the copy exists. `IMPLEMENTED` / `FIXTURE_TESTED`; three unsigned installers on the Releases page. The wake of the VIM is on hold: SDD's data holds only the method's name, its logic is in SDD's own program code, and the VIM is the immobilizer control module — nothing is guessed there.**

# Current State

This file records what is done. `ROADMAP.md` records what is next and why in that
order, including the owner-only gates. Keep both current; neither may live only
in a chat session.

Earlier — **2026-12-01, later — the first tester's session on 1.2.12, engine running: the narrow entry answers on a car, the adapter stays clear; the amendment of `ADR-0043` (decisions 10, 11, 13, 14) is `VEHICLE_CONFIRMED`, its recovery (decision 12) untouched because nothing needed it.** 39 modules in 82 s; 28 answered, every one behind its narrow entry, the PCM in 0.7 s where 1.2.11 had taken 134 s and 147 s; the 11 silent are the same 11 as in every session of his since 1.2.7, all `optional` on the fitment map — not fitted, each costing 2 s behind the narrow entry and 2 s behind the pass-all pair of decision 11, which answered nothing and choked nothing with the engine running. No `0x204`, no `0x0E`, no unanswered close, no dropped frame, the indications one `0x106` per transmit; 49 voltage reads, 14.57–14.92 V, all measured, and one 84 s gap in them where the check ran. On the owner's word the same day, decision 15 of `ADR-0043`: once a narrow entry has answered on the adapter, a silent module is not sent again behind the pass-all pair — the second wait that cost 22 s of his 82 s pass — built with its test, for the next build. Also today, on his ask: the head of the plate holds the top of the window below 1100 px, the voltage in view the whole time as SDD keeps it (commit b80a40f, for the next build).**

Earlier — **2026-12-03 — the first write of this product on a car, confirmed: the clear of a module's fault codes (`ADR-0036`, step 1) on the first tester's Discovery 4, witnessed by his Autel before and after. And the `0xAF` read of 1.2.14 confirmed in the same session.** His session on 1.2.14, car standing, ignition on, engine off: the instrument cluster read two confirmed codes (B1A85-96 at `0x28`, U0121-00 at `0x68`); the clear `14 FF FF FF` was answered `54`; the read right after found none; his Autel listed the same two codes, Intermittent, before, and "No fault codes detected" after. `VEHICLE_CONFIRMED` for the clear over UDS on that module of that car — and for nothing wider. Every fault-code record of the session sends `19 02 AF`, and the BCM answered two codes where 1.2.13 read one, the second (B1B01-87) at `0x20`, historic, as the previous entry predicted. The check of every module answered 28 of 39, the eleven silent ones the same as always, eight codes left on the car; the pass took 115 s against 82 s on 2026-12-01 (engine off this time, engine running then), cause not visible in the file, recorded as an observation. Nothing built; the next work is planned in this entry.**

Earlier — **2026-12-01, night — build 1.2.14 released: the fault-code read asks as SDD's own read does, status mask `0xAF`, and the screen names each code's state beside its byte.** Prompted by the first tester's Autel list of his car's ten codes against our 1.2.12 file: nine code for code, the tenth — the BCM's B1B01-87, Autel "Historic" — a code the mask `0x08` does not ask for. On the owner's word («перевір, яку маску посилає SDD — і зробити так само»): SDD sends `0xAF`, every code that has failed, is pending or confirmed, or has the lamp requested, and none of its module documents for our cars sets another; the read now sends it (`19 02 AF`), and each code's state — present now, confirmed, pending, historic, the lamp — stands beside the byte in the three languages. `IMPLEMENTED` / `FIXTURE_TESTED`; the tester's next session decides it: the BCM should answer two codes, the second historic.**

Earlier — **2026-12-01, evening — build 1.2.13 released: the head of the plate pinned below 1100 px and the second wait dropped once a narrow entry has answered (`ADR-0043`, decision 15); and the first tester's Autel scan, sent as a screenshot, agrees with our 1.2.12 session on 27 of 29 modules.** The Autel lists 29 modules, Pass or Fault with a count: our 28 answers are its 29 less the VIM, and the fault counts agree on 27 — IPC 2, BCM 2, TCCM 1, ACM 2, IPMB 1, KVM 1, AAM 1 on the Autel against ours, which differ only on the BCM (1 against 2). His second screenshot, the Autel's own list of its ten codes, closes that: nine are ours code for code and status for status, decoded from the raw bytes in his file; the tenth, the BCM's B1B01-87 (key transponder), the Autel marks Historic, and our read asks for confirmed codes alone (mask `0x08`), which a historic code is not. Nothing missed, one class not asked for. On the owner's word («зробити так само») the read now asks as SDD's own read does, status mask `0xAF` — every code that has failed, is pending or confirmed, or has the lamp requested; not the untested — and the screen names each code's state (present now, confirmed, pending, historic, the lamp) beside the byte; for the next build. The VIM answers the Autel and not us: fitted, then, and as recorded on 2026-11-23 SDD wakes it through the BCM first (`VIM_CONNECT_01`), a write that stage 1 does not send; the Autel evidently does. The other ten silent modules are not on the Autel's list either — not fitted, confirmed from a second tool.**

Earlier — **2026-12-01 — build 1.2.12 released with the fix for the choked adapter; found 2026-11-30 from the first tester's session on 1.2.11: the pass-all receive filter on a busy bus; `ADR-0043` is amended (the narrow entry, the fallback, recovery, stage times), built and tested; the connector voltage is `VEHICLE_CONFIRMED`.** His file (55 reads, 199 voltage asks, two passes, the second with the engine running): the PCM read took 134 s and then 147 s with the adapter handing up 7 records a second instead of 1,400, the firmware answered `0x204 eOutOfBuffers` once, the close went unanswered, the MS-CAN channel stayed open and every later open was refused `0x0E eDeviceInUse` — twenty modules drawn as silent that never were asked. The same shape was in his 1.2.9 sessions of 2026-11-15, milder with the engine off. Not a regression: the cost decision 1 of `ADR-0043` accepted knowingly, now paid. The amendment: a channel opened for one module listens behind a narrow entry (its response identifier under a full mask, big-endian as the vendor library writes it); the pass-all pair is the fallback, used when the firmware refuses the narrow entry or a read gets no answer behind it, and the record says which one answered; a choked adapter is recovered once per operation — both CAN channels closed when an open is refused as in use or an entry for want of buffers, the transport reopened and the board asked when a stale close times out again — with every step on the record; the record times its stages; the voltage ask pauses during the network check. Built the same day in `mongoose-jlr`, the shell and the interface, with the bench able to fake a firmware that passes nothing behind a narrow entry, swallows closes or holds a channel; 94 adapter tests and the whole-stack reconnect test green. `IMPLEMENTED` / `FIXTURE_TESTED`; the tester's next session on the next build decides it. Settled by the same file: 11.7 V on the header against 11.8 V on his meter, and 14.8 V with the engine running — the voltage at the connector of `ADR-0030` is `VEHICLE_CONFIRMED`; his CCM and OCS drawn grey as optional, as his SDD draws them.**

Earlier — **2026-11-28 — stage 2, step 2 widened: the resets a module declares, run from a reviewed list; the cable confirmed on Apple silicon by a tester; reading on the move allowed with a passenger.** The L322 tester (issue #1) asked for SDD's `Clear adaption values` on his gearbox and for live reading while driving; the owner's answer the same day: nothing stops stage 2 at the desk, a car to correct on arrives in two weeks. `ADR-0036` is amended (written first, accepted, then built): the one routine of step 2, the self test, becomes a **reviewed table of twenty-five lines** — the self test and twenty-four resets of learned values, counters and records — each run only where the module's own index declares the identifier *under a name the table covers*, because the data shows an identifier alone names nothing (`0x4013` is a gearbox adaptation clear on a TCM and an oil-change reset on a PCM; `0xF002` closes a tailgate on one module and clears adaptations on another). The 253 identifiers of the corpus were read through by name; VIN learn, keys, immobilisation, programming, EEPROM, plant modes, configuration and everything that moves or primes stay out, each class named in the ADR. A reset has no screen and no time in the data (`MAX_ROUTINE_RUN_TIME` is empty in all 8,095 declarations): the extended session is opened, the start's answer is the result, one request for results follows and its refusal by name ends nothing, the way back at once, the codes read again. The closed routine type is built from a table line and a declaration's name by its one constructor and the guard counts the table against the ADR; the survey marks the matching declarations `runnable` with their kind; the interface offers one key under such a declaration inside the service mode, one question with a plain sentence by kind («модуль забуде вивчене і вивчить знову під час їзди»), the answer as the module gave it. The bench's SYNTHMOD declares `0x0406 Reset All Adaptions` and answers it; the whole-stack test runs it (`10 03`, `31 01 04 06`, `3E 00`, `31 03 04 06` refused `0x24`, `10 01`) and refuses the same identifier under another name; the interface test runs it after the question; the browser preview walks it (its session now remembers the service mode, which it never could). `IMPLEMENTED` / `FIXTURE_TESTED`; no reset has met a car; the L322 tester's TCM `0x4013` is the one asked for. Also today, from his report in the issue: his clone cable is seen on Apple silicon with macOS 27, the first such confirmation in writing; and the standing-car rule of `ADR-0022` is reversed — reading on the move is allowed when a passenger runs the application.**

Earlier — **2026-11-27 — the connector voltage on the bare adapter, said as it is; the L322's last breakpoint read as open; 1.2.10.** Two sessions of the owner's adapter in USB with nothing known on the OBD side (2026-11-15 and 2026-11-27, 128 reads): the command answers every time with status `0x00000000` (`eSuccess`), body +8 always `0x00000003`, and a value that wanders between 0 and 7.9 V with no pattern, every raw value a whole multiple of 35.44 mV. That is all the bench says: the exchange works, and the value on a bare adapter is noise. A figure of "12.45 V read as ~36 V", carried in the 2026-11-23 status from another session's note, was never seen by the owner and is withdrawn; whether the value is the battery on a car is `NOT_YET_VALIDATED`, and the owner's rule is to show it as the firmware gives it, with no hedging note, and to draw the conclusion from the first tester's session on a car. The L322 of a tester candidate (issue #1, model year 2012) selected no breakpoint: SDD's L322 data ends with `MY10`, whose range the data leaves open above, and the interface read the open end as the one year 2010. The marker is now said as "from 2010" and a VIN of 2012 pre-selects it. The frontend test run is capped at two workers in the repository's own config after a full-width run froze the owner's PC. Released as 1.2.10 with the tester's library `3556-4E52`.**

Earlier — **2026-11-23 — three read-only corrections from the first tester's 2026-11-15 files and his SDD screens, built, verified on those files and in the interface, and the day's wrong turn removed. (1) Fitment: the platform document's `<fitment>` is exported and carried to every surveyed module; a silent `optional` module is drawn as SDD draws it — a neutral square, "optional, not fitted?" — and only a silent `mandatory` one in red: on the tester's last session 0 red instead of 11, the ten absent modules all `optional`, matching his SDD module map. The VIM, `optional` too but seen by his SDD, carries SDD's own reason: the platform document's `<method type="connect">` — SDD connects it through the BCM before reading it (`VIM_CONNECT_01`; the ISM and SCLM likewise through GEM/REM) — exported as a claim of its own and drawn as "not woken", silence expected, since this read-only stage sends no such command. (2) The configuration decoder matched an enumeration's option by the field's bits shifted down, where SDD writes most options in place: the tester's configuration read showed 110 bare numbers, now 4, and three values read wrongly before are corrected (seven seats, message centre fitted, speedometer offset 2.0). The form is chosen per parameter from its own options; 23 rows of 4 parameters in the corpus are really shifted and still are. (3) SDD's datalogger offers 253 signals for his engine where this offered 92 identifiers: the difference is SDD's generic catalogue — 1,140 identifiers qualified to no module and no car — which SDD offers and does not verify. They are now listed under every module of the live read as SDD lists them, behind a fold with a filter, ticked as the module's own are, marked "no module in SDD", declined by the module at read time (`ADR-0044`). A sweep that asked the module for each of the 1,140 was built the same day and withdrawn on the owner's word: minutes per module for a list SDD shows at once. The report dialog opens in Downloads and refuses the library's folder, after a report saved there stopped the library loading. Libraries re-issued from a fresh export carrying both new claims: owner `CBBC-3BEE`, tester `3556-4E52`. The voltage at the connector of 2026-11-15 is committed as it was; what the bare adapter answers is recorded below.**

Earlier — **2026-11-15, afternoon — the tester's session on 1.2.9: the same eleven modules silent in three full passes over two days, with the battery low and after the engine ran, so the battery is not the cause; one of them, the CCM, is on a car that has speed control, and the data points at the adaptive system's radar unit, a hypothesis his SDD screenshot will settle. While the engine ran the adapter answered late and two channels did not open — cause unknown, `ADR-0042`'s matching held. The voltage at the connector that SDD shows is one `cGetValue` with value id 3, read from the vendor library the same afternoon; `ADR-0030` amended, accepted and built the same afternoon: the adapter as an always-on source, gated next on the owner's bare adapter; building it revived a guard rule over `sdd-ingest` that had matched nothing since September. A thirteenth development principle: analyse before recording.**

Earlier — **2026-11-15 — 1.2.9 prepared: every readable identifier says who SDD qualified it to, the car's own come first in the live set and alone start the dials (`ADR-0022` amended), and the catalogue underneath was corrected — 5,687 bit-packed parameters SDD qualifies to a programme, year and engine had been exported since September as enabled for every car; re-exported, the first tester's PCM offers 92 identifiers instead of 104, sixteen of them SDD's own for L319 MY10 V8NA. Both libraries issued again from the corrected export with the first captured manifest (`F6F2-80CA`, `3BE6-F4AE`). The tester gets one message: the build, the library, one session that covers the reads only the bench has seen.**

Earlier — **2026-11-14, evening — the first answers from a car. Build 1.2.8 on the first tester's Discovery 4 (L319 MY10): frames on both buses in the listen-only captures — 20,259 in ten seconds of HS-CAN, 5,399 of MS-CAN — and 28 of 39 modules answering "Check all modules" on their own identifiers, 13 on HS-CAN and 15 on MS-CAN, with seven fault codes in five of them that the tester found to agree with SDD and his Autel on the same car. The pass entry of `ADR-0043` was the missing piece; the read path is `VEHICLE_CONFIRMED` on an L319 of MY10 for the modules that answered, and four of the nine MOST modules of `ADR-0039` answered by their own address. Eleven modules were silent — a question to the data, not a refutation; the PCM declined the two live-read identifiers the catalogue chose (RequestOutOfRange); the report intake, run that night against the tester's library, confirmed 30 reads and recorded 11 attempts, and showed one defect — the adapter's serial copied into a bus-activity note — fixed the same night, the manifest clean on re-run and placed in the export set, the owner's copy (`E108-FA14`) and the tester's (`DB0A-F4F3`), where the L319 MY10 survey now shows 39 modules reachable and no hypothesis. The file read to the end: the data does say which of the eleven SDD regards as optional — the platform document's `<fitment>`, not read until 2026-11-23 — and which one SDD would first connect through another module; the CCF read and the tester's SDD settle the rest; SDD's twelve identifiers qualified to L319 MY10 V8NA are the live set for the next session; six of the seven codes have SDD's description in the index and P1806 its help screen. Next: build 1.2.9.**

Earlier — **2026-11-14, afternoon — the pass filter on every CAN channel (`ADR-0043`), accepted and built: after its pins every channel the application opens gets the PASS entry the owner's bare adapter accepted that morning — an 11-bit and a 29-bit one, zero mask, zero pattern — recorded with the firmware's answer in every read record; a refused entry ends the open in the firmware's words; every status word is said with its name from the library's table. `IMPLEMENTED` / `FIXTURE_TESTED`, and on the owner's bare adapter 450 listen-only opens on both buses and build 1.2.8's 29 reads on diagnostic channels of both buses with every entry accepted; the tester's car is next, where frames in a listen-only capture settle whether the entry was the missing piece.** Earlier — **2026-11-14 — the firmware's status words named from the vendor library's own table (`docs/evidence/MONGOOSE_STATUS_WORDS_2026-11-14.md`): `0x100` is eMsgQueued and the `0x106` the tester's car returned after all 45 transmits of 2026-11-13 is iMsgTxDone — every frame completed on his buses, HS-CAN and MS-CAN alike, and the firmware handed no received frame to the host; the filter table entry is the next work, by its own record, and the library's own session on the owner's bench is the way to its bytes.** Earlier — **2026-11-13 — the transmit path, audited and rebuilt (`ADR-0042`): the first tester's two sessions on his Discovery 4 drew zero answers from 91 requests, and the second session file — ignition on — showed the code, not the car: the adapter's acknowledgement of every transmit (`0x8008`, status `0x100`, no text) was being taken for a refusal a few milliseconds after the write, and one frame the code did not expect then put every later command one answer behind for the whole session. The audit is `docs/evidence/TRANSMIT_PATH_AUDIT_2026-11-12.md`; the record is `ADR-0042`: the acknowledgement recorded, not judged; every answer matched by command word and sequence, indications and late answers skipped and counted; every wait with its own deadline, five seconds for the acknowledgement; what the adapter did around every read written into the read's record. Built and fixture-tested on both sessions' shapes; the gate before the tester's build is the owner's bare adapter; the first answer from a real car is still ahead.** Earlier — **2026-11-12 — builds 1.2.5 and 1.2.6: the cable on SDD's own driver (`ADR-0041`): the first tester's SDD laptop could not see his MongoosePro because SDD's package binds it to its own kernel driver and the application listed COM ports only; a second Windows transport opens that driver's device interface and the panel says which driver holds the cable — hardware-confirmed on the first tester's SDD laptop the same day (his Windows 10 Toughbook loads the driver; the owner's Windows 11 refuses it outright). His first session reached his Discovery 4 and drew no answer — read that day as the bus not acknowledging, which the next day's audit corrected: the code abandoned each request on the adapter's acknowledgement — and a close the adapter did not answer then blocked the session, fixed in 1.2.6 with the report defects his document showed.** Earlier — **2026-11-08 — build 1.2.4: the library is read one manifest at a time, and a 32-bit Windows installer joins the 64-bit one (`ADR-0040`), for the first tester from the forum, whose workshop laptop runs 32-bit Windows 10; his copy is cut to the Discovery 4 in English.** Earlier — **2026-10-12 — the testers' line is 1.2.x (`ADR-0036`, decision 8 amended at the owner's word).** No report has come from the club since September and the owner's car is not a test car, so he looks for testers beyond the club and gives them the current build, the service mode included, with his warning that a write to the car is at the tester's own risk; the tester guide describes the mode. Earlier — **2026-10-03 — the parameter and state names come in SDD's own Russian beside the English (`ADR-0034`, amended before the code), joined by the structure both language packs share, and the library is re-issued for it: `2AFF-199F`, 533,208 records.** Under the switch the help already follows, a Ukrainian or Russian reader sees SDD's own Russian name for a parameter and a decoded state where we have no wording of our own; nothing new is drawn. Later the same day the passport, mileage and battery rows followed: the mileage from the catalogue's twins; the battery through a twin the platform adapter writes from the Russian name the exporter joins to the formatting row by structure, since the platform document has no Russian of its own; the passport with none to show, because SDD names the identification identifiers in the platform document alone, in English — our own wording stands there, and nothing is invented. The library is re-issued again: `0807-B35C`, 533,775 records, 38 battery rows named in Russian. Build 1.2.2 carries the Mac fix of 2026-10-01 and all of this — the third build of stage 2, to the owner alone; build 1.2.3, the same evening, adds the header lamp beating as his own car's Start/Stop button does, measured from his video, and replaces 1.2.2 on his desk. Earlier — **2026-10-01 — the macOS build found the MongoosePro on the owner's Intel Mac, and listed it twice.** macOS gives one USB serial adapter two port names, the call-out `/dev/cu.…` and the dial-in `/dev/tty.…`; the serial library returns both and the enumeration passed both on, so the adapter panel asked him to choose between two names of one adapter. The dial-in twin is dropped now and a Mac shows one adapter. What he reported is discovery: that the adapter connects and reads on a Mac is not yet reported. Build 1.2.1 carries the fix, with step 2 of `ADR-0036` and `ADR-0039` — the second build of stage 2, to the owner alone.

Earlier — **2026-09-19, night — the MOST modules of the L319, L320 and L322 of MY10 are reachable on paper: `ADR-0039`, proposed and built the same night. SDD's data reaches their MOST ring through the ACM by each module's own address, with no routine, so a built-in hypothesis binds the sub-network to the medium-speed pair for exactly those three programme-years — twenty-eight module rows, unverified until one answers — while the older 29-bit `enhanced` layout stays `UNKNOWN` with its five numbers recorded verbatim, the X250's routine-opened gateway stays where it was, and every gatewayed module now says from the data which gateway fronts it and why it waits. At the screen the owner's L322 moved nothing, and rightly twice: the one he described is of the DS2 era, whose ring is the `enhanced` layout; and the L322 of 2010 had not moved either, because the MY10 documents give a MOST module only a physical address in the 11-bit range and no identifier pair — so decision 6 derives the request from that address and the response eight above it, the convention all 1,528 declared pairs in the corpus follow, as a hypothesis on the exporter's request, and the library is re-exported and re-issued for it. Before that, the same day — the interface met the owner's own car through his library, and two things gave way. SDD names the holders of the car configuration by their diagnostic system (`RSJB_SYSTEM_A`), so the X250's configuration read planned nothing until `ADR-0037` taught the library that a system belongs to its module; and the X250's battery monitor declares no voltage, so the low-battery precondition of `ADR-0030` — amended twice today: SDD's own band, under 11.6 V, as a precondition of the session, and the voltage from whichever of three reads is freshest — could never have appeared on his car. Both are built and fixture-tested; the bench's rail follows the scenario on every read it answers, and the owner saw the line, the voltage on the cell and the headings that hold the top of the screen in the running window («все так як і планувалося»). Yesterday's two debts are closed: the operations' names are SDD's English and a caption says so, and the stopwatch is gone. The afternoon rebuilt the live read at the screen: the chooser says what each choice holds and a module's key counts what its press will add — the cap of sixteen, not the bench and not the rule, was what hid the engine speed on his car; the two dials read themselves once the survey names them and the adapter is there (`ADR-0022`, amended); the panel lost its dark screen and its grid and gained needles that rest at zero, the odometer and the gearbox in the dials' windows; and every control on the plate has one of three forms — a key, a latch, a lens (`ADR-0038`), the owner's own sketch, judged by him at the screen: «все ідеально». And at the end of the day he walked the service mode and the clear — the flow he had judged illogical the evening before — and accepted it: «ми виправили всі мої зауваження, все тепер логічно». Then, on his word, the collective clear was built and tested, the K-line clear joined the whole-stack bench test, and stage 2, step 1 is complete on the bench end to end: **1.2.0**, declared by him the same evening — the first build of stage 2, its installers his alone (`ADR-0036`, decision 8). Step 2 began the same evening, on the amendment written before its code: the on-demand self test, routine `0x0202`, runs on the bench end to end — the extended session opened and held, the result shown as the bytes it is — and is offered in the interface under a test the module's index and the ODST pack agree on; the guard was loosened for exactly that, one constructor, one intent, one routine in a closed type. 1.2.1 waits on his word. No operation has met a car.**

Earlier — **2026-09-18, the rework — the owner walked the running window item by item and the interface was rebuilt behind him, but the day's real find was underneath: the bench had been reporting fault codes all along and the interface had nowhere to show them, and the library was being read once per module instead of once per question.** The two numbers that matter, measured on the owner's own library of 517,595 records and his own machine, in a release build: surveying 37 modules fell from 55 s to 6 s, and building the virtual vehicle from 65 s to 8 s, with a repeat of the same vehicle now free. Nothing about what the application answers changed; a test asserts that the narrowed query returns exactly what a walk of the whole store would keep. Two debts are carried to tomorrow: the help-language switch inside the self-test block does not carry all of its text, and the stopwatch used for these measurements is still in `bench_e2e.rs`, ignored by default.

Earlier — **2026-09-18, evening — stage 2, step 1 is on `main` and judged unusable by the owner at the screen: «куча багів, все нелогічно, щоб щось зробити потрібно мати IQ 130». Work stopped for the day; tomorrow begins with his list of what was illogical, and the flow is reworked before anything else of stage 2.** What the day built is described below and is not withdrawn; what it lacks is a walk-through in the real window by the person who has to use it - the tests and the browser demo passed, the owner's hands did not. The two bands (service mode, bench) were already withdrawn on his word the same evening: the switch is red while the mode is on, the header badge carries the bench and its scenario in a circle.

Earlier — **2026-09-18 — stage 2, step 1 is built on the branch `stage-2`: the service mode and the clear of the codes (`ADR-0036`); the 1.1 line waits for a car.** The first operation that changes what a module holds is on the bench end to end: the mode switched on behind one consent, the clear offered only under codes read in this session, one question, `0x14` in the default session or in the extended one opened and left for it, the codes read again, the record with what was erased, the guard loosened for exactly that service. Not yet: the collective "clear every surveyed module". The release 1.2.0, to the owner alone, follows his review of the branch.

Earlier the same day — **stage 2 is authorised (`ADR-0036`).** The owner opened stage 2 on the plan put to him: four steps, one operation class at a time — clear the codes, run a routine, drive an actuator, change an adaptation — behind a service mode switched on per session, one confirmation per operation, the extended session opened and left, every operation recorded, the guard loosened one service at a time; 1.2.x installers to him alone, the testers' line on `release-1.1`. Nothing of it is built yet; the first commit of stage 2 is step 1, the clear.

Earlier — **2026-09-17 — the live view has its face, stage 1 is built, and the product turns 1.1.0; what remains is a car.** The version says where the product stands: the second number is the stage (1.1.x is stage 1 built, 1.2.x will be stage 2, 1.3.x stage 3), the third counts the builds within it — the owner's rule, recorded in ROADMAP.md. The visual layer of F15, the last row the capability matrix held open inside stage 1, was built and pushed: the live table as the one list, a row marked for a tile or for the one chart, rows at zero hidden until asked, the operator's own warning and alarm limits where SDD records no normal range, and over the table, on one button, an instrument panel after the car's own cluster — speedometer, tachometer, and between them what crossed a limit or the key readings. Around it, three corrections the owner's screen demanded: the bench writes a reading a car could show through the parameter's own converter instead of bytes that read 136 V on a 0…5 V channel (`ADR-0020`, amendment), units are symbols in the interface language rather than SDD's codes, and a reading carries the decimals of its converter's step. The owner's words for where this leaves the stage: «з нашого боку закрита умовна теорія. зараз чекаємо підтвердження практикою» — the theory is closed on our side, and what remains is confirmation by practice: the first tester's report (M6), the map-converter scale a tester's read would settle, and F14's second slice on an early Range Rover. The validation states are unchanged in kind: the multi-module read path has never met a car.

Earlier — **2026-09-16 — what a module will accept, listed and not sent (`ADR-0035`), and the product turns 1.0.** The owner opened the desk work of stage 2 before any tester's report exists — "переписати правий бік довідника, скласти ADR, розвести операції по класах і обкатати їх на стенді можна все зараз, за столом" — and the half of SDD's module catalogue this project had always left behind entered the knowledge base. A new adapter in `sdd-ingest` reads `ACCESS_PARAMETERS` and `ROUTINE_IDENTIFIERS` from the same `MDX_<ECU>.xml` documents the readable half already came from, and writes three namespaces of its own: `sdd_module_write`, `sdd_module_control`, `sdd_module_routine`. Measured with the parser over 1,790 documents, 53 programme-years and 102 kinds of module — 2,294 writeable, 124 controllable, and 8,144 routine entries over 253 distinct routine numbers; 628 writeable and 24 controllable stand behind a security level, and every writeable and controllable one names the extended session `session_03`, so stage 2 begins with `0x10 03` and with keeping that session alive rather than with the write itself. A first count taken with regular expressions was wrong on three of the four, and the ADR corrects it in the open rather than quietly. Seven documents carry a second `<DATA_IDENTIFIERS>` or `<ROUTINE_IDENTIFIERS>` section: the adapter reads every section, and the first export, which read only the first of each, lost two routines and said nothing about it. Each row carries its safety class — a write is `PERSISTENT_CHANGE`, a control `VOLATILE_CONTROL`, a routine `SERVICE_ROUTINE` — and the module panel lists them under what was read, with the service, the session, the security level and the run time SDD declares. **Nothing sends any of it**, and the bench now says so at run time: with the declarations loaded and on screen, a whole bench session — survey, reads, fault codes, passport, configuration, battery, odometer, live reading, standard OBD, the K-line modules, a capture and the report preview — asked the vehicle for exactly four services, `0x01`, `0x03`, `0x19` and `0x22`, and for none of `0x10`, `0x11`, `0x27`, `0x2E`, `0x2F`, `0x31`, `0x34`, `0x36`, `0x37` or `0x3E`. The request constructors stay absent, `SAFETY_BOUNDARIES.md` is unchanged, and the guard in `scripts/check-architecture.mjs` is untouched. The library was exported the same day from the eleven corpus roots — 11 bundles, 12,157 sources, 380,149 evidence records, 517,595 knowledge records, none rejected, with `module_access.json.gz` holding 1,764 manifests and 10,482 records — and issued to the owner as copy `A391-A466`, valid until 2027-09-16; the application was then checked against that folder under the issuing key. The instrument itself was finished in the same stretch: the sheet turned a light Jaguar green, every bezel and border went, the plate controls carry a 1 px white hairline, and the battery became the key that starts the reading, with its poles marked and the charge drawn in its cell. **Build 1.0.0** — the owner's decision to leave 0.9.x behind ("переходь замість 0 на 1 на першому місці") — came from `0899641` (CI run 34751963231; the run on the release commit itself never finished on the morning CI stalled): `ProwlOne_1.0.0_x64-setup.exe`, 5,683,534 bytes, SHA-256 `ec3e6c173bb4d74d92ebb6b8486a15dba4807ea017a870f3f216bf4b3d9f5507`; `ProwlOne_1.0.0_universal.dmg`, 15,432,616 bytes, SHA-256 `bcc640cb8811b4dcf797e5d6e03c00d6760d3db3373cd719817c6453053288eb`. **Build 1.0.1** followed on `db9afe8` (CI run 35075826103, all four jobs green), the first that shows what a module will accept: `ProwlOne_1.0.1_x64-setup.exe`, 5,706,533 bytes, SHA-256 `d739b3bb5a110da8cd28a7851a41afa53e7fd8c756bc297a72e259d318cb0465`; `ProwlOne_1.0.1_universal.dmg`, 15,474,011 bytes, SHA-256 `93944fe46bda13db91756ad1667b2e6f44e7f1b2c6b14bf5530b75a1f9e745ff` — in `Downloads\prowlone-build-1.0.1` and on the owner's desk with the library copy A391-A466. `IMPLEMENTED / FIXTURE_TESTED`; nothing here is `VEHICLE_CONFIRMED`, because no car has answered anything yet. Since the build: the folder remembered from last time no longer takes the choice away while it reads — it counts its seconds like any other reading, both buttons stay live, and a folder chosen meanwhile wins, with the slower answer of the one it replaced dropped instead of written over it.

Earlier — **2026-09-13 — the fault-code help is SDD's own text, in English or Russian (`ADR-0034`; supersedes `ADR-0026`).** The owner withdrew the translation layer: the 27,493 rows of `help_texts.tsv` and the module that read them left the product, and no help text is translated by anyone — not by hand, not by a machine, not later. What decided it, in order: a 14B model on the owner's card had turned *exhaust gas recirculation bypass solenoid circuit* into the turbine vane actuator with every code and number intact; the rows already written were then measured against SDD's own text for the first time — 99.2 % carried the same content words and none had swapped a component, but 56 had replaced a specific procedure (*check the neutral sensor, refer to the circuit diagrams, check the circuit, then suspect the powertrain control module*) with one generic sentence about confirming the diagnosis; and SDD 169 turned out to ship the whole layer in Russian, `COMMON_SDD_DATA_DTC_HELP_LANG_RU`, the same 6,171 documents and 42,637 named texts with only the words changed, a Russian text for every one of the 38,526 names the library's screens use. The pack comes from the same installer (every file verified against the cabinet's MD5, the installer's SHA-256 confirmed); the exporter now takes a `_LANG_RU` root and writes each screen's Russian beside its English — `sdd_help_screen.<NAME>.rus`, `sdd_help_screen_items.<NAME>.rus` — from a source of its own, contributing text and nothing else, and refusing a document whose own `<language isoCode>` is not the one it is read as. The session joins a Russian line to its English by the mnemonic's name, so a name the Russian screen lacks keeps English and the lists stay the screen's length; a library issued without the pack reads as it always did. The help panel and the self-test list carry one switch, **English or Russian**, remembered on the machine; a Ukrainian interface reads Russian by default. Ukrainian is not offered for this text. The owner opened the ODST Russian pack the same morning (`COMMON_SDD_DATA_ODST_LANG_RU`, the same 93 documents, `isoCode="ru"`), and the self tests follow the same path: the ODST adapter told the language writes `sdd_odst_screen.<NAME>.rus` and `sdd_odst_screen_items.<NAME>.rus`, the items claim now written for English too, and the session joins a test's Russian to its English line for line by name. Seven mnemonics in both packs carry their own name as their text (`J_HLP_ST_FCIMC_01`…); that is what SDD shows in both languages and it is left as SDD has it. **Later the same day the code descriptions followed** (the amendment to `ADR-0034`, on the owner's word): the Russian pack's `dtcDescriptions.xml` and `dtcModuleDescriptions.xml` enter as `sdd_dtc_description.rus` beside the English alias, checked by their words since the index declares no language; a described code carries `description_data_texts["rus"]` with the same scope as its English, and the code's line on screen follows the same English-or-Russian choice as the help — our own wording for a standard code first, SDD's description next, English last, the English kept beside. The failure type's wording follows that choice too. The library was re-exported the same day with the Russian root: 499,765 records over 10,298 sources, `dtc_help.json.gz` now 9,887 manifests — 6,168 English and 3,719 Russian, the 2,449 Russian documents whose screens no car selects producing no manifest rather than a rejection — with 36,890 screens in each language, every Russian screen's items in the same order as its English twin, and `rejected: 0`; the owner's copy was stamped **2E57-6A34**, and again the same morning as **6E07-030B** once the ODST Russian pack was in — `odst.json.gz` 186 manifests, 5,651 records, 462 screens in each language with every Russian screen's items in its English twin's order, the store at 501,331 records over 10,391 sources, `rejected: 0`; 29.2 MB zipped, valid to 2027-09-13 — and a third time as **B101-0674** with the Russian descriptions: `dtc_index.json.gz` 5 manifests, 11,828 records, 5,566 (code, module) pairs in Russian against 5,569 in English (7 and 10 without a twin, SDD's own asymmetry), the store at 507,113 records over 10,393 sources, `rejected: 0`, 29.5 MB zipped. **Build 0.9.9** was cut the same morning on `c8bdbaf` (CI run 34737814836, all four jobs green): `ProwlOne_0.9.9_x64-setup.exe`, 5,321,004 bytes, SHA-256 `99a29809fad11dd80d1d688f411864e00af8ab39e88ca5e76f317128377d40ec`; `ProwlOne_0.9.9_universal.dmg`, 14,708,795 bytes, SHA-256 `f73e43544548777072d2a651f2b8ffccb871b1b34e5cfd01182090de898ee484` — in `Downloads\prowlone-build-0.9.9` and on the owner's desk beside the stamped library. **Build 0.9.10** followed an hour later on `332deef` (CI run 34739212726, all four jobs green), the first that reads the self tests' Russian: `ProwlOne_0.9.10_x64-setup.exe`, 5,321,138 bytes, SHA-256 `59053ac168978ed8a65c99e22385a3b8dce2337aa3716e89e8e590ae2b02c006`; `ProwlOne_0.9.10_universal.dmg`, 14,717,174 bytes, SHA-256 `33e8292db7f9196874d5c669635bf327e6bd4d684227fb349d72471c1872ca1a` — in `Downloads\prowlone-build-0.9.10` and on the owner's desk with the library copy 6E07-030B. **Build 0.9.11** followed on `df09659` (CI run 34740651226, all four jobs green), the first that shows the code descriptions in Russian: `ProwlOne_0.9.11_x64-setup.exe`, 5,322,684 bytes, SHA-256 `92fbf2517bd03785df613267e82710c2737a3b6c6263383721f9de178f6657bd`; `ProwlOne_0.9.11_universal.dmg`, 14,718,117 bytes, SHA-256 `75178b754686138016c0a7978fe21987ce3a79923ac91a93059ec6ab9c487567` — in `Downloads\prowlone-build-0.9.11` and on the owner's desk with the library copy B101-0674. `IMPLEMENTED / FIXTURE_TESTED`. Not decided: SDD's Russian for the code descriptions, which the same pack carries.

Earlier — **2026-09-12, night — the self tests speak, and the local translation is abandoned.** Two files of wording entered `help_texts.tsv`: the 143 most-used help lines that had none, and all 458 unique texts of the ODST pack, in Ukrainian and Russian, written here rather than by a model on the card. The table went from 26,893 rows to 27,493 — 27,350 by name and 143 by the fingerprint of their line — and the self-test list now shows a test's words in the reader's own language, through the same `help_text::screen` the fault-code help uses: our words where we have them, SDD's English line by line where we do not. Three lines already had a row: two took the wording that was already shipped, so one sentence does not appear in two forms, and one kept the row it had, because the table already uses that name for another sentence. **The local translation was stopped and discarded.** A 14B model on the owner's card had done 12,136 of 15,743 lines when a hand check of thirty random rows found nine with errors — and one of those was not clumsiness but a different component: *exhaust gas recirculation bypass solenoid circuit* came back as the variable-geometry turbine vane actuator, confidently and grammatically, with the codes and numbers intact, so the script's own checks passed it. In a diagnostic tool a line like that is worse than English: it sends a person to dismantle the wrong thing. Nothing from that run entered the library or the table; the cache stays in a temporary folder. What the corpus is, measured while deciding: 15,062 unique lines, 1.43 million characters, 221,717 words — and it is not templated (13,775 distinct frames, the top 5,000 covering 42%), so substitution cannot do it either. What is left, counted from the library rather than estimated: of 38,526 named help lines, 13,415 — 13,130 distinct sentences, 1,230,272 characters — carry no words of ours, and **every one of them is reachable**: the help layer names 21 vehicle programmes, and no line belongs to none of them. An earlier count of 12,412 with a said-to-be-unreachable remainder summed only the ten largest programmes and is withdrawn. How that text gets its words was decided the next day: it does not — `ADR-0034`, above. Earlier the same day — a K-line module is read, end to end (`ADR-0029` slice B complete; `IMPLEMENTED / FIXTURE_TESTED`, `HARDWARE_CONFIRMED` for the adapter's own words). The debt of slice B is paid: the shell reads a module on a serial line in the panel the reader already uses, and the bench answers it. A module the data places on DS2 or KWP2000 offers its own protocol's operations — the fault memory, and the identification on DS2 — and asks for no identifier, because a serial line has none to choose. A KWP2000 identification is refused in as many words: the local identifier SDD states per module does not reach this library yet, and this product does not send a default option to a car. Every K-line read leaves the record a single read leaves, so `report-intake` needed no change at all — the node address stands where a CAN identifier would, written as `node 0x72`. On the bench, `BenchRoute` gained the two lines, the stand-in adapter takes the K-line resources, the single-pin selection and the two line commands — answering the fast init the way the real firmware did, with a timeout when nothing is on the line — and the vehicle answers DS2 and KWP2000 in their own framing, the identification a `BN`-prefixed string no real part carries. The shell's end-to-end bench test now reads DS2MOD's identification and its fault memory through the whole stack and fails if either row reads anything but `SYNTHETIC`. What remains is not code: no K-line module has ever answered this application, and the one adapter command still unproven — the byte framing both these protocols want even parity for — is settled by the first L322 body module that answers or stays silent. Earlier the same day — the K-line is built, and the adapter has answered about it (`ADR-0029` slice B; `IMPLEMENTED / FIXTURE_TESTED`, `HARDWARE_CONFIRMED` for the words the probe settled). The owner plugged the MongoosePro in and asked for the half that needs no car first, then the probe. Both are done. The half without hardware: `kline-execution`, the fourth execution crate — the four reads of `ADR-0029` and no fifth, the architecture check counting them — compiling a resolved plan into DS2 or KWP2000 bytes and reading the answer back, refusing what it cannot know: a protocol not spoken, an addressing mode that is not a node address, a plan with a CAN identifier format on it, a bus that states no framing or no wake-up. The resolver's plan gained `serial_framing` and `serial_wakeup`, filled from the two text claims the platform ingest already wrote on the bus, which closed the last gap between what the data says about a line and what an execution layer needs to open one. **Then the adapter was asked.** On the bench, with no vehicle: resource 3 opens at 9600 and resource 4 at 10400, both status 0; `cSetPin(1, 7, 0)` is taken on both — and pin 99 and pin 0 are **refused**, with the firmware's own words *"MongoosePro JLR board supports ISO9141 K line on pin 3, 7 or 8"*, which is what makes the acceptance mean something. The same run named three more of the firmware's commands from its own status texts: `0x0011` is **Fast Init** — it answered *"Fast Init: Timeout on response"* with nothing on the line — so the `kw2000_fast` wake-up the platform documents name is a command this adapter performs itself; `0x0013` is `cGetString`; and `0x0014` is `SetData`, **a write to the adapter**, which the architecture check now forbids the K-line code to so much as name. One thing is still a guess and says so: the parity. Both protocols this product speaks on a K-line want even parity — DS2 9600 8E1, KWP2000 10400 8E1 — and `0x0010` is a handled command that takes J2534's own `SCONFIG` shape, but it takes a parity of 99 and a parameter that does not exist just as readily, so its zero status proves nothing; the first L322 body module that answers settles it. Evidence and the full transcript: `docs/evidence/mongoose-probe-2026-09-12/`. What slice B still owes is the shell read through the shared record and the intake, and the bench's DS2 and KWP2000 answers. Earlier the same day — the software a module carries, against JLR's own catalogue (`ADR-0033`; `IMPLEMENTED / FIXTURE_TESTED / REAL_SOURCE_INGESTED`). The passport reads what a module says it is; the next question is whether that is the software the unit is supposed to carry, and JLR answers it in the corpus. `COMMON_JLR_SMPACK_XML/IVS` is JLR's own record of which software and calibration part numbers belong to which assembly, and every passport number is now set against it: **the same number**, **the catalogue names …** with the number and SDD's part type, **the catalogue names no part here**, or **the catalogue does not carry this assembly**. Four states and not one of them a verdict — the word *outdated* is in no language file and two tests fail if it ever appears in English, Ukrainian or Russian, because the data cannot support it: `PartLineageId` carries a sequence number but only 26 of 59,254 lineage bases appear with more than one, so the corpus says what belongs together and never what replaced what. The line under the table gives the catalogue's own date, 2022-10-17, and says a difference is a difference: a replaced unit, another market, a later update all produce one. **Nothing that could programme a module was taken.** The same component carries service actions and coordinated flash lists; a document is ingested only where SDD stamps it Production and Validated, never where it holds one of those — in SDD 169 exactly the three test files — and the attributes that exist only to drive programming (`SOTAEnabled`, `CertificationRequired`, `ProgInSvc`, `ConfigurationMethod`) never enter the library at all. `ADR-0005` is untouched and reflashing stays excluded; this compares numbers and changes nothing. Real source: 20 documents found, 5 skipped (three test files, two byte-identical copies), 15 ingested, nothing rejected — 67,755 assembly records naming 258,704 parts over 15 programmes, 122 module families and 39 identifiers. The library went to 425,799 records from 358,044, 21 MB to 24 MB packed; the owner's copy re-stamped, code 0363-3484, valid to 2026-10-12. The join was measured before it was built: the passport reads identifiers on 845 programme-and-module pairs, the catalogue names parts on 878, 581 are the same pair, and on every one of those 581 the identifier the catalogue says the assembly answers on is one the passport actually reads; of the 11,332 identifiers read on those pairs, 2,586 have a catalogue part to be set against. One assumption is named where it can be found again: nothing has met a car, so the shape a module answers a part number in is not known, and `knowledge::part_number` compares letters and digits only — a tester's capture will confirm or correct it. Earlier the same day — a module says what it can be asked to do (`ADR-0032`; `IMPLEMENTED / FIXTURE_TESTED / REAL_SOURCE_INGESTED`). SDD carries, per module, the on-demand self tests that module runs on itself when a technician commands it — a pump motor test on an ABS, a lamp check, an actuator cycle — with a name, a running time, a timeout and a screen of instructions written for whoever runs it. Until now this project recorded only that such a capability existed: no name a person reads, no description at all. The module panel now ends with that list, and the list is all it is. **This build runs none of them and the section has no button**: a self test is a routine, not a read, and routines are stage 2 with their own ADR, their own safety class and their own confirmation. Every record still carries `SERVICE_ROUTINE`, no `RoutineControl` constructor exists anywhere in the product, and the architecture check still forbids one by name. The ingest now writes the test's timings, which help screen a given car is given, and what each screen says — the same chain `ADR-0026` already uses for fault-code help — so the ODST slice went from 1,153 records to 4,085 over the same 93 documents: 1,153 test descriptions, 1,257 screen bindings, 522 screen records over 462 distinct screens, 238,504 characters of SDD's prose. The library re-exported to 358,044 records (from 355,112), nothing rejected; the owner's copy re-stamped, code CE99-19E2, valid to 2026-10-12. What a car sees: 123 module-and-test pairs over 23 programmes — an X250 shows 37 modules with a test each, an X351 43, an L322 30. One honest limit is printed above every list: SDD qualifies a test by a model-year marker (`MY10`, `MY02_5`) that the ODST and DTC ingests record on `sdd_model_year` while the DID catalogue records the same vocabulary on `sdd_year_breakpoint`, and a session states only the second — 1,242 of the pack's 1,355 qualifiers carry such a marker, so demanding a match would have listed nothing at all on any car. The list is therefore what the data does not rule out, which is the rule the fault-code help already uses, and each row shows SDD's marker verbatim. Unifying the two dimensions is named in the ADR and not done there. The texts are SDD's English: the pack holds English and Chinese only, and this project's Ukrainian and Russian wording for those 473 lines is queued behind the help file now on the card. Earlier the same day — the session becomes a document a person can read (`ADR-0031`; `IMPLEMENTED / FIXTURE_TESTED`). The bundle is written for a machine and reads like one; a tester sending results, a workshop showing an owner what was found, and this project reading a session six months later all want prose and tables. The application now renders the same session as a document: the car, the adapter, the library with its issue stamp, the modules with the reason beside each unreachable one, and a section for every kind of read, each saying in its heading what its values are worth and carrying its own caveat under the table. It prints through the platform own dialog, where a PDF writer is a printer like any other, and saves as one web page that carries its styles inside it, so it opens and prints anywhere with nothing behind it. A switch masks the VIN and the adapter serial in the document while the bundle keeps them, which is what the guide has been asking testers to request. After saving, the application says where the file went and offers to show it in the folder, so it can be attached to a message: sending stays a human act, and the application creates no account and uploads nothing. Nothing is recorded and no operation is added: the document is a rendering, the bundle stays the record, and `report-intake` reads the bundle alone. On the bench the head of the document carries a band and every table says `SYNTHETIC`, and the save button is refused with the reason. Checked by 6 interface tests (103 in all), one of which fails if the document ever draws a conclusion of its own. No build: the owner batches the work. Earlier the same night — **the live series leaves as a spreadsheet (`ADR-0022` §5, amended; `IMPLEMENTED / FIXTURE_TESTED`).** Every sample has been in the session bundle since the live read was built, and a tester who watches a value move wants it in a spreadsheet rather than inside a JSON document. The run now exports itself: one header and one row per parameter per sample, with the clock, the module, the identifier, SDD own name for the parameter, the value, the unit, the decoder note, the response bytes, and what the reading is worth in the last column of every row — `SYNTHETIC` on the bench, so a row pasted anywhere still says what it is. A sample that decoded nothing is a row all the same, with the module refusal or the failure where the value would be. Fields are quoted only where a spreadsheet would misread them, and the file is written when the person asks, from the run still in hand, never streamed during a run. It goes through the one command that writes files, so the bench still writes nothing to disk. The button sits in the live-read panel and appears once a run has samples; the path it wrote to is shown. No new operation and no new safety class: the export is a rendering of the record, not a second record. Checked by the escaping test where the rule lives, the shell end-to-end bench run (every exported row marked `SYNTHETIC`) and 2 interface tests (97 in all). No build: the owner batches the work. Earlier the same night — **the battery, read and shown as a standing indicator (`ADR-0030`, F21; `IMPLEMENTED / FIXTURE_TESTED`, nothing has met a car).** The owner took the next row from the capability matrix and set its shape: the battery is not one more parameter in a list of two thousand but the rail every read depends on, so it belongs on the session column as a card of its own. The corpus was read first: the 45 platform documents name, per module and per car, the whole battery-monitor dataset — 106 module-identifier pairs over 17 programmes, served by `GWM`, `BCM`, `RSJB`, `BECM`, `FSJB`, `IPC` and `PSCM` — state of charge and the lowest it has been, estimated temperature, current, quiescent current in three windows, cumulative charge and discharge, amp-hour loss, time in service, monitor resets, estimated cold cranking voltage, battery type, the generator set point, the quiescent relay box, the odometer at the last five shutdowns, the second battery of a dual-battery car, and on a hybrid the traction battery from its own module. A dedicated `type="BATT"` set exists and holds exactly one identifier, the current, so the dataset had to be found where it actually lives: inside each module's own `NET` set. What is **not** there is as important: SDD keeps no state of health and no internal resistance for the 12-volt battery, so this product computes none. Which identifiers are the battery is a rule in the knowledge layer, `ADR-0024`'s precedent — a curated table of identifiers plus a name check, both of which must pass, which is what keeps `Turbocharger valve offset values` out of a card a word match would have let it into. The bytes come from a join no single document makes: the platform document names the module and the parameter, the DID formatting document describes the bytes of 18 of them and names no module, and joined at ingest they make a readable parameter scoped to the module that serves it; a parameter whose bytes nothing describes is shown as the bytes it is, never scaled by guess. Real source: 1,486 battery records in the exported library, which grew to 355,112 records (from 353,626), nothing rejected, the owner's copy re-stamped (code D9C9-6B50, valid to 2026-10-12). The read is one operation, `BATTERY_STATE`, class `READ_ONLY`, stepping like the passport and the configuration: one request per module and identifier, every parameter of that identifier decoded from the one answer, every read leaving the record a single read leaves, so a tester's battery read confirms a route exactly as a passport read does — and no value of the battery ever reaches a manifest. The interface is two things, after the owner saw the first drawing and said the rail's card should stay a card: in the session column, between the steps and the vehicle, a level bar with the state of charge, three tiles for voltage, current and temperature, the time it was read and the button that reads it; and in the working area, beside the passport and the configuration, a battery panel with every group the rule names, each row under SDD's own name in the user's language, a switch for the rows that answered nothing, and one line saying the application states no threshold of its own and says nothing about whether the battery is good. Thirty-odd rows are a panel's worth of reading and not a rail's; whether that panel becomes a dashboard of its own is a later pass. Nothing is written: registration and monitor reset stay out of stage 1, and `0x4020` is read as a count of them. On the bench the battery answers believable values, every row marked `SYNTHETIC`. Checked by the battery rule's own tests, two platform golden tests, the readable-identifier gate's list, the shell's end-to-end bench run, the intake's new test (no reading reaches a manifest) and 7 interface tests (95 in all). No build: the owner batches the work. Not decided: a health percentage of any kind, repeating the read at a cadence, and anything about the traction battery beyond showing what the module answers. Earlier the same day — **the K-line buses enter the product, first slice (`ADR-0029`, F14 brought forward; `IMPLEMENTED / FIXTURE_TESTED`, nothing has met an adapter or a car).** The owner took the third row from the capability matrix — the early Range Rover's body electronics and the Defender L316's ABS and VIM, the only SDD-era modules the product cannot reach over CAN — and brought F14 forward from after M6: "робимо зараз, з внесенням необхідних правок; якщо будуть проблеми — вирішимо на діагностиці саме цих старих авто". The corpus was read first: six `<iso>` buses across the L322 MY06–07 and L316 MY07–12 documents, each stating its rate (9600 or 10400 baud), its byte framing, its wake-up (`bmw_ds2`, `bmw_kw2000_star`, `kw2000_fast`, `rosco`) and, for four of them, the J1962 pin (7 or 8) by the connector's own name; the modules on them carry one-byte node addresses. Three standings, kept apart: the buses, framing, pins and node addresses as *documented* knowledge from the platform documents — 18 bus records (nine of them the `ISO` buses of the X100–X400-era Jaguars, recorded as their documents state them and bound to no route), 70 node-addressed module records (43 of them those Jaguars' NVJCOM units, a protocol named and not spoken), 44 capability records from the real corpus, the library re-exported to 353,626 records (from 353,450), nothing rejected, the owner's copy re-stamped (code 2CD9-E6D0, superseded the same night by the battery slice’s copy); the adapter routes `k-line-7` and `k-line-8` as an `unverified_research` *hypothesis* in a sixth built-in manifest, because this adapter has never opened a K-line with a pin selected; and two protocol crates *implemented offline* against the public specifications — `ds2` (the frame, identification, fault memory, 9 golden tests) and `kwp2000` (ISO 14230 in both length forms, the link handshake, `ReadEcuIdentification`, `ReadDTCByStatus`, 11 golden tests) — with KWP2000\* and ROSCO recorded on their modules as named and not spoken. Nothing that writes: no clear-fault service in either crate, the encoders private, the architecture check naming the forbidden constructors and counting the request constructors. The resolver learned one rule: a CAN identifier format is required under a CAN addressing and not asked for under the serial node addressing `iso9141_node`, and both execution bridges refuse a plan without one. The survey resolves a DS2 or KWP2000 module against its protocol's own capabilities and shows every such module with its bus, pin, baud, protocol and node address — a hypothesis where the protocol is spoken, the reason where it is only named — and says in as many words that the line is not opened yet; the interface table shows the two routes as a *route hypothesis*, a third implementation state. No request travels on a K-line: the routes refuse every open. Checked by the platform golden test, the survey tests (six modules, two hypotheses), the F6 rule, the route tests, 20 protocol golden tests, the shell's tests and 88 interface tests. No build: the owner batches the work. Next: the second slice — the K-line execution path, the device's pin-select, wake-up and outbound commands as hypotheses, and `mongoose_kline_probe.py` to try them on the adapter alone; then the first L322 or L316. Earlier the same day — **the car configuration file, read as SDD reads it (`ADR-0028`, F20; `IMPLEMENTED / FIXTURE_TESTED`, nothing has met a car).** "CCF read" had been in stage 1's own definition since 2026-09-01 without a line of code; the owner took it as the second row from the capability matrix. The corpus was read first: SDD describes one car's configuration in a `CCF_DATA` document — 48 of them, 20 programmes, `MY04_5` to `MY17` — as the module keeping the master copy (`GWM` 19, `BCM` 14, `IPC` 7, `RSJB` 6) and the modules holding copies; blocks each read with `0x22` from one identifier at an offset and a length (`0xF106` for 196 bytes on the X250 of 2010; `0xF105` carrying two blocks at two offsets); and a layout of 38,505 parameters and 141,125 options, of which SDD's own editor displays 2,871. Two schemes: 30 documents address every block plainly and are read; 18 — the gateway cars from 2014 on — page the `CCF` block through VDF blocks over `0xEE00`, and those cars are refused with the reason rather than guessed at. What entered the knowledge base: the block identifiers in the catalogue's shape (`ccf=<BLOCK>;offset;length`, 335 over six modules) so the read is a module read the gate admits; the layout as its own entity kind, `ConfigurationParameter`, one record per parameter with the titles and options resolved in English and Russian through all 6,981 items of SDD's text database; the scheme and the sources as claims on the programme. Nothing that leads to a write: `serviceIdWr`, the VBF names and the memory-read sources are left where they lie. The library exported afresh holds 353,450 records (from 314,462), `ccf.json.gz` 6.8 MB, 21 MB in all, nothing rejected — after two lessons the real corpus taught: the X250 document of 2013 stamps its reserved block `MY12`, so a document's marker is the one most qualifiers name and an address keeps its own; the X351 document of 2016 writes one span backwards, so that parameter stays unrecorded and the other 1,263 stand. The owner's copy was re-stamped. The run reads the keeper first and then each copy, slices every block at its offset, decodes each parameter as the type SDD declares — an option's text, a number, a string, digits, bytes — and never judges it; a copy's difference is two readings side by side. The interface has a panel under the passport's with SDD's groups as headings, the rows SDD hides behind one switch, and a button beside the passport's. Checked by five ingest golden tests, the decoder's tests, the bench's, the intake's (a configuration value never reaches a manifest), the shell's end-to-end bench run and 3 interface tests (88 in all). No build: the owner batches the work. Not decided: describing the vehicle from its configuration (SDD's `qualifier_map`, the "digital car"), the VDF read, the product's own words for the texts. Earlier the same day — **the module passport (`ADR-0027`, F19; `IMPLEMENTED / FIXTURE_TESTED`, nothing has met a car).** The first row the owner took from the capability matrix to finish stage 1: what a module says it is — the part numbers fitted, the serial, the software and hardware levels — read as one operation, `MODULE_PASSPORT`, class `READ_ONLY`. The platform documents were read before the ADR was written: each names, per module, three identifier sets (`NET`, `SWDL`, `PDI`), and every module's own set opens with the same eight *Core PIDs* — `0xF111` core assembly, `0xF112` assembly, `0xF113` delivery assembly, `0xF18C` serial, `0xF188` software, `0xF191` hardware, `0xF190` VIN, `0xF103` active network configuration. The ingest records those members in the DID catalogue's own shape with the encoding `text=ascii`, so a passport read is a module read through the same prepared transaction, the same record and the same intake; a value is the text it is, padding trimmed, or the bytes with the reason; nothing is parsed out of a part number and nothing compared with a catalogue — whether a software level is current is a separate decision, and the report fails a test if it ever says *outdated*. Real source: 34,788 identification records over 45 identifiers, 99 module families, 21 programmes; the library re-exported to 314,462 records (from 279,674), nothing rejected, and the owner's copy re-stamped the same day. The bench answers a text identifier with a part-number-shaped string under a `BN` prefix no real part carries, and the VIN identifier with its VIN. The interface has a panel under the mileage one — one table per module, our label with SDD's name beneath, the address, the text as held — and a button beside *Read the mileage*; labels for 38 identifiers in three languages, keyed by the identifier. Checked by the platform golden test, the decoder's text test, the bench's, the survey and intake tests (22 records, 3 confirmations), the shell's end-to-end bench run and 3 interface tests (85 in all). No build: the owner batches the work. Earlier the same day — **ADR-0020 to ADR-0026 read with a fresh eye, and what the reading found is fixed (`IMPLEMENTED / FIXTURE_TESTED`). The owner asked for the review; every ADR was read beside the code it describes, and each claim checked against the machine rather than the text. Held up: the stamp signs the bundle hashes and not only the fields; the cadence is measured on hardware and recorded; both guides say the car must stand; the bench/real mode is refused at the connection; the refusal to write on the bench lives in the command; `dtc_codes_for` is ordered; the bench transport exposes nothing that transmits. Found and fixed the same day: the mileage survey subtracted readings counted in different units — the reference is now the highest reading among those sharing a unit, and a row in another unit says so instead of carrying a number; its report left every row marked real on the bench while the screen said synthetic — the report marks them, and the bench test now fails if a bench row ever reads `SOURCE_BACKED`; `asked` counted reads while `answered` counted parameters — both count reads; a survey without an adapter said the data named no mileage — it says the adapter is missing; a survey that lost its adapter kept stepping — it finishes, as the live read does; the standard-OBD panel kept its own copy of the help view, English only, under a caption that had been untrue since `ADR-0026` — one `DtcHelp` serves both panels; the transmit-API rule scanned five named files and a new one had fallen outside it — it scans every file in `mongoose-jlr` and `bench-vehicle`. **And the help layer's gap is understood and half closed** (`ADR-0026`, amendment): the ingest now writes a screen's items by name beside the text, the table carries both keys — 26,893 rows, name and fingerprint, 13.0 MB — the library was re-exported (279,674 records) and the owner's copy re-stamped as `656D-B4C9`. Measured on that library: 88.9 % of items find a row by name, 0.35 % by fingerprint, 10.8 % stay English — and the second cause is the assistant's again: the file the owner translated was built from a half copy of the help pack, 26,893 named texts of the 42,636 the full pack holds, so 15,743 were never offered. They are listed by name in the order of their use and are the first input to the translation pipeline. The synthetic fixture had borrowed two real mnemonic names and the name-keyed lookup found real wording under them; the fixture's names are `SYNTH_*` now, and the lesson is in the ADR. **Closed later the same day, as their own commit:** a live read and a mileage survey now leave, per request, the same record a single module read leaves — `read_record` is the one builder all three share — and the intake reads them under the name of the place they sat (`live_read_runs[0].set[0]`, `mileage_surveys[0].reads[0]`), through the builder a module read goes through, so a tester's live session confirms what a single read confirms and no more; `ADR-0022` §5 is true now. The bench's identifier values walk with the request count — the last byte, a triangle of amplitude 8 over 64 requests, deterministic — so smallest, largest and trend have something to show on the bench. Still open: `standard_obd_reads` are not read by the intake; the legislated path talks to an address and not a module, and needs a builder of its own. Checked by the three help suites (16 tests), the shell's end-to-end bench run and 82 interface tests. No build: the owner batches the work. Earlier — the numbers say their names in the user's language (`ADR-0025`, F17; `IMPLEMENTED / FIXTURE_TESTED`). Every reading arrived named in SDD's English in all three interfaces: 15,281 parameter definitions under 4,977 distinct names. Two translations turned out to exist, so the choice was measured rather than assumed. SDD publishes its whole catalogue in twelve languages — the English and Russian components carry the same 15,269 keys, not one left in English, no name with two renderings — and no Ukrainian, ever. The owner translated all 4,977 names himself into Russian and Ukrainian, and his file was taken over JLR's on the numbers: exact coverage including SDD's double spaces, `bank` rendered one way in 254 names against JLR's 249 `блок` and 5 `ряд`, a mean name of 69.8 characters against 78.3 for a column that shares its row with a value, and `Total distance` reading `Общий пробег` where JLR reads `Общее расстояние` — wrong for an odometer, and the very parameter F16 asks every module for. It is a dictionary and not knowledge: no evidence, no applicability, no validation state, no new source type, never in the knowledge store, and it can never move what the product believes about a car. It lives in the repository beside `dtc_standard_text.tsv` because it is the owner's work and not JLR's text. The English stays the identity and every report keeps it, because evidence does not change language; a name with no row shows its English, one name at a time. **The fall-back is counted, not hoped for:** `cargo run -p diagnostic-session --example untranslated_names` surveys every declared breakpoint of every programme in the issued library — 54 surveys — and of the 1,401 distinct names those surveys can put on screen, **0** lack a row. Checked by 5 tests in the crate, one of which fails if the English key is ever reflowed, and 5 interface tests including the language switched faster than the table arrives. No build: the owner batches the work. Earlier the same day — the odometer is read from every module (`ADR-0024`, F16; `IMPLEMENTED / FIXTURE_TESTED`, nothing has met a car). A car keeps its mileage in dozens of places and a rolled-back one is rewritten only where the tool could reach, so the survey asks every module the loaded data names a distance for, once each. The catalogue was read before the ADR was written: SDD declares `0xDD01` **Total distance** for 92 module families over 21 programmes, the cluster's `0x61BB` beside it, and odometer stamps inside event histories — a gearbox stall, a failed gear selection, a delayed park engagement, the Jaguar flight recorder. The rule that tells a mileage from a counter lives in the knowledge layer, beside the catalogue that names the parameters: `Total distance` and `Odometer store` are running totals, anything else naming an odometer is a stamp from a moment in the car's life, and `Distance travelled since the malfunction indicator lamp was activated` is excluded by name because it resets with the codes. The shell plans one read per module and identifier, steps through them with the interface's timer, and does the subtraction: every row carries its difference from the highest running total on the car — the highest, not the cluster's, because the cluster is what gets rewritten. Event stamps sit in their own table, where a positive difference is an event the car has not driven to. No verdict is printed anywhere, in the interface or the report: a module that says nothing says nothing rather than zero, the honest causes of disagreement are stated once under the table, and a test fails the build if the word for the dishonest one ever appears. The whole survey joins the session bundle as `mileage_surveys`; on the bench every reading is `SYNTHETIC`. The button sits with the whole-car actions, beside the check of every module. Checked by the knowledge rule's own test, the shell's end-to-end bench run and 3 interface tests. No build: the owner batches the work. Earlier — build 0.9.8 is the current one, and it carries the whole day: commit 94afde2, tag v0.9.8, run 34479604342, all four jobs green. Windows `ProwlOne_0.9.8_x64-setup.exe`, 4.7 MB, SHA-256 `d40324436bd53d133d8d38e85447a5b57bf3c3f8f85c1e885390cef443bc5183`; macOS `ProwlOne_0.9.8_universal.dmg`, 12.9 MB, SHA-256 `a9d149ac08f54acbaa29fa3ed2ad6d5d058b7adfbb12568a3f99d961dccf93e0`; both in `Desktop/prowlone-build-0.9.8/`. What is new in it, in the order it was built: the legislated OBD-II services end to end, live reading with its measured cadence, the fault-code help SDD carries, and a library that travels compressed. The library **did** change, so every issued copy must be made again: the owner's own was re-issued the same day from the compressed export — 6,515 manifests, 242,691 records, 11 MB on disk, zip 10.2 MB, code C3E1-3BB7, valid to 2027-09-10, and the stamping tool read it back and accepted it under the issuing key. Earlier the same day — the issued library travels compressed (`ADR-0023`), and it is a twentieth of what it was. The help layer of the same day took the export from 131,501 records to 242,691 and the directory from 170 MB to 311 MB; the manifests are JSON, which is repetitive by nature, so a manifest may now be stored as `<name>.json.gz` and the loader reads packed and plain alike. Exported afresh from the real corpus: 6,515 manifests, 242,691 records, nothing rejected, **11 MB** on disk against 311 MB unpacked — `dtc_help.json` alone goes from 275.7 MB to 9.97 MB. The stamp of `ADR-0019` covers what a manifest says, not how it is packed: the hash is of the JSON, so a library stamps identically either way, while the file name in the stamp keeps the set of files exact and a Mac's AppleDouble sidecars stay ignored. The packed export was read back by the application's own loader — `Loaded`, 6,515 manifests, 242,691 records — and the help layer was measured on it: every one of the 74,218 help selections lands on exactly one screen for a described car, so the rule that refuses to guess between screens costs nothing in practice. Libraries issued before today keep loading. The issued copy has to be made again for a tester to get any of this. No build: the owner batches the work. Earlier the same day — the fault-code help SDD carries is read, and shown under the code it belongs to (`IMPLEMENTED / FIXTURE_TESTED`). The corpus was surveyed first: of 6,168 per-code help documents, 4,206 (68 %) carry real text and 1,962 only the `J_H_NO_HELP_AVAIL` placeholder; the text is structured by SDD's own headings — «Actions required:» 3,270 times, «Possible causes» 3,267, «Monitoring conditions:» 456 — and 1,613 codes (26 %) carry a number with a unit or a comparison, which is the manufacturer's own threshold for setting the code, not a norm derived from anything of ours. 223 codes name a datalogger signal with its identifier in the text, and 121 of those 157 identifiers are ones our own catalogue already carries. Every one of the 6,168 files is valid UTF-8 with no replacement character anywhere: the mojibake reported earlier in the day was this terminal's, not the data's, and the ingest reads what the corpus holds — the degree sign, the en dash, the micro sign and ten other characters — unchanged. What is recorded is SDD's chain as it stands: which screen a car is given (`sdd_help`, qualified by module, model, model-year designation and fault type) and, separately, what each screen says (`sdd_help_screen.<name>`), so a screen dozens of cars select is written once rather than dozens of times — the difference between about 45 MB and 44 MB of duplicated text. At run time `describe_dtc_with_help` chooses the screen for the car: the fault type's own screen first, one naming no fault type as a stand-in, and when the data offers several and the vehicle is not described closely enough to choose between them, none is shown and the reason is said — the neighbouring model year's causes would send someone to the wrong part. The interface shows it folded under the code, in both the module read and the standard OBD-II panel. Checked by 7 ingest tests and 3 runtime tests over a synthetic fixture that reproduces the shape, including an empty screen, an undefined mnemonic and the characters that must survive. The issued library has to be exported again for a tester to see any of it. No build: the owner batches the work. Earlier the same day — live reading is in the product (`ADR-0022`, decision 9(c); `IMPLEMENTED / FIXTURE_TESTED`, nothing has met a car). A `LiveReadService` in the shell holds a set of at most sixteen module-and-identifier pairs, each prepared by the same resolver a single read uses — an identifier the loaded library does not list for that module never joins the set, with the resolver's own reason — and reads them in turn, round after round, in the default session with no `0x10` and no `0x3E`, one request in flight, the adapter taken for that one request and released. The service owns the rules and the interface owns only the timer: a step that arrives sooner than the 100 ms floor is refused, so no interface can make the product ask a bus faster than the ADR permits; the ten-minute cap, an adapter that goes away, and an entry that fails three rounds running — silence or a refusal — end the run or drop the entry with its reason, and a run whose set empties stops itself. Every sample is kept with the milliseconds since the run began, the module, the identifier, the raw bytes and the catalogue's own decode, and the whole run joins the session bundle once as `live_read_runs`; on the bench every sample is `SYNTHETIC`. The interface has a panel in the module section: the set chosen by ticking identifiers the survey lists, a plain table — value with the catalogue's unit or its named state, the smallest and largest of the run, how many readings — the achieved round time beside it, and the reasons entries were dropped. Two departures from what the cadence measurement suggested are recorded in the ADR's `Built` section: the route is opened and closed per request, because the device refuses a second open while one is open and refuses to close the transport with a route open, so a route held across the released lock of decision 4 would break every other command and disconnect with it; and the loop's timer is the interface's, its rules the shell's. No gauges: decision 6 waits for a car. Checked by the shell's end-to-end bench run — a set of two, one of which the library cannot plan, the floor refusing a step that comes too soon, the report handed over once — and 5 interface tests. No build: the owner batches the work. Earlier the same day — the legislated OBD-II services are in the product, end to end (`ADR-0022`, decision 7; `IMPLEMENTED / FIXTURE_TESTED`, nothing has met a car). `obd-j1979` now carries the read-only half of SAE J1979 whole: current data and freeze frames (modes 01, 02) over a table of the PIDs with the standard's own formulas — seventy-odd scaled, the rest named and shown raw and labelled raw; stored, pending and permanent codes (03, 07, 0A) in the J2012 text our own Ukrainian and Russian wording joins to; on-board monitoring results (06) with the unit-and-scaling table, an unknown id staying raw; vehicle information (09): VIN, calibrations, verification numbers, in-use performance counters by name, ECU name and serial. Clearing codes (04) and control (08) do not exist here. A read is prepared from the standard alone — ISO 15765-4's eight responders, 0x7E0–0x7E7 asking and 0x7E8–0x7EF answering, 0x7DF for all, 500 kbit/s on pins 6 and 14 — with the standard as the evidence of every field and no resolver in the way; the adapter executes it on the mirror of the UDS live path; the bench's engine controller answers every service with standing-engine values, its scenario's codes behind the lamp, the session's VIN; the shell records each read in the session bundle as `standard_obd_reads`; and the interface has a panel in the listen section — read everything supported (the support maps walked, then six PIDs a request), the three code lists with our wording, the freeze frame walked PID by PID with the code that froze it first, the monitors walked six MIDs a request, the vehicle information walked InfoType by InfoType (VIN, calibrations, verification numbers, in-use counters, ECU name and serial), a responder chooser for the eight; the standard's parameter names, states and refusals worded in Ukrainian and Russian where we carry them, the standard's English otherwise; the session report counts these reads. Checked by 24 codec tests, 5 execution, 5 device through the real framing, 3 bench, the shell's end-to-end bench run, and 6 interface tests. No build: the owner batches the work. Earlier the same day — the cadence of a read is measured, both halves, as `ADR-0022` decision 3 asked before any gauge is drawn (`docs/evidence/mongoose-link-cadence-2026-09-10.md`). Hardware, adapter plugged in and no vehicle: the link to the MongoosePro on COM3 answers a board-info round trip in a median 15.6 ms (p95 22.9 ms, n=306), and an open-pins-close cycle on resource 5, listen-only, in a median 50 ms. Software, the bench answering: the product's own read path — prepared once, executed over the adapter framing through the bench transport, ISO-TP, UDS, decoded and marked — carries 155,867 reads a second over ten modules of the owner's X250 MY10 V8SC on the real library of 131,501 records, 0.01 ms a read (the SYNTHA fixtures: 250,788 a second). So the software is not a term in the cadence at all; the link is, and the module's own answer time is, which only a car can show. Expected on a car with the route kept open for the run: 30–70 ms a read, 15–30 reads a second; with the route opened and closed around each read as a single read does today, about 50 ms more, 8–12 a second. Two consequences for the service: it opens the route once for the run and closes it on stop; and the ADR's floor of 100 ms between requests binds before the hardware does — a courtesy to the bus, to be revisited once a car has been seen, not before. The measurement is `cadence_on_the_bench` in `bench_e2e.rs`, ignored by default and run on purpose; `scripts/mongoose-probe/mongoose_link_cadence.py` is the hardware half. No build: the owner batches the work. Earlier the same day — `ADR-0022` decides live reading: the same read-only reads, repeated at a stated cadence, recorded as evidence of what one read is evidence of, in the default session with no session control and no tester-present, with a floor, a cap and a stop; the library was read first and serves four of the owner's six visualisation blocks per module (15,281 identifier parameters; nothing for restraints or a traction battery), the cadence is unknown until measured on the bench, and no read has yet come from a car — so the order is ADR, cadence, service with a plain table, then the visual layer, with the first tester report outranking the last two. No code yet. The owner names it the start of the 1.1 line. Earlier the same day — build 0.9.7 is the current one, and the first that a person can sit in front of on a slow machine: commit d235cfd, tag v0.9.7, run 34446073454, all four jobs green. macOS ProwlOne_0.9.7_universal.dmg, 12.4 MB, SHA-256 6c0707f802606092748e668d4cb67dc3f3d78be272ce5e1955986e2a269ce181; Windows ProwlOne_0.9.7_x64-setup.exe, 4.6 MB, SHA-256 91a826df781abb2b1ed2960006011c60b2819cc0358594819d830d7534af4a49; both in Desktop/prowlone-build-0.9.7/. The library did not change, so every issued copy stays valid and nothing is re-issued for this build.

What the day found, in the order it found it. **The stamp refused a copy that had lost nothing.** The owner carried his own `BE5E-E564` to the Mac and the application said the data did not match its stamp. It was not the data: macOS writes an AppleDouble sidecar beside every file — `._platform.json` next to `platform.json` — whenever a folder crosses a stick or a share, invisible in Finder and ending in `.json`, and the stamp check counts the files it covers. Reproduced here by adding two empty sidecars to the owner's own copy, which was enough. The loader now skips any name beginning with a dot; the stamp still demands the exact set of real manifests, so nothing can be slipped into an issued copy. Both tester guides carry the workaround for 0.9.6 and earlier.

**The window froze, and it was every command.** Tauri runs a synchronous command on the thread that owns the window, and all twenty-four were synchronous. The owner's 2016 Mac read a 177 MB library with macOS drawing its spinning wheel, and he took the application for hung — reasonably. Measured here: about 8 seconds on the Windows desktop, so three or four times that on his machine. Every command is async now, not only the slow ones: the state a screen polls sits behind the same mutex a long command holds, so a synchronous getter would have waited there on the window's thread and frozen it exactly as before. The case that mattered most was never the library: a bus listen holds the adapter for up to fifteen seconds, in a car, with a tester watching.

**Nothing said what was happening.** While the library reads, the panel now says so and counts the seconds, with a line that tens of seconds are normal on an old machine.

**The folder is remembered between launches**, which the owner asked for: the path only, never the data. The stamp is verified on every start, so a copy still stops working on its own date, and no second copy of licensed data is written anywhere.

Earlier the same day — the macOS build has been opened by a person, for the first time: 0.9.6 on the owner's MacBook Pro of 2016 with the Touch Bar, an Intel machine, so it is the x86_64 half of the universal bundle that ran, natively. It looks and behaves as it does on Windows 11, a little slower, which is what a ten-year-old machine and a WebKit window give. Gatekeeper refused it first with "not downloaded from the App Store" — the App Store-only policy, which offers no "Open Anyway" at all and which neither guide covered; the owner allowed identified developers in Privacy & Security and it opened. Both tester guides now name that case. Nothing has been read on the Mac yet: no library copy is on it, so the bench and the survey are untried there. Earlier the same day — build 0.9.6 is the current one, the first with the bench scenario: commit 4a840c5, tag v0.9.6, run 34350488233, all four jobs green. macOS ProwlOne_0.9.6_universal.dmg, 12.3 MB, SHA-256 16374eb67cadc1aec98e5b465e75c6e4f8a6e96c3cfbaee83af45d8fbcfec5c1; Windows ProwlOne_0.9.6_x64-setup.exe, 4.6 MB, SHA-256 0d044760fa29791ac808c16976b47dd281b40f981c9acfa415ce3b44f1a86b1a; both in Downloads/prowlone-build-0.9.6/. The library did not change, so every issued copy stays valid — the owner's is `BE5E-E564` — and nothing has to be re-issued for this build. Two runs before it were red on `cargo fmt --check`, a step that lived in the CI job and in none of the local checks, which were whatever anyone remembered to type; the tag was moved off the commit that could not build. `scripts/preflight.ps1` is the answer to that: one command that runs everything CI runs — architecture, frontend lint, tests and build, then Rust fmt, clippy and tests for the portable crates and for the shell, both in Docker — and the `pnpm` filters now name a directory instead of a package, so a rename cannot switch the interface checks off in silence again. Earlier the same day — the bench draws its fault codes from the library, by a scenario number the tester chooses (`ADR-0020` amendment). Until now every module reported one or two codes from a fixed list of eight written into the crate: one picture, every time. Now `0` is the healthy vehicle — every module answers, none reports a code, a case the product could not show before — and any other number gives each module none, one or two codes drawn from those the library describes for that module's own family, so every code shown has wording. The seed is the number mixed with the family name: one number always paints one picture, on any machine, from the same library, and the number is in the BENCH band so a tester can quote it. `KnowledgeLibrary::dtc_codes_for` is the new seam. Found while testing it: `pnpm lint`, `pnpm test` and `pnpm build` had filtered the frontend by `@jlr-scanner/frontend` since the rename on 2026-09-09, matched no project, and passed without running anything — in CI too, where the frontend job was green on nothing. Fixed; the 54 interface tests and the lint run again. Earlier the same day — the signature is set aside, the free route included. SignPath Foundation signs open-source projects for nothing, but forbids any proprietary component published by the maintainer, which is precisely what an issued library is; and Microsoft's own comparison of signing options puts an OV certificate, Azure Artifact Signing and EV in one row — reputation accumulates over downloads, first prompts expected, EV's instant bypass gone since 2024 — so for five to ten testers no certificate silences anything. Nothing is applied for, nothing is bought, and `F3_1_WINDOWS_SIGNING.md` holds the three conditions that would reopen it. Whether installers are ever published publicly stays a separate, unanswered question. Same day — build 0.9.5 is the one the club testers receive, and the first to carry the whole day's work: the bench (`ADR-0020`), the product's own name and mark (`ADR-0021`), every one of the library's 1,664 standard fault codes read in Ukrainian and Russian, a module's qualifier reaching the record so its addresses stop colliding, and the engine-variant field that lets a split engine say which half it is. Commit cdf64c1, tag v0.9.5, run 34340565492, all four jobs green. macOS ProwlOne_0.9.5_universal.dmg, 12.9 MB, SHA-256 603bb3a7d665eaa0dbf60a2f45645ec43c11ad30beb81f425ad5687abfad38aa; Windows ProwlOne_0.9.5_x64-setup.exe, 4.8 MB, SHA-256 a743dbd98ec8bc57413a61a7e833d58e2564e78256c6afeea7d515a9cd64fbba; both in Downloads/prowlone-build-0.9.5/. It needs the library re-issued for the qualifier fix: the owner's copy is `BE5E-E564`, and the copy issued to the first tester on 2026-09-06 predates it — the owner decided on 2026-09-09 to leave that tester's copy alone for now. Neither file has been opened by a person yet. Earlier the same day — the qualifier defect is fixed and the library re-exported. The platform adapter now reads a module's own `<qualifier>`: `type` narrows the powertrain, `SubType` the variant, a test naming a market the market, and anything else keeps SDD's own name under `other`; the record id gains a short digest of those tests so two rows for one acronym stop colliding, while an unqualified module keeps the id it always had. The library went from 130,388 records to 131,501, nothing rejected, and the independent cross-check now reports **742 module rows agreeing and nothing disagreeing, in either direction**, with all 3,799 field widths still clean. The owner's copy was re-issued from it: code `BE5E-E564`, valid to 2027-09-09; the previous library is kept as `Downloads/prowlone-library-2026-09-07-before-qualifier-fix`, and the copy issued to the first tester on 2026-09-06 predates the fix and should be replaced before that tester meets a car. What the fix changes for a driver: an X250 of 2010 with the V6 now resolves its instrument cluster at `0x7B2/0x7BA` and its parking-brake module at `0x7B4/0x7BC`, where before both went to the 5.0's addresses and would have looked silent; the survey with the engine stated returns 28 modules reachable on the V6 and 25 with no engine stated, because a module whose address depends on the engine is now refused rather than guessed. That last gap was closed the same day: the catalogue now carries the variants a programme's data declares — for the X250 that is 2L, 4.2L and 5L — and the vehicle card offers them in an **Engine variant** field, shown only for a programme whose data splits an engine at all. With `V8NA` and `4.2L` stated, the X250 of 2010 resolves 28 modules, its cluster at `0x7B2/0x7BA` and its parking brake at `0x7B4/0x7BC`. Earlier the same day — the SDD XML was read a second time, independently, and compared with the exported library (`docs/evidence/xml-crosscheck-2026-09-09.md`). Field widths are clean: all 3,799 byte ranges and masks the library carries are ones the XML declares, so the question of whether we misread a width is closed. Addresses found one real defect of ours: where a platform document declares the same module several times under a `<qualifier>` — an engine type, a build year, a market — with different diagnostic addresses, the ingest writes one record per document and module and only the last address survives. Nine module rows in the corpus do this. It costs the X250 of 2010 with the V6 petrol or the 4.2 V8 the correct instrument-cluster and parking-brake addresses, and L405 and L494 of MY14 built in 2014 the correct ABS address; on the owner's own 5.0 supercharged X250 the surviving address happens to be the right one. The fix is not architectural — `applicability` already carries `powertrain`, `market` and `other`, and the record id needs the qualifier so two rows stop colliding — but it changes the exported library and therefore the issued copies, so it is the owner's call whether it goes into the next build. The check also named a coverage gap that is not a misreading: five platform documents declare programmes (`X101`, `X103`, `X206`, `X356`, `X358`) the ingest does not carry, 51 module rows. Earlier the same day — fault codes read in the interface's language. SDD's text database carries module names and failure-type wording in twelve languages, but a fault code's own description exists in English only and Ukrainian is not among SDD's languages at all, so the wording a Ukrainian or Russian speaker reads has to be ours. It now is, for the codes the standard defines: `crates/diagnostic-session/data/dtc_standard_text.tsv` holds code, Ukrainian, Russian — all 1,664 of them, in nine passes, written from what the standard says each code means, carrying no manufacturer phrasing and therefore safe in a public repository. `dtc_text::standard_texts` is joined into `DtcDescription`, travels to the interface as `DtcSummary::description_texts`, and the read panel shows our wording with the loaded data's English kept underneath it. The report is untouched and stays English, because a report is evidence and evidence does not change language. A manufacturer-specific code gets nothing from us and falls back to the library's English, which is where that wording belongs. Checked in the preview in all three languages, and by 50 interface tests and 58 Rust suites. Not in a build yet: the owner asked for changes to be batched, so this waits for the next one. What is left is not the standard codes — 1,664 are in the library, and every one of them is now covered — and, separately, whether the manufacturer-specific wording is ever translated inside an issued library. Earlier — build 0.9.4 opened on the owner's Windows 11 desktop: from the desktop shortcut, by double-click and by right-click. It is the first ProwlOne build a person has run. What it took, in order: the owner switched Smart App Control off (the registry value still read 1 afterwards; no block was logged for the launch); a silent NSIS install (`/S`) put 0.9.4 in place, because the interactive installer insists on running the previous unsigned uninstaller first and Smart App Control blocks that; both stale installs had been removed by hand, folder, shortcuts, the `Uninstall` entry and the NSIS key `HKCU\Software\prowlone`, which alone makes the installer say "Already Installed"; and the shortcut showed Windows's placeholder until the icon cache was refreshed, while the executable carried the right icon all along, checked by extracting it. The steps are in `OWNER_GUIDE.uk.md` section 9. The day also showed that a new unsigned build restarts the block every time, so builds are to be batched, not made per change. Earlier — Smart App Control blocks the new unsigned build on the owner's Windows 11 desktop (25H2, build 26200.9278): `Microsoft-Windows-CodeIntegrity/Operational` event 3077 against `prowlone-shell.exe` at 09:25, 09:34 and 09:37 and against `uninstall.exe` at 09:38, policy `{0283ac0f-fff1-49ae-ada1-8a933130cad6}`, `VerifiedAndReputablePolicyState = 1`. The first reading of this — that Smart App Control had just switched from evaluation to enforcement — was wrong, and the log says so: it holds 110 block events from 2026-08-29 onwards and exactly one audit event, so enforcement is not new. What the same log shows is stranger and is the fact worth keeping: the previous binary `jlr-scanner-shell.exe` was blocked on 29 and 30 August, on 1 September and on 6 September, and then ran on this machine unblocked, including this morning, while the newly built `prowlone-shell.exe` is blocked from its first launch. The pattern is per file, and a block seems to lapse for a file that has been on the machine a while; the mechanism behind that is not established here and should not be guessed at. The application cannot start there and cannot even be uninstalled by its own uninstaller, because that is unsigned too; both stale installs (JLR Scanner 0.9.2, ProwlOne 0.9.3) were removed by hand — folders under `%LOCALAPPDATA%`, the two Start-menu and desktop shortcuts, and the two `HKCU` uninstall entries. Nothing else on the machine was touched, and Smart App Control was left on. This is not a defect of the build: the same wall waits for any tester whose Windows 11 has it on, and it is the first hard evidence for the `F3.1` signing decision, which until now was deferred until vehicle results. The owner's Windows 10 laptop and the macOS build remain open paths. Build 0.9.4 is the current one — the product's own name and the mark the owner chose (`ADR-0021`): commit 3236785, tag v0.9.4, run 34319517717, all four jobs green. macOS ProwlOne_0.9.4_universal.dmg, 12.7 MB, SHA-256 199662eaa3e40f77e49bc485cccceadd72d39251e9c08992d7a48f41883a9b34; Windows ProwlOne_0.9.4_x64-setup.exe, 4.7 MB, SHA-256 4179d9918330791b928561aa89b70079888325659805bf7058e01c5be16a6f7e; both in Downloads/prowlone-build-0.9.4/. Build 0.9.3 was superseded before it reached anyone, so its number is spent and its files should be discarded: it carried the illustrated icon the owner judged cheap at desktop size. Earlier the same day — 0.9.3 was the first under the product's own name and mark, ProwlOne (`ADR-0021`): commit b13086d, tag v0.9.3, run 34317723468, all four jobs green, so the renamed crate, the renamed macOS binary inside the bundle and the new icon set all survive a real build. macOS ProwlOne_0.9.3_universal.dmg, 14.6 MB, SHA-256 44ba66e56233049bd3b4a873690ce233283762d5223b0e1c22faf6ec8215217f; Windows ProwlOne_0.9.3_x64-setup.exe, 4.9 MB, SHA-256 8949bec5e97eff0e4f5306024f805761c6206fc308a62ce349c258dd00dd4ae5; both in Downloads/prowlone-build-0.9.3/. This is the build the club testers receive; the bundle identifier changed with the name, so it installs beside an older build rather than over it, and the older one should be uninstalled. Neither file has yet been opened by a person. Earlier the same day — build 0.9.2 was the bench build, the one the club testers receive: commit 89a3725, tag v0.9.2, run 34313556981, all four jobs green; the footer reads 0.9.2 · 89a3725. macOS JLR Scanner_0.9.2_universal.dmg, 12.5 MB, SHA-256 d5a272d23f4e14c2d00d3b79213a9c4f6f076aa4b581e01b39621f58a9eb8e98; Windows JLR Scanner_0.9.2_x64-setup.exe, 4.7 MB, SHA-256 de8e67952c677434ad6717667be71f15f9c973f81ea482e034f5b746c594e816; both in Downloads/jlr-scanner-build-0.9.2/. Neither has yet been run by a person; the bench commit before it (8fad2f5) was green on the same four jobs, including the shell's end-to-end bench test under Windows. Same day, earlier — the bench is built (ADR-0020, `IMPLEMENTED / FIXTURE_TESTED`): a virtual vehicle answering on the adapter's own protocol — `mongoose_jlr::bench` speaks the MongoosePro framing below the whole real stack, `bench-vehicle` answers from the loaded library for whatever vehicle the session surveyed, the adapter panel offers «connect the bench» beside «detect adapter», a session is bench or real and never both, nothing is written to disk in bench mode (the report is shown on screen), every bench value is marked `SYNTHETIC` and `report-intake` refuses a bench bundle anyway, and the whole screen turns to a warm Namib Orange tint with a BENCH band top and bottom while it is connected; the shell's end-to-end test drives connect, survey, reads, listen, bundle and refusals on every commit. It is part of the tester programme (recruitment, onboarding, regression) and never reaches VEHICLE_CONFIRMED. Earlier the same day it had only been decided. 2026-09-08 — builds are numbered from here: version 0.9.N, where N is the number testers quote and grows only when a build is handed out; the footer shows version and commit (0.9.1 · abc1234) and every session report carries application_version and application_build; scripts/bump-version.mjs sets the number in the five files that hold it and prints the commit and tag to make. Retroactively, 0.9.0 is the 417d9d1 build the first tester holds; 0.9.1 is the first numbered build: commit a5e86c8, tag v0.9.1, run 34196375573, all four jobs green; the footer reads 0.9.1 · a5e86c8. macOS JLR Scanner_0.9.1_universal.dmg, 13.2 MB, SHA-256 f84936a3824685cee3be0fa82624614cc0cb9c363a6a047fe9c7b321d6bece86; Windows JLR Scanner_0.9.1_x64-setup.exe, 4.7 MB, SHA-256 61481f75e38bf5b7dcad47014102a555783e9e2b9bcfb61bb1a64439ce333094; both in Downloads/jlr-scanner-build-0.9.1/. This is the build the club testers receive with their signed library copies. 2026-09-08 — bench: the diagnostic open of resource 21 (pins 3/11) and the application's outbound record are accepted by the firmware exactly as on resource 5, so the medium-speed read path is `HARDWARE_CONFIRMED` on the bench to the same extent as the high-speed one; the jump from the bootloader measured at 241 ms; a record whose header word after the sequence is 0 draws silence, the application's 1 draws the answer (evidence Part 4). 2026-09-07 — medium-speed diagnostics analysed offline, no code changed (`F10`, dated section): on the SDD-era cars `CAN_MS` is bound from SDD's own platform documents and ready — X250 MY10 carries 14 medium-speed modules with request and response identifiers and reachable fault-code reads, L319 MY10 14, L322 MY07 7 — while on the 2014-and-later cars the medium-speed half is still the `ADR-0015` hypothesis, 25 of L405 MY14's modules and 22 of L494 MY16's. What was called the weak point was reworded on 2026-09-09 at the owner's insistence, and he was right: for the Ford-derived SDD-era cars the binding of `CAN_MS` to pins 3/11 at 125 kbit/s is known from the architecture, from the adapter's own JLR pinout, and from what third-party tooling does on these cars every day, and the adapter path is `HARDWARE_CONFIRMED` on the bench; what is missing is a capture from a car, which is a signature rather than a doubt, and it is now the first step of the tester guide. The genuinely open question is the 2014-and-later gateway. The gatewayed sub-networks `SUB_MOST`, `SUB_CAN1`, `NGI` and L322's `DS2` are a separate, stage-2 problem and should not be counted as medium-speed. Also 2026-09-07: a survey of X350 returns nothing because ten legacy Jaguar platform documents — X100, X202, X350 and X400, 216 modules — sit in the SDD component `CURRENT_JLR_MCP_XML_XML`, which no export has ever walked (`F9`, dated section); **they were ingested the same day**: the exporter now walks that component too, `parse_marker` accepts SDD's dotted mid-year fraction (`MY02.5`) beside the underscored one, and the library grew from 45 platform manifests to 55, 18 programmes to 22, 129,441 records to 130,388, nothing rejected and no failed manifest. `PLATFORM_X400.xml` and `PLATFORM_X404.xml` were not the collision they looked like: X404 is the fuller revision of the same programme-year and the two merge into the union of 19 module families. Ingesting adds knowledge rather than reach, because those cars are pre-UDS: of the four new programmes only the XJ of 2006 and 2008 gains anything usable today, 5 and 6 modules on `CAN_HS` including `PCM` at `0x7E0/0x7E8`. The library folder was replaced and the previous one kept as `Downloads/prowlone-library-2026-09-06-xcl-only`; the owner's own copy was re-issued from the new base (code `0EDF-FCBF`, valid to 2027-09-07), while the copy issued to the first tester on 2026-09-06 (`A2CC-E236`) stays valid and simply lacks the four programmes. 2026-09-06 — published: this repository, github.com/Oleg-mk/jlr-scanner, is the public continuation under AGPL-3.0 of a private archive (jlr-scanner-archive, frozen at its commit c32f8d7) whose commit hashes the older entries below still cite. Same day, earlier — after the first live test failed at channel open, the live CAN path was rebuilt on the firmware's real handshake and resource routes (ADR-0018): jump from the bootloader, resource 5 for `hs-can`, resource 21 for `ms-can`, both listen sequences `HARDWARE_CONFIRMED` on the bench; the next CI build is the first that can meet a car. 2026-09-05 — reports are saved and the library folder is chosen through the shell's native dialogs (F11 slice 10); by owner decision the tester programme runs on the unsigned CI build, with `TESTER_GUIDE.md` as the hand-out. The branch has not been pushed, so no installer of this state exists yet; nothing here has met a Windows build or a vehicle. Also 2026-09-05: the medium-speed buses of the 2014-and-later cars are hypothesised through `ms-can` on pins 3/11, on the owner's community statement (ADR-0015 addendum) — 716 module rows now sit on hypothesised routes, 14 remain on unbound sub-networks.** M3 derived `normal_fixed` identifiers are `IMPLEMENTED / FIXTURE_TESTED / REAL_SOURCE_SURVEYED` (ADR-0017): 73 physically addressed modules of L322 MY04.5–07, L319 MY05 and L320 MY06 now carry derived 29-bit identifiers, `Unverified` until a tester's read confirms them; the live path sends 29-bit frames (transport-fake tested, not hardware-confirmed). F13 report intake (milestone M2) is `IMPLEMENTED / FIXTURE_TESTED`: a tester's session report becomes one `Captured` manifest whose records confirm, for that vehicle, what a module's answer proved — addressing, bus, physical route, protocol, capability — and record silence, captures and calibration reads as observations; loaded with the library, a confirmed route turns from hypothesis to `CAPTURE_VALIDATED` in the survey (ADR-0016). No report from a vehicle exists yet. F11 Tester Application (milestone M1) is `IMPLEMENTED / FIXTURE_TESTED`: the vehicle picker, VIN decoding with SDD's own tables, fault-code wording join, identifier value decoding with named states, module names from SDD's text database, guided session flow, single session report, the SDD-style vehicle network map with a read-only check of every module, and an interface in English, Russian and Ukrainian with SDD's data text following into Russian (the data-derived parts also `REAL_SOURCE_SURVEYED`); the map-converter scale stays open, and nothing has met a vehicle. F10 Multi-Module Read-Only Diagnostics is `IN_PROGRESS`; enumeration, family-level resolution, offline UDS read execution and the composition root are `IMPLEMENTED / FIXTURE_TESTED`, and the vehicle survey is `REAL_SOURCE_SURVEYED` against the exported SDD corpus (offline). F9 SDD Knowledge Ingestion has fully ingested the surveyed SDD corpus; its addressing, DID-catalogue, DTC, ODST, DTC-index, and platform slices are `IMPLEMENTED / FIXTURE_TESTED / REAL_SOURCE_INGESTED`. F8 Tester-Ready Mongoose Alpha Candidate is `TESTER_ALPHA_CANDIDATE_READY / IMPLEMENTED / SIMULATOR_TESTED / REPLAY_TESTED / TRANSPORT_FAKE_TESTED / NO_VEHICLE_INTERACTION`. Live vehicle status is `NOT_YET_EXTERNALLY_VALIDATED`. Distribution is `READY_FOR_SIGNING / DISTRIBUTION_BLOCKED_BY_F3.1`. F7, F6, F5, and F4 remain PASS. F3 is `IMPLEMENTED / CI_FIXTURE_TESTED / NATIVE_USB_VALIDATED`; F3.1: gate `G2` decided 2026-09-03 (Ukraine, individual entrepreneur); the certificate is deferred until real vehicle results, so distribution stays `DISTRIBUTION_BLOCKED_BY_F3.1`; until then the unsigned CI build runs on the owner's own hardware only. Gate `G4` decided the same day: the SDD-derived library goes to named testers only, never inside the installer.**

Capability validation states are recorded independently. `IMPLEMENTED`, `FIXTURE_TESTED`, `HARDWARE_CONFIRMED`, and `VEHICLE_CONFIRMED` are not interchangeable.

## 2026-10-12 — 1.2.x goes to testers

The club testers have held stamped libraries since September and no report
has come; the owner's own car is not a test car (2026-09-01). The club's
copies were connected to cars, the owner says, but no report from one has
reached the project, so nothing a car answered is on record; and under
decision 8 of `ADR-0036` no write would ever meet a car. The owner proposed looking for testers on an English-language
owners' forum and decided to give them the current line — 1.2.x, the
service mode included — with his warning that a write to the car is at the
tester's own risk. The application's own consent for the mode, in three
languages, asked on every start and never remembered, he judged enough; a
second gate carried by the library's stamp, put to him, he declined.
`ADR-0036` is amended (decision 8); `TESTER_GUIDE.md` and its Ukrainian twin
describe the service mode instead of saying the application only reads (the
Ukrainian twin also gained the MOST exception of `ADR-0039` it had lacked);
the roadmap's version paragraph and stage table follow. The installers of
1.2.3 are published as a pre-release on the repository's Releases page
(https://github.com/Oleg-mk/jlr-scanner/releases/tag/v1.2.3), the first release
there, so a tester needs no GitHub account and no message to get the
build; the README and the repository's one-line description no longer say
"read-only". Still open, and his: libraries for new testers — his rule of
2026-09-16 issues none until the club reports — and the message itself.

The same day the issuing of libraries was decided for that road
(`ADR-0019`, amended): beside the hand stamp, an issuing service that keeps
one shared set of bundles in private storage on a hosting account of its
own and gives each tester, for a personal code, a card signed with a key of
the service's own — the owner's choice of a card over one shared set rather
than a whole stamped copy per person, because a library for everyone is the
step after the testers' feedback. Refused: an encrypted library beside the
installers on the public Releases page. Nothing of it is built; the
application's side, its first network request of its own, gets its own
record first. And it waits for demand: until testers come in numbers, the
owner issues a hand-stamped copy on a tester's request, valid for a month,
which replaces his rule of 2026-09-16 of issuing none («витрачати зараз і
свій і твій час на те що може і не знадобиться — так собі ідея»).

The message went out the same day: the owner posted it on jaginfo.org, in
the XF section's General Discussion — the busiest part of that forum —
with a note to the moderators that All Jaguars → Buying, Dealers and
Servicing would be the other fitting home; one thread, no cross-posting.
It introduces the application, says the service operations are used at
one's own risk and that flashing and keys are not planned, offers the
mileage cross-check without a verdict, links the repository, the Releases
page and the tester guide, and asks owners with a MongoosePro JLR for one
session's report each — the variety of real cars being what neither the
bench nor any single car can give. A tester gets the library by private
message, stamped for a month. Waiting for answers.

## 2026-11-08 — the first tester from the forum

The first answer came by private message the day after the post and was
seen only now: the owner of a small JLR workshop who has used SDD for
years, keen to test, asking whether the application runs only on 64-bit
Windows. It does — the Windows installer is x64 and no 32-bit build has
ever been made — and nothing said so; the README, both tester guides and
the release notes now do. A workshop's cars are mostly its customers', so
the rule against sending captures of a car that is not yours became "not
without its owner's consent". At the owner's word, with an apology for the
wait, the copy is stamped for three months rather than one; it loads as
issued (533,775 records). Still unknown, and his report can answer it: how
the application finds the cable on a PC that has the MongoosePro driver
package installed — everything confirmed so far ran over the inbox
`usbser` driver.

His workshop laptop is a Panasonic Toughbook CF-19 that runs only 32-bit
Windows 10, the classic SDD machine. A 32-bit build would not be enough:
measured the same day, loading the full library (533,775 records, the
`survey` example, which loads it as the application does) peaks at about
5 GB of working set, and the running application was seen holding 2.6 to
3.5 GB with it loaded, while a 32-bit program on 32-bit Windows gets at
most 2 GB. He was asked for any 64-bit PC in the workshop; a 32-bit build
with a library cut to the programmes he sees most was offered as the
alternative, unmeasured. The same figure is a concern for 64-bit laptops
with 4 GB, and the guides state no memory requirement yet.

He has no 64-bit machine; the programmes he sees most are X250, X152, L319,
L494, L405, L538 and L359. Cut to those, the library peaks at about 3.5 GB
in both languages and 2.4 GB in English only — still at the 32-bit ceiling.
The peak is mostly the loader's: it holds all 830 MB of decompressed text,
then a generic JSON tree of the largest bundle, then a second parse of each
manifest, beside the growing store. `ADR-0040` is proposed: check the stamp
by streaming, ingest one manifest at a time, measure, cut a copy to named
programmes, and build a 32-bit installer only once such a copy loads under
1.5 GB in a 32-bit build. The owner accepted it the same morning and chose
the scope the tester had asked for next — the Discovery 4 alone, in
English («робимо далі, лише англійська та діско4»).

Built the same day. The loader reads each file twice and keeps nothing:
hashes streamed for the stamp, then one manifest at a time into the store;
the survey over the full library is byte for byte what it was. Peaks, the
release `survey` example, 64-bit: the full library 5.1 → 4.1 GB, the seven
programmes in English 2.4 → 1.9 GB; what remains is the store, decision 3,
not built. `cut_library` cuts an export to named programmes and to
English: the Discovery 4 alone is 118,522 records, 7.8 MB packed, stamped
for the tester as «… — Discovery 4 (L319), English» for three months
(`29F4-5869`). The 32-bit target builds everything unchanged; on that copy
the 32-bit tool peaks at 625 MB, the load at 656 MB settling near 350 MB,
a survey or the bench adding a transient of about 280 MB. The owner ran
the 32-bit application with the copy: about 700 MB resident after the
load, 1.05 GB with the survey and panels — and 2.97 GB at a reload, since
the shell held the old library through the load of the next; it drops it
first now. CI builds an x86 installer beside the x64 one; the guides and
the README say what the measurements allow — 8 GB for the full library,
a 32-bit PC with 4 GB for a copy cut to a few models. Nothing has run on
a real 32-bit machine yet; the tester's CF-19 will be the first.

Build 1.2.4 carries it, at the owner's word («робимо реліз»): commit
75f037c, tag v1.2.4, run 42460239074, all jobs green, the Windows job now a
matrix of two. Windows x64 ProwlOne_1.2.4_x64-setup.exe, 5.6 MB,
SHA-256 3fb26e9d564841d378610a249a8eea2c4fa38608b3ece4113cdc1866b3e0258b; Windows x86 ProwlOne_1.2.4_x86-setup.exe,
5.3 MB, SHA-256 bce5ac1a26cf3294054c53bc751594ecee114f988a2de77cc22d7b7885feb019 — the first 32-bit installer; macOS
ProwlOne_1.2.4_universal.dmg, 15.3 MB, SHA-256 350fe5c33fa4df6a890be85b91be5919e7b7f94e8273f1de4857ca46fb4c50b4. All three
on the Releases page as a pre-release and in `Desktop\ProwlOne-1.2.4`
beside the owner's library zip `0807-B35C`; the 1.2.3 pair moved to
`Downloads\prowlone-superseded\ProwlOne-1.2.3`. No installer of this build
has been opened by a person yet.

The push of this release went out before the preflight had passed: Docker
Desktop was not running, the two Rust steps had FAILED, and the push had
been chained to the preflight by hand with `;`. CI ran the same checks and
was green, and the preflight run afterwards, with Docker up, passed too.
The cause is closed with machinery: the preflight writes the commit it
passed on to `.git/prowlone-preflight-ok`, and a pre-push hook
(`scripts/pre-push.ps1`, installed by `scripts/install-hooks.ps1`) refuses
a push of any other commit.

On 2026-11-11 the tester received the 32-bit installer's name, the
Discovery 4 copy by a private link, the step to load it, and a request for
whatever happens — a crash included, his being the first run of this
product on a real 32-bit machine. Waiting for his report.

## 2026-12-05, later — a captured session replayed, and the bench corrected by it

**Why.** The second point of the day's review, on the owner's word and with
the tester's consent: the three faults of November were found by the car
because the bench answered as the adapter had been imagined. A session
report holds what the car's modules answered and what the adapter's trace
counted; nothing tested the code against it.

**What a session report holds, and does not.** The modules' answers byte
for byte, the identifiers, the route, the pending answers, and per
exchange the trace's counts and status words. Not the bytes between the
application and the cable: the adapter in the replay is the bench's model,
checked against the car's counts and not against its stream.

**What was built.** The fixture (42 exchanges, `captured`; what was removed
is in `fixtures/captured/README.md`) and the test in `mongoose-jlr`: each
request prepared as the application prepares it and compared with the one
sent to the car, executed through `MongooseJlrDevice` over `BenchTransport`
against a vehicle whose framing is written in the test, not taken from
`isotp`; 30 answers and 11 silences as on the car, the clear `54` in the
default session, eight codes in the pass, and for every read the receive
entry (`narrow`), the acknowledgement (`0x100`), the transmits, the
indications by status, the frames delivered, the stale and dropped frames,
the note of `ADR-0043` decision 15, the recovery and the close.

**How the next one is made.** `scripts/session_to_fixture.py` turns a
session report into such a fixture in one command and makes this one again
byte for byte. It refuses a bench session, stops with nothing written if
any private value of the report - serial, port, folder, issue, session
identifier - is in the fixture's text, and lists what it did not convert:
today it takes the UDS fault-code reads and the one-exchange clears, and
leaves identifier reads, live runs and routines out by count. Tried on the
sessions of 2026-11-30 (1.2.11) and 2026-12-01 (1.2.12) as well: 55 and 39
exchanges, the earlier one with fewer counts in its trace, null where the
report has none. Those two are not in the repository.

**What it found.** One difference on every exchange: the bench's
indication after a transmit carried status zero - written on 2026-11-13 as
`ADR-0042`'s hypothesis, before a car had answered - where the adapter has
sent `0x106` iMsgTxDone since the session of 2026-11-14. The bench now
sends `0x106`; its own test that expected zero moved with it. Nothing else
differed.

**Validation.** `FIXTURE_TESTED`. The fixture's answers are `captured`;
no state of any operation changes by this.

## 2026-12-05 — the run loops moved into the shell

**Why.** A review of the project on the owner's ask found that the pace of
every stepped operation was a `setInterval` in the window: the interface
asked the shell for each next request. For a routine run (`ADR-0036`,
step 2) that put the keep-alive of the extended session and the way back to
the default session behind a timer the system may slow down in a minimised
window, and behind a script whose error branch stopped the timer without
sending a stop. The owner's word the same day: do it.

**What changed.** `apps/scanner/src-tauri/src/run_driver.rs`: a start
command that returns a running run hands it to a thread, which calls the
same `*_step_now` function the interface used to ask for — same locks, one
request at a time, same pace (60 ms live read, 40 ms list reads, 1 s
routine) — until the step says the run has ended; a newer run of the same
kind takes over from the one before. The six `*_step` commands are gone
from the shell; the interface's clients read `get_*_state` on their timers
instead, so the screen and its tests are as they were. Nothing in a step,
a request, a record or the library changed.

**What it does not do.** A window closed in the middle of a routine still
ends the process without a stop (the module leaves the extended session by
its own timeout); an interface reloaded in the middle of a run does not
pick the run's display up again. Neither is new, neither is built.

**Validation.** The driver: `FIXTURE_TESTED` (three tests). The wiring:
run the same day in the built application (`tauri build`, the release
exe), bench connected, the owner's library loaded, X250 MY10 V8NA 5L
surveyed (39 modules). Each start command was sent once from the window's
own page and after it only `get_*_state` was read — no step asked:

- mileage survey: `FINISHED`, 31 readings, 7.2 s; configuration read:
  `FINISHED`, 4.7 s; battery read: `FINISHED`, 5.9 s; passport of three
  modules: `FINISHED`, 54 of 54 answered, 13.5 s;
- live read of three PCM identifiers with the window minimised and nothing
  read for 12 s: still `RUNNING`, 36 rounds, 110 samples; a stop ended it
  and the rounds stood still after;
- routine run with the service mode off: refused; with it on, the ABS self
  test and the DDM self test (5 s), the window minimised, nothing read
  until the end: `COMPLETED`, the exchanges `10 03`, `31 01 02 02`, `3E 00`
  (three of them on the DDM), `31 03 02 02`, `10 01`, the codes read again,
  two routine runs in the session's record.

`FIXTURE_TESTED`: every answer was the bench's. Not done: the same runs
started by a click on the screen's own buttons (the commands were sent
from the page, not through the buttons), an adapter, a car.

## 2026-12-03, afternoon — build 1.2.15: the session's own copy, the service step; the VIM wake on hold

**What the tester's day asked for.** Two things from the morning's
session, built the same afternoon on the owner's word («Так, 1.2.15»),
nothing in the protocol, nothing in the library, no re-issue for anyone:

- **The session keeps its own copy.** `autosave_session_report` in the
  shell: after every recorded operation the interface asks the shell to
  write the bundle — the same JSON "Save session report" writes — into
  `ProwlOne` under the Downloads folder, named by the moment the session
  began (`prowlone-session-<started>.json`), so every write replaces the
  last; through a `.json.part` file renamed into place, so a crash
  mid-write leaves the previous complete copy. The report panel shows the
  path with "Show in folder"; the save button stays for a copy elsewhere;
  the bench writes nothing (ADR-0020), an empty session writes nothing,
  the browser preview has no shell to ask. Unit-tested on the write; the
  real write is `IMPLEMENTED`, seen in no desktop run yet.
- **The flow names the service operation.** While the service mode is on,
  `sessionSteps` adds "Run a service operation" after "Read a module" —
  "pick the module and read its codes: the clear and its self tests
  appear under them" — done once a clear or a routine run is recorded;
  and the last step, the save, is done once the shell holds the copy,
  its hint saying so. Tested in the flow's own test.

**Build 1.2.15:** commit 76ebfb7 "release: 1.2.15" on 7984a3b (the
change), the first preflight red on `cargo fmt` alone (two long lines in
the new test; both commits re-made on formatted code), the second green,
tag `v1.2.15` pushed by name, run 47068146332 green on all five jobs the
first time. Windows x64 ProwlOne_1.2.15_x64-setup.exe, 5,978,678 bytes,
SHA-256 a69a37403d54afb090b8050069b9f126f4e9d989f7b0f808fdcfdecb4fc20c6b;
Windows x86 ProwlOne_1.2.15_x86-setup.exe, 5,693,739 bytes, SHA-256
21d58f1ea5730271af1d76d5a2957fa5dec6e65fef4196c75d79620c259931e6; macOS
ProwlOne_1.2.15_universal.dmg, 16,260,667 bytes, SHA-256
50716559868618d5ee8a9f1448bbaf3f94c6102450a46bc079eb0dd82bf7258a. All
three in `Desktop\ProwlOne-1.2.15` beside the owner's library zip
`CBBC-3BEE`; the 1.2.14 folder moved to
`Downloads\prowlone-superseded\ProwlOne-1.2.14`. Published on the
Releases page as a pre-release under the standing rule.

**The wake of the VIM, looked for and put on hold.** The platform
documents of twenty programmes (L319, L320, L322, L405, L494, L538, L550
and their years) give the VIM `<method type="connect">VIM_CONNECT_01</method>`
and a `VIM_DISCONNECT_01` to match, both through the BCM; no XML
document of the corpus — not the BCM's, not the VIM's, not the profile —
defines either. The definition is in SDD's own program code: its
communications library carries a routine named for waking the VIM,
"connect to VIM_SYSTEM_A", with the words "connect" and "prog" beside
it and the sibling names `ISM_CONNECT_01..03` and `SCL_CONNECT_01`.
What it sends is not read from that code and stays **UNKNOWN**. Two more
facts weigh on it: SDD names the VIM "Vehicle immobilizer control
module", so a write of unknown content on its way to the immobilizer is
not a thing to try a byte of; and the BCM's own routines name nothing of
the VIM (its `0x2027` "Power supply system service mode" is a name, not a
link). The one honest route to the bytes is to see SDD send them — a
J2534 log between SDD and the cable on a tester's SDD machine; SDD's own
configuration knows a "PassThruLogger" device, excluded and not shipped,
and the Mongoose driver on this machine shows no logging switch in the
registry — and that is for the owner's word on another day. Until then
the VIM stays drawn as "not woken", as it is.

**Next:** the first tester's self test of the IPC (`0x0202`, "exercises
all gauges, lamps, LCD, message centre and sounder", about 30 s, ignition
on, engine off, standing), asked for the same morning on 1.2.14, no new
build needed; his file will carry the first `routine_runs` record from a
car. Then step 3 of `ADR-0036`, the actuators, its amendment before its
code.

## 2026-12-03 — the first write on a car: the clear of the IPC's fault codes, confirmed

**The session.** The first tester, on 1.2.14 (build cb4b65a) on his
32-bit laptop, the car standing with the ignition on and the engine off,
following a written procedure: a full Autel scan first; the library
loaded, the survey, the adapter connected; the service mode switched on;
the instrument cluster (IPC) picked on the map, its codes read, the clear
pressed and confirmed; a check of every module; the report saved; the
Autel again. The file is his `prowlone-session-1796282165657.json`,
kept outside the repository with the others; the two Autel screens came
as photographs.

**The clear, record for record.**

| step | time from session start | what the file holds |
| --- | --- | --- |
| read before | +438 s | `19 02 AF` → `59 02 7F 9A 85 96 28 C1 21 00 68`: B1A85-96 at `0x28`, U0121-00 at `0x68` — both confirmed, neither present now |
| the clear | +480 s | `14 FF FF FF` → `54`, default session, state `CLEARED`, class `SERVICE_ROUTINE`, route `hs-can` `CAPTURE_VALIDATED` |
| read after | +481 s | `19 02 AF` → `59 02 7F`: no codes |
| Autel before | 08:48 | the same two codes, both "Intermittent" |
| Autel after | 09:17 | "No fault codes detected" |

The Autel's "Intermittent" is our "confirmed, not present now", code for
code and state for state. The record is the one `ADR-0036` decision 5
describes: the read that found the codes and the read after the clear
travel inside `dtc_clears`, with the module's answer and the vehicle.
**`VEHICLE_CONFIRMED`** — for the clear over UDS `0x14`, on the IPC of a
Discovery 4 MY10, through the MongoosePro on `hs-can`. Not for the clear
on another module, another bus, another car, or over DS2 or KWP2000: each
of those is its own confirmation when it comes. `ADR-0036` carries the
amendment; `SAFETY_BOUNDARIES.md` says it beside the row.

**The `0xAF` read, confirmed the same hour.** All 39 fault-code records of
the session send `19 02 AF`. The BCM answered `59 02 FF 9B 01 87 20 C2 41
00 28`: B1B01-87 at `0x20` — bit 3 clear, bit 5 set, historic on the
screen, the code the Autel listed as Historic and the `0x08` read never
asked for — and U0241-00 at `0x28`. The other modules answered as on
2026-12-01: TCCM P1806-00, ACM U2003-86 and U0159-00, IPMB B12C0-31, KVM
B10C6-00, AAM B1A11-13 at `0x2F`. Eight codes on the car after the clear,
none on the IPC.

**The check of every module.** 28 of 39 answered; the eleven silent are the
same eleven as in every session since 1.2.7 (CCM, OCS, VIM, AHCM, FCDIM,
SPRM, DABM, DACMC, REM, SRM, TVM), the VIM among them, unwoken. The pass
took 115 s from the first request to the last against 82 s on 2026-12-01,
with several reads 7–16 s apart (DSM → FCDIM, FCDIM → FCIM, FCIM → FCIMB);
that session had the engine running, this one not; the file does not say
where the time went, and the cause is not guessed at. Connector voltage
11.56–11.91 V, engine off, 103 reads over the session. No `0x204`, no
`0x0E`, no recovery.

**What the day showed about the product for a tester**, kept here because
it is the next work and not a defect of the code: the tester asked twice
which button came next, once lost a whole session when his laptop shut
down instead of hibernating — the report lives in the running application
until "Save session report" is pressed — and one earlier run, he said,
"read up to IPC then didn't read anything else"; that session is gone with
the laptop, and this one ran to the end, so nothing is said about it.

**Planned next, in this order, on the owner's word (2026-12-03):** (1) this
record; (2) step 2 of `ADR-0036` on the same car without new code — one
on-demand self test `0x0202` on a module that declares it, the Autel as
witness; (3) a build with two things: the wake of the VIM through the BCM
(`VIM_CONNECT_01` — a knowledge step first, since only the method's name
is known and not what it sends; an amendment to `ADR-0036` if it is a
routine or write without a security level, unavailable if it is not) and
the product for a tester (the report saved as the session goes, the steps
visible on the screen); (4) step 3, the actuators (`0x2F`,
`VOLATILE_CONTROL`), its amendment before its code; (5) step 4 later,
the named procedures being knowledge the library does not hold.

## 2026-12-01, night — build 1.2.14: the fault-code read with SDD's own status mask

**Build 1.2.14**, on the owner's word («Так, 1.2.14»): commit cb4b65a
"release: 1.2.14" on top of 5c75bbd (the mask `0xAF`, the operation
"Read fault codes", the state words on the screen), the preflight passed
on it before the push, tag `v1.2.14` pushed by name, run 46636693027 —
the macOS packaging job was cancelled once after fifteen minutes and
passed when rerun alone; rust, frontend, x64 and x86 green the first
time. Windows x64 ProwlOne_1.2.14_x64-setup.exe, 5,972,480 bytes, SHA-256
dbe36b4ab158731689b7f7f17f9f7d804e3e90848256925b72b526e0e3e6c403;
Windows x86 ProwlOne_1.2.14_x86-setup.exe, 5,682,257 bytes, SHA-256
3de96b12eb96ac98fe83254fe84d6e083a2d430689ac9ecc81899a103bbcf4ab; macOS
ProwlOne_1.2.14_universal.dmg, 16,232,865 bytes, SHA-256
f997b766f31475cb511341525a8339c2557ac5b5684f328c2940d948e4f5ce11. All
three in `Desktop\ProwlOne-1.2.14` beside the owner's library zip
`CBBC-3BEE`; the 1.2.13 folder moved to
`Downloads\prowlone-superseded\ProwlOne-1.2.13`. Published on the Releases
page as a pre-release under the standing rule. The testers' libraries
need no re-issue: the mask is the application's, not the data's.

**What the next session file should show.** Every fault-code record
with `requestPayload` `19 02 AF`; on the first tester's car the BCM
answering two codes where 1.2.13 read one, the second with a status byte
whose bit 3 is clear — historic on the screen — and the other nine as
before. A module that answers more codes than its Autel listed is a
question to the data, recorded as such.

## 2026-12-01, evening — build 1.2.13; the tester's Autel scan against our session

**The Autel.** The first tester sent a screenshot of his Autel's auto scan
of the same car: 29 modules, each Pass or Fault with a count. Our 1.2.12
session's 28 answers are those 29 less the VIM, and nothing we read is
missing from his list. The fault counts agree on 27 of 29: his IPC 2,
BCM 2, TCCM 1, ACM 2, IPMB 1, KVM 1, AAM 1 and the rest 0, ours the same
except the BCM, 1 against 2 — we ask for confirmed codes alone (`19 02
08`), the Autel may list a pending one too; which code is the second is
`UNKNOWN` until a read with a wider mask or his Autel's own list of the
two. **Answered the same evening by his second screenshot**, the Autel's
own list of ten codes with system, text and status. Decoded from the raw
bytes in his 1.2.12 file (`59 02` mask, four bytes a code, SAE J2012):
AAM B1A11-13 status `0x2F`; ACM U2003-86 and U0159-00; BCM U0241-00; IPC
B1A85-96 and U0121-00; IPMB B12C0-31; KVM B10C6-00; TCCM P1806-00 — nine
of the ten, code for code, the Autel's Permanent on the one with `0x2F`
and Intermittent on the rest. The tenth, the BCM's B1B01-87 (key
transponder), the Autel marks Historic: a code the module no longer holds
as confirmed, so a read with mask `0x08` does not ask for it. Nothing
missed, one class not asked for; the decoder `VEHICLE_CONFIRMED` against a
second tool, code for code.

**Then, on the owner's word («перевір, яку маску посилає SDD — і зробити
так само»).** SDD's own read of a module's codes asks with the status
mask `0xAF`: `testFailed`, `testFailedThisOperationCycle`, `pendingDTC`,
`confirmedDTC`, `testFailedSinceLastClear` and
`warningIndicatorRequested` — every code that has failed or is stored —
and not the two "test not completed" bits; none of SDD's module documents
for our cars sets a mask of its own, so that one is what every module
gets. Built the same evening: the typed mask gained `FailedOrStored`
(`0xAF`) in `uds-execution`, the module read sends it (`19 02 AF`), the
operation is "Read fault codes" (the old name stays recognised for a
clear), and the screen names each code's state from its status byte —
present now, confirmed, pending, historic, with the warning lamp when bit
7 is set — the byte itself kept under the word, in the three languages;
the Autel's "Historic" on the BCM's B1B01-87 is what a `0xAF` read will
bring and the screen will call historic. `IMPLEMENTED` /
`FIXTURE_TESTED`; the first tester's next session on the build decides
it: the BCM should answer two codes, the second historic.

The VIM answers the Autel and not us: so it is fitted, and the record
of 2026-11-23 says why we hear nothing — SDD wakes it through the BCM
first (`VIM_CONNECT_01`), a write stage 1 does not send, drawn as "not
woken"; the Autel evidently sends it. The other ten silent modules are
absent from the Autel's list too: not fitted, now from a second tool.
Evidence from a tester's screenshot, not a file: recorded as that.

**Build 1.2.13**, on the owner's word («Так, 1.2.13»): commit 827f60f
"release: 1.2.13" on top of b80a40f (the head pinned) and 18d4c5d
(decision 15), the preflight passed on it before the push, tag `v1.2.13`
pushed by name, run 46602542470 — the x86 packaging job failed once on
"hash mismatch of downloaded file" fetching the installer's component on
the runner and passed when rerun alone; rust, frontend, x64 and macOS
green the first time. Windows x64 ProwlOne_1.2.13_x64-setup.exe,
5,969,390 bytes, SHA-256
2a6b31b9928b5a364e905185bd79b47338a178b95e39cfcb4715445da89372b6; Windows
x86 ProwlOne_1.2.13_x86-setup.exe, 5,681,419 bytes, SHA-256
dc14b6456400d654388e9fe0f39812db7d3bbc244b91e50c18ed6650492e3b30; macOS ProwlOne_1.2.13_universal.dmg, 16,233,491 bytes, SHA-256
d2301f5227f3cda51768709ff45852cdf45c6970e790234b92128db5c001f68b. All
three in `Desktop\ProwlOne-1.2.13` beside the owner's library zip
`CBBC-3BEE`; the 1.2.12 folder moved to
`Downloads\prowlone-superseded\ProwlOne-1.2.12`. Published on the Releases
page as a pre-release under the standing rule. The testers' libraries
need no re-issue.

## 2026-12-01 — the first session on 1.2.12: the narrow entry answers on a car, the adapter stays clear (`ADR-0043` amendment `VEHICLE_CONFIRMED`)

**The session.** The first tester, his Discovery 4, build 1.2.12 (36fa8ca)
with his library, the engine running the whole time: one pass of "Check
all modules", 39 reads in 82 s, the file saved at the end.

**What the file says.** 28 modules answered, every one behind its narrow
entry (`receive_filter_mode: narrow`, the module's own identifier under the
full mask, big-endian): the PCM in 0.7 s (709 ms waited) where 1.2.11 had
taken 134 s and 147 s, the ABS in 0.5 s, every other answer under 0.1 s,
with two to fifteen inbound frames per read where the pass-all pair had
handed up thousands. The 11 that did not answer — CCM, OCS, VIM on
HS-CAN; AHCM, FCDIM, SPRM, DABM, DACMC, REM, SRM, TVM on MS-CAN — are
the same 11 in every session of his since 1.2.7 and all `optional` on
the fitment map: not fitted. Each cost 2 s behind the narrow entry and,
by decision 11, 2 s more behind the pass-all pair, the record saying so
("no answer behind the narrow entry: sent once more behind the pass-all
pair"); the pass-all pair saw 4,070 frames in its 2 s on HS-CAN and about
1,080 on MS-CAN with the engine running and choked nothing. No `0x204`,
no `0x0E`, no unanswered close, no stale frame, no dropped frame; the
indications one `0x106` per transmit; no recovery ran because nothing
needed it. The voltage: 49 reads, 14.57–14.92 V, all measured, and one
84 s gap in them where the check ran — decision 14 as built.

**What it settles.** Decisions 10 (the narrow entry), 11 (the fallback,
exercised eleven times and never needed for an answer), 13 (the stage
times, present in every record) and 14 (the pause) are `VEHICLE_CONFIRMED`
on an L319 of MY10 on both buses, 11-bit identifiers; the pattern's byte
order, the one claim the bare adapter could not confirm, is the firmware's.
Decision 12 (recovery) stays `FIXTURE_TESTED`: no open was refused, no
close went unanswered. 29-bit identifiers were not exercised. Where the
134 s of 2026-11-30 went is answered by its absence: the wait behind the
choked adapter, nothing in the product.

**Left as it is, for the owner's word.** The 11 silent modules cost about
45 s of the 82: the second 2 s per module is decision 11's price for an
answer that never comes. A shorter second wait for a module the fitment
map draws as optional, or none, would halve the pass; the data for it is
in this file. Not done.

**Decided and built the same day, on the owner's word («Так, роби»):
decision 15 of `ADR-0043`.** The second wait of decision 11 exists for one
uncertainty, the pattern's byte order, and one answer through a narrow
entry settles it for the adapter in hand; so from the first such answer in
a device session a read that gets no answer behind its narrow entry is not
sent again — the record says so in `narrowFallback`, the module is as
silent as the car says. Not the fitment map: that is knowledge, and the
protocol crate's proof is its own. Before the first answer, decision 11
as written. Built in `device.rs` and the three paths of `uds_live.rs`,
one scripted test, 95 tests green natively. `IMPLEMENTED` /
`FIXTURE_TESTED`; on his car it is 22 s off an 82 s pass, which the next
file will show.

**Also today, on the tester's ask.** The voltage was in the head of the
plate all along, but below 1100 px the page is the scroller and the head
went up with it, only the row of steps holding the top; on a wide screen
the frame never moved, so the owner saw nothing wrong. Now the head holds
the top of the window above the row of steps and the long reads' pinned
headings hold under both, the two heights measured into custom
properties on the shell (`usePinnedFrame`); checked in the browser
preview at 1024 px and 700 px in all three languages (commit b80a40f,
for the next build).

## 2026-11-30 — the adapter choked on the first session of 1.2.11: the pass-all filter on a busy bus, amended (`ADR-0043`)

**The session.** The first tester, back from a break, ran 1.2.11 with his
library on his Discovery 4: two passes of "Check all modules", the first
with the ignition on and the battery low, the second with the engine
running; his words as it happened — «stuck on PCM for about 5 minutes»,
«everything is now failing to read», «engine running showing 14.5 volts and
still very slow … IPC no answer. PCM is stuck again» — and the session
file at the end, on request, before anything else was tried.

**What the file says.** HS-CAN modules answered in 1–4 s until the PCM:
134 s in the first pass, 147 s in the second, both "no response", with
the adapter handing the host about 7 inbound records a second where a
normal read on the same bus gets 1,400 (CCM: 3,710 in 2.6 s). The
firmware said why once, late, in a stale answer to a table add: `0x204
eOutOfBuffers`; it never sent the lost-frame indication decision 5 had
been watching for (`0x119`) — the whole session's indications are one
`0x106` per transmit. After the choke the close got no answer, the MS-CAN
channel stayed open on the adapter, and every later open of it was
refused `0x0E eDeviceInUse: Can2Open: SW_ISO15765 protocol already open`:
twenty modules in a row "CAN connection failed" with nothing sent, drawn
as if the car had not answered. The stale-channel close ran and timed out
too. The connector-voltage asks failed in the same seconds. The same shape
is in his 1.2.9 sessions of 2026-11-15 (ABS 74 s and 156 s, RCM 33 s with a
failed close), milder with the engine off and not understood then. Not a
regression of 1.2.11: the cost decision 1 of `ADR-0043` took knowingly —
"on a busy bus every frame reaches the host while a channel is open … a
lost-frame indication says when narrowing has become worth an amendment".

**What the file settles beside the fault.** 11.7 V on the header against
11.8 V on his meter, 14.78 V with the engine running: the voltage at the
connector of `ADR-0030` is `VEHICLE_CONFIRMED`, and the bench of
2026-11-27 is closed for good. The map draws his CCM and OCS grey,
"optional, not fitted?", as his SDD does (`ADR-0044`'s fitment on a car).
39 modules known, 39 reachable.

**The amendment (`ADR-0043`, decisions 10–14), written first and accepted
the same day.** A channel opened for one module's answer gets one narrow
entry — the response identifier under a full mask, big-endian as the
vendor library's own filter path writes it (the probe's README, §3), the
one claim of that reading the bare adapter could not confirm — and so the
pass-all pair is the fallback: used when the firmware refuses the narrow
entry, or when a read gets no answer behind it, once, with the record
saying which entry answered; a write is never sent twice. Recovery, once
per operation and on the record: an open refused `0x0E` or an entry
refused `0x204` closes both CAN channels and tries once more; a stale
close that times out again is "the adapter stopped answering", and the
shell closes and reopens the transport, asks the board and sends the
operation once more — nothing having reached the car. The record times
its stages, because 134 s is explained by no timeout the product has; the
voltage ask pauses during the network check.

**Built the same day.** `passive.rs` builds the narrow record beside the
pass-all one; `device.rs` opens behind a `ReceiveFilter`, carries the
refusal and no-answer fallbacks with the first attempt merged into the
record, turns `0x0E`/`0x204` into the stuck adapter's words and frees both
channels, says `AdapterUnresponsive` on the second unanswered close, and
times the open, the entries, the wait and the close; the shell's adapter
service reconnects once on those verdicts and prepends what it did to the
record; the bench can be told to pass nothing behind a narrow entry, to
swallow closes or to refuse opens as in use, so the fallback and the
recovery run end to end; the interface pauses the voltage ask. Tests: the
narrow bytes, the refused entry, the freed channel, the stuck verdict, the
unresponsive verdict, the bench's fallback and recovery, the two real-car
replays reshaped for the second wait; the whole-stack reconnect in the
shell. 94 tests in `mongoose-jlr`, 35 in the shell's bench suite, clippy,
fmt and the guard (two entry builders now) green. `IMPLEMENTED` /
`FIXTURE_TESTED`; `VEHICLE_CONFIRMED` is the tester's next session on the
next build: a full pass with the engine running, the records saying
`narrow`, no `0x204`, no `0x0E`.

Build 1.2.12, 2026-12-01, on the owner's word («Так, 1.2.12»): the
amendment's commit cb5e0a8 pushed after its own green preflight, then
commit 36fa8ca "release: 1.2.12", the preflight passed on that commit
before the push, tag `v1.2.12` pushed by name, run 46588525481, all five
jobs green. Windows x64 ProwlOne_1.2.12_x64-setup.exe, 5,968,921 bytes,
SHA-256 c2d4a994a468bfa62bff6fed22d49ba16ae627af00658c844fbbe4cf6699191a;
Windows x86 ProwlOne_1.2.12_x86-setup.exe, 5,678,094 bytes, SHA-256
ee4e91e1a03e464f4e9d89db8e962a7605a175c37432631edfd2875c201298a5; macOS
ProwlOne_1.2.12_universal.dmg, 16,234,740 bytes, SHA-256
ff20e8088755394f2a210350644b5da93d28edd36242bfbeadcfb9c33b9b359d. All three
in `Desktop\ProwlOne-1.2.12` beside the owner's library zip `CBBC-3BEE`;
the 1.2.11 folder moved to `Downloads\prowlone-superseded\ProwlOne-1.2.11`.
Published on the Releases page as a pre-release under the standing rule.
The first build with the narrow receive entry; the testers' libraries need
no re-issue. What the next tester session on it should show: records saying
`narrow`, no `0x204`, no `0x0E`, the PCM answering in seconds with the
engine running.

## 2026-11-28, later — stage 2, step 2 widened: the resets a module declares, from a reviewed list (`ADR-0036` amended)

**Why now.** The L322 tester asked whether the product will run SDD's
`Clear adaption values` on his gearbox's TCM; the owner, the same day:
«що нам заважає робити етап 2 … через дві неділі у нас буде авто тестера
… і ми зможемо внести правки». Nothing technical does. The order chosen:
widen step 2 by one class at the desk now, let the first car run the
clear and a reset in one session, then steps 3 and 4 on a mechanism a car
has answered.

**What the data says, read before the ADR was written.** 8,095 routine
declarations over 1,610 module contexts, 253 identifiers, 323 names, all
`service=0x31`, `session=03` but six, no security level anywhere, no run
time anywhere. An identifier alone names nothing: the same number is a
gearbox adaptation clear on one module and an oil-change reset, a voltage
override, a tailgate command on others. The list holds VIN learn (1,308
declarations), key programming, immobilisation, software update, EEPROM
erasure, plant modes, central configuration, and a hundred routines that
move or prime something. So "every routine the module declares" cannot be
offered, and a list reviewed by name can.

**The amendment (decision 11).** A routine is run only where the module's
own index declares its identifier for this car *and* the pair (identifier,
name as the record writes it) is in the ADR's table. First filling: 24
resets of learned values, counters and records — among them the TCM's
`0x4013 Clear adaption values`, the service-interval reset `0x4024` (the
first item of the stage's own scope line), the battery-monitoring reset
`0x201A` — each line listing the names it covers and the modules that
declare it. Left out by name, each with its reason: "… Exchanged" and
"Component Replacement" (a different statement), routines that take a
choice (`0x040E`, `0x405B`, "Set …"), "Clear … Calibration" (leaves the car
needing a calibration the product does not run), EEPROM and data-flash
erasure, routines of unknown meaning. The table is where the work returns
to: a line added or removed with its date, no new record (the owner's
reading, confirmed).

**How a reset runs.** No screen, no time: the extended session is opened
for every run of this slice, `0x31 01` starts it with no option record,
`ResponsePending` is waited through as the executor waits for every
service, the start's positive answer is the result (bytes, undescribed);
one `0x31 03` asks for results and its refusal by name ends nothing; no
keep-alive loop, no stop; `0x10 01` on every ending; the codes read again
after, both reads in the record.

**Built, the same day.**

- `uds-execution`: `RoutineKind`, `ReviewedRoutine`, the table
  `STAGE_2_ROUTINES` of 25 lines; `StageTwoRoutine` is a struct with
  private fields and the one constructor `reviewed(identifier,
  declared_name)`, names compared with case and whitespace folded; the
  self test's line covers every name, as decision 10 identifies it by its
  number and its screen. `uds` names NRC `0x24`
  (`RequestSequenceError`), which the simulator maps back.
- `diagnostic-session`: a declaration the table covers, with no security
  level, is marked `runnable` with its kind in `AcceptedOperationSummary`
  (the self test excluded: its own list).
- The shell's `RoutineRunService`: `RoutineRunRequest.routine` names a
  reset; `prepare` takes the reset path (index declaration → table lookup
  by name → the three prepared steps) or the self-test path as before;
  the snapshot and the record carry `kind` and `screen`; a reset's start
  answer is its result, a results request refused leaves the run
  `COMPLETED` with the refusal beside it.
- The bench: SYNTHMOD's synthetic index declares `0x0406 Reset All
  Adaptions`; the bench answers the start in the extended session with
  one status byte, refuses it in the default session, refuses results
  and stop with `0x24`.
- The interface: one key "Run the routine" under a runnable declaration
  of "What this module will accept", inside the service mode; one
  question — module, the data's name, the plain sentence by kind, the
  class, the battery line where there is one; `RoutineOutcome` says
  "waiting for the module's answer" while a reset is pending and, once
  complete, "the module keeps no result to ask for: …" beside the answer;
  uk/ru wording for all of it. The browser preview's session client now
  answers the service mode its service client set, so the mode can be
  walked in the preview at all (it never could).
- The guard: the table counted against the ADR (25), the type's fields
  private, the one constructor, no struct literal of the type outside
  `uds-execution`. `SAFETY_BOUNDARIES.md`'s `routine_runs` row says both
  paths.
- Tests: the whole-stack bench test runs the reset end to end (the five
  exchanges, the record's kind, screen and name) and refuses `0x0400`
  under its unreviewed name and `0x4013` the index does not declare; the
  service-mode interface test runs it after the question (162 frontend
  tests); the f9 golden counts the new declaration; all Rust tests of the
  touched crates green, clippy and lint green; the slice walked in the
  browser preview in English and Ukrainian.

**State.** `IMPLEMENTED` / `FIXTURE_TESTED`. No reset has met a car.

Build 1.2.11, the same day, on the owner's word («Так, 1.2.11»): commit
f26589c, the preflight passed on that commit before the push, tag
`v1.2.11` pushed by name, run 46121616404, all five jobs green. Windows x64
ProwlOne_1.2.11_x64-setup.exe, 5,957,849 bytes, SHA-256
303edb8d44437d79c1a223170e47be1443522253f48e1c35dd3de3dbaeaa16b0; Windows
x86 ProwlOne_1.2.11_x86-setup.exe, 5,667,679 bytes, SHA-256
1d66c9677b0794b3b779d23a830011e34399d6dc746b881e86e588db23535114; macOS
ProwlOne_1.2.11_universal.dmg, 16,203,061 bytes, SHA-256
9660a7f37f926baa0cab06683660c2b230841fd39bce0c043c4cf3dc2cc76278. All three
in `Desktop\ProwlOne-1.2.11` beside the owner's library zip `CBBC-3BEE`;
the 1.2.10 folder moved to `Downloads\prowlone-superseded\ProwlOne-1.2.10`.
Published on the Releases page as a pre-release under the standing rule.
The first build with a reset in the service mode; the testers' libraries
of 2026-11-23 and 2026-11-27 need no re-issue, the table lives in the
code.

## 2026-11-28 — the cable on Apple silicon, confirmed by a tester; reading on the move allowed with a passenger

**The L322 tester's first report (issue #1, his words, no session file yet).**
On 1.2.10 with his library: the copy loaded (8,812 manifests, the
issued-to line shown), his VIN decoded as L322, 2012, 4.4 V8 diesel, and
`MY10` was pre-selected on its own — the open-breakpoint fix of 2026-11-27
confirmed in a tester's hands. The virtual vehicle answered: 46 modules,
36 reachable, scenario 1's codes with their descriptions. **His clone
MongoosePro JLR arrived and is seen on his Mac with no driver: macOS
27.0.1, Apple silicon, the system lists it as "Drew Technologies Inc."
`18E1:0104` on a `/dev/cu.usbmodem…` port; the application found it,
connected, verified the board link (board-info answered), transport USB
CDC/Serial; listening with no car: silence, no error.** This is the first
Apple-silicon and macOS 27 confirmation in writing, and the first cheap
clone other than the owner's own that reports the same USB identity. State:
`HARDWARE_CONFIRMED` by his words; `VEHICLE_CONFIRMED` waits for his car,
at a workshop, first real read expected in about two weeks with a session
file.

**Reading on the move, decided.** He asked for live reading while driving
— a converter lock-up shudder on a cold ZF 8HP70 at 22–25 km/h, climate
regulation on the move, boost on a climb — with a passenger at the laptop.
The owner allowed it on 2026-11-28: the standing-car rule of `ADR-0022`
(2026-09-17) is reversed, the condition is that a passenger runs the
application and the driver only drives; the mechanism is unchanged (ten
requests a second at most, one at a time, ten minutes a run, every value
timed in the report). Both tester guides and the ADR say so in this
commit. His other questions, answered from the data: the TCM of the L322
from 2010 has SDD's routine `Clear adaption values` (`0x4013`, service
`0x31`) — stage 2 material, after the fault-code clear, no date; SDD ties
no lock-up clutch parameter to the L322's TCM itself, only to TCMs in
general (`0xD90D`, `0xDA11`, `0xDA31`) and to the generic catalogue
(`0x1E24`, `0xDA07`, `0xDA50`…), all of which 1.2.10 offers under the TCM
for the module to answer or decline; a measured solenoid current or
measured slip for this gearbox SDD does not name.

## 2026-11-27 — the bare adapter's voltage said as it is, the L322's last breakpoint read as open, build 1.2.10

**The connector voltage, measured on the bench and closed there.** Two
sessions of the owner's adapter in USB with nothing known on the OBD side
(2026-11-15, 108 reads; 2026-11-27, 20 reads): the `cGetValue` of value
id 3 answered every time with status `0x00000000` (`eSuccess`), body +8
always `0x00000003`, and a value wandering between 0 and 7.9 V with no
pattern — every one of the 29 distinct raw values a whole multiple of
35.44 mV. That is all the bench says: the exchange works, the value on a
bare adapter is noise. The figure "12.45 V read as ~36 V", carried in the
2026-11-23 status from another session's note, was never seen by the owner
and is withdrawn. He also closed the bench itself: a value the adapter
measures is calibrated from a tester's session on a car, where the adapter
sits in the J1962 socket, not from a battery on a desk; the value is shown
as the firmware gives it, with no hedging note in the interface
(«для того і є тестери, які не знають нашу кухню»), and the first car
session decides. `ADR-0030`'s hardware gate is annotated accordingly; the
scale stays `NOT_YET_VALIDATED`.

**The programme's last breakpoint.** A tester candidate with an L322 of
model year 2012 (issue #1) got no breakpoint from the catalogue: SDD's
L322 data ends with `MY10`, whose range the timeline leaves open above
(`model_year_to` null), and the interface read that open end as the one
year 2010 — the label said "2010 (MY10)" and a VIN of 2012 matched
nothing. The marker is now said as "from 2010" (uk «з 2010», ru «с 2010»)
and a VIN past the last breakpoint's year pre-selects it; one frontend
test covers both (`ModuleSurvey.test.tsx`). The library needs no re-export.

**The test run capped.** A full-width frontend test run (one worker per
core, beside the app, Docker and a build) froze the development PC; the cap
of two workers now lives in `vite.config.ts`, so it does not depend on who
types the command.

Build 1.2.10, the same day, on the owner's word («пуш після зеленого
preflight»): commit 89dab28, the preflight passed on that commit before the
push, tag `v1.2.10` pushed by name, run 46003774603, all five jobs green.
Windows x64 ProwlOne_1.2.10_x64-setup.exe, 5,952,672 bytes, SHA-256
e2266639cb0c96598ec0ca147afcfcc0cef0b93898e27ea73544be2f9e0be5c0; Windows
x86 ProwlOne_1.2.10_x86-setup.exe, 5,659,011 bytes, SHA-256
42c3dcf474a31029e0c25588f41379742d92a5c78e62e430b037cb4050b76fe5; macOS
ProwlOne_1.2.10_universal.dmg, 16,179,411 bytes, SHA-256
3c3990af606733c3777da7008a8acf2ead41b50906c15759c12c73409a15f425. All three
in `Desktop\ProwlOne-1.2.10` beside the owner's library zip `CBBC-3BEE`;
the 1.2.9 folder moved to `Downloads\prowlone-superseded\ProwlOne-1.2.9`.
Published on the Releases page as a pre-release under the standing rule.
Libraries for the testers: the Discovery 4 tester's `3556-4E52` (90 days,
cut 2026-11-23) and, cut the same day on the owner's word, the L322
tester's copy with the Russian pack kept, 60 days to 2027-01-26; both go
by email, neither handed over yet.

## 2026-11-23 — fitment, the configuration decoder, SDD's generic identifiers; the sweep withdrawn

Three corrections the first tester's files of 2026-11-15 and his SDD screens exposed, each built, verified
on his files and in the interface, and recorded here only once it was; nothing of it has met a car yet.

- **Fitment (`IMPLEMENTED` / `FIXTURE_TESTED`, verified on the tester's files).** The platform document
  gives every module `<fitment>mandatory|optional|dealer</fitment>` — 2,192 optional, 2,018 mandatory,
  16 dealer across the 110 documents — and SDD's own module map draws a silent optional module as a
  square "optional, not responding / not fitted" and only a silent mandatory one as a red fault. The
  exporter records the field as `sdd_fitment`, the survey carries it on every module, and the map draws
  it as SDD does; a `dealer` or unstated fitment stays a fault, since what SDD draws for them is not known.
  On the tester's four sessions of 2026-11-15: 0 red modules in the two with the engine off (11 before);
  the ten absent modules — CCM, OCS, AHCM, FCDIM, SPRM, DABM, DACMC, REM, SRM, TVM — all `optional`, as his
  SDD map shows them; ABS and RCM red in the two sessions with the engine running, rightly, being
  `mandatory`. The 2026-11-14 line that said the data cannot say which are fitted was wrong and is corrected.
- **The VIM, and every module SDD connects through another.** `optional` too, so it would have been drawn
  as not fitted while the tester's SDD sees it. The platform document says why: `<method
  pwr_module="BCM_SYSTEM_A" type="connect">VIM_CONNECT_01</method>` — SDD runs a method on the BCM before it
  reads the VIM (through the IPC on twelve documents; the ISM and SCLM likewise through GEM or REM). Exported
  as `sdd_connect_method`, carried on the module as `wake`, drawn as "not woken": the module and the method
  named, silence expected, nothing sent — the command is not read-only and is outside stage 1.
- **The configuration decoder.** `decode()` matched an enumeration's option by the field's bits masked and
  shifted down to bit 0; SDD writes most options in place (speed control at mask `0xE0` lists `0x20`,
  `0x40`, `0x60`). Counted over the corpus's one-byte enumerations with options: 15,240 in place, 23
  shifted (four parameters, the coolant warning of the L319/L320 MY10 among them), 17,807 the same either
  way. The form is now chosen per parameter from its own options — the one more non-zero options fit, in
  place on a tie — so the 23 still read right. Replaying the tester's configuration read of 12:23: 110
  bare numbers before, 4 after (two with no options listed, two values SDD's list lacks); three values
  that read wrongly corrected — `BODY_SEAT_STYLE` five to seven seats, `IPK_1_TYPE` message centre
  fitted, `JAG_SPEEDO_KPH_OFFSET` 1.0 to 2.0, each at mask `0x0E` where SDD's own `ERR=0x0E` shows the
  options sit in place. The library is unaffected: the exporter keeps option values verbatim.
- **SDD's generic identifiers (`ADR-0044`).** His SDD offers 253 signals under `303-00 Engine system`;
  this offered the engine 92 identifiers. Every signal legible on his screenshot is one of the catalogue's
  1,140 identifiers qualified to no module and no car, which the resolver had never offered — rightly, as
  evidence; wrongly, as an offer, since SDD offers them without evidence and lets the module decline. Which
  of them SDD groups under the engine is not in its XML data (not the `NET` set, not the module index, not
  any range: 253 matches 9,565 combinations). So they are offered as SDD offers them: one list per library,
  under every module of the live read behind a fold "Other values SDD describes (1,140)" with a filter,
  ticked as the module's own are, marked "no module in SDD", never counted as the car's own, read by the
  same prepared transaction, declined by the module when it lacks one. On the bench a generic identifier
  reads end to end. **The wrong turn:** on the owner's word to "ask the module", a read-only sweep of all
  1,140 was built first — a service, an interface section, a batch of 25 reads on one adapter channel,
  guard rule and ADR — and passed his bare adapter, before its cost was put to him: minutes per module. He
  withdrew it the same day («глухий кут»); it is removed whole, and the lesson is in the ADR.
- **The report dialog** opens in Downloads and refuses the loaded library's folder: the owner's first save
  of the day landed there, and a stamped library accepts no file it was not issued with.
- **Libraries.** Re-exported with both claims (535,920 records, 47 of them the connect methods; the capture manifest of
  2026-11-14 copied in) and re-issued: owner `CBBC-3BEE`, tester `3556-4E52`; `5945-A5A6` and
  `7CBE-1B6D` of the afternoon of 2026-11-15, and `F6F2-80CA` / `3BE6-F4AE` before them, are superseded.
  The tester has not been handed a library or a build since 1.2.9.

## 2026-11-15, afternoon — the tester's session on 1.2.9, and the voltage at the connector

**The session.** The first tester installed 1.2.9 with the library
`3BE6-F4AE` (its stamp matching) and sent two session files and two
captures the same day. He ran a listen-only capture of each bus — 20,317
frames in ten seconds of HS-CAN, 5,393 of MS-CAN, the rates of 2026-11-14 —
and "Check all modules" twice, the battery being low: once at 08:07 UTC,
then, after the engine had run for about five minutes, again at 08:14 with
the engine off; between the two he read modules one at a time. The
configuration file, the passports, the mileage survey, the battery, the
live run and the standard OBD read asked of him are not in the files.

- **The same eleven silent, every time.** CCM, OCS, VIM, AHCM, FCDIM, SPRM,
  DABM, DACMC, REM, SRM, TVM did not answer in either full pass, as on
  2026-11-14 — three full passes over two days, before and after the engine
  ran, every transmit completed on the bus (`0x106`). The battery is not
  the cause. 27 answered in the first pass (ABS said nothing to the
  session's very first request and answered every later one, with its
  usual "response pending"), 28 in the second.
- **One of the eleven is fitted.** The tester wrote that his car has speed
  control and that he noticed the CCM ("Speed control module") marked
  silent. SDD's configuration table for L319 MY10 tells standard speed
  control from adaptive and gives the adaptive one an ECU group of its own
  ("Adaptive speed control ECU"); the reading the data supports is that the
  CCM is the adaptive system's radar unit and standard speed control lives
  in the engine controller — a `HYPOTHESIS` until his SDD's module list,
  which he will send as a screenshot with the datalogger's PCM rows,
  settles it.
- **The engine-running minutes.** Between 08:09 and 08:11, with the engine
  most likely running, the adapter answered the laptop's commands late —
  acknowledgements after 180 to 848 ms where 0–2 ms is usual, stale answers
  arriving after their wait — and twice the 29-bit filter's answer did not
  come within the one-second wait, so the IPC's and the PBM's channels did
  not open; one close timed out; the frames reaching the laptop in a two-
  second wait fell from about 4,000 to about 500. `ADR-0042`'s matching held
  — every late answer was recognised and skipped, the session never lost
  its place — and the pass with the engine off was clean. The tester's
  laptop is always on its own battery at the car, which weakens a ground
  loop through a mains supply as the cause; heavier bus traffic with the
  engine running is the other reading. A capture of HS-CAN with the engine
  running tells them apart. Cause `UNKNOWN`; no change to the waits or the
  filters on one episode.
- **Codes.** The same seven in the same five modules; after the engine ran
  the instrument cluster added U0121, lost communication with the ABS,
  most likely set while cranking — the car's state.

**The voltage at the connector.** The tester asked for "a battery voltage
indicator similar to SDD". The product's battery key fills only from one
of three reads, none of which his session ran, so it stayed empty — and
the owner pointed at why: two lines of `ADR-0030` had been recorded
without analysis («просто запис рішення, а не його аналіз»), one saying
the adapter measures nothing, the other, an open question under *What
this does not decide*, later read back as a rule. Read the same afternoon
from the vendor library (`docs/evidence/MONGOOSE_VBATT_2026-11-15.md`,
static, nothing executed): its `READ_VBATT` is one `cGetValue` (`0x000C`)
with value id 3 on the device route, answered with a status and the
voltage at the connector in millivolts — the same measurement SDD shows.
`ADR-0030` amended, **proposed**: the adapter as a fourth source, first in
freshness, read after the connect, every five seconds between operations
and after each one; one value, read only, held to it by the guard; the
gate on the owner's bare adapter before any tester gets it. The principle
the owner stated became the thirteenth in `DEVELOPMENT_PRINCIPLES.md`:
analyse before recording.

**Accepted and built the same afternoon** («Приймаю, будуй»): the value read
in `passive.rs` with a golden test, the device method that refuses while a
channel is open and leaves the operation's trace alone, the shell's command
that asks only when no operation holds the adapter (`BUSY` otherwise, at
once), the interface asking on the connect, every five seconds and after a
recorded operation, never during a live run or a capture, the reading as
the fourth and freshest source of the battery key, every answer in the
session bundle, the bench answering with the rail its `0x42` reads, the
guard holding the command to value id 3. `IMPLEMENTED` / `FIXTURE_TESTED`;
the gate on the owner's adapter in USB is next. Building it found the
guard's rule over `sdd-ingest` dead since the first public snapshot — every
pattern wrapped in a backspace character instead of a word boundary, so it
matched nothing — now revived, testing code and not comments, and shown
failing on a forbidden word put in the crate.

## 2026-11-15 — 1.2.9: the identifiers SDD qualifies to the car, told apart, and the catalogue corrected underneath

The owner's rule for the day, stated before the work («не хотів би грузити
тестера напівзавданнями … максимально доробити тут, а йому надавати
завдання, яке закриє не одне питання, а потім перевстановка максимум»):
one task to the tester that closes many questions, one reinstall. So the
library and the build travel to him together, and everything the next
session needs is in 1.2.9.

**The finding underneath.** Answering «how does SDD do it» led into the
corpus: SDD's identifier catalogue is six documents, and the one named
"Fully Qualified Bit DID Formatting" puts its model, year, engine and
sub-type tests on each `<ReadParameter>`, not on the record — all 5,687
of them. The F9 adapter read the record level alone, so those 5,687
parameters had been exported since 2026-09-02 as enabled for every
programme and engine; the module-qualified catalogue, qualified to the
module type by design, added its own. That is why the first tester's V8
petrol PCM was offered 104 identifiers with glow-plug duty and particulate
filter pressure among them, and why the two dials asked it for `0xDA02`
and `0xDA48`. Corrected in `did.rs` the same morning: each parameter's own
tests join the record's, a contradiction between them is refused as every
widening is, the synthetic fixture carries the shape, F9 records it.
Re-exported from the twelve roots: 533,775 records, as before; the bit
records now qualified; the L319 English cut falls from 118,743 to 113,447
records, and the tester's PCM from 104 readable identifiers to 92, sixteen
of them qualified by SDD to L319 MY10 V8NA (the twelve of yesterday, plus
`0xDD06` power mode, `0xF403` calculated load, `0xF434`/`0xF438` lambda).

**`ADR-0022` amended, at the owner's word («робимо 1.2.9 за твоїм
планом»).** Every readable identifier now says who SDD qualified it to:
`vehicle` when a record behind it names a programme, a year marker, an
engine or a sub-type; `module` when every record names the module type
alone (`ReadableIdentifierSummary.qualification`, read as `module` from
older session files). The chooser lists the car's own first in every
module's table, each row labelled «this car» or «every PCM», the module's
count split in two, *Choose these* filling the set in that order; the two
dials start from the car's own alone and rest, with a sentence saying why,
where only a module-wide speed exists — the first tester's pair exactly.
Nothing on the bus changes. `IMPLEMENTED` / `FIXTURE_TESTED`: the
resolver's mark from the records' applicability, the interface's order,
labels, counts and the dials' gate (153 frontend tests, the workspace,
clippy, the formatting and the guard clean).

**How SDD itself chooses among its catalogues** is not written anywhere
this project has read (`docs/research/sdd/MODEL_YEAR_BREAKPOINTS.md`); the
mark says what SDD states for the car, not what SDD's screen would show,
and the tester's SDD datalogger, opened on his PCM, is the only check.

**The libraries, issued again** from the corrected export, the first
captured manifest among the bundles of each: the owner's, code
`F6F2-80CA`, 365 days, at `Desktop\prowlone-library-Oleg-F6F2-80CA`;
the tester's L319 English cut, code `3BE6-F4AE`, 90 days, zipped beside
yesterday's. Both check as the application loads them; the L319 MY10
survey shows 39 modules reachable and no hypothesis on both. Yesterday's
`E108-FA14` and `DB0A-F4F3` were never handed out and are superseded.

**Build 1.2.9** carries the amendment and the intake fix of 2026-11-14;
the library it is handed out with carries the corrected catalogue.
What the tester is asked, in one message with the installer and the
library: install 1.2.9 over 1.2.8, point it at the new library folder,
and with the ignition on run the car configuration read, the module
passports, the mileage survey, the battery, "Check all modules", a live
run of the sixteen the panel now lists first for the PCM, and the standard
OBD read; then save the session file. Two questions beside it: which
modules his SDD lists on the car (the eleven silent ones), and how many
rows SDD's datalogger shows for the PCM.

Build 1.2.9, the same morning, on the owner's word («Так, коміть і пуш»):
commit 40f325b, the preflight passed on that commit before the push (its
first run stopped on Docker Desktop not running, the second passed), tag
`v1.2.9` pushed by name, run 43669891336, all five jobs green. Windows x64
ProwlOne_1.2.9_x64-setup.exe, 5,921,341 bytes, SHA-256
cf81a9754755da37f0669da1c7f03361424cdcd8dc4707150ccfc7fa9ea4bf5f; Windows x86
ProwlOne_1.2.9_x86-setup.exe, 5,643,675 bytes, SHA-256
206ca8589744ce37eba39bbf132bfd88283db70064470bcad121dce3aba5e4a7; macOS
ProwlOne_1.2.9_universal.dmg, 16,080,051 bytes, SHA-256
28bb95dc27d5c9d79f9b22251799bc4f017a7135aa47406ab059d9c36e2f9079. All three in
`Desktop\ProwlOne-1.2.9` beside the owner's library zip `F6F2-80CA`; the
1.2.8 folder moved to `Downloads\prowlone-superseded\ProwlOne-1.2.8`.
Published on the Releases page as a pre-release the same morning — the
first release published without a separate word, under the rule the owner
set that day («публікуй кожний реліз сам після запису хешів»; `ROADMAP.md`,
version numbers).

## 2026-11-14, evening — the first answers from a car

Build 1.2.8 read a real vehicle for the first time. The tester ran it on
his Discovery 4 — L319, described as MY10, V8 naturally aspirated — in
the order the 1.2.8 record asked for, and sent the session file with the
two capture files the same day. Everything below is read from those three
files; nothing in them points at the car, the cable, the laptop or the
driver, and his name, the adapter's serial number and his paths stay out
of this repository. Times are UTC.

**The captures: frames.** A ten-second listen-only capture of HS-CAN at
09:51 carried 20,259 frames under 51 identifiers, about 2,000 a second;
one of MS-CAN at 09:52 carried 5,399 frames under 62 identifiers, about
540 a second. Every frame 11-bit with eight data bytes; both entries
accepted with status 0 in each capture's provenance; nothing transmitted.
The hypothesis of `ADR-0043` is confirmed on the vehicle: the pass entry
was the missing piece, and the firmware hands the host every frame on
the bus once one is in place. Decision 8 of that record — the vendor
library's own session on Windows 10 — is not needed. Both files carry
their own state, `captured_listen_only_bus_activity_not_module_confirmed`,
and that is what they are: bus activity, not a module's answer.

**"Check all modules": 28 of 39 answered.** 39 reads of the confirmed
fault codes between 09:59:43 and 10:00:26 — 16 on HS-CAN, 23 on MS-CAN,
43 seconds for the lot. Every one of the 39 traces has the same opening:
both entries accepted with status 0, the transmit acknowledged
(`0x00000100 eMsgQueued`) within 0 to 2 ms, one indication
(`0x00000106 iMsgTxDone`), no stale frame, no dropped frame or byte, no
close error. Then the buses differ from 2026-11-13 in the one way that
matters: 28 modules answered on their own response identifier — 13 on
HS-CAN (ABS, ATCM, BCM, HCM, IPC, PBM, PCM, RCM, RDCM, RLM, SASM, TCCM,
TCM) and 15 on MS-CAN (ACM, DDM, DSM, FCIM, FCIMB, HCMB, HVAC, IPMB, KVM,
PAM, PDM, AAM, APIM, FEM, TEL). Three of them (ABS, PCM, RCM) said
"response pending" once before the codes, and the read waited, as it was
built to. Eleven did not answer within the two seconds: CCM, OCS and VIM
on HS-CAN; AHCM, FCDIM, SPRM, DABM, DACMC, REM, SRM and TVM on MS-CAN.
Their traces say what the silence is made of: about 4,060 inbound frames
in the two seconds on HS-CAN and about 1,080 on MS-CAN — the whole bus
through the zero mask, the rates of the captures — and none of them from
the module's response identifier. No lost-frame indication (`0x119`) in
any of the 39 traces, so the zero mask costs nothing yet and narrow
filters stay where `ADR-0043` left them.

**Fault codes in five modules, seven codes.** BCM two and TCCM one on
HS-CAN; ACM two, KVM one and AAM one on MS-CAN. The other 23 answered
with zero codes and their availability masks. The tester compared the
codes with SDD and with his Autel on the same car and reported that they
agree (the owner's relay of his words). Their descriptions against this
library have not yet been checked here; that is the next work.

**The MOST ring of `ADR-0039`, answered.** The survey put nine modules on
the hypothesised route — the ring's modules by their own 11-bit address
on `ms-can` (AAM, APIM, DABM, DACMC, FEM, REM, SRM, TEL, TVM). Four of
them answered: AAM (with a fault code), APIM, FEM and TEL. The record said
the hypothesis is confirmed per vehicle by the first answered read, and
on this L319 of MY10 it is. The five silent ones are, by their names,
equipment a car has or has not — digital audio broadcast, rear
entertainment, satellite audio, television, and DACMC, which the data
does not name.

**The live read: the PCM answered, and declined.** A run of two
identifiers on the PCM at 09:57 — `0xDA02` and `0xDA48`, two of the 104
the catalogue lists as readable for this PCM — drew `7F 22 31` RequestOutOfRange to
every one of six samples in three rounds, and the run stopped itself as
designed, every entry dropped. The module answered on the first round,
so the path is the same as the fault-code read's; the identifiers the
data chose are ones this PCM does not serve. Which identifiers this
PCM does serve, and why the catalogue chose these two, is a question to
the data, not to the car.

**Validation, stated exactly.**

- The read path — open, two entries, transmit, the module's answer on its
  own identifier, close — is `VEHICLE_CONFIRMED` on an L319 of MY10 for
  the 28 modules that answered, on both buses, on the vendor's own driver
  (`ADR-0041`). These are the first `VEHICLE_CONFIRMED` records the
  project has had.
- Reception through the pass entry (`ADR-0043`) is `VEHICLE_CONFIRMED`
  on both buses: frames in both captures, answers in 28 reads.
- The sub-network hypothesis of `ADR-0039` is `VEHICLE_CONFIRMED` for
  L319 MY10 for the four MOST modules that answered; it stays a
  hypothesis for the five that did not.
- The eleven silent modules refute nothing: the intake's rule (F13) is
  that silence alone never refutes a route, and the fault-code read's
  own `NO_RESPONSE_FROM_ECU` is what their records say. Whether each is
  fitted to this car is a question to the data — the car configuration
  file read (F20), which this session did not run, says which equipment
  the car carries; the catalogue says which of them answer on a separate
  address at all.
- The library's knowledge records are still as they were: the report
  intake (`crates/report-intake`, F13) is the one mechanism that raises a
  route to vehicle-confirmed, and it has not been run on this file yet.
  The capabilities in the session file still say
  `NOT_YET_VALIDATED`, written before the reads ran.
- The capture files are evidence of bus activity on an L319 of MY10 and
  nothing more; no identifier in them is attributed to a module here.

**The file, read to the end, the same night.** On the owner's word
(«Так, починай»), against the L319 English cut of the library the tester
runs (4,314 manifests, 118,555 records):

- *The eleven silent modules against the data.* Every one of them is in
  SDD's platform document for L319 MY10 with an address, a bus and the two
  read capabilities: CCM `0x764`, OCS `0x765` and VIM `0x722` on CAN_HS;
  AHCM `0x7E3`, FCDIM `0x7A5` and SPRM `0x772` on CAN_MS; DABM `0x7D6`,
  DACMC `0x7D5`, REM `0x771`, SRM `0x782` and TVM `0x707` on the MOST ring
  behind the ACM. Eight have a module document of their own at MY10; DACMC,
  SRM and TVM have none, and the data gives DACMC and SPRM no name. The
  platform document's record kinds are addressing, network, gateway,
  capability, identification and physical address: nothing in the data
  says that a module is optional, so the data alone cannot say whether any
  of the eleven is fitted to this car. What can: the car configuration
  file (F20), which this session did not read. The MY10 CCF table has
  parameters named for most of these options — `DAB` and `DAB_RECEIVER`,
  `TV` and `TV_RECEIVER`, `SDARS_RECEIVER` (satellite radio), the `RSE_*`
  group (rear entertainment), `POWERTRAIN_CRUISE_CONTROL` and
  `JAGUAR_CRUISE_FITMENT`, `CLIMATE_FUEL_BURN_HEATER` and the EUCD
  `ADDITIONAL_HEATER`, `HLDF` (the high-level display front), the EUCD
  `VOICE_CONTROL` and `OCCUPANT_WEIGHT_SENSOR`; nothing found by name for
  the VIM. Which parameter governs which module is not stated in the data
  and is not asserted here. Two things answer the question: a CCF read in
  the next session, and the tester's own SDD, which lists the modules it
  finds on his car — a question for him, through the owner.
- *The identifiers for the live read.* The 104 identifiers the catalogue
  lists as readable for this PCM come from SDD's snapshot "DID formatting"
  documents, most of them qualified by module type alone — any programme,
  any engine — which is why glow-plug duty and particulate-filter pressure
  are offered for a V8 petrol. `0xDA02` (vehicle speed) and `0xDA48`
  (engine speed) are of that kind, and this PCM declined both. SDD's fully
  qualified records for L319 MY10 name three engines, and for V8NA twelve
  identifiers: `0x035A` barometric pressure, `0x0504`/`0x0505` mass air
  flow bank 1/2, `0x0917` throttle position sensor 1 voltage, `0xDD01`
  total distance, `0xF41F` time since engine start, `0xF421` distance with
  the lamp on, `0xF431` distance since codes cleared, `0xF402`, `0xF415`,
  `0xF419`, `0xF456`. Those are the ones SDD itself would read on this
  car; they are the live set for the next session. The survey does not
  tell a qualified identifier from a module-wide one, so the picker shows
  all 104 alike; marking the qualified ones, or offering them first, is a
  1.2.9 change for the owner to decide. Speed and engine speed are also
  reachable through the standard OBD read the product already has.
- *The seven codes against the library.* Decoded as the product decodes
  them (`crates/uds/src/dtc.rs`): BCM `B1B01-87` "Key transponder" with
  failure type 87, "system programming failure — invalid/incompatible
  software component", and `U0241-00` "Lost communication with the headlamp
  control module A"; TCCM `P1806-00`; ACM `U2003-86` "Fibre optic
  communication bus" (SDD's module-scoped wording for the ACM) with type
  86, "invalid/incompatible configuration", and `U0159-00` "Lost
  communication with parking assist control module"; KVM `B10C6-00`
  "Exterior luggage compartment antenna"; AAM `B1A11-13` "Speaker 11
  circuit", type 13 "SAE — reserved". Six of the seven have SDD's one-line
  description in the index; `P1806` has none there, and has SDD's help
  screen for the TCCM on L319 ("LED circuit short to power", "switch pack
  LED failure"), which the help path shows. The HCM and the PAM, whose loss
  two codes record, both answered this session with no codes: the state of
  the car, not a question for the data. Whether the screen showed these
  texts was not checked here; the session file does not carry them.
- *The intake, run.* `report-intake` ran natively on the file against the
  same library and wrote `capture-session-1fcf67149a4956f0.json`: 221
  records with 221 observations, all `capture_validated` — 30 confirmations
  (the 28 fault-code reads and the PCM's two negative responses, six facts
  each: addressing, bus, physical and adapter route, protocol, capability;
  five for a negative response), 11 attempts recorded for the silent
  modules, 2 bus-activity observations. The four MOST modules' routes are
  among the confirmations, as `ADR-0039` said they would be. **One defect**:
  the bus-activity record copies the capture's own note verbatim, and that
  note, written by `capture_service.rs`, carries the adapter's serial
  number — against F13's rule that the manifest never does. The manifest
  stayed in the scratch folder, outside the repository and every library.
  **Fixed the same night, on the owner's word («Так, обоє»)**: the intake
  cuts every part of the note that names a serial before its `via` clause
  — the route, pins and bit rate stay, the adapter's model and number go —
  with a unit test on the shell's own note and the F13 fixture's capture
  note now carrying a serial that the manifest must not; re-run on the
  tester's file, the manifest has no serial, no name and no path.
  **Placed the same evening in all three places, on the owner's word**
  («для всіх трьох»): a stamped copy accepts no added file — the card
  lists every bundle and its hash, and an unlisted one is a mismatch that
  stops the load — so the manifest went into the export set as a bundle
  of its own (`capture-session-<16 hex>.json.gz`, 221 records), and both
  copies were issued again from there: the owner's, code `E108-FA14`,
  365 days; the tester's L319 English cut (118,776 records, the manifest
  among them), code `DB0A-F4F3`, 90 days, zipped for the owner to hand
  over. Both check as the application loads them. Surveyed for the L319 of
  MY10 V8NA, both copies now show 39 modules reachable and none on a
  hypothesised route: the four answers on the MOST ring confirmed the
  ring's binding to the medium-speed pair for that programme-year, which
  is the record `ADR-0039` made and `ADR-0016`'s decision 7 raises — the
  route is confirmed for the ring, while the five modules on it that did
  not answer are still modules that did not answer. The manifest is not in
  the repository; `ADR-0016` keeps it in the library directory.

**Next.** Build 1.2.9: the intake note without the serial (built); the qualified
identifiers told apart in the live set, if the owner says so; and the
record asked of the tester — the car configuration file, the module
passports, the mileage survey, the battery, a live run on the twelve
qualified identifiers and the standard OBD read, all of which only the
bench has seen so far — on a car that now answers.

## 2026-11-14, afternoon — the pass filter on every CAN channel (`ADR-0043`)

The bare adapter took the filter table's PASS entry in the morning
(`docs/evidence/mongoose-probe-2026-11-14/`): the record of the vendor
library's own PASS/BLOCK path, after the 27-byte builder the research had
named was refused and a sweep of the table's type word showed which types
reach the filter handler. The probes were research scripts on the bare
adapter, nothing transmitted on a bus. The owner's attempt to run the
library's own session on his PC ended the same morning: the package's 2012
kernel driver did not load on his Windows 11 even with memory integrity and
Smart App Control off (Code Integrity events 3076, 3077 and 3004), so that
capture needs a Windows 10 machine.

`ADR-0043` was written at the owner's word and accepted the same afternoon
(«Приймаю, будуй»): every CAN channel gets one pass entry per identifier
format after its pins — the record the bare adapter accepted, unchanged,
a zero mask that passes every frame, the reads choosing their module's
frames by identifier as they already did; nothing else from the table
family, never its periodic-message type; a refused entry closes the channel
and ends the operation in the firmware's words; the entries, the
acknowledgement's name and the indications counted by status word in every
read record's `adapterTrace`; the bench silent on a channel without an
entry; the architecture guard holding the entry to that one record. If the
car still sends nothing with the entry accepted, the next step is the
library's own session on Windows 10, not another command tried on the car.

Built the same afternoon, both entries in the build until the gate says
otherwise: 84 tests in `mongoose-jlr` (74 before), 511 in the workspace,
clippy, the formatting and the guard clean. `IMPLEMENTED` /
`FIXTURE_TESTED`.

The gate on the owner's bare adapter ran the same afternoon through the
product's own code (`docs/evidence/mongoose-probe-2026-11-14/`, §4): 450
listen-only opens on HS-CAN and MS-CAN, both entries accepted with status 0
every time, and a 20-second capture of MS-CAN with both entries and a
clean close. The 29-bit entry stays; the firmware's table did not fill.

Build 1.2.8 carries it, at the owner's word («Так, 1.2.8»): commit
8e635bb, the preflight passed on that commit before the push, run
43577253487, all five jobs green. Windows x64 ProwlOne_1.2.8_x64-setup.exe,
5,922,600 bytes, SHA-256
6f1cee7aa46b7f038a6763b315b18395875b0a5222c69c6793b370521084165e; Windows
x86 ProwlOne_1.2.8_x86-setup.exe, 5,644,911 bytes, SHA-256
ccb61779ff2c07fa356ccb2c0449e5c5eac9ddfa881ac6e99a4f578a244a7b24; macOS
ProwlOne_1.2.8_universal.dmg, 16,078,231 bytes, SHA-256
fc8535eca4d18553587c106073eaf4239d5464273a5921cb49a9218ca8d3baf5. All three
in `Desktop\ProwlOne-1.2.8` beside the owner's library zip `0807-B35C`.

The installer's gate ran the same day on the owner's bare adapter, the x64
installer over 1.2.7, the X250 of MY08 described: "Check all modules" — 27
reads, 15 on HS-CAN and 14 on MS-CAN, on diagnostic channels — a live run
of two samples, and a listen-only capture of each bus. Every one of the 29
read records carries both entries accepted with status 0, the transmit
acknowledged (`0x00000100 eMsgQueued`, 0 ms), zero inbound frames, zero
indications, zero stale or dropped frames and a clean close; both
captures carry both entries and zero frames. No module answered, as none
can without a car. The diagnostic channel with both entries is
`HARDWARE_CONFIRMED` on both buses. The word an accepted entry returns ran
on from `0x9128` to `0x01C0` between the two captures, the range the
probe's runs showed: a position that wraps, its meaning unknown. Tag
`v1.2.8` on `8e635bb`, pushed by name; the three installers on the
Releases page as a pre-release the same day, at the owner's word («Так,
публікуй»); the 1.2.7 folder moved to
`Downloads\prowlone-superseded\ProwlOne-1.2.7`. Next: the tester's car,
with the ignition on — a listen-only capture of HS-CAN, then of MS-CAN,
then "Check all modules", and the session file with the two capture files.

## 2026-11-14 — the firmware's status words, from the library's own table

The owner opened the day with an idea: put SDD and the MongoosePro driver
on his own PC, so that the library's own session with the adapter can be
captured without asking the tester for anything. The repository already
holds the tools for it (`scripts/mongoose-probe/j2534_session.ps1`, the
USBPcap capture and decoder), the library, the configuration tool and the
J2534 registration are still installed here, and the driver package is on
his disk; what stands in the way is the driver itself, which does not load
with memory integrity on (`ADR-0041`), and the library's `PassThruOpen`,
which can start a firmware update of the adapter on its own
(`docs/research/mongoose/MONGOOSE_FIRMWARE_PATH.md`) — his adapter has
never been through it. He accepted both and the attempt is his next step;
SDD itself is not needed for the filter question, the library's own
connect and filter calls are.

Before any of that ran, the one word the third session left unexplained
got its name without the driver: the library carries a table of the
firmware's status words in the function that names them for its log
lines, and that table, read back from the bytes
(`docs/evidence/MONGOOSE_STATUS_WORDS_2026-11-14.md`), names every status
this project has ever seen — `0x003` eInvalidProtocolID, `0x206`
ePinNotSupported and `0x208` eInitTimeout word for word against the
firmware's own texts, **`0x100` eMsgQueued** for every acknowledgement,
and **`0x106` iMsgTxDone** for the indication after every transmit on the
tester's car. A CAN frame completes only when another node acknowledges
it, so all 45 frames of 2026-11-13 went out and were acknowledged on his
Discovery 4, 16 on HS-CAN at 500 kbit/s and 29 on MS-CAN at 125 kbit/s:
the cable, the driver, both buses and this application's own frames are
confirmed, and the reading that the adapter was not on the bus is out.
What the firmware never did is hand a received frame to the host, on
either bus, with or without a transmit. The filter table entry
(`cTableAddEntry`) is the next work, by its own record; the library's
session on the owner's bench is the shortest way to its bytes, and the
next build prints these names beside the words in every trace.

## 2026-11-13 — the transmit path: the acknowledgement recorded, every answer matched

The second session file came the afternoon of 2026-11-12, from build 1.2.6
on the tester's Discovery 4, the ignition on and the engine off (his words,
sent before the file). It said more than the first and nothing good: a live
read of the PCM (6 requests), "Check all modules" (39) and the mileage
survey (46) drew zero answers again. The first request of the session
failed as every request of the first session had — `cOutboundData failed
with device status 0x00000100` — and then the failures changed shape:
`unexpected Mongoose command 0x8007; expected 0x8006`, then `response
sequence mismatch: expected 9, got 8`, `expected 10, got 9`, and so on to
`expected 97, got 96` for the last mileage reading. Every command of the
session from the sixth on had read the previous command's answer.

The owner stopped the next patch before it was proposed: no more requests to
the tester, no more fixes aimed at the last symptom — «замість аналізу ми
тушимо пожар локально» — the tester gets thanks, and the transmit path gets
a full analysis first. The tester answered that he is available whenever
needed. The analysis is `docs/evidence/TRANSMIT_PATH_AUDIT_2026-11-12.md`,
written that evening from the two session files, the bench transcripts of
2026-09-06/08, the static research on the vendor library, the sister
product's open client and the code. What it found:

- The adapter answers every transmit with `0x8008` and status `0x100`,
  with no text — within milliseconds, in the car and on the bench alike
  (the audit first read the bench as three seconds; the next day's gate
  and the firmware's own ticks corrected it). The code applied the rule it had learned from open, pins
  and close — a non-zero status is a refusal — to that word, on no evidence
  (`ADR-0018` had left the word open), and abandoned every request a few
  milliseconds after sending it. Nothing was ever waited for. Three signs
  say the word is the acknowledgement: this firmware's refusals carry text
  and this word carries none; the refusals seen are `(family << 8) | code`
  and `0x100` is the transmit family with code zero; the sister product's
  client does not read the acknowledgement's status at all. The 1.2.5
  reading recorded here the day before — "the bus did not acknowledge, the
  ignition most likely" — was wrong: the code never listened.
- One frame the code did not expect entered the stream after the
  acknowledgement — after the first transmit in the second session, after
  the second in the first — and the next wait took it for its answer. The
  code handed the first command-class frame to the parser and consumed it
  either way; it knew `cInboundData` and nothing else of the adapter's own
  records. The vendor library hands `cIndication` (0x000A) to a handler of
  its own; that the frame was one is the one reading the sources offer,
  and a hypothesis, because its identity was not recorded: the close's error
  was discarded when the exchange before it had failed.
- The one-second acknowledgement wait had no evidence behind it either
  way; the audit's claim that the firmware takes three seconds on a silent
  bus did not survive the next day (below).
- The close's error and the adapter's counters were never in a read's
  record; the number of inbound frames delivered during a read — which
  answers the filter question on its own — was counted for captures only.
- Reception on a real bus without a filter table entry is unverified, and
  the sister product's client says its firmware forwards nothing without
  one; the JLR filter record is only partly reconstructed.
- The bench and the test transports answered a transmit with status 0 and
  never sent an indication: the fixture tests proved the code against its
  own guess of the firmware.

Nothing in the two sessions points at the car, the cable, the laptop or the
driver: the adapter answered every command, at once, with the words the
bench has seen.

Today, on the owner's word — «робимо за твоїм планом, але відповідальніше»
— the change set the audit ends with became `ADR-0042` and was built as one:

- the acknowledgement of a transmit is recorded, not judged: `0x8008` with
  the transmit's sequence ends the wait whatever its status word, and the
  word, the firmware's words if any and the wait in milliseconds go into
  the operation's trace; text after the status is a refusal, the one
  judgment kept, because every refusal this firmware has given carried text;
- every answer is matched by command word and sequence: an inbound record
  is kept for the open route, an indication is recorded and waited on, a
  command-class frame with another sequence is a stale answer skipped and
  recorded, the expected sequence under another command is an error;
  board-info, the jump, open, pins, close, the line commands and the
  transmit all wait this way, and bytes the codec cannot frame are dropped
  one at a time, so a stream an earlier session left half-read resyncs;
- every wait sets its own timeout from its own deadline: one second for the
  commands, five for the acknowledgement. This closed a finding the building
  itself made (the audit's §9, finding 8): the waits had been reading with
  whatever timeout the transport was last given, so a close after a read
  that ran its budget down waited milliseconds, and so did the
  acknowledgement of a flow control sent mid-read;
- an answer that was received stands when the close after it fails — the
  close's error in the trace, the channel remembered as stale (1.2.6's
  rule) — and a clear or routine the module performed is no longer reported
  as failed for the close;
- one trace per operation, from the open to the close, in every result and
  readable after every failure; the shell writes it into every read record
  — module read, live read, mileage, passport, configuration, battery,
  standard OBD, the K-line's — as `adapterTrace`, and its words into the
  error's technical details, so the printed report shows them in the
  answer's place; the "CAN connection failed: CAN connection failed: …"
  doubling of 1.2.6's records is gone;
- the bench answers as the adapter has: the recorded `0x8008` body with
  `0x100`, then one `0x000A` indication carrying the transmit's sequence —
  the hypothesis made executable and labelled — then the vehicle's frames.

The fixtures replay both sessions' shapes and the bench chain: the second
session's (acknowledgement at once, nothing from the module, the indication
met by the close's wait, the next read clean), the first's (the indication
after the second transmit, during its close), a late acknowledgement
arriving while the close is awaited, an acknowledgement with words, an
answer kept when the close fails, a frame on another channel, an earlier
session's leftovers before board-info, indications during a capture; the
recorded acknowledgement frame of 2026-09-08 is a golden test byte for byte.
74 tests in `mongoose-jlr`, the shell's bench run on the new shape, clippy
and the architecture check clean. `IMPLEMENTED` / `FIXTURE_TESTED`. Not
added, for want of evidence: a filter table entry, any value/config command
after the open, `cOpenDevice`.

**The gate before the tester gets a build** was the owner's bare adapter,
no car, and it ran the same day on build 1.2.7: the PCM's fault codes read
twice. The record carries the acknowledgement (`0x00000100`, no words),
zero inbound frames, zero indications, zero stale or dropped frames and a
clean close, and the second read ran clean — no `expected k, got k-1`. The
build does what the record says. It also corrected the record: the
acknowledgement came after 0 ms, not the "about three seconds" the audit
had read off the 2026-09-08 bench transcript — those were the probe's own
collection window, and the firmware's ticks in the same transcript put the
acknowledgement tens of milliseconds after the transmit then too (the
audit's §10). So `0x100` at once says nothing about the bus. What the bare
adapter never sent — an indication — the car sent once after every
acknowledgement: a bus that completes the transmit is the one difference,
which sharpens the reading of that frame as the transmit's completion
without confirming it. Then the tester's car: an acknowledgement, one
indication and a module's frame confirm the whole path; the same with zero
inbound frames in two seconds, the ignition on, is the filter question
answered and the next work named. Build 1.2.7 carries all of it; its
record follows below.

Build 1.2.7, the same morning: commit fa430f3, the preflight passed on
that commit before the push, run 43367485173, all five jobs green. Windows
x64 ProwlOne_1.2.7_x64-setup.exe, 5,912,968 bytes, SHA-256
fd113f40b685b92dd9250d9fdcac84b0ecab8ae0868b67b38b3dc29cda853f3e; Windows
x86 ProwlOne_1.2.7_x86-setup.exe, 5,641,662 bytes, SHA-256
ddde8ec6f24534498299b3cf776cfbe43655d3b818c53bbb871f147e14058e00; macOS
ProwlOne_1.2.7_universal.dmg, 16,085,805 bytes, SHA-256
20a2d37da45443ad9599199212420556ea4f8402a0de538503c3b9ff22a62d07. All three
in `Desktop\ProwlOne-1.2.7` beside the owner's library zip `0807-B35C`;
the 1.2.6 folder moved to `Downloads\prowlone-superseded\ProwlOne-1.2.6`.
The gate above ran on the x64 installer, and its session file, read in
full, carried the two reads and a live run of six samples, every one of
them the same: acknowledged with `0x100` after 0 ms, zero inbound frames,
zero indications, zero stale frames, a clean close, and the run stopping
itself after three silences per entry, as designed. Tag `v1.2.7` on
`fa430f3`, pushed by name; the three installers on the Releases page as a
pre-release the same morning. The tester is asked to run it with the
ignition on, as last time, and to add a listen-only capture of HS-CAN:
the capture's frame count answers the filter question without a
transmit, and every read's `adapterTrace` says how far each request got.

The tester's third session came the same afternoon, from 1.2.7 on his
Discovery 4 with the ignition on: a live run of the PCM, "Check all
modules" — 16 reads on HS-CAN, 23 on MS-CAN — and a listen-only capture of
HS-CAN, saved at 07:09 UTC. For the first time every record says what
happened, and every record says the same: the transmit acknowledged with
`0x100` within milliseconds (the first after 163 ms), then one `cIndication`
— `0x000A`, the transmit's own sequence, status `0x00000106` — after every
one of the 45 transmits on both buses, zero inbound records in every
two-second wait, zero frames in the capture, no stale frame, no dropped
frame, no close error; the live run stopped itself after three silences per
entry, as designed. So: the extra frame that ended the second session is
confirmed as `cIndication` on the vehicle; the state machine of `ADR-0042`
held for 45 transmits and 49 opens and closes; and the firmware handed the
host no frame on either bus, with or without a transmit. What `0x106`
means is not known — not one of the three faults the sister product's
client names, no table for it in the research — and the audit's §11 takes
the reading the evidence favours, as a hypothesis: the frame went out and
was acknowledged, and the firmware forwards nothing without a filter table
entry, the rule the sister product's client states for its firmware. The
reading against it — a transmit that fails because the adapter is not on a
bus at the right rate — has the identical result on two buses of two rates,
SDD reading the same car through the same cable, and the bare adapter's
silence (no indication at all without a bus) against it. Nothing points at
the car, the cable, the laptop, the driver or the application's sequencing.

The next work is the filter table entry (`cTableAddEntry`), which
`ADR-0042` left undecided for want of its record: first the static
research on the vendor library's builder and on its table of transmit
status words, where `0x106` has a name; then the bench, where the firmware
refuses a malformed entry in words; then a record of its own and a build.
The strongest evidence would be a USB capture of SDD's own session on the
tester's laptop, with the capture scripts the repository holds since
September — the owner's call, since it asks the tester for a capture driver
and a script. The tester is thanked and asked for nothing more.

## 2026-11-12 — the cable on SDD's own driver

The tester's first run, 2026-11-11, on the 32-bit laptop his SDD runs on:
"won't detect my Mongoose adapter". The cause was in the repository's own
research and in the package installed on the owner's PC: SDD's MongoosePro
package binds the cable to Drew Technologies' kernel driver `dtmonpro.sys`
("MongoosePro JLR J2534 Interface" under "Vehicle PassThru Interfaces"),
which creates no COM port, and the application enumerated COM ports only.
SDD's own library never opens a COM port, so every PC where SDD works has
the cable there. On the owner's Windows 11 the same package is installed
and Windows bound its own `usbser` anyway — why was not investigated — so
the problem never showed in development. The sentence added to the guides
the day before, that the application sees the cable through Windows's
driver while SDD keeps using its own, was unverified and wrong; corrected
the same day (commit 0b23d60), and the guides gained the Device Manager
steps that hand the cable to "USB Serial Device" and back.

On 2026-11-12 the tester confirmed the listing, handed the cable over, and
the application detected it: the first run of this product on a real
32-bit machine. He then "connected to the car", surveyed the modules and
found every other button grey — the survey transmits nothing, it lists the
modules the library knows for the car, and every read needs the adapter
connected and its board verified, which from his words he had not done:
the panel said "detected", and the one line saying why the buttons sleep
was grey text under the map. He called the window very slow on that
laptop and asked for a menu along the top instead of scrolling. No read
has reached his car yet.

`ADR-0041`, proposed 2026-11-11 and accepted 2026-11-12 («правимо та
кодимо по плану»), built the same morning: the crate `transport-dtmonpro`
opens the device interface `dtmonpro.sys` exposes — found by its GUID,
identified by the device instance id so that only `18E1:0104` is ever
opened — and moves the adapter's byte stream through overlapped
`ReadFile`/`WriteFile`, a reader thread feeding a channel, no IOCTL, no
rebinding, nothing of the package loaded or shipped. The shell lists the
cable from both paths and connects on either; the panel says which driver
holds it. Nine tests in the crate against a fake pipe, two in the shell;
`IMPLEMENTED / FIXTURE_TESTED`. The hardware check of the ADR — the
owner's cable handed to the package's driver, board information `0x8109`
back through it — is the gate for build 1.2.5 and has not run yet.

What the tester's day asked of the interface, built alongside: a button
that sleeps now says why, under the vehicle network ("connect the adapter
first") and under the report ("nothing has been read yet"); the name's
heartbeat moves opacity alone, the glow a second layer beating in step,
because the old beat redrew a drop-shadow at every stop and that is the
most likely thing his laptop was drawing without a graphics chip; and
below 1100 px the plate's grid, which had kept the two columns at every
width and so showed him a 322 px rail beside a cramped session, folds to
one column with the steps as a row of buttons stuck to the top of the
window. 150 interface tests pass; the owner has not yet seen these at the
screen.

The hardware check of `ADR-0041` ran into Windows 11 itself: the owner's
cable, handed to the package's driver, came up with Code 39 — the Code
Integrity log says the 2012 driver "did not meet the Authenticode signing
level requirements or violated code integrity policy", with Smart App
Control off and memory integrity on. That is why his PC had bound `usbser`
all along, and it means SDD's own driver cannot load on a Windows 11 PC
like his at all. Handing the cable back through "Update driver" did not
stick, nor after a restart; at his hand the package was removed from his
PC with `pnputil /delete-driver oem90.inf /uninstall /force`, the replugged
cable came up as "USB Serial Device (COM4)", and the new build listed it on
Windows's serial driver, connected and got `0x8109` back — the merged
discovery `HARDWARE_CONFIRMED` on the serial path, the path through
`dtmonpro.sys` still `FIXTURE_TESTED`, its check moved at the owner's word
to the first tester's SDD laptop (the ADR's "Built" note). At the owner's eye the narrow window
was tidied twice more: the head of the plate in two rows — the name, the
two actions and the language marks, then the three state capsules — and
the steps four to a row in columns, so that 5 stands under 1.

Build 1.2.5 carries all of it, at the owner's word («робимо реліз 1.2.5»):
commit 12943b9, tag v1.2.5, the preflight passed on that commit before the
push, run 43171269129, all five jobs green. Windows x64
ProwlOne_1.2.5_x64-setup.exe, 5.9 MB, SHA-256
f4eb070ff9832ddc13905428ac61534b81b262ddab79a152479cba9e2028ad6c; Windows
x86 ProwlOne_1.2.5_x86-setup.exe, 5.6 MB, SHA-256
f762a283dd4ca2c14c746821c62ecc7442592379b9557704165a9a9588a2991f; macOS
ProwlOne_1.2.5_universal.dmg, 16.0 MB, SHA-256
91eb1ad82e361d2ffdfa3ed5841c9524bdd233aa27b82c4eb0cd96ef3c3a292f. All three
on the Releases page as a pre-release whose notes say what is new and that
the path through SDD's driver meets its first real SDD laptop in the
tester's hands; and in `Desktop\ProwlOne-1.2.5` beside the owner's library
zip `0807-B35C`, the 1.2.4 folder moved to
`Downloads\prowlone-superseded\ProwlOne-1.2.4`. The first tester gets the
x86 installer's name and the ask: the cable back on "MongoosePro JLR J2534
Interface", the application expected to list it there on its own.

The same afternoon the first real car: the tester connected build 1.2.4,
on Windows's serial driver, to his Discovery 4, surveyed it, read it, and
has a session report — the first this product has had from a car; it is
on its way, and the 1.2.5 run on SDD's driver is still to come. His
two observations on the vehicle card were both right and both in the
data's own terms: his VIN decoded to "508PN - V8 5.0 NA Petrol" but the
engine field stayed "not stated", and the "Engine variant" list offered
him the diesels' 2.7 and 3.0 under a V8. The Discovery 4's data is
qualified by four engines (V6DIESEL, V6NA, V6SC, V8NA) and splits only the
diesel by displacement. Built at the owner's word («роби обидва
поліпшення»): the catalogue carries the variants per engine, the card
offers only the chosen engine's and none under one the data does not
split, and the decode suggests the engine code when SDD's own words for it
fit exactly one of the programme's codes — `V8` and `NA` to V8NA, `V6` and
`Diesel` to V6DIESEL — with the variant where the words carry the
displacement; two codes, or none, suggest nothing, and the person confirms
either way. Checked against his copy with three Discovery 4 VINs: the V8
suggests V8NA and no variant, the 3.0 diesel V6DIESEL and 3L, the 2.7
V6DIESEL and 2.7L. Not yet in a build.

Then the tester's own report arrived, as a PDF of eleven pages: build
1.2.5, his Discovery 4, saved that morning — and the adapter's port in it
is the device interface path of `ADR-0041`: his laptop found the cable on
SDD's driver by itself and connected through it. The ADR is
`HARDWARE_CONFIRMED` on the machine it was written for, the day it was
written. (The report's adapter serial equals the owner's own cable's,
character for character, which first read as the owner's session: two
clones of one batch carry one serial, so the serial is no identity.)
What his car answered the document does not say, and that is the
document's fault: its reader asked the module-read records for snake-case
keys the shell's `ModuleReadReport` never writes, so all thirty-nine reads
printed as dashes — module, answer, responder and time — with the test
fixture carrying the same wrong keys and seeing nothing; and five blank
pages followed the document, the hidden window's height still on the
sheet. Both fixed: the reader takes the record as written and prints a
read's error where it brought no answer, the printed page holds the
document and nothing else, and the adapter block names the driver that
held the cable. The mileage rows were empty and the live run read
nothing, so the car may have answered nothing at all; the session file
and the state of the ignition are asked for. Also that day, a guard in
the pass-through enumeration: an interface counts only when it is active
and the device's bound service is `dtmonpro`. Not yet in a build.

The session file came within the hour and says what the document could
not. The first operation to reach the car was a live read of the PCM on
HS-CAN: the adapter opened the channel (500 kbit/s, pins 6/14) and then
answered the transmission with its own status — `cOutboundData failed
with device status 0x00000100` — twice. The car took nothing; the bus
did not acknowledge, which is what an ignition left off looks like, and
the status word's meaning is not in the research. After the second
refusal the close of the channel failed too, and this code left the
route marked open: from then on every operation of the session — the
rest of the live run and all thirty-nine reads of "Check all modules",
MS-CAN never tried — was refused by the application itself with "a
passive receive route is already open", and a disconnect would have
been refused the same way. Fixed: a failed close releases the route and
remembers the channel, the next open closes that channel first, and a
disconnect closes an open route instead of refusing; the module-read
record now carries the error in words, the adapter's status among them,
so the next report says what this one could not. The tester is asked
to run again with the ignition on. All of it goes into build 1.2.6.

Build 1.2.6, the same afternoon, at the owner's word («робимо реліз
1.2.6»): commit 60cfd2b, tag v1.2.6, the preflight passed on that commit
before the push, run 43188132210, all five jobs green. Windows x64
ProwlOne_1.2.6_x64-setup.exe, 5.9 MB, SHA-256
453bab42c405e67f42e9bea209dafe2b7d4214ce08d0d4c0333600b2980eceff; Windows
x86 ProwlOne_1.2.6_x86-setup.exe, 5.6 MB, SHA-256
1b67379e714a42736261660800111fc180ecce81f3de31c11b226d464c265433; macOS
ProwlOne_1.2.6_universal.dmg, 16.0 MB, SHA-256
d1959df52085853c72d25d821be4311898162cc244d4dc57065e0d26ad42ee34. All three
on the Releases page as a pre-release, and in `Desktop\ProwlOne-1.2.6`
beside the owner's library zip `0807-B35C`; the 1.2.5 folder moved to
`Downloads\prowlone-superseded\ProwlOne-1.2.5`. The tester is asked to run
it on his Discovery 4 with the ignition on and send the session file.

## 2026-10-03 — the parameter and state names in SDD's own Russian

The owner's idea for the assistant — speak Russian where there is no
Ukrainian, and the translation problem falls away — reached the one data
layer still English only: the names of identifiers and parameters in the
live read, the passport and the configuration, and the decoded states
beside them. Measured against the English pack, SDD's Russian one,
`COMMON_SDD_DATA_SNAPSHOT_LANG_RU`, is the same 1,861 files with only the
text changed — 4,930 parameter names and 1,575 state names
in Cyrillic, the rest numbers and units that are the same in both.

This layer could not take the help layer's join. A help screen's Russian
joined its English by the mnemonic's name; here the English *name is the
parameter's own claim key* and the state names sit inside the encoding
string, so a join by text would join a thing to its translation. What the
two packs share is structure, and it is identical — 6,440 `KeyedData` and
`ReadParameter` ids with equal sets, the same converters, the same state
ranges with only the `<name>` different — so `ADR-0034` was amended before
the code: the Russian names are a channel beside the English, joined by
the record id both packs build from the same ids. The adapter, told the
language, writes one `sdd_parameter.rus` record per parameter with the
name and the Russian-named states as its encoding text and refuses a file
whose `langcode` is not the language it was told, or a converter catalogue
whose states are in the wrong script; the resolver joins by the id's tail;
the decoder names a state in Russian by the same raw count; the survey's
lists, the module read and the live read carry the Russian beside the
English, and the interface shows it under the switch the help already
follows — our own wording first, SDD's Russian next, SDD's English last —
with nothing new drawn.

The library is re-exported with the Russian snapshot root, the twelfth:
the DID catalogue doubled from 15,281 to 30,562 records, one twin per
parameter, 533,208 records in all, nothing rejected; the owner's copy is
`2AFF-199F`, valid to 2027-10-03, at `Desktop\prowlone-library-Oleg-2AFF-199F`.
The platform golden, the session test, a decoder test and the whole-stack
bench test cover it; `IMPLEMENTED`, `FIXTURE_TESTED`.

Later the same day, on the owner's question whether the three rows that
still named their parameters in English or our own wording — the passport,
the mileage, the battery — could follow before the push («можливо це
зробити а вже потім пушити»), they did. Each row carries SDD's name in its
other languages beside its English identity and the three panels show it by
the rule above; no new control. The mileage rows take the name from the
catalogue's twins, as the live read does. The battery rows could not: their
parameters come from the platform document, which exists in no Russian. So
the exporter, which already joins the formatting document's byte
description to the platform's row (`ADR-0030`), joins the Russian pack's
name to the same row by the record id's tail — by structure, as the
amendment's first decision — and the platform adapter records it as a twin
under the English record's id with the language appended, keyed as the
catalogue's twins are, on the same module; the resolver joins it by the id
it already joins by. In SDD 169 that names 38 battery rows of 18
identifiers in Russian — the ones the catalogue describes at all, in
`Unqualified DID Formatting.xml` and nowhere else. Probed on the real
library for the L322 and the X250 of MY10: the BCM declares fourteen battery
identifiers, the catalogue describes two (`0x4028` the state of charge,
`0x4027` the time in service) and those two carry the Russian name; the
other twelve SDD describes nowhere, in either language, so they stay bytes
under their English name as before (`ADR-0030`); every mileage row of both
cars carries its Russian name («Общее расстояние»), and no passport row
does. The passport rows carry the name only where a module-scoped
catalogue record of the same identifier bears the same English name, and
that is nowhere: SDD names the identification identifiers in the platform
document alone, in English, so those rows keep our own wording
(`ADR-0027`, decision 5) or SDD's English, and no Russian is invented for
them. The library is re-exported and re-issued: `0807-B35C`, valid to
2027-10-03, 533,775 records, at `Desktop\prowlone-library-Oleg-0807-B35C`.
The platform golden, the session test, the bench and the three panels'
tests cover it; `IMPLEMENTED`, `FIXTURE_TESTED`. Not in this slice: the
browser demo. Nothing has met a car.

Evening — the lamp beats as his car does. The owner judged the header
lamp's `waiting` beat a flicker («просто мерехтить») and filmed his X250's
Start/Stop button at 240 frames a second. Seven cycles folded and averaged,
the LED's own ~93 Hz PWM smoothed out: 1.395 s a cycle — 43 a minute, not
the brochure's 72 — a first beat rising over about 0.12 s and falling to a
quarter by 0.375 s, a second as fast to the full peak at 0.525 s, and then
no rest but a fade, still at a fifth of the peak when the next beat starts.
The keyframe carries those stops over that period now, and the lamp's red
is a shade brighter at his word. He judged it at the screen: «ідеально,
назва миготить аналогічно кнопці». A detail of style, no ADR; the plate
keeps its three forms (`ADR-0038`). Three darker, bluer reds he then asked
for and rejected at the screen are not kept: on that plate a red needs its
red channel near full, or the name vanishes at the bottom of the fade.

Build 1.2.3 carries it, at his word («збірки на робочий стіл замість
існуючих»): commit cfd5beb, tag v1.2.3, run 37101795073, all four jobs green.
macOS ProwlOne_1.2.3_universal.dmg, 15.2 MB, SHA-256
32ebefc391c4a52641ccbab2e008af9e6eeca40bda6a98a215ef2851fcd4fb3b; Windows
ProwlOne_1.2.3_x64-setup.exe, 5.6 MB, SHA-256
6f49f2d0c31e8beb0a76b98ee5c30ae73f8edaf865063082ba452c44cb4ecafd; both in
`Desktop\ProwlOne-1.2.3` beside the owner's library zip `0807-B35C`; the
1.2.2 pair moved to `Downloads\prowlone-superseded\ProwlOne-1.2.2`. To the
owner alone, per decision 8 of `ADR-0036` — until 2026-10-12, when that
decision was amended. On 2026-10-12 the owner installed both from the
Releases page as a tester would: on Windows the installer ran, the
MongoosePro connected through a USB-A to USB-C adapter, the board link
verified and the library loaded; on his Mac, in his words, «все ок, все
працює». The release notes' file names became download links the same
day, after he looked for them in the table.

Build 1.2.2 carries it, with the Mac fix of 2026-10-01: commit 4ce518e,
tag v1.2.2, run 37089692403, all four jobs green. macOS
ProwlOne_1.2.2_universal.dmg, 15.2 MB, SHA-256
3a19b35df37de4d71480ae343d6f7e19de5db6e1014da1833b52e308e50dec81; Windows
ProwlOne_1.2.2_x64-setup.exe, 5.6 MB, SHA-256
e2552936a8713a992757b6ac5b1d8bf398991f697609a6a04a10bf5a2335a568; both in
`Desktop\ProwlOne-1.2.2` beside the owner's library zip `0807-B35C`, which
the release code loads as issued (533,775 records, stamp matches). To the
owner alone, per decision 8 of `ADR-0036`. Neither installer has been
opened by a person yet.

## 2026-10-01 — the Mac meets the adapter: one adapter under two names

The owner plugged the MongoosePro JLR into his Intel Mac and the macOS
build found it — the first time that build has seen the adapter — but
found it twice, and asked him to choose («знаходить не один пристрій а
два»). Nothing was wrong with the adapter. macOS names every USB serial
device twice, the call-out device `/dev/cu.<name>` and its dial-in twin
`/dev/tty.<name>`; `serialport` 4.10.0 returns both (its macOS
enumeration walks `IOCalloutDevice` and `IODialinDevice` for each
device), and this product's enumeration outside Windows passed every USB
port on. So one adapter matched the MongoosePro's identifiers twice and
discovery stopped on an ambiguity that was not one.

`transport_serial::without_dial_in_twins` drops a `/dev/tty.<name>` whose
`/dev/cu.<name>` is in the same list, and the enumeration outside Windows
goes through it. Two real adapters still give two entries and the choice
stays the person's; a dial-in name with no call-out beside it is kept,
since nothing is hidden on a guess; Linux and Windows names carry neither
prefix. Unit-tested on the function; `IMPLEMENTED`, and the path it sits on
compiles only outside Windows, so the Mac itself has not shown the one
adapter yet. The tester guide tells a tester on an earlier build to choose
the `/dev/cu.` name, and no longer says nobody has run the Mac build.

What this does not establish: that the adapter connects, that its
bootloader jump and board-info exchange work through macOS's driver, or
that anything is read. He reported that it is found; the rest is the next
thing to try on that Mac.

Build 1.2.1 carries it, with step 2 of `ADR-0036` and `ADR-0039`: commit
7d07430, tag v1.2.1, run 36829683461, all four jobs green. macOS
ProwlOne_1.2.1_universal.dmg, 15.1 MB, SHA-256
84150e1b98ae5866bd16798b9045b4007553a08ad20cbd17890f2cb1973c8f65; Windows
ProwlOne_1.2.1_x64-setup.exe, 5.6 MB, SHA-256
909733a254103c5164447489fae12a93d84b36138c17891a8ccc67eb5a134742; both in
`Desktop\ProwlOne-1.2.1` beside the owner's library zip `4994-9DFB`, which
the release code loads as issued (517,927 records, stamp matches). To the
owner alone, per decision 8 of `ADR-0036`. Neither installer has been
opened by a person yet.

## 2026-09-19 — the owner's car in the library: a system belongs to its module, and the rail on the bench

The day was the owner's again, item by item at the running window, with the
bench under it. Two of the items reached the library and got their records;
the rest stayed in the interface.

### What was underneath

**The car's configuration could not be read, because SDD names its holders
by their diagnostic system.** The owner's X250 refused the configuration
read: the library declared no readable block for the `RSJB`, the `FSJB` or
the `PCM`, the holders of its three copies. Counted in his library: 335
records, all of them addresses of configuration blocks, are scoped not to a
module but to a diagnostic system of one — `RSJB_SYSTEM_A`, `PCM_SYSTEM_B` —
and every one of the six families named that way is also named bare
elsewhere. The read plans its route by the module, so a record scoped to the
system was applicable to nothing. `ADR-0037` gives the rule and its limits:
`_SYSTEM_` followed by one capital letter at the end of a name, and nothing
else, names the module before it; the module dimension of applicability, the
store's filter and index, the resolver's own match and the configuration's
sources all read it through one function, `knowledge::system_family`.
Written before the change, built the same hour. On the X250 through the same
library: sources `RSJB` (sync), `FSJB`, `PCM`; four blocks under `RSJB`
(`0xC25F`, `0xD900`, `0xF105`, `0xF106`), the same four under `FSJB`, two
under `PCM`; a layout of 629 parameters. Whether the car answers is
`VEHICLE_CONFIRMED` and unearned — the read plans now, where before it
refused.

**The X250's battery monitor has no voltage.** The owner chose a scenario
ending in nine on the bench and saw no warning. The battery read's headline
voltage, `0x402A`, is not among the thirteen battery parameters his library
declares for the `RSJB`, so the low-battery line — `ADR-0030`, amended in
the morning to make SDD's own low band, under 11.6 V, a precondition of the
session, said in one sentence under the header and repeated inside the
clear's confirmation — could never appear on his car, bench or road. Amended
again the same day: the voltage is the freshest of three readings, each with
its time — the battery read's headline, the legislated `0x42`, and a live
read of a module's supply voltage — and the bench's rail follows the
scenario on every one of them, not on the battery read alone: 11.2 V on
`0x402A`, on `0x42` and on a live supply on a scenario ending in nine, 12.6
and 14.0 V otherwise, a sensor channel keeping its band. Read through the
whole stack in a shell test. The adapter measures nothing itself, and the
record says so rather than inventing a read.

### What the owner named at the screen

- **the debt from yesterday** — the help-language switch does carry the self
  tests' text (24 of 24 on the X250 have Russian screens); what it cannot
  carry are the operations' names, which SDD writes in English only and the
  data holds in no other language (`ADR-0034`). A caption says so, and the
  names lost their weight;
- **the battery and the configuration go away on a button**, as the passports
  and the mileage already did, and each is one table now, with its groups as
  rows rather than a stack of tables;
- **the battery's fill is the phone's green** — a white at half strength on
  the pale plate was all but invisible;
- **the voltage is on the cell**, in bold, from whichever read last brought
  one, and gives way to the cell's word under the pointer;
- **the headings of the four long reads hold the top of the screen** while
  the read scrolls under them, so the button that puts a read away is at
  hand thirty rows down and not back at the head of the table;
- **the technical details of a failed read** sit behind one spoiler in each
  of the four panels, in the shape the self tests and the accepted operations
  already had;
- the probe and the stopwatch that measured yesterday's numbers are gone from
  `bench_e2e.rs` on the owner's word.

Every number above with a scenario in it is the bench's and `FIXTURE_TESTED`;
the X250 numbers come from the owner's own library through the same code —
`IMPLEMENTED`, confirmed by no car.

### The afternoon: the live read, at the screen

**The engine speed was never hidden by the bench or by the rule.** The
owner chose «Quantities» for the PCM and pressed the module's button, and
neither the engine speed nor the road speed came; by hand they came. Run
against his library: the PCM declares 102 readable addresses, 81 of them
quantities by the rule of the morning, and `0xDA48 Engine speed (rpm)`,
`0xDA02 Vehicle speed (kph)` are among them. The button took the first
sixteen by address — `0x0347` to `0xD703` — because the set holds sixteen,
and said «81 offered» while it did. It now says what its press will
actually add, in a ring, and how many are left for the boxes; the two
choices stand as two buttons with their own words and their counts for
this car; and the rule is sharper — a real unit, not `int`, a scaling, and
no enumerated states — so a brake switch reading Inactive/Active is a
state and not a quantity: 459 → 193 addresses on the X250, the PCM's 81 →
39. Tested on the rule and on the chooser.

**The instrument panel.** The faint grid is gone; the dark green screen
gave way, on the owner's question and this side's recommendation, to the
sheet's own pale surface with white dials in the plate's ink and the
accent for the needle — a panel that belongs to the window, not a spot on
it. Each dial has a needle now, resting at zero while nothing is read; the
speedometer carries the odometer in its window — the highest total the
mileage read found, or the total a run reads — and the tachometer what the
gearbox says. The captions under the dials are switches, and the two
parameters read themselves: once the survey names them and the adapter is
there, the run starts without a click and the panel shows, once per
survey; a click on a caption during a run stops it and starts it again
with the set as it now is (`ADR-0022`, amendment of 2026-09-19). «Tile» is
«Table» on the row marks, at the owner's word.

**The forms of the controls (`ADR-0038`).** The owner's sketch of four
forms became three classes: a key that stands in a bezel and sinks only
while pressed, a latch that stands proud released and sits sunk with its
lamp lit engaged, a lens — a raised rim round a sunk face — for every
indicator. The state is the markup's own (`aria-pressed`, `aria-expanded`,
the badge's class), so no markup moved. The first cut drew the bezel as a
halo round the old capsule and the owner saw it for what it was; the
second draws the bezel as geometry, the key under the word. The service
switch keeps its amber and its red; the bench badge its red. His verdict
at the screen: «все ідеально»; the one correction after it — the live
values' columns jumped as the numbers grew — is a fixed table; and a
button whose word changes with its state («Show» / «Put away», «Show all» /
«Only informative», the report's) keeps the width of its widest word, the
word changing in place.

All of it is the interface and the bench: `IMPLEMENTED`, `FIXTURE_TESTED`
where the bench is in the test, and nothing of it has met a car.

### The night: step 2 begins with the self test

The owner's question at the end of the day — «ми ж робимо не тільки для
X250?» — was answered from the library before anything was built: 491
modules across 22 programmes declare routine `0x0202`, 391 carry its
screens; 42 of SDD's 45 platform documents have a gateway, and the gateways
are three problems, not one — `ROUTINE_CONTROL` in 32 documents, whose
routine number is in no data file and needs a capture for evidence;
`NETWORK_ADDRESSED` in 8 (L319, L320, L322), a read-only route through
enhanced addressing; `NGI_NETWORK_ADDRESSED` in 7 (2016+), to be read
before any claim. The order he approved: the self tests first, the
`NETWORK_ADDRESSED` route as its own ADR beside them, the rest when they
have evidence.

The amendment to `ADR-0036` came first, as decision 10 asks, then the
code. What runs: `0x0202` and no other routine, on a module whose index
declares it without a security level and whose screen the ODST pack gives
this car, with its time and timeout; the extended session opened with the
start and held with a keep-alive on every step, the request for results
once the data's time has run, the way back with whichever step ends the
run; the result as the bytes the module wrote, said to be undescribed by
this library. The guard's rules that forbade `RoutineControl` became rules
that require one constructor, one intent, one routine in a closed type
and a count of two intents. The bench's `SYNTHMOD` gained the test's
screen in the synthetic ODST (three goldens moved), answers the routine
in the extended session and refuses it in the default one, and the
whole-stack test runs the test end to end and finds its record; the
run-time guard's list of services seen on the bus gained `0x31` and
`0x3E` and nothing else. In the interface: one key under a runnable test,
one question with SDD's own instructions, the run stepped every second,
the outcome in every state, and "Self tests run" in the readable report.
His question at the screen — «і про що самотест говорить нам?» — had its
answer in SDD's own screens: the test makes the module run its monitors
now and log what it finds. So once a run has ended the module's codes are
read again, as after a clear, and the codes that were not there before
are listed as what the test found, both reads in the record and taken by
the intake as reads. `IMPLEMENTED`, `FIXTURE_TESTED`; nothing has met a
car; 1.2.1 on his word.

### The night, later: the MOST modules by their own address (`ADR-0039`)

The debt the owner put next in line — «на черзі борг із недосяжної
шини мост» — was read again from the 45 platform documents before a
line was written, and the eight `NETWORK_ADDRESSED` documents turned
out to be two kinds. The MY10 documents of the L319, L320 and L322
declare `SUB_MOST` with `CAN_MS`'s own parameters — 125 kbit/s, 11-bit,
normal addressing — behind `ACM_SYSTEM_A` by network address, and give
its modules ordinary identifiers in the main bus's space: `AAM` 0x7A4,
`APIM` 0x7D0, `DABM`, `DACMC`, `FEM`, `REM`, `SRM`, `TEL`, `TVM`, and the
L322's `CDP`; twenty-eight rows. The five older documents (L319 MY05,
L320 MY06, L322 MY04.5–07) address the same ring with a 29-bit
`enhanced` layout — prefix `0x6F`, masks 3 and 3, network addresses
`0x600` and `0x500` — whose composition is in no data this product
holds. From MY12 the L319 and L320 switch the ring to `ROUTINE_CONTROL`
behind the `FCDIM`, like the X250 and everything after it.

`ADR-0039` does four things and no more: the platform adapter records
every sub-network's gateway on its modules as SDD states it (`sdd_gateway`:
main net, sub net, gateway, access method, the `enhanced` numbers
verbatim); a seventh built-in manifest binds `SUB_MOST` to pins 3/11 at
125 kbit/s and `ms-can` for L319 MY10–11, L320 MY10–11 and L322 MY10–12
as an `ADR-0015` hypothesis, confirmed per vehicle by the first answered
read; the older layout stays out and says so; and the survey and the
map say, from the record, which gateway fronts a module and why it
waits — by address and unverified, by a routine this build does not
send, on NGI not read yet, or on a layout the data does not compose —
falling back to the bus's name on a library issued before this. The
read path is untouched: such a module is read on `ms-can` exactly as a
medium-speed module is. On the bench the synthetic platform gained a
sub-network of the same kind behind `SYNTHMOD` and a module `TVMOD` on
it, bound by a test-side manifest of the same form; the session tests
survey it as a hypothesis with the gateway named and the whole-stack
test reads its codes end to end. `IMPLEMENTED`, `FIXTURE_TESTED`; the
three real bindings are `UNVERIFIED` until an L319, L320 or L322 of
MY10 answers. Not built: any routine to a gateway, the `enhanced`
layout, NGI; the X250's ring still waits for a capture of a genuine SDD
session, or the owner's decision on SDD's program binaries.

Then the owner surveyed an L322 and nothing had moved («L322 нічого з
недосяжного не стало доступним»), and he was right twice. The car was
of the DS2 era — the K-line lane on his map says so — whose ring
decision 3 leaves out. And the L322 of 2010 had not moved either:
surveyed on his library it had the route and no identifiers, because
the MY10 documents give a MOST module only `phys` 0x7A4 and no
`can_tx`/`can_rx`, and identifiers were derived from a physical address
only on the 29-bit `normal_fixed` buses of `ADR-0017`. Measured over
the 45 documents: 1,528 of 1,528 declared pairs answer eight above the
request, and exactly 31 rows — the MOST rows of the three MY10
documents — carry a physical address in the 11-bit range. Decision 6
derives them on the exporter's request, `Unverified`, citing the
measured convention beside the module's own address; the synthetic
`TVPHYS` proves it in the platform golden, and the synthetic survey
keeps its declared `TVMOD`, because a synthetic record may not cite
research evidence. His second remark — that the names under the map's
nodes jump in height and the state with them — is a fixed two-line name
box. The library is re-exported and re-issued from this: 517,927 records
(517,595 before — the gateway claims and the 31 derived rows), nothing
rejected, the owner's copy `4994-9DFB` valid to 2027-09-19 at
`Desktop\prowlone-library-Oleg-4994-9DFB`; surveyed on it, an L322 of
2010 has 33 modules reachable and 10 on the hypothesised MOST route, an
L319 or L320 of 2010 28 and 9, and the X250 exactly what it had. The
first export, from a copy of the payload whose file names are garbled,
gave 166,840 records; the roots that work are in the owner's guide,
section 11.

### What this day did not touch
No operation has met a car. Stage 2 is what `ADR-0036` describes; the clear's
confirmation gained the precondition line and nothing else. The 47-second
library load is unchanged.

### The evening: step 1 accepted at the screen

The walk-through that 2026-09-18 ended without: the owner went through the
service mode and the clear of a module's codes in the running window and
accepted the flow — «ми виправили всі мої зауваження, все тепер логічно».
His remarks of the evening before were the interface's, not the
operation's, and the two days of rework answered them. Then, on his word,
the one thing the built note had left for a later commit: **the
collective clear** — under the list of what the car answered, one
question that names every module with codes and its count, then each
module asked in turn, each answer its own `dtc_clears` record, the list
following the read made after each clear, and what the sequence came to
said under it (`ADR-0036`, amendment of 2026-09-19). Tested in the
interface over two modules, and on the bench in the whole-stack test,
which now clears two modules in turn — `SYNTHMOD` over CAN and `DS2MOD`
over the K-line, DS2 `0x05` down the serial line, the memory read again
empty, no session in the record — and finds two records. That put the
K-line clear on the bench end to end, which the built note of 2026-09-18
had left at the crate level; KWP2000's clear stays there, the fixture
having no KWP2000 module. Step 1 is on the bench end to end, as decision
1 of the record asks before the next step begins; no operation has met
a car: `IMPLEMENTED`, `FIXTURE_TESTED`, and nothing above it.


## 2026-09-18 — the rework day: the interface the owner can use, and the library read once

The morning began where `ADR-0036` left off: the owner's own list, at the
screen, in the order he found things. What follows is that list and what
each item turned out to be.

### What was underneath

**The bench had been reporting fault codes all along.** The owner went
through eight scenarios and saw none. Measured on his library through the
real read path: every non-zero scenario gives codes — 16 to 21 modules with
codes, 22 to 31 codes, no read failing. The check asks every reachable
module for its confirmed codes and kept each answer inside whichever module
was clicked afterwards, so a check that found two dozen looked exactly like
a check that found none. The map now has a list under it: how many codes in
how many modules, each module and its codes in the reader's own language,
and a plain count of what answered clean and what did not answer at all.

**The library was read once per module, not once per question.** The
knowledge store had no index: every query walked all 517,595 records. The
first fix, an index by module and by diagnostic implementation, changed
almost nothing, and the measurement said so honestly. The cost was not
finding the records but asking for all of them: `DiagnosticEnvironmentResolver::resolve`
requested the whole store and filtered it in Rust, and a survey resolves two
or three capabilities per module. It now names to the store the three things
`record_is_related` can match on — the module, the implementation, and the
entity — so the index has something to work with, and the filter still
decides. One query naming a module went from a share of a second to 5 ms.

| step, release build, the owner's library | before | after |
| --- | --- | --- |
| reading the library | 49 s | 47 s |
| surveying 37 modules | 55 s | 6.3 s |
| building the bench, first time | 65 s | 8.3 s |
| building the bench, same vehicle again | 65 s | instant |
| building the bench, another scenario | 83 s | 6.5 s |

The index has to be built as the library loads, and a first version that
allocated a key for every one of half a million records added forty seconds
to the load; written to allocate only for a new name, the load is unchanged.

**The bench was rebuilt on every connection**, over a vehicle the survey had
already built, which is what the owner watched take minutes. It is now built
when what it is built from changes — another vehicle, another scenario, a
new session — and not otherwise. And a bench connection while the survey is
running no longer waits for the session the survey holds, which used to hold
the adapter service with it and freeze the connection card: it is refused at
once with its reason (`SessionBusy`), and the interface does not offer the
button while a survey runs.

No ADR was written for any of this: no boundary moved, the architecture
guard is unchanged and passes, and what the application answers is the same.
The knowledge crate gained an index and a query filter; the contract gained
one error code.

### What the owner named at the screen

- **the bench badge had no colour** — it had been given one when the red
  bands were withdrawn, and three later rules for the plate's capsules,
  carrying the same weight and standing lower in the sheet, had painted over
  it ever since. It is red now, written at the foot of the sheet;
- **the connection said nothing while it worked** — the card fell through to
  its empty state and offered a button reading "detect adapter" for as long
  as a build took. It now names what is being connected and counts the
  seconds, as the library load and the survey already did;
- **the header moved when the language changed** — measured at the owner's
  1500-point window, the left edge of the row shifted 205 points between
  English and Russian, 141 of them from one badge that carried a whole
  sentence. The badges now name the thing and let the dot carry the state,
  every capsule reserves the width of its longest language, and the language
  switch stands outside the group that wraps. Measured after: identical
  geometry in all three languages at every width tried, 1500 down to 860. A
  test counts the labels against the reserved width so a future translation
  cannot quietly start the movement again;
- **"Identifier" named the address, not the thing at it** — the operation now
  says what it brings back, "one value the module holds", before the list is
  opened;
- **the long reads never left the screen** — the passports and the mileage
  are shown when the read arrives and go away on one button, the same rule
  for both;
- **the self tests and what a module accepts** are spoilers now, in the shape
  of the exchange above them;
- **one face, four weights** — a serif on one circular mark was the only
  other typeface in the sheet, and seventeen distinct weights had grown up in
  it. The scale is 400, 500, 600, 700, and emphasis is size;
- **the network actions** have the width of the panel to themselves, with the
  option that modifies one of them under them rather than in front of them,
  and the repeated verb is gone from three buttons of four.

### What this day did not touch

No operation has met a car; stage 2 step 1 is what `ADR-0036` describes and
nothing was added to it. The collective clear is still unbuilt. The library
load is still 47 seconds and is a different problem — parsing 12,151
manifests — left alone.

## 2026-09-17 — the live view has its face; stage 1 is built and waits for a car

What was built, in the order the owner asked for it — all in the interface
but for the bench and the decoder's formatting:

- **The table is the one list.** Tiles and the chart are marks on its rows —
  a plate like the language switch, each mark its own lens — with «mark all
  for the chart» and «clear marks». Rows that read zero and never moved are
  hidden behind one button that says the opposite of the current state, with
  a count of what is hidden. «Seen» became «Min … max».
- **One chart for the run.** Every marked parameter on the same axis of time,
  each scaled to its own span, no legend: the table row carries the colour.
- **Limits are the operator's.** SDD records no normal or display range for
  any parameter — checked across the library — so a tile colours itself only
  against warning and alarm limits the person sets, kept on the machine; one
  starter suggestion, the battery's 11.5…15 V, is marked as ours. The
  application states no threshold of its own.
- **The instrument panel.** On one button beside «show all», remembered on
  the machine: the speedometer to 260 km/h, the tachometer to 7 000 rpm,
  whole numbers in the face, a pointer and a progress arc on the rim, the
  person's alarm and warning limits as red and amber arcs; between them what
  crossed a limit, alarms first, or the key readings — coolant, supply
  voltage, oil, intake air, fuel pressure, boost; below, the outside
  temperature and the odometer when the run reads them. A dial reads the
  quantity itself (`PCM 0xDA48` engine speed, `PCM 0xDA02` vehicle speed),
  not a timeout log that mentions it.
- **Units as symbols.** The library's 29 SDD unit codes — `int` on 65 % of
  the 15,281 parameter records, then `V`, `pct`, `km`, `degC`, … — become
  symbols in the interface language; `int` is SDD's «no unit» and shows
  nothing; a code the table does not know is shown as it is. The CSV keeps
  the codes.
- **Decimals of the step.** A reading is written with the decimals its
  converter's step calls for, three at most, and keeps them on a whole
  number; the run's smallest and largest take the same.
- **The bench writes readings, not bytes.** The 136.8 V the owner saw was
  `PCM 0x1265`, a 10-bit channel at 5/1024 V a count in a 16-bit field, filled
  by the bench with 0x6D72 — 28 018 counts where a real converter never
  exceeds 1 023. Every parameter the catalogue places now gets a number a
  standing car with the engine running could show, through its own converter,
  wandering over 64 requests; the battery table's 0x402A is 132 counts,
  12.6 V, where 202 read 16.1 V (`ADR-0020`, amendment of 2026-09-17).
- **A failed bench call is the bench's failure**, in the interface language,
  not USB advice: the development window restarting under the owner's click
  had shown «Detect adapter» again.

Where stage 1 stands, in the owner's words: «з нашого боку закрита умовна
теорія. зараз чекаємо підтвердження практикою». Every function declared for
the stage is built; the capability matrix holds no row open inside it. What
closes the stage is not ours to build: the first tester's report (M6) with
the first `VEHICLE_CONFIRMED` records of the multi-module path, a tester's
read of one quantity through a linear and a map identifier for the
map-converter scale, and F14's second slice on the adapter and an early
Range Rover. Stage 2's desk work (`ADR-0035`) remains preparation, not
authorisation.

Recorded the same day for whoever works in the running development window:
a saved Rust file rebuilds and restarts the window under the person testing
it, and a click during the swap fails; interface files reload in place.

## 2026-09-09 — the product is named ProwlOne

The owner chose the name and drew the mark. Nothing of Jaguar Land Rover's
is in either: the name is our own, the icon is a spotted big cat lying on a
generic boxy off-roader with a green pulse beside it, drawn for us. The old
name put a manufacturer's marks in the product's own identity, which is
exactly what a public launch cannot carry (`ADR-0021`).

What the name reaches: the product and window title, the bundle identifier
(`com.prowlone.desktop`), the shell crate and therefore the binary inside
the macOS bundle (`prowlone-shell`), the installer and disk-image names, the
saved report file names, the issuer written into new library stamps, the
signing description, the CI artifact names, and the icon set for Windows and
macOS. The interface's title line now reads ProwlOne with
"Multi-platform vehicle diagnostics" under it, translated; the marks are
named in prose, where the README's disclaimer already stands.

What the name deliberately does not reach, because it is data and not
branding: the session-report schema id `jlr-scanner.session-report`, which
the copies already in testers' hands write and the intake checks; the
recorded source ids of evidence such as
`jlr-scanner-mongoose-jlr-route-bindings`; the crates named after what they
hold (`jlr-profiles`, `mongoose-jlr`); and the dated history in these
documents, which names files that really were called that. Library copies
issued under the former name stay valid: a stamp is verified against the
issuer written inside its own signed file, and the check was run against the
owner's own copy after the rename.

## 2026-09-09 — the bench: a virtual vehicle behind a stand-in adapter

Decided in the morning (`ADR-0020`), built the same day, with the owner's
words as the brief: a stand for testing and for showing the diagnostic
programme, data that is illustrative and never evidence, a file that can
never leave, and a screen that cannot be mistaken for a car.

What exists:

- **`transport_api::BenchBus`** — frames in, frames out, per route; the
  protocol-neutral contract a bench vehicle implements. `EmptyBench`
  answers nothing.
- **`mongoose_jlr::bench::BenchTransport`** — a `ByteTransport` that
  answers the device code with the firmware's own records: board-info from
  the bootloader until `cJumpToFirmware`, resources 5 and 21 with their
  pins and the listen-only flag, close, and the application's outbound
  record answered with inbound frames from the bus. It knows no vehicle.
  Four tests, one of them a multi-frame UDS read through the real stack.
- **`bench-vehicle`** — the vehicle, built from the loaded library and the
  session's context: one responder per module the survey can reach, on its
  bus and identifiers, answering ReadDataByIdentifier for the identifiers
  the library marks readable (with the catalogue's widths), the VIN,
  ReadDTCInformation with fault codes the library describes, and J1979
  calibration identification; ISO-TP with flow control. Five tests on the
  synthetic SYNTHA library.
- **The shell** — `connect_bench` connects it with no port and no
  discovery; the vehicle on the bench follows every survey; capture, module
  read and calibration read mark what came from it (`Synthetic` fixture
  named `bench-…`, `route_validation: SYNTHETIC`, execution source
  `BENCH_SYNTHETIC`); the session bundle carries `session_mode`; a session
  holding records of one kind refuses the adapter of the other kind
  (`SESSION_MODE_MISMATCH`, the connection kept); `save_text_file` refuses
  a bench session outright. `report-intake` refuses a bench bundle. The
  shell test `bench_e2e` drives all of it on Linux.
- **The interface** — one button, «Connect the bench (virtual vehicle)»,
  beside «Detect adapter»; while connected, the ground of the whole
  application is the owner's colour B (a warm Namib Orange tint, `#f6e3d3`)
  with a `#c8763a` band «BENCH · virtual vehicle · synthetic data» in the
  header and at the foot; the adapter panel names the bench; every save
  button is disabled with «Bench: nothing is saved»; the report step shows
  the bundle on screen instead of a file; the last step of the rail reads
  «Review the report on screen». Switching kind while records exist asks
  for a new session first. Four interface tests; 45 in all.

State: `IMPLEMENTED / FIXTURE_TESTED`. The bench proves the software, never
a car: nothing from it can become `VEHICLE_CONFIRMED`, by the project's
own rule and by three layers of refusal. Handed out as build 0.9.2 the same
day (commit 89a3725, hashes in the status line above); CI ran the shell's
end-to-end bench test under Windows, but no person has yet opened the
Windows or macOS build.

## 2026-09-05 — towards a working build for testers

The owner redirected the effort: the community gets a working product first,
explanations second, and an unsigned build is acceptable for testers who
run SDD of their own anyway. Recorded in `CLAUDE.md` and `ROADMAP.md`
("Interim runtime", revised).

What changed in the application, so that it works outside the browser:

- **Saving goes through the shell.** Session, capture, calibration and
  module-read reports are saved with a native "Save as" dialog opened by the
  shell (`save_text_file`), which writes the file itself and returns the
  path; a WebView2 download link was never verified and is no longer relied
  on. The browser preview keeps the download.
- **The library folder is chosen, not typed.** "Choose folder…" opens the
  native folder dialog (`pick_directory`); the text field remains.
- **Window** opens at 1280×860, the size the cockpit is drawn for.
- **CI would have failed** on the shell's test-only execution sources
  (`-D warnings` on unused imports outside `cfg(test)`); gated.

State: `IMPLEMENTED / FIXTURE_TESTED`. The shell with the dialog plugin
builds, lints as CI does and passes its tests under Linux in Docker; the
frontend passes 25 tests. The dialogs have not been opened on Windows: the
Windows build of this branch does not exist until the branch is pushed and
CI runs. The hand-out for testers is `TESTER_GUIDE.md` (English) and
`TESTER_GUIDE.uk.md` (Ukrainian, the one to send).

**The medium-speed buses, hypothesised.** The owner relayed a community
statement (`research/sdd/COMMUNITY_NOTES.md`): `BO_MSCAN` and `CO_MSCAN`
are two physical buses joined by the gateway, which relays the tester's
requests from J1962 pins 3/11 to the BO or CO branch. It is the sentence
ADR-0015 lacked; recorded as `UnverifiedResearch` in the built-in hypothesis
manifest (addendum to ADR-0015), it binds both buses to route `ms-can` at
125 kbit/s, `Unverified`. Fleet after the change, same 45 programme-years:
1,705 module rows, 688 reachable on documented routes (unchanged), **716 on
a hypothesised route** (every 2014-and-later high- and medium-speed bus),
287 without identifiers (unchanged), and **14 on unbound buses** — only the
gatewayed sub-networks `NGI`, `SUB_MOST` and `SUB_CAN1` remain. The
statement's provenance is being asked for; a first answered read on such a
car confirms or refutes it per vehicle.

**The tester address, re-checked.** Prompted by a published Discovery 3
reverse-engineering series, SDD's per-module protocol configuration
(`VERONA` blocks, 2,229 of them) was examined for a tester source address:
there is none; the 29-bit files' `srcId` is the module address plus eight
in all 152 cases. ADR-0017's `0xF1` hypothesis stands (addendum), with the
"+8" reading recorded as the one alternative to try on silence. IIDTool
and the series are placed in `research/sdd/COMMUNITY_NOTES.md`.

**A Mac build, 2026-09-05.** Asked by the owner. The macOS CI job no longer
only checks compilation: it builds an unsigned, un-notarised universal disk
image (`jlr-scanner-macos-unsigned-alpha-<sha>`, Apple silicon and Intel).
The tester guides say how the first launch is allowed ("Open Anyway", or
removing the quarantine mark). Adapter discovery on macOS goes through the
serial crate's USB enumeration, not the Windows registry path, and is
`IMPLEMENTED` only: nobody has run the application on a Mac, and no clone
adapter has been seen on one. First image: run 33957488920 on `27b8900`,
all jobs green, `JLR Scanner_0.9.0_universal.dmg`, 6.7 MB, SHA-256
`5b847b18933e3fdaebd00055b5e037230352b5aa9429252773336bf184fcf7c0`, in `Downloads/jlr-scanner-macos-27b8900/`.

**Library copies are stamped, signed and dated (owner's decisions,
2026-09-05 and 2026-09-06; ADR-0019).** Each copy handed to a tester is
made by `stamp_library` (`crates/diagnostic-session/examples/
stamp_library.rs`): `[issued CODE]` goes into every manifest's source
notes, the stamped bundles are written afresh, and `issued_to.json`
records the name, the issue date, the last valid day (thirty days on by
default), the code, each bundle's SHA-256, and the owner's Ed25519
signature over all of that. The application loads a folder **only** under
a stamp signed by a key in its trusted list, matching every bundle and not
past its date; otherwise the built-in data stays, the state is `Failed`,
and the panel says why in the tester's language — expired, unsigned, not
the owner's signature, data changed, stamp removed, no stamp — and to ask
for a new copy. A week before the date the panel asks for a renewal. The
owner's private key is `C:\Users\<you>\.jlr-scanner\library-issuer.key`
(made 2026-09-06, never in the repository; public key id `382146ce` in
`TRUSTED_ISSUER_KEYS`). Tools and tests keep the reporting loader, which
refuses nothing. Setting the clock back is not defended against: the aim
is traceable, stale copies, not an unbreakable lock. The owner's own
working copy is stamped for a year the same way. *Built as `8587697` — the first build of the public
repository and the first that carries both this check and the localized
capture verdict (run 34023004882, all four jobs green, on free public
minutes): macOS `JLR Scanner_0.9.0_universal.dmg`, 8.1 MB, SHA-256
`4f219a569cd8bf621296a56cb42cf3801b042bbc2fe0bec7f489fb4a4358d520`;
Windows `JLR Scanner_0.9.0_x64-setup.exe`, 2.5 MB, SHA-256
`a3e2a4a29d30fca7093befb28b6084a1aab955d92293305c4c33cd7cf3748056`; both
in `Downloads/jlr-scanner-build-8587697/`. This build loads only a signed,
dated library copy.*

**The owner's pictures of the models (2026-09-06).** Twenty-eight pictures,
one per model, drawn in one style, trimmed and stored as WebP under
`apps/scanner/frontend/public/vehicles/` (1.7 MB in all). The rail shows
the picture of the described car by SDD programme, refined by model year
where the model changed face (X250 from 2012, X260 from 2021, X351 from
2016, L319 Discovery 4 from 2010) and by body where the model came as more
than one (X150 and X152 coupe or convertible, X260 Sportbrake). Covered:
S-Type, XF (both), XJ (X350, X358, X351), XK, F-Type, Defender L316 and
L663, Range Rover L322, L405, L460, Range Rover Sport L320, L494, L461,
Evoque L538 and L551, Velar L560, Discovery 3, 4 and 5; and, from the
owner's second batch the same day, Discovery Sport (L550), Freelander 2
(L359), X-Type (X400; the X404 estate wears the saloon's picture), XK8
(X100), XE (X760) and F-Pace (X761): 34 files, 2.2 MB. Only the XK8
convertible (X103) still draws the rail's mark. Verified in the browser
preview: X250 shows the 2008 face at model year 2009 and the 2012 face at
2013. *Built as
`189d9ec` (run 34024659188, all four jobs green): macOS
`JLR Scanner_0.9.0_universal.dmg`, 11.6 MB, SHA-256
`4ff12927c52fde566979865d344f079196539ea0548041c89ef38ac0c76910dd`;
Windows `JLR Scanner_0.9.0_x64-setup.exe`, 4.3 MB, SHA-256
`a04065287f7decdf81291e61670fb19153908881f79339fcdebaa5f30c867c10`; both
in `Downloads/jlr-scanner-build-189d9ec/`. The installers grew by the
pictures.* *Then `417d9d1` with all 34 (run 34025743774, all four jobs
green): macOS dmg 12.4 MB, SHA-256
`a43bd0a3acc7d04ce22e2131abfe60ef908b78b32f2a326eca9dc259ae3b8eb3`;
Windows setup 4.7 MB, SHA-256
`cc361d4482678593cfca82921e4d77d1ab5d37a57f8a178eb91f0b42e53ba6bc`; in
`Downloads/jlr-scanner-build-417d9d1/`.* **Owner's check of `417d9d1` on his Windows PC, same evening:** his own
XF's VIN decoded to the right model and the rail drew the X250 picture;
capture on the bus listened and stayed silent with no car, as it should;
the library panel accepted his signed copy and named its 365 days. The
signed-issue path (ADR-0019), the model pictures and the localized verdict
are therefore `HARDWARE_CONFIRMED` in the product on Windows; the Mac
check of the same build is still his to do.

```bash
# a signed copy for one tester, valid 30 days (Docker; library and key mounted)
docker run --rm -v "C:/Users/<you>/Desktop/jlr-scanner:/w" -w /w -v jlr-cargo-registry:/usr/local/cargo/registry -v "C:/Users/<you>/Downloads:/downloads" -v "C:/Users/<you>/.jlr-scanner:/issuer" rust:1.98-slim sh -c 'cargo run --release -p diagnostic-session --example stamp_library -- /downloads/prowlone-library "/downloads/prowlone-issued/Ім_я" "Ім'"'"'я Прізвище" 30'
```

```bash
# check a folder exactly as the application will
docker run --rm -v "C:/Users/<you>/Desktop/jlr-scanner:/w" -w /w -v jlr-cargo-registry:/usr/local/cargo/registry -v "C:/Users/<you>/Downloads:/downloads" rust:1.98-slim sh -c 'cargo run --release -p diagnostic-session --example stamp_library -- --check "/downloads/prowlone-issued/Ім_я"'
```

`scripts/stamp-library.ps1 -IssuedTo "Ім'я Прізвище" [-Days 30]` wraps the
first command and zips the result. The owner's own hand-book, in Ukrainian,
covers the key, issuing, renewals, reports and builds; since 2026-10-12 it
is kept outside the repository.

What happens next, in order:

1. Push `f8/mongoose-alpha-candidate`; CI builds the unsigned installer
   (`jlr-scanner-windows-unsigned-alpha-<sha>`). *Done 2026-09-05 on the
   owner's word: run 33949327482 on `b0fb46a`, all four jobs green
   (frontend, Rust on Windows, installer, macOS check). Artifact
   `jlr-scanner-windows-unsigned-alpha-b0fb46a…`, expires 2026-09-19;
   downloaded to `C:/Users/<you>/Downloads/jlr-scanner-installer-b0fb46a/`
   as `JLR Scanner_0.9.0_x64-setup.exe`, 2.3 MB, SHA-256
   `901f6341409ac18b147aa6f2a514eea056fa4a6494eabf4166ee906175ae4280`. Unsigned, so Windows will prompt as `TESTER_GUIDE.md`
   describes. Later builds the same day: `cb21a7a` (no console window,
   run 33955685712) and `9a6b08f` (step-driven layout, "New session", the
   calibration panel explained; run 33956980507, all jobs green;
   `Downloads/jlr-scanner-installer-9a6b08f/`, SHA-256
   `355a59878c8f5005ee669126b82dfb95412e7e9168298e37dae9c8ac1847e067`).
   The owner's verdict on 9a6b08f the same day: the structure ("the
   philosophy") is right, but the look is not yet something to give to
   testers; his detailed remarks follow after his own test. Until they are
   in and acted on, no build goes to a tester. The remarks came the same
   afternoon and were worked through live on the dev server, remark by
   remark (F11 slice 13); his verdict at the end: "splendid for a test
   version". Built as `8cfd571` (run 33965860856, all four jobs green) with
   the gateway explanation and the library stamp: Windows
   `JLR Scanner_0.9.0_x64-setup.exe`, 2.3 MB, SHA-256
   `fd7c541d663f266950149b10b77b7e4840dcb64e10ef02f8fde6de9145b31449`;
   macOS `JLR Scanner_0.9.0_universal.dmg`, 6.7 MB, SHA-256
   `95b6a35c69be40b751e89d3e2f7aeddeee8afbdb72e0ebb74f1d520f267f0cea`;
   both in `Downloads/jlr-scanner-build-8cfd571/`. The owner's second
   round on that build: the ground read blue rather than green — greener
   now; the MOST modules stood in a column while the others lay in rows —
   the sub-network's note had taken the nodes' grid cell, fixed; the rail
   chips differed in size and the state word wandered — every chip is now
   48 px with the state in its own right-aligned column and no hint text;
   the car silhouette is gone, a ring-and-hooks mark after the owner's
   emblem stands where the vehicle image will be. Rebuilt as `adf7eba`
   (run 33967630251, all four jobs green): Windows SHA-256
   `02ef8f1cc0b8644958fc8f62f10e9cf9fea87a14ac21f0c32178dfcf58a4c1a0`,
   macOS SHA-256
   `439b0867e9e8c35cab40976d99e7d496387d607be520af574556614b800f0618`,
   both in `Downloads/jlr-scanner-build-adf7eba/`. These supersede
   8cfd571 as the builds to hand to testers. The owner's verdict on his
   PC the same evening: "simply superb; ideal for now". Still to run:
   the Windows build on the laptop. The macOS image was tried the same
   evening and refused outright — Finder's "cannot be opened", OK only,
   no "Open Anyway": Apple silicon does not start a bundle with no
   signature at all. The macOS job now seals the bundle with an ad-hoc
   signature (identity "-") and builds the disk image from the sealed
   bundle; the tester guides carry the two-command repair for a copy
   already downloaded. A second cause found in the CI log the same night:
   Tauri warns that the bundle identifier `com.jlrscanner.app` ends in
   `.app`, which macOS confuses with the bundle extension — a known way to
   get exactly Finder's terse refusal. The identifier is now
   `com.jlrscanner.desktop` (a fresh install on Windows, not an in-place
   upgrade of the alpha; nothing was stored under the old name). Built as
   `7a38b68` (run 33987521013, all four jobs green; the log shows
   `Identifier=com.jlrscanner.desktop`, `Signature=adhoc`): macOS
   `JLR Scanner_0.9.0_universal.dmg`, 7.6 MB, SHA-256
   `385cf98ba54813f479b4dec126a2ad864223d300bbd2257adf41a80d7e9af342`;
   Windows `JLR Scanner_0.9.0_x64-setup.exe`, 2.3 MB, SHA-256
   `abcdf809556ab5b80fd34a1bd107156180c8058b02a596af73932aa6b867237e`;
   both in `Downloads/jlr-scanner-build-7a38b68/`. The image opened on
   the owner's Mac.*

**First live test, 2026-09-06 — the live CAN path does not work on real
hardware, and the reason is now known.** On the Mac and then on Windows,
every capture and read failed at channel open with device status 1. A
direct byte-level probe of the genuine adapter (`docs/evidence/
F2_MONGOOSE_FIRMWARE_STATE_2026-09-06.md`) showed: the adapter boots in
its **bootloader** (1.1.8; firmware 1.1.16 both visible in board-info);
in the bootloader every working command is "Invalid or Unhandled command
type"; `cJumpToFirmware` (0x0103) moves it to the firmware cleanly; and in
the firmware our `cOpenChannel` is rejected as "Unsupported or Invalid
Resource ID 31". Consequences: F1/F3 `HARDWARE_CONFIRMED` was bootloader
board-info only; F2's channel-open encoding, `STATICALLY_CONFIRMED`, is
contradicted on hardware. Two gaps: the application never leaves the
bootloader, and the firmware's channel-open resource sequence is unknown
to us. Everything without an adapter — library, VIN, survey, UI — is
unaffected. Reads cannot work against a car until both gaps are closed and
validated on this device. The exact sequence is best obtained from a USB
capture of genuine SDD opening a channel on the owner's Windows PC with
this adapter; blind probing is not the way to a trustworthy fix. No build
goes to testers for live reads until then. **Update, same day:** probing
found a hardware-validated listen-only HS-CAN sequence (jump to firmware,
open a CAN resource, `cSetPin(6,14)`, listen — all status 0); the board
refuses pins 3/11 ("only supports CAN on pins 6 and 14"), casting doubt
on ms-can as a route; the canonical resource ids and the read sequence
still want a genuine vendor-library capture, which needs the 2012 driver
loaded (blocked by driver-signature enforcement on this Windows 11). See
the Part 2 evidence. **Update, same evening:** the owner objected that SDD
reaches MS-CAN through this very adapter, and a sweep of every resource id
proved him right — resource 21 (CAN2) takes pins 3/11 and refuses 6/14,
resource 5 (CAN1) the reverse; `ms-can` listen-only runs end to end, and
the application's own `cOutboundData` record is accepted (status `0x100`
on a bench where nothing can acknowledge it). Part 3 of the evidence holds
the resource map. **ADR-0018 is implemented** in `crates/mongoose-jlr`:
the transport reads board-info at the first route open, sends
`cJumpToFirmware` when the bootloader answers, opens the route's resource
word and demands it back as the token, and puts the firmware's own words
into a refusal. The workspace passes in Docker, with the transport-fake
tests scripting the board-info exchange and the jump. Validation: the
command sequence is `HARDWARE_CONFIRMED` on the bench by the probe, the
Rust encoding `FIXTURE_TESTED` against the same bytes; what a car does
with it — frames in non-listen mode without a filter, the meaning of
`0x100` — is `VEHICLE_CONFIRMED` territory, still empty. The
vendor-library capture, and the driver-signature change it needed, are no
longer required. *Built as `5d9840e` (run 34017617970, all four jobs
green; the shell compiles against the new crate): macOS
`JLR Scanner_0.9.0_universal.dmg`, 7.9 MB, SHA-256
`3e3d8c055d5f1e5d903e4f05a3471a2e36a73aaba7d18c9d868b88199a828591`;
Windows `JLR Scanner_0.9.0_x64-setup.exe`, 2.4 MB, SHA-256
`aa5ca6d8773d508626d0a6f04444f0e7b10ca7ed926c1ddc7da847799c6ea248`;
both in `Downloads/jlr-scanner-build-5d9840e/`. **Bench check passed the
same evening on the owner's Windows PC:** with the adapter and no car,
capture on HS-CAN (pins 6/14, 500 kbit/s, 5.0 s) and on MS-CAN (pins
3/11, 125 kbit/s, 5.2 s) each finished "Silent", zero frames, no error —
first with the adapter already in firmware, then again after unplugging
and replugging it, so the jump from the bootloader and its polling ran
inside the application too. The F2 live path is therefore
`HARDWARE_CONFIRMED` in the product itself on Windows (channel open, pins,
listen, close, both buses, the jump); frames from a vehicle remain
`VEHICLE_CONFIRMED` territory, still empty. The same build carries the
owner's third round on the ground colour (leaf green, not blue-grey) and
the tester guide's new bench step. One defect seen in the test: the
capture verdict was English in the Ukrainian interface — it was composed
in the shell; the frontend now composes it in the interface language
from the snapshot's counts. **That fix (`c1a6c33`) has no build yet:**
from 07:05Z on 2026-09-06 GitHub starts no job on this private
repository — "recent account payments have failed or your spending limit
needs to be increased" — the month's Actions minutes went on two days of
pushes, each billing the macOS universal build at ten times its wall
clock. Only the owner can lift this (GitHub → Settings → Billing: raise
the spending limit or fix the payment; or make the repository public,
where standard runners are free). The workflow now skips pushes that
touch only documents and cancels a superseded run, so the next month's
allowance lasts. The `5d9840e` builds remain valid for testing; once
minutes exist, `gh run rerun 34018679986` builds `c1a6c33`.*
2. The owner installs it on the Windows 10 laptop with the MongoosePro JLR
   plugged in — the first time since F3 — and walks `TESTER_GUIDE.md` to the
   end without a car: install prompt, library, adapter. Anything that fails
   there is fixed before a tester sees it. *First result, 2026-09-05: the
   owner installed and ran the `b0fb46a` build on his own Windows machine;
   everything he tried behaved as expected. One defect: a black console
   window opened beside the application, because `main.rs` lacked the
   `windows_subsystem = "windows"` attribute for release builds. Fixed in the
   next commit; the next CI build carries it. His fuller report: started
   without the adapter, plugged the MongoosePro in, the application found it,
   offered the connection, connected and verified the board; vehicle chosen
   by hand and by VIN; library loaded through the folder dialog; every
   module of the survey shown with its explanation; reports saved through
   the save dialog; the step legend praised. No car. The F11 application is
   therefore `HARDWARE_CONFIRMED` on real Windows for the adapter, library,
   dialog and survey paths, not `VEHICLE_CONFIRMED`. His remarks: the
   layout mixes everything at once and lacks a logic — restructured around
   the steps (F11 slice 12); no
   way to start over — a repeated survey redrew the map but the legend
   stayed — fixed by "New session"; the F8 "first supported live profile"
   card made no sense beside a survey of another car — removed, the
   calibration panel now explains itself (F11 slice 11).*
3. The library folder is zipped for named testers (`G4`). *Done
   2026-09-05: `C:/Users/<you>/Downloads/jlr-scanner-library-2026-09-04.zip`,
   4.9 MB (166 MB unpacked), the eight bundles plus a Ukrainian read-me;
   it stays with the owner and goes to each tester by hand.*
4. First cars: the owner's circle, then the community.

## Where things stand at the break of 2026-09-04

Resume from here. Seven commits landed on 2026-09-04, all on
`f8/mongoose-alpha-candidate`:

| Commit | What |
| --- | --- |
| `191bb2e` | M1: vehicle picker from the library, fault-code wording, decoded values |
| `c747882` | M1: one session flow, one session report |
| `8e9ff42` | M1: the vehicle network map as SDD draws it, explained; check all modules; named states |
| `611513d` | M1: VIN decoding from SDD's own tables, module names from SDD's text database, Ukrainian interface |
| `25351d0` | M1: Russian interface, data text following it |
| `898ccc0` | M2: session reports become captured evidence (`report-intake`, ADR-0016) |
| `0dc27be` | M3, first half: derived `normal_fixed` identifiers, 29-bit live reads (ADR-0017) |

**Milestones.** M1 done (`F11_TESTER_APPLICATION.md`). M2 done
(`F13_REPORT_INTAKE.md`), awaiting the first report. M3 first half done;
the medium-speed bindings of the 2014-and-later cars wait on a tester's
evidence. M4 (signing) and M5 (library to testers) deferred by the owner
until real results, the unsigned build running on the owner's own hardware
meanwhile. M6 (tester programme, first live tests) is next and is the first
step that needs the MongoosePro plugged in and a car.

**Open, and why.** The map-converter scale (404 parameters shown as raw
counts; no converter runtime in the payload, paired siblings disagree);
the tester address `0xF1` for normal-fixed buses (a hypothesis until a
module answers); the 29-bit transmit encoding (flag set in both status
words, not hardware-confirmed); the 2014-and-later medium-speed bus
bindings (454 module rows on hypothesised routes, 276 on unbound buses);
K-line for the early Range Rover's body modules (F14); aggregation rules
across many reports (F13, after reports exist); Ukrainian data text (SDD has
none); an "import a report" action inside the application.

**Nothing has met a vehicle.** Every state above is `IMPLEMENTED` and
`FIXTURE_TESTED`; the data-derived parts are `REAL_SOURCE_SURVEYED` against
the exported library; adapter discovery and board identity remain the only
`HARDWARE_CONFIRMED` facts (F3); `VEHICLE_CONFIRMED` is still empty.

**The exported library** lives on the owner's machine at
`C:/Users/<you>/Downloads/prowlone-library` (6,500 manifests, 6,505
sources, 129,437 records, exported 2026-09-04 from the eight roots below).
It is not in the repository (`G4`: named testers only) and loads in about
eight seconds.

**How to reproduce today's numbers.** Rust work runs in Docker on this host
(Smart App Control blocks fresh binaries); the corpus is mounted read-only.

```bash
# workspace lint and tests (207 tests, 55 suites)
docker run --rm -v "C:/Users/<you>/Desktop/jlr-scanner:/w" -w /w -v jlr-cargo-registry:/usr/local/cargo/registry rust:1.98-slim sh -c 'cargo fmt --all; cargo clippy --workspace --exclude prowlone-shell --exclude transport-serial --all-targets; cargo test --workspace --exclude prowlone-shell --exclude transport-serial'
```

```bash
# the Tauri shell under Linux (21 tests)
docker run --rm -v "C:/Users/<you>/Desktop/jlr-scanner:/w" -w /w -v jlr-cargo-registry:/usr/local/cargo/registry -v jlr-apt-cache:/var/cache/apt -e CARGO_TARGET_DIR=/w/target/linux-shell rust:1.98-bookworm sh -c 'apt-get update -qq && apt-get install -y -qq libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev libsoup-3.0-dev libjavascriptcoregtk-4.1-dev libudev-dev pkg-config; cd apps/scanner/src-tauri && cargo test'
```

```bash
# re-export the library from the ten corpus roots (about 100 s)
docker run --rm -v "C:/Users/<you>/Desktop/jlr-scanner:/w" -w /w -v jlr-cargo-registry:/usr/local/cargo/registry -v "C:/Users/<you>/Downloads/prowlone-library:/library" -v "C:/Users/<you>/Downloads/SDD169_XML:/corpus_d" -v "C:/Users/<you>/Downloads/SDD169_PAYLOAD/SDD_XML_PAYLOAD:/corpus_e" rust:1.98-slim sh -c 'cargo run --release -p sdd-ingest --example export_manifests -- /library /corpus_d/CURRENT_JLR_XCL_XML_DATA_XML /corpus_d/CURRENT_JLR_MCP_XML_XML /corpus_d/CURRENT_JLR_VIN_DECODE_XML /corpus_d/COMMON_JLR_SMPACK_XML /corpus_e/COMMON_SDD_DATA_SNAPSHOT_LANG_EN /corpus_e/COMMON_SDD_DATA_DTC_HELP_LANG_EN /corpus_ru/COMMON_SDD_DATA_DTC_HELP_LANG_RU /corpus_e/COMMON_SDD_DATA_ODST_LANG_EN /corpus_e/CURRENT_PAG_UTILS_RUNTIME /corpus_e/CURRENT_PAG_MCP_TEXT_XML'
# — with the Russian packs mounted as well and their roots added: COMMON_SDD_DATA_DTC_HELP_LANG_RU, COMMON_SDD_DATA_ODST_LANG_RU and COMMON_SDD_DATA_SNAPSHOT_LANG_RU (`ADR-0034`); the current roots are in the owner's guide, section 11
```

```bash
# fleet coverage over the 45 programme-years (docs/research/sdd/fleet_programme_years.txt)
docker run --rm -v "C:/Users/<you>/Desktop/jlr-scanner:/w" -w /w -v jlr-cargo-registry:/usr/local/cargo/registry -v "C:/Users/<you>/Downloads/prowlone-library:/library" rust:1.98-slim sh -c 'cargo run --release -p diagnostic-session --example fleet_coverage -- /library $(tr "\n" " " < docs/research/sdd/fleet_programme_years.txt)'
```

The frontend runs natively: `corepack pnpm lint`, `corepack pnpm test`
(22 tests), `corepack pnpm build` in `apps/scanner/frontend`; the browser
demo is `corepack pnpm dev` at `http://localhost:1420/?demo=alpha`. The
catalogue and VIN tools are `cargo run --release -p diagnostic-session
--example catalogue -- <library> [--vin <VIN>...]`; the intake is `cargo run
-p report-intake --example intake -- <report.json> <library dir>`.

**What M6 needs before the first car.** Testers with a two-bus-era car
(X250, X150, X351 MY10–13, L319/L320 MY10 onward, L405 MY13) and a
2014-or-later car; the safety and consent text; a build they can run — the
owner's unsigned build on the owner's hardware, or the signed one once M4 is
taken up; the library folder handed to each named tester (`G4`); and the
MongoosePro JLR plugged in, for the first time since F3.

## M3 derived normal-fixed identifiers

ADR-0017. The platform adapter derives, on request, 29-bit CAN identifiers
for every physically addressed module on a `normal_fixed` bus — the
platform's prefix and address, ISO 15765-2's layout, and the tester address
`0xF1` as a research hypothesis — and the record stays `Unverified` until a
module answers (F13 intake). Two built-in manifests carry the standard and
the hypothesis; the exporter loads them first. The MongoosePro live path
accepts `normal_fixed` and sends 29-bit frames with the device's 29-bit flag
in both status words, not yet hardware-confirmed. Fleet-wide after
re-export: 73 derived records, reachable rows 617 → 688, "no
identifiers" 360 → 287 (the gatewayed sub-network modules remain).
Surveyed after re-export: L319 MY05 27 modules, 19 reachable; L320 MY06 28, 20; L322 MY04.5 10, 2; L322 MY06 33, 10 (ACM on ms-can at 0x18DA80F1/0x18DAF180, the rest gatewayed sub-network or K-line modules); L322 MY07 36, 20. Every one of the 45 programme-years now has at least one reachable module (40 before).

## F13 report intake (milestone M2)

F13's intake is `IMPLEMENTED / FIXTURE_TESTED`; see `docs/F13_REPORT_INTAKE.md`
and ADR-0016. `crates/report-intake` turns one session report and the
library into one `Captured` manifest (`capture-session-<id>.json`) that the
application's loader reads like any other. What a module's answer confirms
is copied from the library so agreement is exact; silence, listen-only
captures and calibration reads are observations that confirm nothing; fault
codes are not knowledge. With ADR-0016 the resolver rates a fact by the best
of its agreeing records and calls a route a hypothesis only while every
trace behind it is research, so one direct observation makes the route
`REACHABLE` and `CAPTURE_VALIDATED`. The tool is a command line for the
programme's maintainer; nothing has met a vehicle.

## F11 tester application (milestone M1)

F11 is `IN_PROGRESS`; see `docs/F11_TESTER_APPLICATION.md`. Done on
2026-09-04, all offline and without the adapter:

- **Vehicle picker.** `KnowledgeLibrary::catalogue()` lists, per programme,
  the SDD breakpoint markers with derived model years and the engines the
  DID catalogue is qualified by; the shell's `get_vehicle_catalogue` feeds
  three lists in the survey panel. On the exported library: all 18
  programmes, 49 markers, 2–7 engines each.
- **Fault-code wording.** `KnowledgeLibrary::describe_dtc` joins a J2012
  code and failure-type byte to SDD's wording, module-scoped first, generic
  otherwise; every live fault-code read carries it.
- **Value decoding.** Converter arithmetic is now exported verbatim into each
  parameter's encoding; `diagnostic_session::decode` applies linear
  converters (engine speed `0xF40C` agrees with SAE J1979) and withholds map
  converters, whose breakpoint values are not consistently in the declared
  unit — shown as raw counts with the reason.

- **One session, one report.** The `Session` panel orders the seven steps
  and marks them from evidence; `SessionReportService` bundles every capture,
  module read and calibration read with the adapter, library and last survey
  into one `jlr-scanner.session-report` document that says of itself that
  bundling confirms nothing.
- **The vehicle network, as SDD draws it, explained.** Buses as lanes with
  their adapter route or the reason there is none, modules as nodes whose
  state is in words with a reason, a legend in sentences, a detail panel with
  the read actions and results, and *Check all modules* — SDD's network
  integrity test, read-only, one fault-code request per module in lane order.
- **Named states.** The 4,438 `quantityState` ranges of 969 converters are
  exported into the encoding descriptors and shown by name beside the value.

- **VIN decoding.** SDD's `VINDecode.xml` — 79 rule blocks, 33 decode
  models, 2,473 lookup rows — is ingested verbatim and applied by
  `diagnostic_session::vin`; the vehicle card decodes a typed VIN and
  pre-selects programme and breakpoint, naming what the tables do not hold.
- **Module names.** SDD's text database names 60 of the 114 ECU families in
  twelve languages; the map and the module panel show the English name.
- **Interface language.** English, Russian or Ukrainian from the header.
  SDD's data text — module names, failure-type wording — follows the Russian
  interface (SDD's text database has Russian) and stays English for the
  Ukrainian one (it has no Ukrainian); fault-code descriptions are English
  only in the payload. Owner decision 2026-09-04.

Still open: the map-converter scale (no converter runtime in the payload's
jars; paired linear siblings disagree), so 404 parameters stay raw counts.

## F10 multi-module read-only diagnostics

F10 is `IN_PROGRESS`. Three slices are `IMPLEMENTED / FIXTURE_TESTED`; see
`docs/F10_MULTI_MODULE_DIAGNOSTICS.md`.

- **Enumeration.** `DiagnosticEnvironmentResolver::enumerate_ecu_families`
  reports which ECU families the knowledge associates with a vehicle, whether
  each has a request and a response identifier, and which bus it sits on. A
  report, not a permission.
- **Family-level plans and route bindings (`ADR-0013`, 2026-09-03).** A plan
  may now omit the diagnostic implementation when the target names only a
  family, which is all SDD ever describes. The platform adapter records bus
  rate, protocol and the two read-only UDS capabilities per module. Which
  adapter route reaches an SDD bus is a documented knowledge manifest,
  `fixtures/knowledge/documented/mongoose_jlr_route_bindings.json`; only
  `CAN_HS` and `CAN_MS` are bound, and every other bus resolves INDETERMINATE
  with the missing route named. `resolve_ecu_family` and
  `readable_identifiers` are the F10 entry points.
- **UDS read execution (`ADR-0012`, 2026-09-03).** `crates/uds-execution`
  prepares and executes `0x22` ReadDataByIdentifier, gated by the module's
  readable-identifier catalogue, and `0x19` ReadDTCInformation by typed status
  mask, against simulator and replay sources only. Negative responses are
  results; NRC `0x78` is waited through; DTCs decode to SAE J2012 codes with
  failure type. `enhanced` addressing is refused. The architecture checker
  guards the crate like `diagnostic-execution`, plus session-control and
  programming constructors.

- **Composition root (`ADR-0014`, 2026-09-03).** `crates/diagnostic-session`
  loads a data library — the built-in documented manifests plus a directory of
  exported F5 manifests or bundles, each ingested atomically and reported by
  name when it fails — and surveys a vehicle into reachable and unreachable
  modules with the resolver's reasons. The shell exposes it as three commands;
  the UI gains a data-library panel and a module table. `KnowledgeStore::ingest`
  is now atomic without cloning. The `sdd-ingest` example `export_manifests`
  exported the real corpus in 30 seconds: 6,316 manifests, 126,706 records,
  none rejected. Surveyed offline: X250 MY2010 → 39 modules, 28 reachable and
  11 gatewayed ones shown with the reason; L405 MY2014 → 52 modules, none
  reachable, each naming its unbound bus; L322 MY2006 → 33 modules, none
  reachable, CAN ones for want of derived `normal_fixed` identifiers and DS2
  ones for want of K-line. The survey exposed that the platform adapter had
  skipped physically addressed modules entirely; they are now recorded
  verbatim (`sdd_physical_address`) and seen, never routed. Distributing the
  exported library is the open owner gate `G4`. Fleet-wide, `fleet_coverage`
  counts 1,705 module rows over all 45 programme documents, 617 reachable on 23
  programmes; 728 wait on bus bindings for the 2014-and-later architectures and
  360 on `normal_fixed` identifier derivation.

- **Listen-only capture (2026-09-03).** `MongooseJlrDevice::capture_route`
  records a route with the listen-only flag for a bounded time; the shell's
  `capture_bus` command summarises it and saves a `captured` replay fixture
  with its provenance; the UI gains a "Bus capture" panel. The verdict states
  what listening proves — traffic present or absent on a pair — and that it
  cannot name which vehicle bus was heard. It is the tester's zero-risk first
  contact, not a bus binding. The search for public evidence on where the
  2014-and-later diagnostic connector attaches found leads but no citable
  source; nothing was recorded as a fact.

- **Route hypotheses and live UDS reads (`ADR-0015`, 2026-09-03).** The
  2014-and-later high-speed buses are bound to `hs-can` as an
  `UnverifiedResearch` hypothesis the survey shows as such; a plan's rate is
  the route's. `MongooseJlrDevice::execute_prepared_uds_read` executes a
  prepared read live — padded single frame, flow control, ResponsePending,
  route closed whatever happens — and the shell's `read_module` command with
  the "Module read" panel drives it and keeps a report. Fleet-wide: 617
  modules reachable, 454 on a hypothesised route, 360 without identifiers,
  274 on unbound buses; 40 of 45 programmes have something to attempt.

Two earlier claims in this file and in the F10 document were wrong and are
corrected there: MDX `ECU_DATA` access parameters were never ingested, and the
early Range Rover is not "unreachable over CAN"; only its body modules are on
K-line. Bus coverage is decided in `ROADMAP.md`: CAN first, K-line as F14.

Workspace: 207 (55 suites) Rust tests, 21 shell tests (run under Linux in Docker; the
shell compiles there), 22 frontend tests; clippy clean, formatted,
architecture boundaries pass. Live vehicle status is unchanged.

## F9 SDD knowledge extraction and ingestion

F9 has ingested the surveyed SDD corpus across six slices, each
`IMPLEMENTED / FIXTURE_TESTED / REAL_SOURCE_INGESTED`. The `sdd-ingest`
crate implements the existing F5 `IngestionAdapter` and depends only on
`knowledge` plus a read-only XML parser; nothing depends on it. ADR-0009
records the decision.

Evidence class and validation state are derived from the registered source
type, so a synthetic fixture cannot be presented as JLR evidence. Ingesting the
extracted SDD `CANLinkMonitorData.xml` produced 161 evidence and 161 knowledge
records: 25 vehicle addressing claims and 136 module aliases. `X250` MY2010
resolves to `Standard11Bit`, independently corroborating the F8 prepared
transaction; the global `7E0` alias resolves as `InsufficientEvidence` for a
specific vehicle, which is the intended fail-closed outcome.

Real data revealed two cases the synthetic fixture did not: prose model-year
markers (`Post MY10`) whose boundary is unstated and therefore left `Unknown`,
and ten reused mnemonics that now surface as `ConflictReport` rather than
overwriting each other. Both are golden-tested.

The DID slice adds a converter catalogue and a formatting-catalogue adapter.
Real ingestion loaded 1,854 converters and produced 15,281 parameter definitions
across 1,385 distinct DIDs, every one carrying an engineering unit, with nothing
rejected. SDD qualification maps onto applicability: module to ECU family, model
to vehicle program, type and subType to powertrain and variant. Model-year
breakpoints such as MY10 are recorded verbatim on their own dimension and leave
model_year unknown, because the published data never states what a breakpoint
spans. Unrecognised qualification, disjunction, and any non-ReadParameter
element stop ingestion rather than being skipped.

The DTC slice parses the 6,168 per-code help documents into 93,521 records over
6,168 fault codes, 119 modules, and 28 vehicle programs, with 897 conflicts in
SDD's own data surfaced rather than resolved, with none rejected: a malformed identifier is
normalised while the raw code stays verbatim in the evidence. ADR-0010 adds EntityKind::DiagnosticTroubleCode for this. The
corpus spans MY94 to MY17, which is why model-year designations are recorded
verbatim and never mapped onto calendar years: 2000+## would have placed 1990s
Jaguars in the 2090s.

The ODST slice is the first to touch material that is not read-only. An
on-demand self test commands an ECU to act, so it is stage-2 material: all 1,153
records from 93 module documents carry DiagnosticSafetyClass::ServiceRoutine and
none is ReadOnly, asserted by both a golden test and the real-source example.
Recording them as known-but-unavailable is what ADR-0009 permits; nothing can
execute them, because the execution surface accepts only typed read-only intent.

ADR-0011 adds opt-in model-year resolution. Supplying a ModelYearTimeline
expresses an SDD marker additionally as a calendar year range while always
retaining the marker verbatim, so the derivation is reversible. Two-digit years
resolve by validation against SDD's closed 1994-2017 window rather than by an
assumed century, which keeps 1990s Jaguars out of the 2090s. Deriving the ranges
exposed a separate defect: because SDD qualification is a conjunction, a
dimension its expression does not test is unconstrained rather than
undetermined, and leaving those Unknown had made every qualified record
unresolvable. Asking for X250, model year 2010, PCM, V6 diesel now returns 8
applicable parameter definitions with names, units and byte layouts.

The platform documents of the corpus became available to the ingestion on
2026-09-02; the provenance record notes that this
assistant predicted the addressing would be in the MDX PROTOCOL sections and was
wrong twice before finding it. The addressing is in the platform documents:
1,418 module addressing claims over 89 modules and 22 vehicle programs from 110
files, none rejected. PLATFORM_X250_201000 declares PCM at 0x7E0/0x7E8 on CAN_HS,
a third independent confirmation of the route F6 and F8 already used.
Programming-session addressing is deliberately not ingested.

Derived knowledge is documented evidence only. Nothing here is vehicle
confirmed, and ingesting a manufacturer document never makes it so. Firmware is
never ingested and programming-session addressing is never recorded. See
`docs/F9_SDD_KNOWLEDGE_INGESTION.md`.

## F8 tester-ready Mongoose alpha candidate

F8 adds the first real desktop diagnostic workflow for exactly one supported
profile: 2010 Jaguar XF/X250 5.0L Supercharged ECM/PCM. The only operation is
the typed read-only Calibration Identification request. The frontend sends no
CAN ID, bytes, service, DID, route, or protocol values; its Tauri intent has no
user payload. Startup, automatic USB discovery, adapter connection, and
board-info do not open CAN or send a diagnostic request.

The product profile supplies an F6 evidence-backed RESOLVED plan to the existing
F7 compiler. `mongoose-jlr` accepts only the resulting
`PreparedDiagnosticTransaction`, validates the confirmed HS-CAN pins 6/14,
500000 bit/s and 11-bit physical `0x7E0` / independently evidenced `0x7E8`, and
keeps active open, outbound frames, flow control, ACK correlation, and close
private. Shared ISO-TP and SAE J1979 decode the response. Arbitrary application
CAN TX API remains NO.

The same application service returns `CX23-14C204-ZAD` through simulator and
replay. A transport fake covers the fixed Mongoose exchange without hardware.
Machine-readable reports are local-only and omit adapter serial/COM, VIN, and
unrelated personal information.

No vehicle was connected and no live CAN channel was opened for acceptance.
The live path is `NOT_YET_EXTERNALLY_VALIDATED`. CI produces an explicitly
unsigned NSIS alpha and checks macOS compilation. Public distribution remains
blocked by the unchanged F3.1 trusted-signing dependency; macOS Mongoose runtime
is not validated. See `docs/F8_MONGOOSE_ALPHA_CANDIDATE.md`.

## F7 offline read-only diagnostic execution

F7 adds the independent `obd-j1979` and `diagnostic-execution` crates.
The architecture audit confirmed that the existing F4 `diagnostics-core` is
UDS-specific, so SAE J1979 remains a separate application protocol rather than
being forced into UDS request/result types. ADR-0007 records the decision.

The execution bridge accepts only a RESOLVED F6 plan and typed
`ReadOnlyDiagnosticIntent::CalibrationIdentification` for an explicit ECU
family and implementation. It rejects INDETERMINATE, CONFLICT, target or
capability mismatch, unsupported protocol/addressing, incomplete routes, zero
bitrate, invalid CAN ID width, and missing observed calibration provenance.

The prepared transaction retains HS-CAN, J1962/C2DB04B pins 6/14, 500000 bit/s,
the explicit physical request `0x7E0`, independently evidenced response
`0x7E8`, functional `0x7DF` metadata, Mode 09 InfoType 04 identity, target
ECM implementation, READ_ONLY safety, and field-level F6 traces. It contains no
request/response arithmetic and exposes no arbitrary payload or transmit API.

The SAE J1979 codec validates SID `0x49`, InfoType `0x04`, the item count,
fixed 16-byte printable-ASCII calibration fields, and trailing NUL padding. The
real F6 environment drives both a synthetic multi-frame simulator golden and a
machine-readable deterministic replay golden through the existing ISO-TP
reassembler. Both return exactly `CX23-14C204-ZAD`; synthetic execution bytes
remain distinct from real environment evidence.

F7 opens no vehicle, Mongoose adapter, live CAN channel, ECU discovery, Mode 22,
DTC workflow, write/control/security operation, frontend, or signing path.
Application CAN TX API remains NO. See
`docs/F7_READ_ONLY_DIAGNOSTIC_EXECUTION.md`.

## F6 diagnostic environment resolution

F6 adds the independent `diagnostic-environment` crate. It consumes an
explicit F5 VehicleContext and DiagnosticTarget and returns typed RESOLVED,
INDETERMINATE, or CONFLICT data. A complete CAN plan represents applicability,
ECU family and implementation, logical and physical routes, an evidence-backed
backend route descriptor, bitrate, protocol, addressing mode, CAN-ID width,
physical request/response IDs, optional functional address, READ_ONLY
capability, optional implementation markers, and field-level provenance.

The resolver depends only on knowledge. It cannot construct UdsRequest, call
diagnostics-core, open Mongoose/CAN, transmit, or execute diagnostics. F4
production behavior is unchanged, frontend is unchanged, and application CAN
TX remains absent.

The existing X250 C2DB04B pins 12/13 wiring source is a mandatory real negative
golden and remains INDETERMINATE. It supplies no inferred bitrate, protocol,
addressing, or Mongoose route.

The real positive X250 Service 09 InfoType 04 golden is accepted through a
field-level evidence join. A minimal normalized public-index snapshot preserves
the OBD Fusion report's 2010 Jaguar XF Supercharged context, VIN
`SAJWA0HE4AMR59890`, observed response `0x7E8`, and calibration ID
`CX23-14C204-ZAD`. The unavailable original forum attachment is not
represented as locally captured evidence.

OEM and standards sources independently establish X250 5.0L ECM applicability,
HS-CAN through J1962/C2DB04B pins 6/14 at 500 kbit/s, ISO 15765-4 11-bit
addressing, functional request `0x7DF`, physical request `0x7E0`, and SAE
J1979 Mode 09 InfoType 04 semantics. The production source descriptor
independently establishes the `mongoose-jlr` `hs-can` backend route. The
golden keeps documented request roles separate from the directly observed
response and never derives one CAN ID from another.

The evidence matrix, locators, fingerprints, acquisition limitation, and join
are recorded in `docs/evidence/F6_EXTERNAL_EVIDENCE_2026-08-31.md`. The
existing X250 pins 12/13 CCP negative, synthetic conflicts, and deterministic
coverage remain intact. No production execution mapping or CAN TX API was
added.

Windows Application Control previously blocked rebuilt unsigned local test
binaries with error 4551; signing remains out of scope. The evidence-bearing F6
commit is validated once locally for the relevant changed crates and by the
checks attached to PR #6, which are the CI source of record. See
`docs/F6_DIAGNOSTIC_ENVIRONMENT_RESOLUTION.md`.

## F5 evidence-first JLR knowledge

F5 implements `SOURCE -> INGESTION -> EVIDENCE -> NORMALIZED KNOWLEDGE ->
APPLICABILITY -> QUERY` in the standalone `knowledge` crate. The source
registry, SHA-256 identity, strict schema/parser versions, typed records,
multi-dimensional fail-closed applicability, discrete validation states,
conflict preservation, deterministic transactional JSON ingestion, structured
query, and exact source trace-back are implemented.

The real-source golden fixture references the user-provided X250 Electrical
Wiring Diagrams, JLR publication `13 56 10_1E`, SHA-256
`406e07bfc3a8afc2caaa7384795210d911d44b3e23ca53ed7aab663c2782bee3`.
PDF page 181 / printed page 133 / section `418-00` identifies diagnostic
connector `C2DB04B` pins 12/13 as `HS_CAN_POS_CCP` / `HS_CAN_NEG_CCP`. The
restricted PDF is not committed; only metadata, hash, exact locator, and a
minimal excerpt are retained. The extracted route is `source_backed`, scoped to
X250, and all unproven applicability dimensions remain `unknown`. This is
vehicle-side knowledge, not a Mongoose capability; F2 still prohibits touching
pins 12/13.

Synthetic fixtures are generic, visibly synthetic, and cannot be promoted or
mixed with real evidence. Conflicting claims coexist and query returns an
explicit conflict. `UNKNOWN != ANY`; insufficient source scope and missing
vehicle context cannot become an exact match.

Focused formatting, clippy with warnings denied, compile-only workspace tests,
and architecture checks pass locally. Local test executables remain subject to
the previously documented Windows Application Control error 4551. GitHub
Baseline validation run `33359988532` passed frontend lint/tests/build and the
Windows Rust fmt, workspace clippy, all workspace tests, both F5 source-to-query
golden tests, the conflict scenario, and Tauri shell check for implementation
commit `1e7890f`. F5 satisfies its real-evidence and CI gates. See
`docs/F5_JLR_KNOWLEDGE_SYSTEM.md`.

Mongoose device transport is `HARDWARE_CONFIRMED` on Windows 11:

- MongoosePro JLR USB VID/PID `18E1:0104` is discovered dynamically; no COM port is hardcoded.
- The F1 accepted device was `AOLHE00000xxxxxx` on dynamically resolved `COM3`, Microsoft `usbser`, PnP `OK`.
- Production `cGetBoardInfo` request/response framing and its real golden fixture remain unchanged.

F2A Mongoose CAN Backend is `IMPLEMENTED`, `FIXTURE_TESTED`, `STATICALLY_CONFIRMED`, and `NOT_VEHICLE_VALIDATED`. It provides:

- a corrected two-route production inventory that separates logical protocols from physical pins;
- HS-CAN pins 6/14 at 500 kbit/s: backend route implemented, `NOT_VEHICLE_VALIDATED`;
- MS-CAN pins 3/11 at 125 kbit/s: backend route implemented, `NOT_VEHICLE_VALIDATED`;
- X250 vehicle-side `CCP_HS_CAN` on 12/13 classified `UNSUPPORTED_BY_MONGOOSE_JLR` and not an F2 blocker;
- MongoosePro JLR pin 12 classified as PS GND and pin 13 as FEPS; both are prohibited in F2;
- atomic CAN `cOpenChannel` with `DT_LISTEN_ONLY`;
- dynamic device channel correlation and exact `cSetPin`/`cCloseChannel` setup restricted to production route descriptors 6/14 and 3/11;
- raw inbound CAN parsing for DLC 0..8, standard and 29-bit IDs, raw device timestamp, and route identity;
- fail-closed route/status/sequence/channel/length/verifier validation;
- close/reopen support and cleanup after setup failure;
- safe probe modes `--enumerate`, `--board-info`, `--routes`, and `--passive-route <route>`.

Production boundaries now include:

- `transport-api`: protocol-neutral byte stream plus validated raw classic-CAN frame and read-only source contracts;
- `transport-serial`: Windows/serial device adapter;
- `mongoose-jlr`: transport-independent identity and passive raw-CAN receive subset;
- `transport-replay`: deterministic/real-time machine-readable CAN replay without protocol logic;
- `diagnostic-simulator`: deterministic scripted offline ECU responses emitted as raw CAN;
- `isotp` and `uds`: vehicle-independent protocol core;
- `diagnostics-core`: shared source-to-ISO-TP-to-UDS orchestration;
- `mongoose-jlr-probe`: fixed allowlisted hardware operations only.

There is no public CAN TX, raw hardware command, live diagnostic request, KWP, ECU discovery, signal decoding, firmware, bootloader, security, or programming API. F4 ISO-TP/UDS requests are offline correlation/simulation inputs only. No `cOutboundData` serializer was added.

Validation state:

- implementation: `IMPLEMENTED`;
- static reverse-engineering evidence: `STATICALLY_CONFIRMED`;
- golden-fixture and workspace tests: `FIXTURE_TESTED`;
- vehicle validation: `NOT_VEHICLE_VALIDATED`;
- local `cargo fmt --check`, scoped Rust clippy, compile-only F2 test targets, frontend lint/test/build, and architecture checks pass;
- GitHub `Baseline validation` run `33293377659` passed frontend and Windows Rust jobs for corrective commit `08495c2`, including workspace clippy, workspace tests, the pins 12/13 regression test, and shell check;
- Windows Application Control can block newly built local executables and build scripts (`os error 4551`). On 2026-08-31, supported temporary SAC control allowed the F3 native debug acceptance; SAC was restored to `ON`, and Defender, VBS, Code Integrity, and other controls were not weakened;
- no hardware test is part of CI.

F2B vehicle validation state:

- status: `DEFERRED_BY_OWNER_DECISION`, not failed and not an F2A blocker;
- reason: the available X250 is operationally critical and is not a development test bench;
- physical vehicle test: `NOT_RUN`;
- no F2 Mongoose CAN command has been sent;
- Mongoose was not connected to X250 by this phase work;
- frames received: 0;
- raw F2 vehicle fixtures: none;
- application CAN data TX during F2: 0.

F2A is complete on implementation, static evidence, and fixtures without claiming vehicle confirmation. F2B retains the vehicle criterion: all CAN networks physically accessible through the current MongoosePro JLR backend must be captured; known vehicle networks unsupported by this VCI are documented as `UNSUPPORTED_BY_BACKEND` and are not blockers. F2B is deferred. Pins 12/13 remain prohibited.

## F4 replay, simulation, ISO-TP, and UDS

F4 implements an independent offline path: Replay or Simulator to raw CAN
frames to ISO-TP to UDS to typed diagnostic result. Replay and simulator both
implement the same read-only production CanFrameSource boundary consumed by
diagnostics-core. A future live backend can feed that boundary without
duplicating protocol logic, but F4 adds no live adapter and no transmit API.

Implemented scope:

- classic-CAN standard/extended ID and DLC validation, timestamp, route, source kind, malformed-data rejection, and explicit end of stream;
- schema-versioned JSON replay with deterministic and real-time modes;
- metadata axes for open vehicle program, year range, architecture generation, ECU family, powertrain, variant, market, diagnostic implementation, evidence, and validation;
- strict synthetic/documented/captured fixture separation;
- deterministic simulator behaviors for positive, negative, timeout, multi-frame, malformed sequence, and delayed response;
- ISO-TP SF, FF, CF, FC, segmentation, reassembly, sequence wrap, block size, STmin, timeouts, padding, and length validation;
- generic UDS positive/negative parsing, NRC handling, correlation, raw payload preservation, and typed 0x10, 0x19, 0x22, and 0x3E support;
- simulator and replay golden end-to-end tests through the same production orchestration.

The golden fixture is synthetic and generic. No JLR-specific fixture, Mongoose
device, vehicle, CAN channel, or physical interaction was used. Protocol and
source code contain no vehicle-program branch. The product model covers the
whole Jaguar, Land Rover, and Range Rover SDD era; X250 is only one reference
program. SDD-era KWP, ISO 9141, and other legacy protocols remain possible
future peers rather than being forced into UDS.

Focused local Rust tests passed before Windows Application Control again blocked
a newly rebuilt unsigned test executable with known error 4551. Compilation,
focused clippy with warnings denied, formatting, and architecture checks pass.
GitHub Baseline validation run `33318590434` passed both jobs for implementation
commit `a166033`: frontend lint/tests/build, workspace Rust fmt, clippy, all
workspace tests, both F4 golden E2E paths, and Tauri shell check. F4 therefore
meets all acceptance criteria. See `docs/F4_REPLAY_SIMULATION_ISOTP_UDS.md`.

## F3 application integration

The F3 production vertical slice now connects the adaptive React UI to a small Tauri application service and the existing `transport-serial` / `mongoose-jlr` production path. It dynamically discovers `18E1:0104`, never hardcodes COM3, requires explicit selection for multiple adapters, opens the serial transport only after **Connect**, and requests only allowlisted board info. The UI does not expose capability rows before a verified connection and does not open a CAN channel.

F3 status is `IMPLEMENTED / CI_FIXTURE_TESTED / NATIVE_USB_VALIDATED`. On 2026-08-31, Windows 11 Pro 25H2 build `26200.9278` launched the real native Tauri shell after SAC was temporarily disabled through Windows Security. With no vehicle, the UI passed adapter-absent, `18E1:0104`/dynamic `COM3` discovery, production `0x8109` board-info, disconnect/reconnect, physical unplug fail-closed, and physical replug rediscovery. The 168-byte response is retained with SHA-256 `EF7C4F017856A4954B43239FFC5C0815F08345E8D6410E7EBDF67375457732C6`. SAC was restored to `ON`; no other security control was disabled. See `docs/F3_MONGOOSE_APP_INTEGRATION.md` and `docs/evidence/F3_NATIVE_USB_ACCEPTANCE_2026-08-31.md`.

Vehicle validation remains deferred. No X250 connection, vehicle CAN open/capture, CAN transmission, ISO-TP, UDS, ECU discovery, or diagnostic request is part of F3.

## F3.1 Windows trusted distribution

The exact local blocker is Smart App Control Code Integrity policy `VerifiedAndReputableDesktop`, not a generic Cargo or Tauri failure. It denied unsigned JLR Scanner, Rust test, Cargo build-script, and proc-macro PE files with status `0xc0e90002` / Windows error `4551`. The product executable had Authenticode status `NotSigned`; no matching AppLocker denial was found. See `docs/F3_1_WINDOWS_EXECUTION_AUDIT.md`.

The selected production path changed on 2026-09-01. Microsoft restricts Artifact
Signing Public Trust certificates to organizations in an explicit region list and
to individual developers in the US or Canada. Nothing in this repository
establishes the owner's registered country, so `OWNER_SIGNING_REGION = UNKNOWN`
and Azure Artifact Signing is now `BLOCKED_PENDING_OWNER_REGION_ELIGIBILITY`
rather than selected. The planning baseline is `OPTION_B_OV_CERTIFICATE`: an RSA
OV code-signing certificate from a CA in the Microsoft Trusted Root Program,
which has no region gate. Resolving the region gate is the first reactivation
step because it decides whether the cheaper Azure path is available at all.

The committed pipeline remains Artifact Signing shaped and must be adapted to the
chosen CA before a release build can run. `verify-windows-release.ps1` depends
only on `JLR_EXPECTED_PUBLISHER`, Authenticode, and SignTool, so it survives that
change unmodified. That committed baseline provides:

- manual GitHub Windows release-candidate workflow only;
- pinned Rust `1.98.0`, Node `24.15.0`, pnpm `11.19.0`, and Artifact Signing CLI `0.11.0`;
- Tauri 2 environment-driven custom `signCommand` with no committed credentials or private keys;
- NSIS installer plus standalone application executable;
- fail-closed Authenticode, expected-publisher, timestamp, SHA-256, and SignTool verification;
- no unsigned artifact upload and no GitHub Release publication.

Current F3.1 state is `DEFERRED_EXTERNAL_DEPENDENCY — requires trusted signing identity`, with `OWNER_SIGNING_REGION = UNKNOWN` and `SELECTED_PATH = OPTION_B_OV_CERTIFICATE`. The signing-ready baseline remains committed but inactive. No Azure account/resource, identity verification, billing, signing profile, external account, or certificate was created or purchased, and none is currently required to continue unrelated development. Trusted distribution can be resumed later by explicit owner decision; until then the signing workflow, trusted-builder bootstrap, and external resources remain untouched. See `docs/F3_1_WINDOWS_SIGNING.md`.

Local development is no longer gated on that decision. Disabling Smart App
Control was historically irreversible without a PC reset, but Microsoft shipped a
reversible toggle in the March 2026 update (`KB5079391`, superseded by
`KB5086672`) and the April 2026 security update; the development host on build
`26200.9278` is past both, which is why the 2026-08-31 disable/restore worked and
`VerifiedAndReputablePolicyState` reads `1` today. Toggling per build is still
discouraged. Only `transport-serial` and `jlr-scanner-shell` require Windows, so
`cargo test --workspace --exclude prowlone-shell --exclude transport-serial`
runs every F4–F8 golden test, including the F8 transport-fake Mongoose exchange,
under WSL2 or Linux with Smart App Control uninvolved.

Existing F3 automated validation evidence remains valid: frontend lint/architecture, all 6 UI tests, frontend production build, Rust fmt, workspace clippy, all 46 pre-F4 Rust unit tests, doc tests, and shell compile check passed with pinned Rust `1.98.0`; baseline runs `33306889477` and `33306891173` passed frontend and Windows Rust jobs for commit `af39df4`. The real native USB gate is now `NATIVE_USB_VALIDATED`; no automated suite was repeated because no code changed. `SIGNED_PRODUCT_ARTIFACT = NOT_AVAILABLE` and F3.1 remains deferred. PR #3 remains draft/unmerged; no `v0.4.0-f3` tag exists. F4 does not alter the signing pipeline.
