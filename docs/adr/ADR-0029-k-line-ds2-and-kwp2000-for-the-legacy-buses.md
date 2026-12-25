# ADR-0029: K-line — DS2 and KWP2000 for the legacy buses

- Status: Accepted, 2026-09-12 (the owner brought F14 forward on this day:
  "робимо зараз, з внесенням необхідних правок; якщо будуть проблеми —
  вирішимо, коли з'являться на діагностиці саме цих старих авто")
- Decision: the buses the platform documents call `ISO` — the BMW-era
  body electronics of the Range Rover L322 of 2006–2007 over **DS2**, its
  diesel engine and transfer case over **KWP2000\***, the ABS of the base
  Defender L316 over **KWP2000**, its VIM over **ROSCO** — enter the
  product in three layers with three different standings: the buses, the
  modules and their node addresses as *documented* knowledge from SDD's own
  platform documents; the adapter routes `k-line-7` and `k-line-8` as
  *hypotheses*, because this adapter has never opened a K-line channel with
  a pin selected; and the protocols DS2 and KWP2000 as read-only protocol
  crates *implemented offline* against their public specifications, with
  KWP2000\* and ROSCO recorded as known and not spoken. Every module on
  these buses is shown in the survey with its bus, protocol, pin and node
  address, and with the honest reason it is or is not readable today.
- Reason: 12 body modules of the L322 MY06 (13 on MY07), its TCM, PCM and
  TCCM, and the ABS and VIM of the L316 are the only modules in the SDD-era
  fleet the product cannot reach over CAN. `ROADMAP.md` had F14 after the
  first live tests so that a new transport would not be debugged alongside
  the first multi-module pipeline; the owner weighed that against having
  the code ready for the first such car and chose to build now and correct
  on the car. That is a decision on order, not on scope, and it is his to
  take.
- Consequence: the platform ingest reads `<iso>` buses; a hypothesis
  manifest binds six SDD bus names to two adapter routes; two new crates,
  `ds2` and `kwp2000`, hold the framing and the read-only services; the
  Mongoose device gains the two routes and, in the second slice, a K-line
  execution path whose device commands are marked hypothesis until the
  adapter answers them; a probe script for the adapter alone; the survey
  says what it knows. Nothing is written to any module: the clear-fault
  services of both protocols (`DS2 0x05`, `KWP 0x14`) and every session,
  security, routine and write service are absent, and the architecture
  check enforces it.

## What SDD says, measured

Read from the platform documents on 2026-09-12:

| programme, marker | bus | modules | physical layer | wake-up | pin |
| --- | --- | --- | --- | --- | --- |
| L322 MY06, MY07 | `DS2` | BPM DSM FBH HVAC LCM MFSW PAM RAIN RCM SASM SCLM VDM (MY07: BPM DSM FBH HVAC LCM PAM RAIN SCLM) | ISO 9141, 9600 baud, 8 data bits, even parity, 1 stop | `bmw_ds2` | **not stated** |
| L322 MY06 | `DS2_PIN7` | TCM | as above | `bmw_ds2` | 7 (`K_LINE_PIN_7`) |
| L322 MY06 | `KW2000STAR` | PCM (diesel) at 0x12 | ISO 9141, 9600, 8N1 | `bmw_kw2000_star` | **not stated** |
| L322 MY06 | `KW2000STAR_PIN8` | TCCM at 0x34 | ISO 9141, 9600, 8N1 | `bmw_kw2000_star` | 8 (`K_LINE_PIN_8`) |
| L316 MY07, MY11, MY12 | `KW2000` | ABS at 0x29 | ISO 9141, 10400, 8E1 | `kw2000_fast` | 7 (`ISO_K_KW2000`) |
| L316 MY07, MY11, MY12 | `ROSCO` | VIM at 0x1C | 9600, 8N1 | `rosco` | 8 (`ISO_K_ROSCO`) |

Each module has a one-byte node address in `<address type="phys"
session="diag">` (the DSM is `0x72`); the module documents of the DS2
modules are stubs, the L316's name the protocol (`VKW2000`, `ROSCO`) and
the address. What SDD reads from them, by the identifier sets: DS2 — the
identification (`service 0x00`) and two "AIF" blocks (`0x02`); KWP2000 and
KWP2000\* — `ReadEcuIdentification 0x1A` with local identifiers (`0x8A`,
`0x8B`, `0x8D`, `0xE0` on the ABS; `0x80` on the BMW units); ROSCO — an
identification under `0x9B`. Fault descriptions exist: 57 index entries
and 259 help documents name the DSM, LCM and PAM with 16-bit codes such as
`0x000B`.

**The adapter.** The firmware's own words, recorded in `ADR-0018` and the
2026-09-06 sweep: resources **3 and 4** open and answer a wrong pin pair
with *"supports ISO9141 K line on pin 3, 7 or 8"*; resource 13 *"UEB on pin
7"*; 25 and 26 *"ISO9141_PS K line on pin 15"*. The user guide gives the JLR
variant K-Line on pin 7 and ROSCO on pin 8. In the J2534 numbering the
firmware appears to follow, 3 is ISO 9141 and 4 is ISO 14230. What we have
never seen: the pin-select word for a single line, the wake-up command, and
the outbound record for K-line bytes. Those are the hypotheses of the
second slice, and only the adapter can confirm them — no car is needed for
that.

## Decisions

1. **Three standings, kept apart.** The bus, its physical layer, its
   wake-up, the stated pin and each module's node address are recorded from
   the platform document as documented knowledge: `NetworkRoute` on the
   bus's own name with the pin and the baud rate where the document states
   them, `sdd_iso_settings` and `sdd_iso_wakeup` as text claims, and
   `DiagnosticAddressing` on the module with the node address in both
   identifier fields and the addressing mode `iso9141_node`. The adapter
   route — which Mongoose route carries which bus — is an
   `unverified_research` hypothesis in its own manifest, resolved as
   `Unverified`, shown as a hypothesis, confirmed by the first answer from a
   module on that bus (`ADR-0015`'s rule). The protocol implementation is
   `IMPLEMENTED / FIXTURE_TESTED` against the standards and nothing more.

2. **Two routes, chosen by pin; the resource chosen by protocol.**
   `k-line-7` and `k-line-8` are Mongoose routes on J1962 pin 7 and pin 8,
   with no fixed bit rate — the bus states 9600 or 10400. Opening one
   selects the firmware resource by the protocol's physical layer: 3 for
   ISO 9141 framing (DS2, ROSCO), 4 for ISO 14230 (KWP2000). Neither route
   has a listen-only mode; a capture on them is refused with that reason.

3. **The bindings.** `DS2_PIN7` and `KW2000` → `k-line-7`; `ROSCO` and
   `KW2000STAR_PIN8` → `k-line-8` — the pin from the document, the route the
   hypothesis. `DS2` and `KW2000STAR`, whose documents state no pin, →
   `k-line-7` on a weaker hypothesis: the same documents name `DS2_PIN7` for
   the one module they had to place explicitly, and the user guide gives
   K-Line on pin 7; recorded as such, refuted the day a module answers on
   pin 8.

4. **Two protocols spoken, two named.** `ds2`: the frame is node address,
   length (the whole frame), data, XOR checksum; the requests are the
   identification (`0x00`) and the fault memory (`0x04`); the reply's first
   data byte `0xA0` is acceptance, anything else is the module's own answer
   shown as such. `kwp2000` (ISO 14230): physical addressing with the
   format byte, target, source and a sum checksum; the fast-init
   `StartCommunication 0x81` as the link handshake the standard requires
   before any request — a handshake, not a diagnostic session —
   `ReadEcuIdentification 0x1A` and `ReadDiagnosticTroubleCodesByStatus
   0x18`; nothing else. KWP2000\* — BMW's variant with its own wake-up and
   8N1 framing — and ROSCO — a JLR protocol the corpus names and does not
   describe — are recorded on their modules as protocols with **no read-only
   capability**, so the survey says "protocol KW2000STAR: not spoken by this
   product" rather than trying the wrong one.

5. **What a read returns is shown as read.** A DS2 identification is the
   bytes and their printable text; a DS2 fault memory is the bytes, with the
   module's 16-bit codes joined to SDD's index where the code is in it and
   raw where it is not. A KWP identification is the text of the record; a
   KWP fault list is code, status byte and the index's description where
   there is one. Nothing is interpreted beyond what the frame says.

6. **The second slice and its hypotheses.** A K-line execution path
   prepares a transaction from the resolver's plan — route, pin, baud,
   framing, wake-up, node address, request bytes, capability — and the
   Mongoose device executes it: open the resource, select the pin, wake the
   bus as the bus says, send, wait, close. The pin-select word, the wake-up
   command and the outbound record are written to the J2534 shape the
   firmware has followed so far and are **hypotheses**, each parameterised
   in one place and each tried by `scripts/mongoose-probe/mongoose_kline_probe.py`
   against the adapter alone, which answers with its own status texts as it
   did for the resource sweep. Until that probe has run, the path is
   `IMPLEMENTED / UNVERIFIED` and the shell says so before any read.

7. **Nothing that writes.** No clear-fault service, no security access, no
   session control beyond the link handshake, no routine, no write. The
   architecture check lists the forbidden constructors of both crates by
   name.

## What this does not decide

- The read of the "AIF" blocks and other DS2 data beyond identification and
  fault memory; the decode of module-specific fault-memory layouts.
- KWP2000\* and ROSCO: named, not spoken. Speaking them needs a capture of
  SDD talking to such a module, or a specification.
- SCP (J1850 PWM) and NVJCOM (JAGCAN) of the older Jaguars: different
  physical layers, their own decision.
- Where the `DS2` bus without a stated pin really is: decided by the first
  L322 that answers.

## Built

**Slice A, 2026-09-12 — `IMPLEMENTED / FIXTURE_TESTED`.** Nothing has met
an adapter or a car; no request travels on a K-line.

- *Knowledge.* `PlatformAdapter` reads the `<iso>` buses: the rate as the
  bit rate, the `settings` as `sdd_iso_settings`
  (`data_bits=8;parity=even;stop_bits=1`), the wake-up as `sdd_iso_wakeup`,
  the connection pin's name as a J1962 pin number through the document's own
  `<connector>`; the `NetworkRoute` sits on the bus's own name, where the
  resolver looks for a physical route. A module with a `phys` address on such
  a bus gets `DiagnosticAddressing` with the node address in both identifier
  fields, no CAN identifier format and the mode `iso9141_node` — a word that
  lives in the `knowledge` crate (`ISO9141_NODE_ADDRESSING_MODE`) because the
  resolver reads it too. Capabilities by protocol: DS2 two, KW2000 two,
  KW2000\* and ROSCO none. Real source: 18 K-line bus records over
  14 platform documents, 70 node-addressed
  module records, 44 K-line capability records — and, because the older
  Jaguars' documents describe their `ISO` bus the same way, nine `ISO` bus
  records of the X100–X400 era with 43 NVJCOM modules on them, recorded as
  the documents state them, bound to no route and given no capability,
  exactly as *What this does not decide* leaves them; the library
  re-exported to 353,626 records (from 353,450), nothing rejected; the
  owner's copy re-stamped (code 2CD9-E6D0, valid to 2026-10-12).
- *Hypotheses.* `fixtures/knowledge/research/mongoose_jlr_kline_route_hypotheses.json`,
  the sixth built-in manifest: `k-line-7` for `DS2_PIN7` and `KW2000`,
  `k-line-8` for `KW2000STAR_PIN8` and `ROSCO`; `DS2` and `KW2000STAR` get a
  pinned `NetworkRoute` (pin 7, 9600) beside their backend route, on the
  weaker evidence, as decision 3 says.
- *Resolver.* One rule it did not have: the plan's `can_id_format` is an
  `Option` now — required under every CAN addressing mode, not asked for
  under `iso9141_node`, never invented. `uds-execution` and
  `diagnostic-execution` refuse a plan without one (`MissingCanIdFormat`); a
  UDS or J1979 read never gets that far on a K-line plan, the protocol check
  comes first. F6 test:
  `a_serial_node_addressing_needs_no_can_identifier_format`.
- *Protocols.* `crates/ds2`: the frame, the two requests, echo stripping,
  the payload as bytes and printable text, `words_from` as candidates for
  the fault index with no layout decided — 9 golden tests. `crates/kwp2000`:
  the physical header in both length forms, the sum checksum, the three
  requests, positive and negative responses with the response codes named,
  echo stripping — 11 golden tests. Both encoders private. The architecture
  check names the forbidden constructors, counts the request constructors
  (two and three) and forbids `ds2` and `kwp2000` wherever it forbids `uds`.
- *Adapter.* Routes `k-line-7` and `k-line-8`: pins 7 and 8, no bit rate of
  their own, `NetworkType::Other`, `Blocked` with the reason; the resource
  word is `None` for them and the device refuses every open of them both
  before and after the firmware check. The interface table shows them as a
  *route hypothesis* — a third `InterfaceImplementationState`, `Hypothesis`,
  the ADR had not named — with nothing confirmed.
- *Survey.* A module whose protocol is DS2 or KW2000 is resolved against its
  protocol's own read-only capabilities; every K-line row carries the reason
  the line is not opened yet; a protocol named and not spoken says so in
  those words. On the synthetic platform: `DS2MOD` a hypothesis with pin 7,
  9600, node `0x72`; `STARMOD` indeterminate with *protocol KW2000STAR: named
  in the data and not spoken by this product*.
- *Tests, in all:* the platform golden test for the buses, the addressing
  and the capabilities; the survey tests (six modules, two hypotheses); the
  built-in library counts (six manifests); the route tests; the F6 rule; 20
  protocol golden tests; 88 interface tests with the new interface row.

**Departures from the text above.** Decision 2 says opening a K-line route
selects the firmware resource by protocol; in this slice the route has no
resource word and refuses to open — the selection is the second slice's,
where the probe can confirm it. Decision 4's "the survey says *protocol
KW2000STAR: not spoken by this product*" reads *named in the data and not
spoken by this product*.

**Slice B, 2026-09-12 — the line is built and the adapter has answered about
it.** `IMPLEMENTED / FIXTURE_TESTED`, and `HARDWARE_CONFIRMED` for what the
probe settled. No K-line module has answered, because no such car has been
met.

- *The crate.* `kline-execution`: the four reads of decision 4 and no fifth
  — the architecture check counts them — compiled from a resolved plan into
  bytes, and the bytes read back. It refuses what it cannot know: a protocol
  this product does not speak, an addressing mode that is not a node
  address, a plan carrying a CAN identifier format, a bus that states no
  framing or no wake-up. `SerialFraming::parse` reads the ingest's own
  `data_bits=8;parity=even;stop_bits=1` and names each field it does not
  find rather than assuming one. 8 golden tests.
- *The resolver.* The plan gained two optional fields, `serial_framing` and
  `serial_wakeup`, filled from the two text claims the platform ingest
  already wrote on the bus (`sdd_iso_settings`, `sdd_iso_wakeup`). A CAN
  plan carries neither. That closed the last gap between what the data says
  about a line and what an execution layer needs to open one.
- *The adapter answered.* `scripts/mongoose-probe/mongoose_kline_probe.py`
  on the bench, no vehicle
  (`docs/evidence/mongoose-probe-2026-09-12/`): **resource 3 opens at 9600
  and resource 4 at 10400**, both status 0; **`cSetPin(1, 7, 0)` is taken on
  both**, and pin 99 and pin 0 are refused with the firmware's own
  *"MongoosePro JLR board supports ISO9141 K line on pin 3, 7 or 8"* — a
  refusal that is what makes the acceptance mean something. The outbound
  record this product writes was taken and failed at the line, which is what
  an empty line should do.
- *What the same run named.* `0x0011` is **Fast Init** — it answered *"Fast
  Init: Timeout on response"* with nothing on the line — so the
  `kw2000_fast` wake-up of the platform documents is a command this adapter
  performs itself, and the product does not time a wire. `0x0013` is
  `cGetString`; `0x0014` is `SetData`, **a write to the adapter**, and the
  architecture check now fails if either the K-line module or the live path
  so much as names it in code; `0x0016` and above are unhandled.
- *What is still a guess, and said so.* The parity. Both protocols this
  product speaks on a K-line ask for even parity — DS2 9600 8E1, KWP2000
  10400 8E1 — and `0x0010` is a handled command that takes J2534's own
  `SCONFIG` shape, but it takes a parity of 99 and a parameter that does not
  exist just as readily, so its acceptance proves nothing. The first module
  that answers confirms it. The inbound record is unconfirmed for the same
  reason: nothing has come back on a K-line yet.
- *The device.* `MongooseJlrDevice::execute_prepared_kline_read` takes a
  prepared transaction and nothing else — the architecture check asserts the
  signature — opens the line for its protocol, selects the pin, sets the
  framing, performs the bus's own wake-up where the adapter has one, sends
  once, listens until the line is quiet, and closes whatever happens. A
  wake-up SDD names and this adapter has not been shown to do (`bmw_kw2000_star`,
  `rosco`) is refused rather than skipped.

- *The shell.* `kline_read_service`: a module the data places on a K-line
  protocol this product speaks is read over that line, in the panel the
  reader already uses. It keeps no state — the snapshot and the record go to
  the module read service, which is where the panel and the session report
  look — and it offers only what `ADR-0029` allows: on DS2 the
  identification and the fault memory, on KWP2000 the fault codes. A
  KWP2000 identification is refused in as many words, because the local
  identifier SDD states per module does not reach this library yet and this
  product does not send a default option to a car. Every read leaves the
  record a single read leaves (`SerialRead`, beside the CAN one), so the
  intake needed no change at all: the node address stands where a CAN
  identifier would, said as `node 0x72`.
- *The interface.* A K-line module's operations are its protocol's —
  *Fault memory*, and *Identification* on DS2 — and no identifier is asked
  for, because a serial line has none to choose.
- *The bench.* `BenchRoute` gained the two lines, the bench transport takes
  the K-line resources, the single-pin selection and the two line commands
  (answering the fast init as the real firmware does, with a timeout where
  nothing is on the line), and `bench-vehicle` answers DS2 and KWP2000 in
  their own framing — the identification a `BN`-prefixed string no real part
  carries, the fault memory the same codes the CAN modules draw. The shell's
  end-to-end bench test now reads DS2MOD's identification and its fault
  memory over a K-line, through the whole stack, and fails if either row
  reads anything but `SYNTHETIC`.

**Slice B is complete.** What remains is not code: a K-line module has still
never answered, and the parity command stays a guess until one does.

## Amendment, 2026-12-19: the pin SDD opens, the twelve fault memories, and the two blocks

On the owner's word of 2026-12-18 and 2026-12-19: what SDD does comes before
any assumption of ours.

**The pin.** Decision 3 put the two buses whose documents state no pin on
pin 7, as the weaker half of the hypothesis. SDD opens DS2 on pin 8 unless
the bus is `DS2_PIN7`, and KWP2000 on pin 7 unless the bus says 8. So
`KW2000STAR` was right and `DS2` was wrong: the twelve body modules of the
L322 of MY06 and the eight of MY07 were asked on a pin SDD does not use.
`DS2` is bound to `k-line-8` now. The bindings stop being a hypothesis and
move to `fixtures/knowledge/documented/mongoose_jlr_kline_routes.json`: the
pin is the document's or SDD's own, and the adapter's two K-line pins are
its firmware's words and its user guide's.

**The fault memory.** Decision 5 showed a DS2 fault memory as bytes and
offered their 16-bit words to the index, "the day a module answers". It
would have answered wrongly: our request was the bare command, which SDD
sends to one module of the twelve, and the layout is each module's own. SDD
reads them in twelve ways, and `crates/ds2/src/fault_memory.rs` holds them
as SDD names them:

| Method | Asked | A record | The number | Present now |
| --- | --- | --- | --- | --- |
| `BPM` | count; block 1; block 2 above 16 | 2 bytes | 10 bits: the first byte, and the top two of the second above it | second byte, `0x20` |
| `DSM` | mode on; count; block 1; mode off | 2 | as `BPM` | not said |
| `FBH` | count; each by its number | 2 and how often | 16 bits | seen at least once |
| `FLM` | count; blocks 1 to 12 without 6 and 10 | 2 | the first byte | `0x20` |
| `GM5` | count; each by its number | 2 and how often | the first byte | `0x80` and not `0x20` |
| `HVAC` | count; each by its number | 2 and one more | the first byte above the low half of the second | `0x40` and not `0x80` |
| `PAM` | blocks 1 and 2, no count | 3, nine in each | its place, 1 to 18 | `0x40`; there at all with `0x40` or `0x80` |
| `RAIN` | the bare command | one byte, zero is none | that byte | not said |
| `RCM` | identification; count; each by its number; mode off | 2 and how often | the first byte above the second through `0x7D` | `0x02` |
| `SASM` | count; block 1 whatever it said | 3 | the first byte | `0x40` and not `0x80` |
| `SCLM` | count; block 1; block 2 above 10 | 2 | the first byte | `0x20` |
| `VDM` | block 1 | 5 | the first byte | `0x40` and not `0x80` |

The crate knows the methods by name and no car. Which module reads by which
is knowledge, `fixtures/knowledge/documented/kline_fault_memory_methods.json`:
the L322's light module by `FLM`, its gearbox by `GM5`, the fuel-burning
heater by `FBH` under both of its names, the rest by their own. The MFSW has
none, and is not asked: "SDD reads no fault memory of this module".

1. **A reading is a conversation** (`FaultMemoryReading`): what is asked next
   depends on the answers before it. The adapter's code opens the line once,
   asks the conversation for the next request until there is none, and
   closes; the record keeps all the line carried, and the same conversation
   over it gives the same faults.
2. **What fails, and what goes on.** On three methods (`FBH`, `GM5`, `HVAC`)
   SDD passes over a fault the module does not give and asks for the next; we
   do too, count it, and stop after three silences in a row. One block of the
   parking aid lost costs that block. Anywhere else a refusal ends the
   reading, and a mode that was entered is left all the same.
3. **The number is SDD's**, and the index is asked for it with four digits
   and with two, as SDD writes it. On the gearbox the method keeps the
   component alone while the index writes its kind beside it: the number with
   the kind is used only where the index holds it for that module.
4. **Whether a fault is present** is said in the module's own way and not in
   an ISO 14229 status byte it does not have (`DtcSummary.present`).
5. **Two commands more, both of the reading**: `0x9E` and `0x9F`, the
   diagnostic mode SDD enters before it reads the driver's seat module and
   leaves after it, and leaves after the restraints module it identified
   first. Neither writes anything; the mode is left whatever was answered.
   Decision 7 stands otherwise: the guard names the six DS2 requests and
   checks that a reading is made of the read ones alone.

**KWP2000.** Decision 4 had the ABS of the L316 asked for a list of codes,
`ReadDiagnosticTroubleCodesByStatus 0x18`. SDD asks that of a module on a
KWP2000\* line, and of none on a KWP2000 one. This module it reads by two
blocks of data, `ReadDataByLocalIdentifier 0x21` with `0x47` and then `0x11`,
twelve bytes each, and every bit of them is a fault: its number is ten times
the byte, counted from one, and the bit. Bit 2 of the first byte is the fault
SDD's index calls `DTC_12` and its text writes `01,2`, a pump failure; the
index words 66 of them, up to `DTC_110`.

6. **The two blocks are the only reading of faults on this line**
   (`crates/kwp2000/src/fault_blocks.rs`), both or nothing as SDD has it. The
   request takes a block and not a number, so no other data can be asked for
   by it, and `0x18` has left the crate. The guard names the four requests and
   the two identifiers.
7. **Every bit that is set is said.** SDD's own arithmetic finds the highest
   bit of each byte alone; its index words every one of them as a fault of its
   own, so a second fault in a byte is shown here where SDD passes over it.
8. **No state is said of such a fault.** What sets the two blocks apart is not
   stated anywhere in SDD, and it keeps no state for a fault read this way: the
   screen says that the state is not known, and the record names the blocks the
   fault stood in.

The clear is as it was, `0x14`, with SDD's group for every code, `0xFFFF`, where
this product sent `0xFF00`. That the module can be read so is said by a
built-in record (`fixtures/knowledge/documented/kline_fault_memory_methods.json`),
so the copies of the library issued before this day have it too.

**What it does not decide.** KWP2000\* (the L322's diesel engine controller
and transfer case) and ROSCO stay named and not spoken. What the unread
bytes of the records mean - the third of `SASM`, the last three of `VDM` -
is not known, and nothing is read into them.

**Validation: `IMPLEMENTED` / `FIXTURE_TESTED`** - every method over answers
written for it, the conversation end to end on the bench. No car: no tester
has an L322 of these years.

**The bench found two more, the same day.** The modules of the 2006 Range Rover
stand in SDD's list under names of their own, `LR_HVAC_L322` for the `HVAC`,
and neither their method nor the words of their codes was looked for under the
short one; both are now (`ADR-0037`, amended). And a wording SDD ties to no
module was said of any module that reported the number: the seat module's
`0x0120` was called the driver's air bag circuit, which it is in the restraint
module. A code that is a bare number is one module's own, so it is worded for
the module SDD words it for and for no other; the failure type, a thing of ISO
14229 these protocols do not have, is no longer said of their codes. The
stand-in adapter took pin 7 alone for a serial line; it takes pin 7 or 8 now,
as the adapter's firmware says it does. The bench's own modules still answer in
one of the twelve ways, the `FBH`'s: the other eleven are proved on bytes, not
on the bench. It knew no module of a KWP2000 line by its address, and such a
module was silent there whatever it was asked; it answers now, in its two
blocks.

## Amendment, 2026-12-25: the line is listened to until the module has answered

The adapter hands back the bytes a serial line carried, and says nothing of
where an answer ends. The listening ended with the first quiet gap of 120 ms
once anything had been heard, and the echo of the request itself counted as
heard: a module that took longer than that behind the echo was told as silent,
and one that paused in the middle of its answer as broken. A KWP2000 module's
"received, the answer follows" (`0x78`) ended the listening too, and was told as
a refusal - of a clear as well, which such a module goes on to do.

9. **The protocol says when the module has had its say**, not the line's
   silence: a quiet gap ends the listening only behind a whole answer. Without
   one the module has the time an answer has, a second for a read and two for a
   clear, and then it is silent.
10. **"Received, the answer follows" is waited for**: five seconds, ISO
    14230-2's longest, anew after every such word, and thirty in all, as on the
    CAN buses. A module that says it and never answers is told so, and is not
    told as one that refused.

What it costs: a silent module on a line with an echo takes its whole second,
where it took a fifth of one.

**Validation: `IMPLEMENTED` / `FIXTURE_TESTED`** - two tests over a stand-in
line, both protocols, each seen to fail first: an answer three gaps behind the
echo, one in two halves, and a module that says nothing; a read and a clear
that say "wait" for more than a second. No car.

The same evening, from the first tester's session of 2026-12-23 on a CAN car:

11. **A KWP2000 module that says "busy, repeat the request" is asked again**, as
    decision 18 of `ADR-0043` has it for the CAN buses: a read, after 100 ms and
    for up to five seconds; a clear goes out once. SDD does the same on this
    protocol and names no such time for DS2, where nothing changes.

`IMPLEMENTED` / `FIXTURE_TESTED` over the stand-in line. No car.
