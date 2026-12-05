"""A session report a car answered, reduced to a replay fixture.

    python scripts/session_to_fixture.py SESSION.json FIXTURE.json \
        --name l319-my10-fault-code-pass-and-clear-2026-12-03 \
        --captured-on 2026-12-03 \
        --conditions "car standing, ignition on, engine off"

The fixture keeps the exchanges in the order they happened - every
fault-code read and every clear of the codes - with the request, the
identifiers, the route, the module's answer byte for byte, the pending
answers counted, and what the adapter's trace counted around each read. It
is what `crates/mongoose-jlr/tests/captured_session_replay.rs` replays.

It keeps nothing that names a person, a machine, a cable or a folder: not
the adapter's serial number or port, not the library's folder or issue, not
the session's identifier, and not the wording of the codes, which is the
library's and not the car's. The codes are spelled from the answer's bytes.
Before the fixture is written, every one of those values in the report is
looked for in the text, and finding one stops the run with nothing written.

A session report holds the modules' answers and a summary of the adapter,
not the bytes between the application and the cable, so neither does the
fixture. What the report holds and this does not convert - identifier
reads, live runs, routines, the other records - is listed when the run
ends, by count; nothing is dropped without being said.

Use it only on a report whose owner has agreed to it being published.
"""
import argparse
import json
import sys

SCHEMA = "prowlone.captured-session-replay"
SCHEMA_VERSION = 1

# The records of a session report this does not convert, named so that the
# run can say how many of each it left out.
OTHER_RECORDS = [
    "captures",
    "calibration_reads",
    "standard_obd_reads",
    "live_read_runs",
    "mileage_surveys",
    "module_passports",
    "ccf_reads",
    "battery_reads",
    "routine_runs",
]


def fault_codes(raw):
    """SAE J2012 form of the records of a `59 02` answer, from the bytes alone."""
    if raw is None:
        return None
    answer = bytes.fromhex(raw.replace(" ", ""))
    if answer[:2] != b"\x59\x02":
        raise SystemExit(f"not a fault-code report: {raw}")
    records = answer[3:]
    if len(records) % 4:
        raise SystemExit(f"a fault-code report with a partial record: {raw}")
    codes = []
    for at in range(0, len(records), 4):
        high, middle, failure_type, status = records[at : at + 4]
        codes.append(
            {
                "code": "%s%X%X%02X" % ("PCBU"[high >> 6], (high >> 4) & 3, high & 0xF, middle),
                "failure_type": "%02X" % failure_type,
                "status": "0x%02X" % status,
            }
        )
    return codes


def adapter_trace(trace):
    """The counts and status words of the trace. A report of an earlier build
    has fewer of them; what it does not hold is null here, never a guess."""
    if trace is None:
        return None
    return {
        "receive_filter_mode": trace.get("receiveFilterMode"),
        "narrow_fallback": trace.get("narrowFallback"),
        "acknowledgement_status": trace.get("acknowledgementStatus"),
        "transmits": trace.get("transmits"),
        "indications": trace.get("indications"),
        "indications_by_status": trace.get("indicationsByStatus"),
        "inbound_frames": trace.get("inboundFrames"),
        "stale_frames": trace.get("staleFrames"),
        "dropped_frames": trace.get("droppedFrames"),
        "recovery": trace.get("recovery"),
        "close_error": trace.get("closeError"),
    }


def is_fault_code_read(read):
    return read.get("protocol") == "ISO14229" and (read.get("requestPayload") or "").startswith("19 02")


def read_exchange(read):
    return {
        "kind": "read_fault_codes",
        "ecu_family": read["ecuFamily"],
        "logical_bus": read["logicalBus"],
        "route": read["backendRoute"],
        "request_id": read["requestId"],
        "response_id": read["expectedResponseId"],
        "request": read["requestPayload"],
        "pending_responses": read["pendingResponses"],
        "response": read["rawDiagnosticResponse"],
        "outcome": read["timeoutOrErrorCategory"] or "ANSWERED",
        "fault_codes": fault_codes(read["rawDiagnosticResponse"]),
        "adapter_trace": adapter_trace(read.get("adapterTrace")),
    }


def is_plain_clear(clear):
    """A clear the module answered in one exchange over UDS, as the replay sends it."""
    return (
        clear.get("protocol") == "ISO14229"
        and clear.get("before") is not None
        and clear.get("exchanges") == [[clear["request_payload"], clear["raw_diagnostic_response"]]]
    )


def clear_exchange(clear):
    before = clear["before"]
    return {
        "kind": "clear_fault_codes",
        "ecu_family": clear["ecu_family"],
        "logical_bus": before["logicalBus"],
        "route": clear["route_id"],
        "request_id": before["requestId"],
        "response_id": before["expectedResponseId"],
        "request": clear["request_payload"],
        "pending_responses": 0,
        "response": clear["raw_diagnostic_response"],
        "outcome": "ANSWERED",
        "session": clear["session"],
    }


def private_values(report):
    """Every value of the report that must not reach a published file."""
    values = set()
    adapter = report.get("adapter") or {}
    for device in [adapter.get("adapter") or {}] + list(adapter.get("adapters") or []):
        values.update([device.get("serialNumber"), device.get("port")])
    values.add(adapter.get("selectedAdapterPort"))
    library = report.get("library") or {}
    values.add(library.get("directory"))
    issue = library.get("issue") or {}
    values.update([issue.get("issuedTo"), issue.get("issueCode")])

    def session_ids(node):
        if isinstance(node, dict):
            for key, value in node.items():
                if key in ("sessionId", "session_id") and isinstance(value, str):
                    values.add(value)
                else:
                    session_ids(value)
        elif isinstance(node, list):
            for item in node:
                session_ids(item)

    session_ids(report)
    return {value for value in values if isinstance(value, str) and len(value) >= 4}


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("session", help="the session report, as the application saved it")
    parser.add_argument("fixture", help="where the fixture is written")
    parser.add_argument("--name", required=True, help="the fixture's name, in lower case with hyphens")
    parser.add_argument("--captured-on", required=True, help="the day of the session, YYYY-MM-DD")
    parser.add_argument("--conditions", required=True, help='the car\'s state, e.g. "car standing, ignition on, engine off"')
    arguments = parser.parse_args()

    with open(arguments.session, encoding="utf-8") as source:
        report = json.load(source)
    if report.get("session_mode") != "real":
        raise SystemExit("not a session with a car: the bench's answers are synthetic and are never a captured fixture")

    reads = report.get("module_reads") or []
    clears = report.get("dtc_clears") or []
    events = [(read["timestampUnixMs"], read_exchange(read)) for read in reads if is_fault_code_read(read)]
    events += [(clear["timestamp_unix_ms"], clear_exchange(clear)) for clear in clears if is_plain_clear(clear)]
    if not events:
        raise SystemExit("nothing to convert: no fault-code read and no clear in this report")
    events.sort(key=lambda event: event[0])
    began = events[0][0]
    exchanges = [
        {"order": order, "offset_ms": at - began, **exchange}
        for order, (at, exchange) in enumerate(events, 1)
    ]

    vehicle = reads[0]["vehicle"] if reads else clears[0]["vehicle"]
    adapter_model = reads[0]["adapterModel"] if reads else clears[0]["adapter_model"]
    fixture = {
        "schema": SCHEMA,
        "schema_version": SCHEMA_VERSION,
        "fixture_class": "captured",
        "name": arguments.name,
        "metadata": {
            "vehicle_program": vehicle["vehicleProgram"],
            "model_year": vehicle["modelYear"],
            "year_breakpoint": vehicle["yearBreakpoint"],
            "powertrain": vehicle["powertrain"],
            "captured_on": arguments.captured_on,
            "application_version": report["application_version"],
            "adapter_model": adapter_model,
            "evidence": "a tester's session report, with his consent: every request the application sent and every answer the vehicle's modules gave, with what the adapter's trace counted around each; "
            + arguments.conditions,
            "removed": "the tester, his machine, the adapter's serial number and port, the library's folder and issue, the session's identifier, the wording of the codes",
            "validation": "captured_module_answers_adapter_trace_summarised_not_raw_adapter_bytes",
        },
        "exchanges": exchanges,
    }
    text = json.dumps(fixture, indent=2, ensure_ascii=True) + "\n"

    found = sorted(value for value in private_values(report) if value in text)
    if found:
        raise SystemExit(f"not written: {len(found)} private value(s) of the report are in the fixture's text")

    with open(arguments.fixture, "w", encoding="utf-8", newline="\n") as target:
        target.write(text)

    answered = sum(1 for exchange in exchanges if exchange["response"] is not None)
    print(f"{len(exchanges)} exchanges written, {answered} answered, {len(exchanges) - answered} silent")
    left_out = {
        "module reads that are not a UDS fault-code read": len(reads) - sum(map(is_fault_code_read, reads)),
        "clears that are not one UDS exchange": len(clears) - sum(map(is_plain_clear, clears)),
    }
    left_out.update({name: len(report.get(name) or []) for name in OTHER_RECORDS})
    for name, count in left_out.items():
        if count:
            print(f"left out: {count} {name}")


if __name__ == "__main__":
    sys.exit(main())
