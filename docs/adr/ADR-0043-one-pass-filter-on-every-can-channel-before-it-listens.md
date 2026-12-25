# ADR-0043: One pass filter on every CAN channel before it listens — the record the firmware waits for before it hands the host a frame

- Status: **Accepted, 2026-11-14**, on the owner's word («Приймаю,
  будуй»), the day it was written at his word («прочитай … а потім напиши
  ADR на наступний крок»), the day the firmware's status words were named
  and the bare adapter accepted a pass filter entry.
- Scope: what `mongoose-jlr` sends between opening a CAN channel and using
  it, what it records of that, how the bench answers it, and the
  architecture guard's rule for the one table command it adds. The frames
  sent to modules, the read and service operations, their safety classes,
  knowledge, the interface and the transports are not touched; no
  operation is added. The K-line routes are not CAN and are not touched.

## Context

### What the car showed

The tester's third session (build 1.2.7, his Discovery 4, ignition on,
2026-11-13) accounted for every frame
(`docs/evidence/TRANSMIT_PATH_AUDIT_2026-11-12.md`, §11): 45 transmits, each acknowledged with `0x100` and followed by one
`cIndication` with status `0x106`; zero inbound records in every wait; zero
frames in a ten-second listen-only capture of HS-CAN. The vendor library's
own table of status words, read statically the next morning
(`docs/evidence/MONGOOSE_STATUS_WORDS_2026-11-14.md`), names `0x100`
eMsgQueued and `0x106` iMsgTxDone. A CAN frame completes only when another
node acknowledges it, so all 45 frames went out on both buses at the rates
the data gives. The cable, the driver, the routes, the bit rates and this
application's transmit path are confirmed. One thing is left: the firmware
handed the host no received frame, on either bus, to a diagnostic channel
or a listen-only one.

### Why a filter

- The sister product's open client (MongoosePro GM II, same vendor, same
  framing, same command family) states the rule for its firmware: a pass
  filter per identifier, or nothing is received; a filter with mask zero
  passes everything (the audit's §4).
- The vendor library implements `PassThruStartMsgFilter` with
  `cTableAddEntry`, command `0x000D` (`MONGOOSE_USB_PROTOCOL.md`,
  `MONGOOSE_REVERSE_ENGINEERING.md`, strong inference), and this
  application has never sent it: `ADR-0042` left the entry undecided for
  want of its record.
- No frame has reached the host on any channel this application has ever
  opened on a car, and every channel it opened had no entry. Nothing
  observed contradicts the rule. That reading is a `HYPOTHESIS` until a
  frame arrives.

### What the bare adapter said, 2026-11-14

`docs/evidence/mongoose-probe-2026-11-14/` (research scripts in
`scripts/mongoose-probe/`, the owner's adapter in USB, nothing on the OBD
side, nothing transmitted on a bus):

1. The 27-byte record the research had attributed to the filter builder,
   table subtype 7, was refused: `0x200`, "CanTableAdd: Unsupported or
   Invalid table type".
2. A sweep of the type word: types 0 and 1 reach the filter handler
   (`0x202` eInvalidValue, "FilterAdd: Invalid Filter type", refusing the
   next field); type 4 reaches the periodic-message table (`0x203`,
   "PeriodicAdd: Invalid message length"); the others are unsupported.
3. The record of the library's own PASS/BLOCK path, read statically, was
   **accepted with status 0**, twice (`pass_filter_hs.txt`,
   `pass_filter_hs_first_run.txt`). After the 12-byte command header:
   a 32-bit table subtype (0, PASS), a 16-bit flags word (0x0100 for a
   29-bit identifier), the rule byte (1, PASS), the pattern length (4),
   four mask bytes, four pattern bytes:

   ```
   TX 1C 00 FA 51  01 05 00 00  0D 00 04 00  00 00 00 00  00 00 00 00  00 00 01 04  00 00 00 00  00 00 00 00
   RX             00 00 01 05  0D 80 04 00  00 00 00 00  00 00 00 00  9C 04 34 03  CC 04 00 00
   ```

   The offsets agree with the sister product's open client byte for byte —
   rule at +0x12, length at +0x13, mask at +0x14, pattern at +0x18 (the
   research's compatibility matrix) — with the JLR subtype at +0x0C and the
   flags at +0x10. The answer carries four bytes after the tick, `CC 04 00
   00` in one run and `90 02 00 00` in the other; their meaning is
   `UNKNOWN`.
4. A third run (`pass_filter_rust_usb_hs.txt`) went through this
   project's serial transport and codec: a capture without the entry, one
   with it (status 0), and one on a reopened channel, twenty seconds each,
   zero frames each and a clean close each. On a bare adapter zero frames
   is expected either way; the run shows the entry and the close after it
   on the product's own path. The program that printed it is a modified
   copy of `tools/mongoose-jlr-probe` that is not in the tree.

Not seen on the bench: an entry on MS-CAN, on a listen-only channel, with
the 29-bit flag, with a non-zero mask or pattern, a second entry on one
channel, and whether entries outlive the channel.

`ADR-0042` said the entry would get a record of its own before any byte of
it is sent. These probes were research tools on the bare adapter and ran
before this record; the product sends nothing of it until this record is
accepted.

### Why not the library's own session first

The strongest evidence would be the vendor library's own session, captured
on the wire: its filter and whatever else it sends after the open. It
needs the library running against the cable through the package's kernel
driver, and on the owner's Windows 11 PC that driver did not load on
2026-11-14 even with memory integrity and Smart App Control off (Code
Integrity events 3076, 3077 and 3004; the device reported that its driver
failed to load). It needs a Windows 10 machine: a virtual machine with USB
pass-through on the owner's PC, or the tester's SDD laptop with the capture
scripts the repository holds. The entry the bare adapter accepted costs one
build and one session on the tester's car, and that session answers the
question either way. The capture is kept as the next step if it does not
(decision 8).

## Decision

1. **Every CAN channel gets one pass entry per identifier format, after its
   pins and before anything is sent or listened for.** The entry is the
   record the bare adapter accepted, unchanged: subtype 0 (PASS), rule 1
   (PASS), pattern length 4, mask `00 00 00 00`, pattern `00 00 00 00` —
   one with flags 0 for 11-bit identifiers, one with flags `0x0100` for
   29-bit. A zero mask passes every frame; the reads keep choosing their
   module's frames by identifier and format, as they already do
   (`uds_live.rs`, `j1979_live.rs`). It is added in the one place every CAN
   channel is opened (`open_route_internal`), so module reads, live reads,
   services, J1979, the calibration read and the listen-only capture all
   get it. The 29-bit entry is in the build only if the bench gate below
   shows the firmware accepting it beside the 11-bit one; otherwise the
   build carries the 11-bit entry alone and its record says so.
2. **Nothing else from the table family.** No BLOCK entry, no flow-control
   entry, no remove, modify or clear (`0x000E`–`0x0010`), and never table
   type 4: the periodic-message table is a transmit the firmware would
   repeat on its own, and the product has no periodic transmit. The entry's
   subtype, rule, mask and pattern are constants in one function, not
   parameters.
3. **The entry lives and dies with its channel.** It is added after every
   open; there is no removal command; the close is its end. Whether the
   firmware frees it at the close is `UNKNOWN`, so the bench gate opens,
   adds and closes fifty times and must see every entry accepted.
4. **A refused entry fails the open, in the firmware's words.** A non-zero
   status or any text after it closes the channel and ends the operation
   with the status, its name and the firmware's text: "the adapter refused
   the receive filter", not a silent two-second timeout. Without an entry
   nothing can be heard, so going on would only hide the cause.
5. **Recorded, as `ADR-0042` records the acknowledgement.** Each entry's
   format, status, name and the four bytes returned go into the operation's
   trace and into every read record's `adapterTrace`. Indications are
   counted by status word, not only the last one, so a lost-frame
   indication (`0x119` iMsgRxQueueOvflw) is visible once frames flow on a
   busy bus.
6. **Every status word carries its name.** Traces, error words and the
   printed report show the word with its name from the library's table —
   `0x00000106 iMsgTxDone` — and "unnamed" for a word the table does not
   have. The table is that library build's (1.1.16); it is data in the
   adapter crate, not knowledge of a vehicle.
7. **The bench answers as the firmware does.** A PASS entry is accepted
   with status 0 and a four-byte word; a malformed rule byte draws `0x202`
   with "FilterAdd: Invalid Filter type"; an unknown table type draws
   `0x200` with "CanTableAdd: Unsupported or Invalid table type". The bench
   vehicle hands a channel its frames only once a PASS entry is on it — the
   hypothesis of this record made executable and labelled as such, as
   `ADR-0042` did with the indication. The entry and its answer of
   `pass_filter_hs.txt` are a golden test byte for byte.
8. **If the car still sends nothing, no more guesses.** Zero frames in a
   listen-only capture with the ignition on and the entry accepted takes
   the hypothesis out. The next step is then the vendor library's own
   session captured on Windows 10 (the virtual machine or the tester's
   laptop, the owner's call), not another command tried on the car.
9. **The guard is loosened for exactly this.** `scripts/check-architecture.mjs`
   gets a rule over `mongoose-jlr` and `bench-vehicle`: `0x000D` is built
   in one function; no constructor names `0x000E`, `0x000F`, `0x0010`, a
   BLOCK rule or the periodic table; the entry's fields are constants. It
   lands in the commit that adds the entry.

Narrow filters — the module's response identifier as the pattern, mask
`0x7FF` — are not decided here. Whether the firmware compares a non-zero
pattern in the byte order the record carries can only be seen on a bus
with frames; they get an amendment once frames flow and a busy bus is
shown to cost anything.

## Validation

- `IMPLEMENTED` / `FIXTURE_TESTED`: the golden entry and answer; the bench
  silent on a channel without an entry and speaking on one with it; a
  refused entry ending the open in the firmware's words with the channel
  closed; the third session's shape replayed with the entry accepted; the
  trace and `adapterTrace` carrying the entries, the counted indications
  and the names; every opener getting the entry.
- `HARDWARE_CONFIRMED` — **the gate before the tester gets the build**, on
  the owner's bare adapter in USB, nothing on the OBD side, when he says
  so: on `hs-can` and `ms-can`, on a diagnostic and a listen-only channel,
  the 11-bit and the 29-bit entries accepted with status 0; fifty
  open–entry–close cycles on one connection, every entry accepted; a module
  read and a capture whose records carry the entries and a clean close.
  What the bare adapter cannot show: reception.
- `VEHICLE_CONFIRMED`: the tester's car, ignition on — a listen-only
  capture of HS-CAN and of MS-CAN, then "Check all modules". Frames in the
  captures confirm the entry as the missing piece; a module's answer
  confirms the whole path. Zero frames with the entry accepted is decision
  8. Either way the session settles the question.

## Consequences

- If the hypothesis holds, this is the first build in which a module can be
  heard, and the capture becomes a capture.
- On a busy bus every frame reaches the host while a channel is open. The
  reads already discard other identifiers; the trace's inbound count will
  run into thousands per read, and a lost-frame indication says when
  narrowing has become worth an amendment.
- Every CAN open costs one or two more command exchanges, a few
  milliseconds each.
- The bench changes behaviour: without the entry its vehicle is silent, so
  every test that opens a channel goes through the entry.
- The research's line "No filter/control command is enabled in the JLR
  runtime implementation" is out of date once this is built, and is
  corrected in the same change.
- No safety class changes and `SAFETY_BOUNDARIES.md` gets no row: the entry
  selects what the adapter hands up and transmits nothing; it is part of
  opening a channel, not an operation.
- What `ADR-0042` left undecided for want of evidence — a filter table
  entry — is decided here. Still undecided, for the same reason: any value
  or configuration command after the open, `cOpenDevice`, flow-control
  entries, narrow filters.

## Built, 2026-11-14

Decisions 1 to 7 and 9 were built the day the record was accepted, with
both entries, 11-bit and 29-bit, in the build until the gate says
otherwise:

- `passive.rs` builds the entry in one function, its subtype, rule, mask
  and pattern constants, and reads the firmware's answer without judging
  it; the recorded entry and answer of `pass_filter_hs.txt` are a golden
  test byte for byte, the type sweep's refusal another.
- `device.rs` adds the entries after the pins in the one function every
  CAN channel is opened by, records each in the trace with its word, and
  closes the channel on a refused one with the firmware's words
  (`ProtocolError::ReceiveFilterRefused`). The trace counts indications by
  status word.
- `status.rs` holds the library's table; every status word in a trace or
  an error is said with its name, and a word the table does not have is
  "unnamed".
- The bench answers the entry as the firmware did and hands a channel its
  vehicle's frames only through a pass entry.
- The shell writes the entries, the acknowledgement's name and the
  indications by status into every read record's `adapterTrace` (new fields,
  read as empty from older session files), and the entries into a
  capture's provenance.
- The probe tool prints the entries of a passive capture and has a gate
  mode, `--filter-cycles <route> <count>`: listen-only opens and closes on
  one connection, nothing listened for, nothing transmitted.
- The architecture guard has decision 9's rule; it was shown to fail on a
  periodic subtype put in the PASS constant's place.

84 tests in `mongoose-jlr` (74 before this change), 511 in the workspace, clippy and the formatting clean, the architecture guard clean.
`IMPLEMENTED` / `FIXTURE_TESTED`.

## The gate on the bare adapter, 2026-11-14

The owner's adapter, USB only, nothing on the OBD side, the product's own
code through the probe tool (`docs/evidence/mongoose-probe-2026-11-14/`,
§4 of its README): 25 listen-only opens on `hs-can` and 25 on `ms-can`,
then 200 and 200 more on `hs-can`, every one with both entries accepted
with status 0; a 20-second listen-only capture of `ms-can` with both
entries, zero frames, a clean close. The 29-bit entry stays in the build.
450 opens did not fill the firmware's table; the word an accepted entry
returns rose and fell between `0x01C0` and `0x91C4` and is still unknown.
Listen-only channels on both buses, the 29-bit flag and two entries on one
channel are `HARDWARE_CONFIRMED`.

The installer's gate followed the same day on build 1.2.8 (commit
8e635bb), the owner's bare adapter, the X250 of MY08 described: "Check all
modules" — 27 reads, 15 on HS-CAN and 14 on MS-CAN — a live run of two
samples and a listen-only capture of each bus. Every one of the 29 read
records carries both entries accepted with status 0 on a diagnostic
channel, the transmit acknowledged (`0x00000100 eMsgQueued`), zero inbound
frames and a clean close; both captures carry both entries. The diagnostic
channel with both entries is `HARDWARE_CONFIRMED` on both buses. What the
bare adapter cannot show — reception — is the tester's car.

## Amendment, 2026-11-30: the narrow entry — the module's own identifier, with the pass-all entry as the fallback; recovery after the adapter chokes

- Status: **Accepted, 2026-11-30** — written first, on the owner's word
  («так, починай з поправки до ADR-0043»), before any code; accepted the
  same day («Приймаю, роби»).

### What the car showed, 2026-11-30

The first tester's session on build 1.2.11, his Discovery 4, two passes
of "Check all modules", the first with the ignition on and a low battery
(11.7 V on the header, 11.8 V on his meter — the voltage of `ADR-0030` is
`VEHICLE_CONFIRMED` by that pair), the second with the engine running
(14.78 V in the file). His words: «stuck on PCM for about 5 minutes»,
«everything is now failing to read», and with the engine running «still
very slow … IPC no answer. PCM is stuck again». The session file
(`prowlone-session-…025150.json`, 55 reads, 199 voltage asks) says what
happened:

- HS-CAN modules answered in 1–4 s each — ABS, ATCM, BCM, HCM, IPC, PBM —
  until the PCM: its read took **134 s** in the first pass and **147 s** in
  the second, ending "no response from ECU". During those reads the
  adapter handed the host about 7 inbound records a second; during a
  normal read on the same bus it hands 1,400 (CCM: 3,710 records in
  2.6 s). The adapter was not reading the bus; it was choking.
- The firmware said so once, in a stale answer to a table add at 13:25:50:
  status **`0x0204 eOutOfBuffers`**. It never sent the lost-frame
  indication decision 5 was watching for (`0x119 iMsgRxQueueOvflw`): the
  indications of the whole session are 1 × `0x106` per transmit and
  nothing else. The choke shows as silence and a late `0x204`, not as an
  indication.
- After the choke the close of the channel got no answer ("close failed:
  transport read timed out"), the channel stayed open on the adapter, and
  every later open of MS-CAN was refused with **`0x0E eDeviceInUse:
  Can2Open: SW_ISO15765 protocol already open`** — twenty modules in a row
  "CAN connection failed" with 0 inbound frames, which the interface drew
  as the car not answering. The stale-channel close of `open_route_internal`
  ran and timed out too: an adapter that has stopped answering is not
  recovered by one more command. The connector-voltage asks of `ADR-0030`
  failed in the same seconds ("transport read timed out"): the adapter was
  silent for everyone.
- The same shape is in his sessions of 2026-11-15 on 1.2.9 (`…105545`,
  `…518613`): ABS reads of 74 s and 156 s, RCM 33 s with a failed close,
  PCM 15–20 s — milder, with the engine off most of the time, and not
  understood then. This is not a regression of 1.2.11; it is the cost
  decision 1 accepted knowingly: "on a busy bus every frame reaches the
  host while a channel is open … a lost-frame indication says when
  narrowing has become worth an amendment". The bus has said it; the
  firmware said it in a different word.

Two things the file settles beside the fault: the module map's fitment
(`ADR-0044`'s `sdd_fitment`) draws his CCM and OCS as "optional, not
fitted?" on the car, grey, as his SDD does; and 39 modules are known,
39 reachable in the survey.

### Decision, continued

10. **A channel opened for one module's answer gets the narrow entry.**
    One PASS entry, subtype 0, rule 1, pattern length 4, in the format of
    the expected response identifier: mask `0x000007FF` and the identifier
    as the pattern for an 11-bit response, mask `0x1FFFFFFF` and the
    identifier for a 29-bit one, both words **big-endian in the record** —
    the order the vendor library's own filter path writes them, read
    statically on 2026-11-14 (the probe's README, §3: "as J2534 carries
    them, identifier words big-endian"), the one claim of that reading the
    bare adapter could not confirm. Every operation that opens a channel
    to hear one identifier takes it: the module read, the calibration
    read, each request of a live round, the service sequences, the J1979
    read. The listen-only capture keeps the pass-all pair of decision 1:
    hearing everything is what it is for. The entry is built in the one
    function beside the pass-all one, its subtype, rule and masks
    constants; decision 2 (nothing else from the table family) and
    decision 9's guard rule hold, the rule gaining the one constructor.
11. **The pass-all entry is the fallback, and the record says which one
    answered.** A narrow entry the firmware refuses — a non-zero status,
    `0x202` on the pattern, anything — closes the channel and the operation
    opens it again with the pass-all pair, once, and goes on; the refusal
    stands in the trace. A read that ends in no answer from the module
    behind a narrow entry is sent once more behind the pass-all pair — on
    a quiet bus a narrow entry passes nothing but the answer, so the only
    proof that the entry's byte order is wrong is an answer that comes
    through the pass-all pair and not through the narrow one. The trace and
    every record carry `receiveFilterMode` (`narrow` or `everything`) and
    `narrowFallback` (why the pass-all pair was used, or none). A silent
    optional module therefore costs two waits instead of one on this build;
    the first car session that shows the narrow entry answering lets a
    later line drop the second wait.
12. **Recovery, once per operation, recorded.** The adapter that has
    choked does not answer one more command, so one more command is not
    the recovery. (a) A close that times out marks the channel stale as
    today; if the stale close before the next open times out too, the
    transport is closed and reopened (the serial port), board-info asked,
    the firmware jumped to if the adapter came back in its bootloader
    (`ADR-0018`), and the open tried once more. (b) An open refused with
    `0x0E eDeviceInUse` closes both CAN channel tokens explicitly (`0x0501`,
    `0x1501`), whether or not the product believes them open, and tries
    the open once more; if that is refused too, (a). (c) A table add
    answered with `0x204 eOutOfBuffers` is treated as (b). Every recovery
    step and its outcome is in the trace and the record — `recovery`: what
    was tried, what the adapter answered — and one recovery per operation
    is the limit: after it the error stands in the firmware's words, and
    the interface says the adapter stopped answering and was reconnected,
    not that the car did not answer.
13. **The record times its stages.** `adapterTrace` gains milliseconds
    per stage — the open (board-info, the open, the pins), the entries,
    the transmit to its acknowledgement, the wait for the answer, the
    close — so the next file says where two minutes go: the serial read's
    own timeout is one second and the wait's budget two, and neither
    explains 134 s. Until a file says otherwise, where the time went on
    2026-11-30 is `UNKNOWN`; the candidates are the serial driver not
    honouring its timeout while the device stalls, and the close's wait
    through a backlog. The timings cost nothing and decide it.
14. **The connector voltage is not asked while the network check runs.**
    The interface pauses the ask of `ADR-0030` for the check as it does
    for a live run and a capture, and asks once when the check ends. An
    adapter that is choking is not helped by a third party knocking every
    five seconds, and the asks' failures in the file only repeated what
    the reads said.
15. **The second wait is dropped once a narrow entry has answered on this
    adapter (added 2026-12-01).** Decision 11's second attempt exists for
    one uncertainty: whether the firmware reads the pattern in the order
    the entry is written. An answer that comes through a narrow entry
    settles it for the adapter in hand, for every channel and both
    identifier lengths alike, since the four pattern bytes are one field.
    So, from the first answer behind a narrow entry in a device session, a
    read that gets no answer behind its narrow entry is not sent again: the
    record says `narrowFallback: "no answer behind the narrow entry; not
    sent again: a narrow entry has answered on this adapter"`, and the
    module is as silent as the car says. Before that first answer — a
    fresh connection, a car on which nothing has answered yet — decision
    11 stands as written. Why this and not the fitment map: the map is
    knowledge and the protocol crate may not read it; the proof the
    protocol needs is its own, one answer. What it costs: a module that
    would answer only behind the pass-all pair on a car where another
    module answered behind a narrow one — none is known, and the first
    session that shows one is the line to reopen this. Decided on the
    first session of 1.2.12 (2026-12-01): 28 answers behind narrow
    entries, 11 silent modules each paid the second wait, 22 s of 82.

### What this amendment does not decide

Flow-control entries; the periodic table (never); any value or
configuration command after the open; `cOpenDevice`; whether the firmware
frees entries at the close (decision 3's question stands — the narrow entry
makes the table one line shorter per open, and the gate's 200 cycles were
accepted either way); the tester's modules that did not answer behind the
pass-all pair for their own reasons (CCM, OCS, VIM, AHCM, FCDIM — optional
on his car, or woken through another module).

### Validation

- `IMPLEMENTED` / `FIXTURE_TESTED`: the narrow entry a golden test byte for
  byte beside the pass-all one; the bench matching an inbound identifier
  against a narrow entry's mask and pattern in big-endian order and
  handing a channel only the frames that pass, so a read behind a narrow
  entry sees its module's answer and nothing else; a bench scenario in
  which narrow entries pass nothing, so the fallback of decision 11 is
  exercised end to end and the record names it; a bench scenario in which
  a close goes unanswered and the next open draws `0x0E`, so the recovery
  of decision 12 runs through the whole stack and the record names it; the
  stage timings present in every record; the interface pausing the voltage
  ask for the check.
- `HARDWARE_CONFIRMED`, on the owner's bare adapter in USB, when he says so
  and not before: a narrow entry accepted with status 0 on `hs-can` and
  `ms-can`, 11-bit and 29-bit. What the bare adapter cannot show: whether
  the pattern's byte order is the firmware's. Not a gate: decision 11 makes
  the build safe without it.
- `VEHICLE_CONFIRMED`: the tester's next session — a full pass with the
  engine running in which the reads' records say `narrow` answered, no
  `0x204`, no `0x0E`, and the PCM answers in seconds as it did on
  2026-11-15 with the engine off.
- Decision 15: `FIXTURE_TESTED` by a scripted exchange — one answer behind
  a narrow entry, then a silent module not sent again, the record saying
  so; `VEHICLE_CONFIRMED` when a session file shows the silent modules'
  records carrying that line and the pass shorter by their second wait.

## Built, 2026-11-30

Decisions 10 to 14 were built the day the amendment was accepted:

- `passive.rs` builds the narrow entry beside the pass-all one
  (`narrow_entry_request`): the same record, the mask `0x7FF` or
  `0x1FFFFFFF` and the identifier as the pattern, both big-endian; a golden
  test checks the sixteen bytes for an 11-bit and a 29-bit identifier and
  that the pass-all record is unchanged byte for byte. The guard counts two
  builders now and requires the masks.
- `device.rs`: `ReceiveFilter` (`Everything` or `Narrow(id)`) is a parameter
  of every open; a diagnostic read, a service sequence, a keep-alive and the
  calibration read open narrow, the J1979 read (functional, several
  responders) and the listen-only capture open behind the pass-all pair.
  `open_narrow_or_everything` is decision 11's refusal fallback; the reads
  carry the no-answer fallback and `merge_fallback_trace` keeps the first
  attempt's entries, counts and indications in front of the second's with
  `narrow_fallback` saying why. A write is never sent twice: the service
  paths take the refusal fallback alone. `open_once` turns `0x0E` on the
  open and `0x204` on an entry into the stuck adapter's words,
  `free_can_channels` closes `0x0501` and `0x1501` and records each
  answer, and a second refusal is `ProtocolError::AdapterStuck`; a stale
  close that times out again is `ProtocolError::AdapterUnresponsive`. The
  trace carries `receive_filter_mode`, `narrow_fallback`, `recovery` and
  `stage_ms` (the open, the entries, the wait less the acknowledgement,
  the close); each entry says `narrow 0x7E8` or `pass`.
- The shell's `AdapterService` runs every CAN operation through
  `with_reconnect`: on `AdapterUnresponsive`, `AdapterStuck` or a transport
  timeout at the open — nothing sent to the car — it closes and opens the
  transport again (the bench on its scenario), asks the board, sends the
  operation once more and prepends what it did to the record's `recovery`.
  `AdapterTrace` gains the four fields and the four stage times;
  `read_record` writes them.
- The bench matches a narrow entry's mask and pattern big-endian, as it
  already did, so a read behind one sees its module's answer alone;
  `BenchFaults` (`narrow_entries_pass_nothing`, `unanswered_closes`,
  `opens_refused_in_use`) lets a test make it a firmware that reads the
  pattern in another order, swallows closes or refuses opens as already
  open; the shell's backend hands them to its next bench connection once.
- The interface pauses the connector-voltage ask while the network check
  runs (decision 14).
- Tests: in `mongoose-jlr`, the narrow record's bytes; a refused narrow
  entry followed by the pass-all pair with the refusal in front; an open
  refused as in use freed and opened once more, and refused twice ending
  as the stuck verdict; a stale close timing out twice ending as the
  unresponsive verdict; the bench answering a read through the fallback
  when narrow entries pass nothing; the bench's choked adapter said
  unresponsive and its held channel freed; the replays of the two real-car
  sessions reshaped for the fallback's second wait. In the shell, the
  whole-stack test in which the bench swallows two closes, the service
  reconnects once, the read is sent again and answered, and the next read
  carries no recovery. 94 tests in `mongoose-jlr` (88 before), 35 in the
  shell's bench suite.

`IMPLEMENTED` / `FIXTURE_TESTED`. Not run on the bare adapter: the owner
has not asked for it, and decision 11 makes the build safe without it.
Where the 134 s went on 2026-11-30 stays `UNKNOWN` until a record with the
stage times says.

## Confirmed on a car, 2026-12-01

The tester's first session on 1.2.12, his L319 of MY10 with the engine
running: 39 reads in 82 s, 28 answered behind their narrow entries on
both buses — the PCM in 0.7 s where 1.2.11 had waited 134 s and 147 s —
with two to fifteen inbound frames per read; the 11 silent ones the same
11 as in every session of his since 1.2.7, all `optional` on the fitment
map, each sent once more behind the pass-all pair by decision 11 and
answered by nothing; that pair saw 4,070 frames in 2 s on HS-CAN with
the engine running and choked nothing. No `0x204`, no `0x0E`, no
unanswered close, no recovery; the stage times in every record; the
voltage ask paused for the 84 s of the check.

Decisions 10, 11, 13 and 14: `VEHICLE_CONFIRMED`, 11-bit identifiers on
`hs-can` and `ms-can`; the pattern's byte order is the firmware's.
Decision 12: `FIXTURE_TESTED`, not exercised. 29-bit identifiers not
exercised. The 134 s of 2026-11-30 was the wait behind the choked adapter.

## Built, 2026-12-01: decision 15

The device remembers the first answer that came through a narrow entry
(`narrow_answered`, set by the read, the service sequence and the
keep-alive alike); from then on a read that times out behind its narrow
entry is not closed, reopened and sent again — the record's
`narrowFallback` says "no answer behind the narrow entry; not sent again:
a narrow entry has answered on this adapter" and `receiveFilterMode` stays
`narrow`. Before that first answer, decision 11 runs as before, and so do
the bench's fallback scenario and the two real-car replays. One scripted
test: an answer behind the narrow entry, then a silent module sent once,
nine writes and two narrow entries in all, no pass-all pair. 95 tests in
`mongoose-jlr`. `IMPLEMENTED` / `FIXTURE_TESTED`; the next session file
decides it — the silent modules' records carrying that line, the pass
shorter by their second wait (on the first tester's car, 22 s of 82).

## Amendment, 2026-12-15: an answer that breaks off is asked for once more

On the owner's word («Так, роби»), from the first tester's session of
2026-12-10 on 1.2.18. His PCM's configuration block `0xF105` gave its first
frame, the flow control went out and was acknowledged after 109 ms, and
nothing followed in five seconds. On 2026-11-15 the same car gave the same
block whole, 505 bytes; the next block of the same session, `0xF106`, came
whole. Decision 15 then withheld a second request, as it should for a silent
module - but this module was not silent.

**Decision 16.** A read whose answer began and did not finish is asked once
more: the route closed and opened anew on the same entries, so that a late
frame of the first answer is not taken for the second. The record's
`brokenAnswer` says after how many of how many bytes the answer broke off and
what asking again brought. A service operation is never sent twice, whatever
its answer did.

Why the PCM stopped is `UNKNOWN`. The laptop was slow enough that day for the
flow control to have gone out late, and the record has no time for it.

The trace also answers one more question, `reached_the_bus`: whether the
adapter said `iMsgTxDone` of any transmit of the operation. A module read
carries it as `requestReachedBus`. "No" is the adapter's silence and not a
verdict: a cable that does not reach the pair, a bus that is down and an
adapter that never says the word look the same.

`IMPLEMENTED` / `FIXTURE_TESTED`: one scripted test, 96 in `mongoose-jlr`.

## Amendment, 2026-12-16: the cable is taken up again by itself

On the owner's word («спочатку повідом джефу що зараз буде 20 версія і зроби
повідомлення що ми поправимо»), from the first tester's second session of
2026-12-15 on 1.2.19. He had read his Discovery 4, moved the cable to an
F-Type with the application running, and checked every module. All 31 failed
to open the bus with Windows' own `The device does not recognize the command.
(0x80070016)`, 81 readings of the connector voltage failed with it, and the
panel said connected throughout. By his words SDD read the same car through
the same cable.

What the error says is that the path was still in the system's list while
everything opened on it before was dead. That the cable restarted on USB when
it changed cars is the reading of it and not a measurement. Decision 12 takes
up again an adapter that does not answer; this it took for the module's own
failure.

**Decision 17.** A link that fails at the open - the system refuses the call,
or the port is closed - is taken up again as decision 12 takes up a silent
adapter: once per operation, the request sent once more, the record saying so.

- The cable is the same one by its serial number, on whatever port the system
  lists it now; where it has none, by the port it was on.
- The connector voltage, asked every few seconds, does the same, so that the
  cable is usually back before anybody asks the car anything.
- A cable that is not there is said to be disconnected, and is connected again
  by the first discovery that sees it. One that does not answer yet is tried
  again at the next; one another application holds is said to be held, and not
  fought over. A disconnect asked for, or another adapter connected, ends it.
- A read that left no cable behind is the adapter's failure and not the
  module's, with what the system said of it. The check of every module stops
  there, says how many modules were asked, and draws nothing on the one that
  met the missing cable.

`IMPLEMENTED` / `FIXTURE_TESTED`: the stand-in adapter's link dies after a
read, and the next read, and the voltage, are answered through the whole
stack; a cable gone, back on another port, still starting up, and held by
another application; the check that stops. Not yet seen on a cable moved
between two cars.

## Amendment, 2026-12-22: one exchange has a limit, and a session is the one asked for

From the outside review of the day (journal, 2026-12-22), on the owner's «Так, далі».

1. **One exchange ends at its limit, however often the module says it is still
   working.** Each ResponsePending (`0x78`) restarted the wait at five seconds, with
   nothing above it: a module that said it for ever held the cable for ever, and the
   window looked hung. The limit is 30 s over all the waits of one exchange, of a
   UDS read, a clear, a routine's step and an OBD read alike; a routine's start is
   given its own time from SDD's data, and one wait more, where that is longer. A
   module that gives up nothing within it is recorded as not answering.
2. **A session is opened only by its own answer.** Before the clear or a routine was
   sent, the answer to the request for the extended session, or for the default one,
   was taken for the session if it was positive at all. It is now taken only where it
   is `50` with the session's own number; anything else ends the operation before it
   is sent, as the reading behind a gateway already did.

`IMPLEMENTED` / `FIXTURE_TESTED`: the transport's tests - a module that answers
"wait" past the limit and then answers is given up at the limit; an answer that names
another session sends nothing after it. No car has said "wait" for long yet.

## Amendment, 2026-12-22 (night): a command is not sent again after a reconnect

From the second outside review of the day (journal, 2026-12-22, night), finding 01.
Decision 12 took the cable up again and sent the operation once more where the
adapter stopped answering before anything was sent, and decision 17 did it where the
link itself had died; the clear, a routine's steps and the first module behind a
gateway went through the same way. A command is now sent once, over the link it was
confirmed on and compared under the lock it is sent under: where its channel does not
open the cable is taken up again for what follows, the command is not sent again, and
the link that comes back is another one (`ADR-0036`, amended the same night). A read
is still sent once more after a reconnect, as decision 12 has it: it is a question.

`IMPLEMENTED` / `FIXTURE_TESTED`: the bench's link dies after the read's close, and
the clear that follows sends nothing; on the link that comes back it is sent once.

## Amendment, 2026-12-25: a module that says it is busy is asked again

On the owner's «Так, робимо», from the first tester's session of 2026-12-23 on
1.2.27: the parking brake module of his X152 answered the question for its fault
codes with `7F 19 21` - busy, repeat the request - and this product took the word
for a refusal, the one such answer among the 597 in the testers' files. The module
has refused nothing with it: it has not taken the question and asks for it again.

SDD sends the same request again, on CAN (ISO 14229) and on KWP2000 alike, a tenth
of a second after the word and for five seconds unless it is told otherwise. Its DS2
gives no such time.

**Decision 18.** A read answered `0x21` is put again after 100 ms, for as long as
five seconds from the first such answer: a module's identifiers and fault codes, the
reads behind a gateway, the standard OBD services and KWP2000. What the module says
at the end of that time stands; if it is silent when asked again, "busy" stands, for
the module is there. The record's `busyAnswers` says how often it was. A service
operation goes out once, whatever is said to it: the clear, a routine's start and its
steps, a gateway's mode and the sessions around it.

`IMPLEMENTED` / `FIXTURE_TESTED`: a module busy twice and then free, on each of the
four ways; one that is busy on and on, and one that falls silent; a clear answered
"busy", sent once on CAN and on KWP2000. No car has been asked again yet.
