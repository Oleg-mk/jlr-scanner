# Captured fixtures

Sanitized real captures belong here only with provenance and validation
metadata.

## `l319_my10_fault_code_pass_and_clear_2026-12-03.json`

A tester's session on build 1.2.14, placed here with his consent: an
L319 of MY10, V8NA, car standing, ignition on, engine off. Forty-two
exchanges in the order they happened - the fault-code read of one module
(`19 02 AF`), the clear of its codes (`14 FF FF FF`, answered `54`), the
read after it, then the read of each of the 39 modules the survey named:
28 answered, 11 were silent, eight codes were left on the car. Each
exchange has the request, the identifiers, the route, the module's answer
byte for byte, the pending answers counted, and what the adapter's trace
counted around it - the receive entry, the acknowledgement, the transmits,
the indications, the frames delivered.

**Class: `captured`.** The modules' answers are the car's. The adapter is
summarised, not recorded: a session report keeps counts and status words,
not the bytes between the application and the cable.

**Removed:** the tester, his machine, the adapter's serial number and port,
the library's folder and issue, the session's identifier, and the wording
of the codes, which is the library's and not the car's. The codes
themselves are spelled from the answer's bytes.

**Used by** `crates/mongoose-jlr/tests/captured_session_replay.rs`, which
sends the same requests through the adapter stack over the bench transport
to a vehicle that answers with these bytes, and requires every exchange and
every count of the trace to come out as it did on the car.

**Made by** `scripts/session_to_fixture.py` from the session report, and
made again byte for byte by the same command (`.gitattributes` keeps the
file's line endings as written):

    python scripts/session_to_fixture.py SESSION.json FIXTURE.json         --name l319-my10-fault-code-pass-and-clear-2026-12-03         --captured-on 2026-12-03         --conditions "car standing, ignition on, engine off"

The script refuses a bench session, looks for every private value of the
report in the fixture's text before writing it, and says what it left out.
A report goes through it only when its owner has agreed to publication.
