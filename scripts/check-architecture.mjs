import { readFile, readdir } from "node:fs/promises";
import { extname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { mapFailures } from "./capability-map.mjs";

const root = new URL("../", import.meta.url);

const manifestRules = [
  ["crates/core-types/Cargo.toml", ["tauri", "serialport", "tokio", "reqwest", "rusqlite"]],
  ["crates/app-contracts/Cargo.toml", ["tauri", "serialport", "tokio", "reqwest"]],
  // ADR-0047: the application core holds no shell; whichever application
  // holds the core brings its own platform.
  ["crates/app-core/Cargo.toml", ["tauri", "react", "frontend"]],
  ["crates/knowledge/Cargo.toml", [
    "tauri",
    "react",
    "frontend",
    "serialport",
    "tokio",
    "reqwest",
    "rusqlite",
    "mongoose-jlr",
    "transport-api",
    "transport-serial",
    "transport-replay",
    "diagnostic-simulator",
    "diagnostic-environment",
    "diagnostic-execution",
    "diagnostics-core",
    "obd-j1979",
    "isotp",
    "uds",
    "ds2",
    "kwp2000",
    "windows",
    "winreg",
  ]],
  ["crates/diagnostic-environment/Cargo.toml", [
    "tauri",
    "react",
    "frontend",
    "serialport",
    "tokio",
    "reqwest",
    "rusqlite",
    "mongoose-jlr",
    "transport-api",
    "transport-serial",
    "transport-replay",
    "diagnostic-simulator",
    "diagnostic-execution",
    "diagnostics-core",
    "obd-j1979",
    "isotp",
    "uds",
    "ds2",
    "kwp2000",
    "windows",
    "winreg",
  ]],
  ["crates/obd-j1979/Cargo.toml", [
    "tauri",
    "react",
    "frontend",
    "mongoose-jlr",
    "knowledge",
    "diagnostic-environment",
    "diagnostic-execution",
    "diagnostics-core",
    "transport-api",
    "transport-replay",
    "transport-serial",
    "diagnostic-simulator",
    "isotp",
    "uds",
    "ds2",
    "kwp2000",
    "windows",
  ]],
  ["crates/diagnostic-execution/Cargo.toml", [
    "tauri",
    "react",
    "frontend",
    "mongoose-jlr",
    "transport-serial",
    "diagnostics-core",
    "uds",
    "ds2",
    "kwp2000",
    "windows",
    "winreg",
  ]],
  ["crates/report-intake/Cargo.toml", [
    "tauri",
    "react",
    "frontend",
    "serialport",
    "tokio",
    "reqwest",
    "rusqlite",
    "mongoose-jlr",
    "transport-serial",
    "transport-api",
    "transport-replay",
    "diagnostics-core",
    "diagnostic-execution",
    "uds-execution",
    "uds",
    "ds2",
    "kwp2000",
    "isotp",
    "obd-j1979",
    "windows",
  ]],
  ["crates/diagnostic-session/Cargo.toml", [
    "tauri",
    "react",
    "frontend",
    "serialport",
    "tokio",
    "reqwest",
    "rusqlite",
    "mongoose-jlr",
    "transport-serial",
    "diagnostics-core",
    "obd-j1979",
    "windows",
    "winreg",
  ]],
  ["crates/uds-execution/Cargo.toml", [
    "tauri",
    "react",
    "frontend",
    "mongoose-jlr",
    "transport-serial",
    "diagnostics-core",
    "obd-j1979",
    "windows",
    "winreg",
  ]],
  // ADR-0029 slice B: the K-line execution crate compiles a plan into bytes
  // and reads bytes back. No transport, no adapter, no UDS, no shell.
  ["crates/kline-execution/Cargo.toml", [
    "tauri",
    "react",
    "frontend",
    "serialport",
    "mongoose-jlr",
    "transport-api",
    "transport-serial",
    "transport-replay",
    "diagnostics-core",
    "obd-j1979",
    "isotp",
    "uds",
    "uds-execution",
    "windows",
    "winreg",
  ]],
  ["crates/mongoose-jlr/Cargo.toml", ["tauri", "react", "frontend", "serialport", "transport-serial", "windows", "winreg"]],
  ["crates/jlr-profiles/Cargo.toml", [
    "tauri",
    "react",
    "frontend",
    "serialport",
    "mongoose-jlr",
    "transport-api",
    "transport-serial",
    "transport-replay",
    "diagnostic-simulator",
    "diagnostic-execution",
    "diagnostics-core",
    "obd-j1979",
    "isotp",
    "uds",
    "ds2",
    "kwp2000",
    "windows",
    "winreg",
  ]],
  ["crates/transport-serial/Cargo.toml", ["tauri", "react", "frontend", "mongoose-jlr", "diagnostics-core", "uds", "ds2", "kwp2000", "isotp", "knowledge"]],
  ["crates/transport-api/Cargo.toml", ["tauri", "react", "frontend", "mongoose-jlr", "diagnostics-core", "uds", "ds2", "kwp2000", "isotp", "knowledge"]],
  ["crates/transport-replay/Cargo.toml", ["tauri", "react", "frontend", "mongoose-jlr", "diagnostics-core", "uds", "ds2", "kwp2000", "isotp", "knowledge", "windows"]],
  ["crates/isotp/Cargo.toml", ["tauri", "react", "frontend", "mongoose-jlr", "diagnostics-core", "uds", "ds2", "kwp2000", "knowledge", "windows"]],
  ["crates/uds/Cargo.toml", ["tauri", "react", "frontend", "mongoose-jlr", "diagnostics-core", "isotp", "knowledge", "windows"]],
  // ADR-0029: the K-line protocol crates know a frame and nothing else — no
  // transport, no knowledge, no adapter, no other protocol.
  ["crates/ds2/Cargo.toml", ["tauri", "react", "frontend", "serialport", "tokio", "reqwest", "rusqlite", "mongoose-jlr", "transport-api", "transport-serial", "transport-replay", "diagnostic-simulator", "diagnostic-environment", "diagnostic-execution", "diagnostics-core", "knowledge", "sdd-ingest", "obd-j1979", "isotp", "uds", "kwp2000", "windows", "winreg"]],
  ["crates/kwp2000/Cargo.toml", ["tauri", "react", "frontend", "serialport", "tokio", "reqwest", "rusqlite", "mongoose-jlr", "transport-api", "transport-serial", "transport-replay", "diagnostic-simulator", "diagnostic-environment", "diagnostic-execution", "diagnostics-core", "knowledge", "sdd-ingest", "obd-j1979", "isotp", "uds", "ds2", "windows", "winreg"]],
  ["crates/diagnostic-simulator/Cargo.toml", ["tauri", "react", "frontend", "mongoose-jlr", "diagnostics-core", "knowledge", "windows"]],
  // ADR-0020: the vehicle on the bench answers from the library and never sees the adapter protocol or the shell.
  ["crates/bench-vehicle/Cargo.toml", ["tauri", "react", "frontend", "mongoose-jlr", "transport-serial", "serialport", "windows", "winreg"]],
  ["crates/diagnostics-core/Cargo.toml", ["tauri", "react", "frontend", "mongoose-jlr", "knowledge", "windows"]],
  ["crates/sdd-ingest/Cargo.toml", [
    "tauri",
    "react",
    "frontend",
    "serialport",
    "tokio",
    "reqwest",
    "rusqlite",
    "mongoose-jlr",
    "transport-api",
    "transport-serial",
    "transport-replay",
    "diagnostic-simulator",
    "diagnostic-environment",
    "diagnostic-execution",
    "diagnostics-core",
    "obd-j1979",
    "jlr-profiles",
    "isotp",
    "uds",
    "ds2",
    "kwp2000",
    "windows",
    "winreg",
  ]],
];

async function sourceFiles(directory) {
  const entries = await readdir(directory, { withFileTypes: true });
  const files = [];
  for (const entry of entries) {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) files.push(...(await sourceFiles(path)));
    else if ([".ts", ".tsx", ".js", ".jsx"].includes(extname(entry.name))) files.push(path);
  }
  return files;
}

async function rustFiles(directory) {
  const entries = await readdir(directory, { withFileTypes: true });
  const files = [];
  for (const entry of entries) {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) files.push(...(await rustFiles(path)));
    else if (extname(entry.name) === ".rs") files.push(path);
  }
  return files;
}

const failures = [];

for (const [path, forbidden] of manifestRules) {
  const source = (await readFile(new URL(path, root), "utf8")).toLowerCase();
  for (const dependency of forbidden) {
    if (source.includes(dependency)) {
      failures.push(`${path} contains forbidden dependency: ${dependency}`);
    }
  }
}

// Both windows (ADR-0047): ProwlOne's and ProwlOne DX's, held to the same rules.
const frontendFiles = [];
for (const directory of ["apps/scanner/frontend/src/", "apps/dx/frontend/src/"]) {
  frontendFiles.push(...(await sourceFiles(fileURLToPath(new URL(directory, root)))));
}
for (const file of frontendFiles) {
  const source = (await readFile(file, "utf8")).toLowerCase();
  // The contract types the core generates for the interface (ADR-0045). Its
  // text is the core's own - a test in `app-contracts` fails while the file
  // differs from what the types declare - so a word of a field's name or of
  // its documentation is not an import (`acknowledgement` holds `knowledge`).
  // What it may never do is import anything at all.
  if (file.endsWith("contracts.generated.ts")) {
    if (/^\s*import\b|\brequire\(|\bfrom\s+["']/m.test(source)) {
      failures.push(`${file} must declare types only: it imports`);
    }
    continue;
  }
  for (const forbidden of [
    "crates/",
    "src-tauri",
    ".rs\"",
    "diagnostic-environment",
    "diagnostic-execution",
    "diagnostics-core",
    "knowledge",
    "obd-j1979",
    "isotp",
    "transport-api",
    "uds",
  ]) {
    if (source.includes(forbidden)) failures.push(`${file} imports Rust internals`);
  }
}

// Every file in the adapter crate and in the vehicle on the bench, not a
// list that a new file can fall outside of: bench.rs did, until 2026-09-12.
const transmitRuleFiles = [];
for (const directory of ["crates/mongoose-jlr/src/", "crates/bench-vehicle/src/"]) {
  transmitRuleFiles.push(...(await rustFiles(fileURLToPath(new URL(directory, root)))));
}
for (const path of transmitRuleFiles) {
  const source = await readFile(path, "utf8");
  for (const forbidden of [
    /pub\s+fn\s+send_can_frame\b/,
    /pub\s+fn\s+raw_can_tx\b/,
    /pub\s+fn\s+diagnostic_request\b/,
    /pub\s+fn\s+send_isotp\b/,
    /pub\s+fn\s+send_uds\b/,
    /pub\s+fn\s+send_raw\b/,
    /pub\s+fn\s+send_can\b/,
    /pub\s+fn\s+send_bytes\b/,
    /pub\s+fn\s+send_payload\b/,
    /pub\s+fn\s+execute_arbitrary\b/,
  ]) {
    if (forbidden.test(source)) failures.push(`${path} exposes forbidden vehicle TX API`);
  }
}

// ADR-0043, decision 9: the filter table's one command is the pass entry.
// `cTableAddEntry` is built in one function of passive.rs, with its subtype,
// rule, mask and pattern fixed; nothing in the adapter crate or the bench
// names the table's other commands, its BLOCK rule or its periodic-message
// type, which would be a transmit the firmware repeats on its own. Test code
// (after `#[cfg(test)]`) may write malformed entries to the bench.
const productionPart = (source) => source.split("#[cfg(test)]")[0];
let tableEntryBuilders = 0;
for (const path of transmitRuleFiles) {
  const source = productionPart(await readFile(path, "utf8"))
    .split(String.fromCharCode(10))
    .filter((line) => !line.trim().startsWith("//"))
    .join(String.fromCharCode(10));
  const builders = source.match(/command\([^;]*?\bTABLE_ADD_ENTRY\b(?!_)/g) ?? [];
  if (builders.length > 0 && !path.replace(/\\/g, "/").endsWith("crates/mongoose-jlr/src/passive.rs")) {
    failures.push(`${path} builds a cTableAddEntry outside passive.rs (ADR-0043)`);
  }
  tableEntryBuilders += builders.length;
  for (const forbidden of [
    /TABLE_(REMOVE|MODIFY|CLEAR)/,
    /cTable(Remove|Modify|Clear)/,
    /PERIODIC_(TABLE|ENTRY|MESSAGE|SUBTYPE)/,
    /fn\s+\w*periodic\w*\s*\(/i,
    /BLOCK_(RULE|TABLE|SUBTYPE|ENTRY)/,
    /fn\s+\w*block\w*_entry\w*\s*\(/i,
  ]) {
    if (forbidden.test(source)) {
      failures.push(`${path} names a filter-table command, rule or type outside ADR-0043`);
    }
  }
}
// Two builders since the amendment of 2026-11-30: the pass-all entry and
// the narrow entry, both in passive.rs, the same record with the mask and
// the pattern the only difference.
if (tableEntryBuilders !== 2) {
  failures.push(`cTableAddEntry must be built exactly twice, in passive.rs (found ${tableEntryBuilders}; ADR-0043, amended 2026-11-30)`);
}
const passiveSource = await readFile(new URL("crates/mongoose-jlr/src/passive.rs", root), "utf8");
for (const required of [
  /const PASS_TABLE_SUBTYPE: u32 = 0;/,
  /const PASS_RULE: u8 = 1;/,
  /const PASS_EVERYTHING_MASK: \[u8; 4\] = \[0; 4\];/,
  /const PASS_EVERYTHING_PATTERN: \[u8; 4\] = \[0; 4\];/,
  /pub\(crate\) fn pass_everything_entry_request\(\s*sequence: u16,\s*channel_id: u16,\s*format: CanIdFormat,?\s*\) -> Vec<u8>/,
  // The narrow entry (ADR-0043, amended 2026-11-30): a full mask of the
  // identifier's format and the identifier as the pattern, nothing else.
  /const NARROW_MASK_STANDARD: u32 = 0x0000_07FF;/,
  /const NARROW_MASK_EXTENDED: u32 = 0x1FFF_FFFF;/,
  /pub\(crate\) fn narrow_entry_request\(\s*sequence: u16,\s*channel_id: u16,\s*identifier: CanId,?\s*\) -> Vec<u8>/,
]) {
  if (!required.test(passiveSource)) {
    failures.push(`the pass entry is not the fixed record of ADR-0043 (${required})`);
  }
}

// ADR-0030, amended 2026-11-15, decision 3: the one value command is the
// read of the battery voltage at the connector. `cGetValue` is built in one
// function of passive.rs with the value id a constant 3; nothing in the
// adapter crate or the bench names `cSetValue` (0x000B) or the programming
// voltage, and no other value id is built.
let valueReadBuilders = 0;
for (const path of transmitRuleFiles) {
  const source = productionPart(await readFile(path, "utf8"))
    .split(String.fromCharCode(10))
    .filter((line) => !line.trim().startsWith("//"))
    .join(String.fromCharCode(10));
  const builders = source.match(/\bGET_VALUE\b(?!_)\s*,/g) ?? [];
  if (builders.length > 0 && !path.replace(/\\/g, "/").endsWith("crates/mongoose-jlr/src/passive.rs")) {
    failures.push(`${path} builds a cGetValue outside passive.rs (ADR-0030)`);
  }
  valueReadBuilders += builders.length;
  for (const forbidden of [
    /SET_VALUE/,
    /cSetValue/,
    /\b0x000[bB]\b/,
    /PROG(RAMMING)?_VOLTAGE/i,
    /VALUE_ID\s*:\s*u32\s*=\s*(?!\s|3;)/,
  ]) {
    if (forbidden.test(source)) {
      failures.push(`${path} names a value command or value outside ADR-0030 (${forbidden})`);
    }
  }
}
if (valueReadBuilders !== 1) {
  failures.push(`cGetValue must be built exactly once, in passive.rs (found ${valueReadBuilders}; ADR-0030)`);
}
for (const required of [
  /const CONNECTOR_VOLTAGE_VALUE_ID: u32 = 3;/,
  /pub\(crate\) fn connector_voltage_request\(sequence: u16\) -> Vec<u8>/,
]) {
  if (!required.test(passiveSource)) {
    failures.push(`the value read is not the fixed record of ADR-0030 (${required})`);
  }
}

const mongooseDeviceSource = await readFile(
  new URL("crates/mongoose-jlr/src/device.rs", root),
  "utf8",
);
if (!/pub\s+fn\s+execute_prepared_calibration_identification\s*\([\s\S]*?transaction:\s*&PreparedDiagnosticTransaction/.test(mongooseDeviceSource)) {
  failures.push("Mongoose live execution does not require PreparedDiagnosticTransaction");
}
for (const forbidden of [/physical_request_id\s*\+\s*8/, /wrapping_add\(8\)/]) {
  if (forbidden.test(mongooseDeviceSource)) {
    failures.push("Mongoose diagnostic path derives response identifiers arithmetically");
  }
}

// ADR-0015: the live UDS path takes only a prepared UDS transaction and never
// derives a response identifier or exposes a session or programming service.
const mongooseUdsSource = await readFile(
  new URL("crates/mongoose-jlr/src/uds_live.rs", root),
  "utf8",
);
if (!/pub\s+fn\s+execute_prepared_uds_read\s*\([\s\S]*?transaction:\s*&PreparedUdsTransaction/.test(mongooseUdsSource)) {
  failures.push("Mongoose live UDS execution does not require PreparedUdsTransaction");
}
// ADR-0036 (stage 2, step 1): the one service operation reaches the adapter
// only as a prepared service, through its own function, and that function is
// the only place a diagnostic session is opened. The read function's body
// names no session control; the crate names no service of a later step.
if (!/pub\s+fn\s+execute_prepared_uds_service\s*\([\s\S]*?service:\s*&PreparedUdsService/.test(mongooseUdsSource)) {
  failures.push("Mongoose live UDS service execution does not require PreparedUdsService");
}
const udsReadStart = mongooseUdsSource.indexOf("pub fn execute_prepared_uds_read(");
const udsServiceStart = mongooseUdsSource.indexOf("pub fn execute_prepared_uds_service(");
const udsReadBody =
  udsReadStart >= 0 && udsServiceStart > udsReadStart
    ? mongooseUdsSource.slice(udsReadStart, udsServiceStart)
    : "";
if (udsReadBody === "" || /diagnostic_session_control\s*\(|tester_present\s*\(/.test(udsReadBody)) {
  failures.push("Mongoose live UDS read opens a diagnostic session, or the read and the service are not laid out as ADR-0036 says");
}
for (const forbidden of [
  /physical_request_id\s*\+\s*8/,
  /wrapping_add\(8\)/,
  /\bSecurityAccess\b/,
  /\bRoutineControl\b/,
  /\bWriteDataByIdentifier\b/,
  /\bInputOutputControl\w*\b/,
  /\bEcuReset\b/,
  /\bRequestDownload\b/,
  /\bTransferData\b/,
]) {
  if (forbidden.test(mongooseUdsSource)) {
    failures.push("Mongoose live UDS path exposes forbidden behaviour");
  }
}

// ADR-0029 slice B: the live K-line path takes only a prepared K-line
// transaction, speaks no service beyond the four reads, and never writes to
// the adapter — 0x0014 is that firmware's SetData, and nothing sends it.
const mongooseKlineSource = await readFile(
  new URL("crates/mongoose-jlr/src/kline_live.rs", root),
  "utf8",
);
if (!/pub\s+fn\s+execute_prepared_kline_read\s*\([\s\S]*?transaction:\s*&PreparedKlineTransaction/.test(mongooseKlineSource)) {
  failures.push("Mongoose live K-line execution does not require PreparedKlineTransaction");
}
// ADR-0036: the K-line clear reaches the adapter only as a prepared service.
if (!/pub\s+fn\s+execute_prepared_kline_service\s*\([\s\S]*?service:\s*&PreparedKlineService/.test(mongooseKlineSource)) {
  failures.push("Mongoose live K-line service execution does not require PreparedKlineService");
}
// Comments may name the write command in order to forbid it; code may not.
const withoutComments = (source) =>
  source
    .split(String.fromCharCode(10))
    .filter((line) => !line.trim().startsWith("//"))
    .join(" ");
const klineSources = [
  withoutComments(mongooseKlineSource),
  withoutComments(await readFile(new URL("crates/mongoose-jlr/src/kline.rs", root), "utf8")),
];
for (const source of klineSources) {
  for (const forbidden of [
    /0x0014/,
    /SetData/,
    /\bsecurity_access/i,
    /start_diagnostic_session/i,
    /routine_control/i,
    /write_memory/i,
  ]) {
    if (forbidden.test(source)) {
      failures.push("Mongoose K-line path names a write or a service outside ADR-0029 and ADR-0036");
    }
  }
}

const klineExecutionSource = await readFile(
  new URL("crates/kline-execution/src/lib.rs", root),
  "utf8",
);
for (const forbidden of [
  /pub\s+fn\s+execute_raw\b/,
  /pub\s+fn\s+send_\w*\(/,
  /pub\s+fn\s+transmit\w*\(/,
  /\bsecurity_access\b/i,
  /\bstart_diagnostic_session\b/i,
  /\broutine_control\b/i,
  /\bwrite_memory\b/i,
]) {
  if (forbidden.test(klineExecutionSource)) {
    failures.push("kline-execution exposes forbidden raw or non-read-only behaviour");
  }
}
// ADR-0036 step 1: the service intents are the two clears and no third.
const serviceEnumStart = klineExecutionSource.indexOf("pub enum ServiceKlineIntent {");
const serviceEnumEnd =
  serviceEnumStart >= 0
    ? klineExecutionSource.indexOf(String.fromCharCode(10) + "}", serviceEnumStart)
    : -1;
const klineServiceBlock =
  serviceEnumStart >= 0 && serviceEnumEnd > serviceEnumStart
    ? klineExecutionSource.slice(serviceEnumStart, serviceEnumEnd)
    : "";
const klineServices = (klineServiceBlock.match(/^\s{4}(Ds2|Kwp)\w+\s*\{/gm) ?? []).length;
if (klineServices !== 2) {
  failures.push(`kline-execution declares ${klineServices} service intents, ADR-0036 step 1 names 2`);
}
// The four reads of ADR-0029 and no fifth.
const enumStart = klineExecutionSource.indexOf("pub enum ReadOnlyKlineIntent {");
const enumEnd =
  enumStart >= 0
    ? klineExecutionSource.indexOf(String.fromCharCode(10) + "}", enumStart)
    : -1;
const klineIntentBlock =
  enumStart >= 0 && enumEnd > enumStart
    ? klineExecutionSource.slice(enumStart, enumEnd)
    : "";
const klineIntents = (klineIntentBlock.match(/^\s{4}(Ds2|Kwp)\w+\s*\{/gm) ?? []).length;
if (klineIntents !== 4) {
  failures.push(`kline-execution declares ${klineIntents} read intents, expected 4`);
}

const frontendSources = await Promise.all(frontendFiles.map((file) => readFile(file, "utf8")));
const combinedFrontend = frontendSources.join("\n");
for (const forbidden of [
  /send_raw/i,
  /send_can/i,
  /send_bytes/i,
  /send_payload/i,
  /execute_arbitrary/i,
  /name=["']can[_-]?id/i,
  /name=["']service/i,
  /name=["']did/i,
]) {
  if (forbidden.test(combinedFrontend)) {
    failures.push("frontend exposes raw diagnostic command entry");
  }
}

for (const directory of [
  "crates/transport-api/src/",
  "crates/transport-replay/src/",
  "crates/diagnostic-simulator/src/",
  "crates/isotp/src/",
  "crates/uds/src/",
  "crates/diagnostics-core/src/",
  "crates/knowledge/src/",
  "crates/diagnostic-environment/src/",
  "crates/diagnostic-execution/src/",
  "crates/uds-execution/src/",
  "crates/obd-j1979/src/",
  "crates/ds2/src/",
  "crates/kwp2000/src/",
]) {
  const absolute = fileURLToPath(new URL(directory, root));
  for (const file of await rustFiles(absolute)) {
    const source = await readFile(file, "utf8");
    if (/x250/i.test(source)) failures.push(`${file} contains vehicle-program hardcoding`);
  }
}

const knowledgeRoot = fileURLToPath(new URL("crates/knowledge/src/", root));
for (const file of await rustFiles(knowledgeRoot)) {
  const source = await readFile(file, "utf8");
  for (const forbidden of [
    /\bCanFrame\b/,
    /\bMongooseJlr\b/,
    /\bcOpenChannel\b/,
    /\bcSetPin\b/,
    /\bsend_can_frame\b/,
    /\bsend_isotp\b/,
    /\bsend_uds\b/,
    /\bSecurityAccess\b/,
    /\bRequestDownload\b/,
  ]) {
    if (forbidden.test(source)) {
      failures.push(`${file} contains protocol, transport, or programming logic`);
    }
  }
}

// Knowledge never carries protocol, transport or programming code. The
// patterns test the code, not the prose: a comment saying that VBF names
// or flash lists are not read is the rule kept, not broken. Until
// 2026-11-15 every pattern here was wrapped in a backspace character
// instead of a word boundary (a tool's escaping, since the first public
// snapshot), so the rule matched nothing and checked nothing.
const sddIngestRoot = fileURLToPath(new URL("crates/sdd-ingest/src/", root));
for (const file of await rustFiles(sddIngestRoot)) {
  const source = (await readFile(file, "utf8"))
    .split(String.fromCharCode(10))
    .filter((line) => !line.trim().startsWith("//"))
    .join(String.fromCharCode(10));
  for (const forbidden of [
    /\bCanFrame\b/,
    /\bMongooseJlr\b/,
    /\bcOpenChannel\b/,
    /\bsend_can_frame\b/,
    /\bsend_isotp\b/,
    /\bsend_uds\b/,
    /\bSecurityAccess\b/,
    /\bRequestDownload\b/,
    /\bTransferData\b/,
    /\bvbf\b/i,
    /\bflash\b/i,
  ]) {
    if (forbidden.test(source)) {
      failures.push(`${file} contains protocol, transport, or firmware-programming logic`);
    }
  }
}

const udsSource = await readFile(new URL("crates/uds/src/lib.rs", root), "utf8");
for (const forbidden of [
  /pub\s+fn\s+security/i,
  /pub\s+fn\s+write/i,
  /pub\s+fn\s+request_download/i,
  /pub\s+fn\s+transfer/i,
  /pub\s+fn\s+ecu_reset/i,
]) {
  if (forbidden.test(udsSource)) failures.push("UDS exposes an out-of-scope active/programming service");
}
// ADR-0036 step 2: the routine constructor - the sub-function and the routine,
// no option record. Since the amendment of 2026-12-17 a second one, which
// takes one node's address and nothing else; since that of 2026-12-19 a
// third, which takes the one byte SDD sends after a routine's number, and no
// fourth.
const udsRoutineConstructors = (udsSource.match(/^\s*pub\s+fn\s+routine\w*\s*\(/gm) ?? []).length;
if (
  udsRoutineConstructors !== 3 ||
  !/^\s*pub\s+fn\s+routine_control\(sub_function: u8, routine: u16\) -> Self/m.test(udsSource) ||
  !/^\s*pub\s+fn\s+routine_start_for_node\(routine: u16, node: u16\) -> Self/m.test(udsSource) ||
  !/^\s*pub\s+fn\s+routine_start_with_option\(routine: u16, option: u8\) -> Self/m.test(udsSource)
) {
  failures.push("UDS must have exactly the three routine constructors ADR-0036 names: routine_control(sub_function, routine), routine_start_for_node(routine, node) and routine_start_with_option(routine, option)");
}
// Every request this product can make is one of these, whatever a new one is
// called: a rule by the name's beginning sees only the names it expects.
const udsRequestBlock = udsSource.slice(udsSource.indexOf("impl UdsRequest {"));
const udsRequests = [...udsRequestBlock.slice(0, udsRequestBlock.indexOf(String.fromCharCode(10) + "}")).matchAll(/^ {4}pub fn (\w+)\([^)]*\) -> (?:Self|Option<Self>|Result<Self)/gm)].map((found) => found[1]).sort().join(" ");
if (udsRequests !== "clear_diagnostic_information diagnostic_session_control read_data_by_identifier read_dtc_information read_memory_by_address routine_control routine_start_for_node routine_start_with_option tester_present") {
  failures.push(`UDS makes other requests than the nine its ADRs name: ${udsRequests}`);
}

// ADR-0029 decision 7, amended by ADR-0036 step 1: the K-line protocol
// crates speak their read-only services and, since stage 2, the one clear
// each - DS2 clear-fault (0x05), KWP2000 ClearDiagnosticInformation (0x14) -
// and nothing else that writes. No public frame encoder; KWP2000 has no
// session control beyond the link handshake, no tester-present, no security
// access, no routine, no write, no download or upload.
const ds2Source = await readFile(new URL("crates/ds2/src/lib.rs", root), "utf8");
for (const forbidden of [
  /^\s*pub\s+fn\s+(?!clear_fault_memory\()(clear|erase|reset|write|program|code|secur|session|frame|encode|raw|send|transmit)\w*\(/im,
  /COMMAND_(?!CLEAR_FAULT_MEMORY\b)(CLEAR|ERASE|RESET|WRITE|CODE|PROGRAM)/,
]) {
  if (forbidden.test(ds2Source)) failures.push("DS2 exposes a service or an encoder outside ADR-0029 and ADR-0036");
}
const kwpSource = await readFile(new URL("crates/kwp2000/src/lib.rs", root), "utf8");
for (const forbidden of [
  /^\s*pub\s+fn\s+(?!clear_diagnostic_information\()(clear|erase|reset|write|program|secur|routine|session|tester_present|stop_communication|input_output|download|upload|transfer|memory|frame|encode|raw|send|transmit)\w*\(/im,
  /SID_(?!CLEAR_DIAGNOSTIC_INFORMATION\b)(CLEAR|SECURITY|WRITE|ROUTINE|ECU_RESET|START_DIAGNOSTIC_SESSION|TESTER_PRESENT|INPUT_OUTPUT|REQUEST_DOWNLOAD|REQUEST_UPLOAD|TRANSFER_DATA|STOP_COMMUNICATION|ACCESS_TIMING)/,
  /\bSecurityAccess\b/,
  /\bWriteDataBy/,
  /\bStartDiagnosticSession\b/,
]) {
  if (forbidden.test(kwpSource)) failures.push("KWP2000 exposes a service or an encoder outside ADR-0029 and ADR-0036");
}
// The K-line request types must have exactly the constructors ADR-0029 and
// ADR-0036 name, by name: six for DS2, four for KWP2000. Since the amendment
// of ADR-0029 of 2026-12-19 a module's faults are read as a conversation; it
// is built from the read requests alone and never from the clear.
const ds2Constructors = [...ds2Source.matchAll(/^\s{4}pub fn (\w+)\(node_address: u8/gm)].map((found) => found[1]).sort().join(" ");
if (ds2Constructors !== "clear_fault_memory ecu_identification enter_diagnostic_mode fault_memory fault_memory_block leave_diagnostic_mode") {
  failures.push(`DS2 makes other requests than the six ADR-0029 and ADR-0036 name: ${ds2Constructors}`);
}
const ds2ReadingSource = await readFile(new URL("crates/ds2/src/fault_memory.rs", root), "utf8");
const ds2Reading = ds2ReadingSource.split("#[cfg(test)]")[0];
const ds2ReadingRequests = [...new Set([...ds2Reading.matchAll(/Ds2Request::(\w+)\(/g)].map((found) => found[1]))].sort().join(" ");
if (ds2ReadingRequests !== "ecu_identification enter_diagnostic_mode fault_memory fault_memory_block leave_diagnostic_mode" ||
    /\bencode\b|CLEAR|\bL3\d\d\b|\bX\d{3}\b/.test(ds2Reading)) {
  failures.push("the reading of a DS2 fault memory must be made of the read requests alone and know no car (ADR-0029, 2026-12-19)");
}
const kwpConstructors = [...kwpSource.matchAll(/^\s{4}pub fn (\w+)\(target: u8/gm)].map((found) => found[1]).sort().join(" ");
if (kwpConstructors !== "clear_diagnostic_information read_ecu_identification read_fault_block start_communication") {
  failures.push(`KWP2000 makes other requests than the four ADR-0029 and ADR-0036 name: ${kwpConstructors}`);
}
// A block of data is read by its identifier, and only the two SDD reads the
// faults by exist: no caller names a block of its own.
const kwpBlocksSource = await readFile(new URL("crates/kwp2000/src/fault_blocks.rs", root), "utf8");
const kwpBlocks = [...kwpBlocksSource.matchAll(/Self::\w+ => (0x[0-9A-F]{2}),/g)].map((found) => found[1]).join(" ");
if (kwpBlocks !== "0x47 0x11" || !/pub fn read_fault_block\(target: u8, block: FaultBlock\)/.test(kwpSource) ||
    /\bencode_physical\b|SID_CLEAR|\bL3\d\d\b|\bX\d{3}\b/.test(kwpBlocksSource)) {
  failures.push("the reading of a KWP2000 module's faults must be its two blocks and nothing else (ADR-0029, 2026-12-19)");
}

for (const path of [
  "crates/transport-api/src/can.rs",
  "crates/diagnostics-core/src/lib.rs",
]) {
  const source = await readFile(new URL(path, root), "utf8");
  for (const forbidden of [
    /pub\s+fn\s+send_can_frame\b/,
    /pub\s+fn\s+transmit\b/,
    /pub\s+fn\s+write_frame\b/,
  ]) {
    if (forbidden.test(source)) failures.push(`${path} exposes forbidden CAN TX API`);
  }
}

const executionSource = await readFile(
  new URL("crates/diagnostic-execution/src/lib.rs", root),
  "utf8",
);
for (const forbidden of [
  /pub\s+fn\s+execute_raw\b/,
  /pub\s+fn\s+send_frame\b/,
  /pub\s+fn\s+send_diagnostic\b/,
  /pub\s+fn\s+send_can\b/,
  /pub\s+fn\s+execute_live\b/,
  /\bWriteDataByIdentifier\b/,
  /\bSecurityAccess\b/,
  /\bRoutineControl\b/,
  /\bEcuReset\b/,
  /physical_request_id\s*\+\s*8/,
  /wrapping_add\(8\)/,
]) {
  if (forbidden.test(executionSource)) {
    failures.push("diagnostic-execution exposes forbidden raw/live/non-read-only behavior");
  }
}

// ADR-0012: the UDS bridge carries every guard the J1979 bridge carries, plus
// a check that no session-control or programming constructor appears.
const udsExecutionSource = await readFile(
  new URL("crates/uds-execution/src/lib.rs", root),
  "utf8",
);
for (const forbidden of [
  /pub\s+fn\s+execute_raw\b/,
  /pub\s+fn\s+send_frame\b/,
  /pub\s+fn\s+send_diagnostic\b/,
  /pub\s+fn\s+send_can\b/,
  /pub\s+fn\s+execute_live\b/,
  /\bWriteDataByIdentifier\b/,
  /\bSecurityAccess\b/,
  /\bEcuReset\b/,
  /\bRequestDownload\b/,
  /\bTransferData\b/,
  /diagnostic_session_control\s*\(/,
  /tester_present\s*\(/,
  /physical_request_id\s*\+\s*8/,
  /wrapping_add\(8\)/,
]) {
  if (forbidden.test(udsExecutionSource)) {
    failures.push("uds-execution exposes forbidden raw/live/session/non-read-only behavior");
  }
}
// ADR-0036 step 1: one service intent, the clear, prepared as a service the
// read path cannot take.
if (!/pub\s+struct\s+PreparedUdsService\b/.test(udsExecutionSource)) {
  failures.push("uds-execution does not prepare a service as its own type (ADR-0036)");
}
const udsServiceEnumStart = udsExecutionSource.indexOf("pub enum ServiceUdsIntent {");
const udsServiceEnumEnd =
  udsServiceEnumStart >= 0
    ? udsExecutionSource.indexOf(String.fromCharCode(10) + "}", udsServiceEnumStart)
    : -1;
const udsServiceBlock =
  udsServiceEnumStart >= 0 && udsServiceEnumEnd > udsServiceEnumStart
    ? udsExecutionSource.slice(udsServiceEnumStart, udsServiceEnumEnd)
    : "";
const udsServices = (udsServiceBlock.match(/^\s{4}[A-Z]\w+\s*\{/gm) ?? []).length;
if (udsServices !== 2) {
  failures.push(`uds-execution declares ${udsServices} service intents, ADR-0036 step 2 names 2`);
}
// ADR-0036 step 2, widened on 2026-11-28: the routines this product sends
// are a closed set - the reviewed table, one line per entry of the ADR's
// table (the self test and twenty-three resets since 2026-12-19) - and the
// closed routine type is built from a line of that table, a declaration's
// name and the way SDD runs it, by its one constructor, never from a number
// the interface chose.
const STAGE_2_ROUTINE_LINES = 24;
if (!/pub const SELF_TEST_ROUTINE: u16 = 0x0202;/.test(udsExecutionSource)) {
  failures.push("uds-execution must name the self test, 0x0202, as ADR-0036 step 2 does");
}
const routineTableStart = udsExecutionSource.indexOf("pub const STAGE_2_ROUTINES: &[ReviewedRoutine] = &[");
const routineTableEnd =
  routineTableStart >= 0 ? udsExecutionSource.indexOf(String.fromCharCode(10) + "];", routineTableStart) : -1;
const routineTable =
  routineTableStart >= 0 && routineTableEnd > routineTableStart
    ? udsExecutionSource.slice(routineTableStart, routineTableEnd)
    : "";
const routineLines = (routineTable.match(/ReviewedRoutine \{/g) ?? []).length;
if (routineLines !== STAGE_2_ROUTINE_LINES) {
  failures.push(
    `uds-execution's reviewed table holds ${routineLines} routines, ADR-0036 (2026-12-19) names ${STAGE_2_ROUTINE_LINES}`,
  );
}
// What may follow a routine's number in its start is the table's to say, one
// line at a time: the byte the data gives is sent only where the line of the
// routine covers it, and the request with a byte is built in one place, from
// the closed type (ADR-0036, 2026-12-19).
if ((routineTable.match(/^ {8}options: &\[/gm) ?? []).length !== STAGE_2_ROUTINE_LINES) {
  failures.push("every line of uds-execution's reviewed table must say what may follow the routine's number (ADR-0036, 2026-12-19)");
}
if (!/if !line\.options\.contains\(&run\.option\) \{\s*return None;/.test(udsExecutionSource)) {
  failures.push("uds-execution's closed routine type must refuse a byte its reviewed line does not cover (ADR-0036, 2026-12-19)");
}
if ((udsExecutionSource.match(/routine_start_with_option\(/g) ?? []).length !== 1 ||
    !/UdsRequest::routine_start_with_option\(routine\.identifier\(\), option\)/.test(udsExecutionSource)) {
  failures.push("uds-execution must build the start with a byte in one place, from the closed routine type (ADR-0036, 2026-12-19)");
}
const routineStructStart = udsExecutionSource.indexOf("pub struct StageTwoRoutine {");
const routineStructEnd =
  routineStructStart >= 0 ? udsExecutionSource.indexOf(String.fromCharCode(10) + "}", routineStructStart) : -1;
const routineStruct =
  routineStructStart >= 0 && routineStructEnd > routineStructStart
    ? udsExecutionSource.slice(routineStructStart, routineStructEnd)
    : "";
if (routineStruct === "" || /^\s{4}pub /m.test(routineStruct)) {
  failures.push("uds-execution's closed routine type must keep its fields private: it is built from the reviewed table alone");
}
const reviewedConstructors = (
  udsExecutionSource.match(/^\s{4}pub fn reviewed\(identifier: u16, declared_name: &str, run: RoutineRun\) -> Option<Self>/gm) ?? []
).length;
if (reviewedConstructors !== 1) {
  failures.push("uds-execution's closed routine type must have the one constructor ADR-0036 (2026-12-19) names: reviewed(identifier, declared_name, run)");
}
if (!/routine: StageTwoRoutine,/.test(udsServiceBlock)) {
  failures.push("uds-execution's routine intent must take the closed routine type, not a number");
}
// ADR-0036, amendment of 2026-12-17: the mode in which a gateway passes
// requests on to one module behind it is the one routine SDD uses for it, and
// the gateway and the address come from the loaded data through one closed
// type. The reading is its own prepared type, which the read path refuses.
if (!/pub const GATEWAY_MODE_ROUTINE: u16 = 0x0300;/.test(udsExecutionSource)) {
  failures.push("uds-execution must name the gateway mode, 0x0300, as ADR-0036 (2026-12-17) does");
}
if ((udsExecutionSource.match(/routine_start_for_node\(/g) ?? []).length !== 1 ||
    !/routine_start_for_node\(GATEWAY_MODE_ROUTINE, node\.address\(\)\)/.test(udsExecutionSource) ||
    !/leave: UdsRequest::routine_control\(uds::ROUTINE_CONTROL_STOP, GATEWAY_MODE_ROUTINE\),/.test(udsExecutionSource)) {
  failures.push("uds-execution must start exactly one routine for a node, the gateway mode for a declared node, and stop that one (ADR-0036, 2026-12-17)");
}
// The node has one way to be built: the data's words, the one way through a
// gateway checked, the address never a number handed over.
const nodeBlockStart = udsExecutionSource.indexOf("impl SubNetworkNode {");
const nodeBlock = nodeBlockStart < 0 ? "" : udsExecutionSource.slice(nodeBlockStart, udsExecutionSource.indexOf(String.fromCharCode(10) + "}", nodeBlockStart));
const nodeMakers = [...nodeBlock.matchAll(/^ {4}pub fn (\w+)\([^)]*\) -> (?:Self|Option<Self>|Result<Self)/gm)].map((found) => found[1]);
if (nodeMakers.join(" ") !== "declared" ||
    (udsExecutionSource.match(/\bimpl SubNetworkNode\b/g) ?? []).length !== 1 ||
    !/if access_method != GATEWAY_OPENED_BY_ROUTINE \{\s*return Err\(/.test(nodeBlock) ||
    !/pub fn declared\(\s*ecu_family: &str,\s*gateway_family: &str,\s*access_method: &str,\s*address: &str,\s*\) -> Result<Self, PreparationError>/.test(nodeBlock)) {
  failures.push("uds-execution's SubNetworkNode must be built only from the data's words, and only where the data opens the gateway by the routine (ADR-0036, 2026-12-17)");
}
for (const closed of ["SubNetworkNode", "PreparedSubNetworkRead"]) {
  const start = udsExecutionSource.indexOf(`pub struct ${closed} {`);
  const end = start >= 0 ? udsExecutionSource.indexOf(String.fromCharCode(10) + "}", start) : -1;
  const body = start >= 0 && end > start ? udsExecutionSource.slice(start, end) : "";
  if (body === "" || /^\s{4}pub /m.test(body)) {
    failures.push(`uds-execution's ${closed} must keep its fields private (ADR-0036, 2026-12-17)`);
  }
}
const subNetworkLive = await readFile(new URL("crates/mongoose-jlr/src/sub_network.rs", root), "utf8");
if (!/pub fn execute_prepared_sub_network_read\(\s*&mut self,\s*read: &PreparedSubNetworkRead,\s*timeout: Duration,\s*\)/.test(subNetworkLive) ||
    (subNetworkLive.match(/\bpub(?:\([^)]*\))?\s+fn\b/g) ?? []).length !== 1) {
  failures.push("the live reading behind a gateway must be the one function that takes a PreparedSubNetworkRead and a time, and nothing else (ADR-0036, 2026-12-17)");
}
// What the interface may say of it: which of the car's sub-networks, and the
// car. No gateway, no address, no routine.
const contractsSource = await readFile(new URL("crates/app-contracts/src/lib.rs", root), "utf8");
const subNetworkRequest = /pub struct SubNetworkReadRequest \{([\s\S]*?)\n\}/.exec(contractsSource.replaceAll("\r\n", "\n"))?.[1] ?? "";
if ([...subNetworkRequest.matchAll(/^ {4}pub (\w+):/gm)].map((found) => found[1]).join(" ") !== "sub_network context") {
  failures.push("the request to read behind a gateway must name the sub-network and the car, and nothing else (ADR-0036, 2026-12-17)");
}
for (const path of [
  ...(await rustFiles(fileURLToPath(new URL("crates/app-core/src/", root)))),
  ...(await rustFiles(fileURLToPath(new URL("crates/mongoose-jlr/src/", root)))),
  ...(await rustFiles(fileURLToPath(new URL("apps/scanner/src-tauri/src/", root)))),
  ...(await rustFiles(fileURLToPath(new URL("apps/dx/src-tauri/src/", root)))),
]) {
  const source = await readFile(path, "utf8");
  if (/routine_start_for_node\s*\(/.test(source) || /(?<!-> )\b(SubNetworkNode|PreparedSubNetworkRead)\s*\{/.test(source)) {
    failures.push(`${path} builds a reading behind a gateway by hand; only uds-execution may (ADR-0036, 2026-12-17)`);
  }
}
// ADR-0067: a module's memory is read at the places the loaded data declares
// for the software the module has named, and at no other. A place is made one
// way, of the data's own words; the reading is a prepared type of its own,
// which the ordinary read path refuses; the cable's side takes that and a time;
// one service of the core makes the places; and what the window may say of it
// is the car. No address ever comes from a caller.
const inUnix = async (path) => (await readFile(new URL(path, root), "utf8")).replaceAll("\r\n", "\n");
const codeOf = (source) => source.split("#[cfg(test)]")[0].split("\n").filter((line) => !line.trim().startsWith("//")).join("\n");
const blockOf = (source, head) => {
  const start = source.indexOf(head);
  return start < 0 ? "" : source.slice(start, source.indexOf("\n}", start));
};
const memoryPrepared = codeOf(await inUnix("crates/uds-execution/src/memory.rs"));
const placeBlock = blockOf(memoryPrepared, "impl MemoryPlace {");
const placeMakers = [...placeBlock.matchAll(/^ {4}pub fn (\w+)\([^)]*\) -> (?:Self|Option<Self>|Result<Self)/gm)].map((found) => found[1]);
if (placeMakers.join(" ") !== "declared" ||
    (memoryPrepared.match(/\bimpl MemoryPlace\b/g) ?? []).length !== 1 ||
    !/pub fn declared\(address: &str, size: u8\) -> Result<Self, PreparationError>/.test(placeBlock)) {
  failures.push("uds-execution's MemoryPlace must be made one way, of the data's own words: declared(address, size) (ADR-0067)");
}
for (const closed of ["MemoryPlace", "PreparedMemoryRead"]) {
  const body = blockOf(memoryPrepared, `pub struct ${closed} {`);
  if (body === "" || /^\s{4}pub /m.test(body)) {
    failures.push(`uds-execution's ${closed} must keep its fields private (ADR-0067)`);
  }
}
const memoryLive = codeOf(await inUnix("crates/mongoose-jlr/src/memory.rs"));
if (!/pub fn execute_prepared_memory_read\(\s*&mut self,\s*read: &PreparedMemoryRead,\s*timeout: Duration,\s*\)/.test(memoryLive) ||
    (memoryLive.match(/\bpub(?:\([^)]*\))?\s+fn\b/g) ?? []).length !== 1 ||
    /UdsRequest::(?!diagnostic_session_control\()/.test(memoryLive)) {
  failures.push("the live reading of a module's memory must be the one function that takes a PreparedMemoryRead and a time, and make no request of its own but the two sessions (ADR-0067)");
}
if ([...blockOf(contractsSource.replaceAll("\r\n", "\n"), "pub struct TimingChainRequest {").matchAll(/^ {4}pub (\w+):/gm)].map((found) => found[1]).join(" ") !== "context vin") {
  failures.push("the request to check the timing chain must name the car and nothing else (ADR-0067)");
}
const readsByAddress = [], placesMade = [];
for (const name of (await readdir(fileURLToPath(new URL("crates/", root)))).sort()) {
  const source = fileURLToPath(new URL(`crates/${name}/src/`, root));
  for (const path of await rustFiles(source)) {
    const text = codeOf((await readFile(path, "utf8")).replaceAll("\r\n", "\n"));
    const at = path.replaceAll("\\", "/").split("/crates/").at(-1);
    if (/\bread_memory_by_address\(/.test(text) && name !== "uds") readsByAddress.push(at);
    if (/\bMemoryPlace::declared\b/.test(text)) placesMade.push(at);
    if (name !== "uds-execution" && /(?<!-> )\b(MemoryPlace|PreparedMemoryRead)\s*\{/.test(text)) {
      failures.push(`${at} builds a reading of a module's memory by hand; only uds-execution may (ADR-0067)`);
    }
  }
}
if (readsByAddress.join(" ") !== "uds-execution/src/memory.rs" || placesMade.join(" ") !== "app-core/src/timing_chain_service.rs") {
  failures.push(`a read by address is made in uds-execution's memory.rs alone, of places made in the chain's check alone: ${readsByAddress.join(", ")}; ${placesMade.join(", ")} (ADR-0067)`);
}
// The application core and the shell may look a declaration up in the table
// and may not build the type any other way: no struct literal of it anywhere
// outside uds-execution. The routine service and its composition moved from
// the shell into the core on 2026-12-09 (ADR-0047); the rule moved with them.
for (const [name, path] of [
  ["app-core", "crates/app-core/src/routine_run_service.rs"],
  ["app-core", "crates/app-core/src/lib.rs"],
  ["prowlone-shell", "apps/scanner/src-tauri/src/lib.rs"],
  ["prowlone-dx-shell", "apps/dx/src-tauri/src/lib.rs"],
  ["diagnostic-session", "crates/diagnostic-session/src/lib.rs"],
]) {
  const source = await readFile(new URL(path, root), "utf8");
  if (/StageTwoRoutine\s*\{/.test(source)) {
    failures.push(`${name} builds the closed routine type by hand; only StageTwoRoutine::reviewed may`);
  }
}

const diagnosticsCoreSource = await readFile(
  new URL("crates/diagnostics-core/src/lib.rs", root),
  "utf8",
);
for (const forbidden of [/KnowledgeStore/, /KnowledgeQuery/, /DiagnosticEnvironment/]) {
  if (forbidden.test(diagnosticsCoreSource)) {
    failures.push("diagnostics-core queries F5/F6 knowledge");
  }
}

// The shells and the application core (ADR-0047) compose the production crates
// and hold no protocol or CAN logic of their own.
const applicationSourceFiles = [
  ...(await rustFiles(fileURLToPath(new URL("apps/scanner/src-tauri/src/", root)))),
  ...(await rustFiles(fileURLToPath(new URL("apps/dx/src-tauri/src/", root)))),
  ...(await rustFiles(fileURLToPath(new URL("crates/app-core/src/", root)))),
];
for (const path of applicationSourceFiles) {
  const source = await readFile(path, "utf8");
  for (const forbidden of [
    /MongoosePacket/,
    /FrameDecoder/,
    /open_receive_route/,
    /receive_frame/,
    /set_pin_request/,
    /open_channel_request/,
    /DT_LISTEN_ONLY/,
    /cSetPin/,
  ]) {
    if (forbidden.test(source)) {
      failures.push(`${path} contains protocol or CAN logic outside production crates`);
    }
  }
}

// ADR-0049, decision 4: a car is asked for its number by ProwlOne DX alone. In
// ProwlOne a connection sends nothing, and its shell does not offer the request;
// the core makes it in one place, with nothing of the caller's in it, and never
// on a connection of its own accord. Like every read of the car, it ends in the
// session it was begun in: `reading` is what a new session waits for.
const scannerShell = await readFile(new URL("apps/scanner/src-tauri/src/lib.rs", root), "utf8");
if (/identify_vehicle|identify_vehicle_now/.test(scannerShell)) {
  failures.push("ProwlOne's shell offers the search for the car's number; only ProwlOne DX's may (ADR-0049)");
}
const appCoreSource = (await readFile(new URL("crates/app-core/src/lib.rs", root), "utf8")).replaceAll("\r\n", "\n");
if ((appCoreSource.match(/\bidentify_vehicle_now\(/g) ?? []).length !== 2 ||
    !/pub fn identify_vehicle\(&self\) -> Result<CarIdentificationSnapshot, String> \{\n\s*let _reading = self\.reading\(\);\n\s*Ok\(identify_vehicle_now\(/.test(appCoreSource)) {
  failures.push("the core must ask the car for its number in one place, when identify_vehicle asks, and take nothing from the caller (ADR-0049)");
}
// What ProwlOne DX's window may ask of the core: the commands of its pages. An
// engine's calibration read, a text of the window's own written to a file -
// whatever else the core or a shell can do - comes with the page that uses it.
const dxShell = (await readFile(new URL("apps/dx/src-tauri/src/lib.rs", root), "utf8")).replaceAll("\r\n", "\n");
const dxCommands = (/generate_handler!\[([\s\S]*?)\]/.exec(dxShell)?.[1] ?? "").split(",").map((name) => name.trim()).filter(Boolean);
const DX_COMMANDS = [
  "get_data_library", "load_data_library", "pick_library", "get_vehicle_catalogue",
  "take_library_card", "take_library_part", "open_library_copy", "awaited_library_part", "decode_vin",
  "discover_adapters", "connect_adapter", "connect_model", "disconnect_adapter", "read_adapter_voltage", "read_ignition",
  "identify_vehicle", "survey_vehicle", "service_procedures", "complaints", "causes", "fault_causes", "start_ccf_read", "get_ccf_state", "read_module", "capture_bus",
  "start_mileage_survey", "get_mileage_state", "start_fault_records", "get_fault_records_state", "start_battery_read", "get_battery_state", "start_module_passport", "get_passport_state",
  "stop_start_offer", "start_stop_start", "get_stop_start_state", "stop_stop_start",
  "misfire_offer", "start_misfire_check", "get_misfire_state", "stop_misfire_check",
  "gearbox_offer", "start_gearbox_check", "get_gearbox_state", "stop_gearbox_check",
  "gears_offer", "start_gears_check", "get_gears_state", "stop_gears_check",
  "fuel_trim_offer", "start_fuel_trim_check", "get_fuel_trim_state", "stop_fuel_trim_check",
  "timing_chain_offer", "start_timing_chain_check", "get_timing_chain_state", "stop_timing_chain_check",
  "adblue_offer", "start_adblue_check", "get_adblue_state", "stop_adblue_check",
  "start_beyond_read", "get_beyond_state",
  "crash_record_offer", "start_crash_record_read", "get_crash_record_state",
  "alarm_memory_offer", "start_alarm_memory_read", "get_alarm_memory_state",
  "terrain_modes_offer", "start_terrain_modes_read", "get_terrain_modes_state",
  "start_car_past_read", "get_car_past_state",
  "start_live_read", "get_live_read_state", "stop_live_read", "live_lists", "get_generic_identifiers", "get_parameter_names",
  "set_service_mode", "clear_dtcs", "start_routine_run", "get_routine_run_state", "stop_routine_run", "start_sub_network_read", "get_sub_network_state", "finish_sub_network_read",
  "begin_session", "begin_session_for_named_car", "autosave_session_report", "save_session_file", "get_session_history", "get_every_session", "get_kept_session", "pick_session_file", "open_session_file",
];
const dxOther = dxCommands.filter((name) => !DX_COMMANDS.includes(name));
if (dxCommands.length === 0 || dxOther.length > 0) {
  failures.push(`ProwlOne DX's shell offers what no decision names: ${dxOther.join(", ") || "no command was found"} (ADR-0049)`);
}

// ADR-0050: ProwlOne DX's window asks one address of the internet, our own
// server's, for the data and for nothing else: the code, the program's version
// and a part's hash go out. The address stands once in the window and once in
// its security policy, and they are one; the asking is in one file. ProwlOne's
// window has no way out, and neither has any crate.
const connects = async (application) => {
  const { app } = JSON.parse(await readFile(new URL(`apps/${application}/src-tauri/tauri.conf.json`, root), "utf8"));
  return app.security.csp["connect-src"];
};
const OWN = "ipc: http://ipc.localhost";
const windowBuild = await readFile(new URL("apps/dx/frontend/vite.config.ts", root), "utf8");
const serverAddress = /process\.env\.PROWLONE_CLOUD \?\? "(https:\/\/[a-z0-9.-]+)"/.exec(windowBuild)?.[1];
if (serverAddress === undefined || (await connects("dx")) !== `${OWN} ${serverAddress}`) {
  failures.push("ProwlOne DX's window may ask the one address its build names, by https, and no other (ADR-0050)");
}
if ((await connects("scanner")) !== OWN) {
  failures.push("ProwlOne's window may ask nothing of the internet (ADR-0050)");
}
// The show of its window in a browser (ADR-0066) is built apart and asks the site it stands on for its own recording. The application takes
// from it what says where the two differ, and neither the core that plays a recording nor the page that asks for one.
const WAYS_OUT = /\bfetch\(|XMLHttpRequest|new WebSocket|EventSource|sendBeacon|importScripts/g;
const ASKS_ONCE = ["apps/dx/frontend/src/cloud.ts", "apps/dx/frontend/src/show/main.tsx"];
for (const directory of ["apps/scanner/frontend/src/", "apps/dx/frontend/src/", "apps/look/"]) {
  for (const path of await sourceFiles(fileURLToPath(new URL(directory, root)))) {
    if (/\.test\.tsx?$/.test(path)) continue;
    const text = await readFile(path, "utf8");
    const at = path.replaceAll("\\", "/");
    const ways = (text.match(WAYS_OUT) ?? []).length;
    const allowed = ASKS_ONCE.some((one) => at.endsWith(one)) ? 1 : 0;
    if (ways !== allowed) failures.push(`${path} asks the internet in ${ways} places, where ${allowed} may (ADR-0050)`);
    const taken = at.includes("/src/show/") ? [] : [...text.matchAll(/["']\.\/show\/(\w+)["']/g)].map(([, name]) => name);
    const other = taken.filter((name) => name !== "show" && name !== "InProgram");
    if (other.length > 0) failures.push(`${path} takes ${other.join(", ")} of the show in a browser into the application (ADR-0066)`);
  }
}
const crateFolders = (await readdir(fileURLToPath(new URL("crates/", root)))).map((name) => `crates/${name}`);
for (const folder of [...crateFolders, "apps/scanner/src-tauri", "apps/dx/src-tauri"]) {
  const manifest = await readFile(new URL(`${folder}/Cargo.toml`, root), "utf8").catch(() => "");
  if (/^(reqwest|ureq|hyper|curl|attohttpc|isahc|tauri-plugin-(http|updater|websocket|upload))\b/m.test(manifest)) {
    failures.push(`${folder} has a way to the internet of its own (ADR-0050)`);
  }
}

// The public tree says that the library is derived from SDD's own data and
// never how that data was obtained: no local corpus folder names, no account
// of the owner's own tooling (2026-10-12, when both were found in the docs).
async function documentFiles(directory) {
  const entries = await readdir(directory, { withFileTypes: true });
  const files = [];
  for (const entry of entries) {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) files.push(...(await documentFiles(path)));
    else if (extname(entry.name) === ".md") files.push(path);
  }
  return files;
}
const publicDocuments = [
  ...(await documentFiles(fileURLToPath(new URL("docs/", root)))),
  fileURLToPath(new URL("README.md", root)),
  fileURLToPath(new URL("CLAUDE.md", root)),
];
for (const path of publicDocuments) {
  const text = await readFile(path, "utf8");
  for (const forbidden of [
    /SDD\d*_(DECRYPTED|EXTRACTED)/i,
    /owner'?s (own )?scripts|his own scripts/i,
    /сво(їми|ими) скриптами|твої скрипти/i,
  ]) {
    if (forbidden.test(text)) {
      failures.push(`${path} says how the SDD corpus was obtained (${forbidden})`);
    }
  }
}

// The product is measured by the map of SDD's functions, never by cars
// (the owner, 2026-12-26). Its count is that of its rows, and no version goes
// out without the map being gone through for it.
failures.push(...(await mapFailures()));

if (failures.length > 0) {
  console.error(failures.join("\n"));
  process.exitCode = 1;
} else {
  console.log("Architecture boundaries: OK");
}
