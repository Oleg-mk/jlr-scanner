// ProwlOne DX opened on this computer, and what was seen. Made for Windows 11 on ARM, which runs our programs in
// emulation and drivers not at all (.github/workflows/windows-on-arm.yml); on another Windows it looks the same way.
//   node scripts/open-on-arm.mjs <installer> <folder for the picture>    installs, opens, looks, closes
//   node scripts/open-on-arm.mjs --at <port> <folder>                    looks at a window that is open already
import { spawn, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const given = process.argv.slice(2);
const isOpen = given[0] === "--at";
const port = isOpen ? Number(given[1]) : 9333;
const folder = isOpen ? given[2] : given[1];
mkdirSync(folder, { recursive: true });
const pause = (ms) => new Promise((go) => setTimeout(go, ms));
const flat = (text) => String(text ?? "").replace(/\s+/g, " ").trim();
let wrong = 0;
const tell = (what, seen, isWell = true) => {
  if (!isWell) wrong += 1;
  console.log(`${isWell ? "  " : "!!"} ${what}: ${seen}`);
};

// For which processor a file of Windows is made stands in its own head.
const madeFor = (path) => {
  if (!existsSync(path)) return "not there";
  const head = readFileSync(path);
  const machine = head.readUInt16LE(head.readUInt32LE(0x3c) + 4);
  return { 0x14c: "x86", 0x8664: "x64", 0xaa64: "ARM64" }[machine] ?? `0x${machine.toString(16)}`;
};

const windows = join(process.env.SystemRoot ?? "C:\\Windows", "System32");
tell("this computer", `${process.env.PROCESSOR_ARCHITEW6432 ?? process.env.PROCESSOR_ARCHITECTURE}, ${flat(spawnSync("cmd", ["/c", "ver"]).stdout)}`);
// The cable is a serial port to Windows by the class of USB devices it names, and this is the driver of that class.
// Until such a device has once been plugged in, it lies in Windows's store of drivers and nowhere else.
const store = join(windows, "DriverStore", "FileRepository");
const kept = readdirSync(store).filter((name) => /^usbser\.inf_/i.test(name));
tell("Windows's own driver of a USB serial port", kept.map((name) => `${name.split("_")[1]}, made for ${madeFor(join(store, name, "usbser.sys"))}`).join("; ") || "not there", kept.length > 0);
for (const name of kept) {
  const said = readFileSync(join(store, name, "usbser.inf"));
  const text = said[0] === 0xff ? said.toString("utf16le") : said.toString("latin1");
  tell("it is taken for", [...new Set(text.match(/USB\\Class_02[\w&]*/gi) ?? [])].join(", ") || "nothing is said");
}

const inPowerShell = (command) => spawnSync("powershell", ["-NoProfile", "-Command", command], { encoding: "utf8" }).stdout ?? "";
// What the window draws with, and how it is asked what it shows. GitHub's computers run everything as an administrator,
// and for such a program Windows does not heed the environment a browser is given (Microsoft, "Develop secure WebView2
// apps"), only the computer's own policy: it is set for this one program and taken away at the end.
const name = "prowlone-dx-shell.exe";
const policy = "HKLM\\Software\\Policies\\Microsoft\\Edge\\WebView2\\AdditionalBrowserArguments";
const spoken = `--remote-debugging-port=${port} --remote-allow-origins=*`;
const isAdministrator = !isOpen && spawnSync("net", ["session"], { stdio: "ignore" }).status === 0;

let shell = null;
if (!isOpen) {
  const known = ["HKLM:\\SOFTWARE\\WOW6432Node", "HKLM:\\SOFTWARE", "HKCU:\\Software"].map((root) => `(Get-ItemProperty '${root}\\Microsoft\\EdgeUpdate\\Clients\\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}' -ErrorAction SilentlyContinue).pv`).join("; ");
  tell("the browser part of Windows before the installer", flat(inPowerShell(known)) || "not there");
  const installed = spawnSync(given[0], ["/S"]);
  tell("and after it", flat(inPowerShell(known)) || "not there");
  const program = join(process.env.LOCALAPPDATA, "ProwlOne DX", "prowlone-dx-shell.exe");
  tell("the installer", `ended with ${installed.status}; the program is made for ${madeFor(program)}`, existsSync(program));
  if (!existsSync(program)) process.exit(1);
  if (isAdministrator) tell("asked as an administrator", `the policy is ${spawnSync("reg", ["add", policy, "/v", name, "/t", "REG_SZ", "/d", spoken, "/f"]).status === 0 ? "set" : "not set"}`);
  shell = spawn(program, [], { stdio: "ignore", env: { ...process.env, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: spoken } });
}

let socket;
let last = 0;
const waiting = new Map();
const ask = (method, params = {}) =>
  new Promise((ok, no) => {
    last += 1;
    waiting.set(last, { ok, no });
    socket.send(JSON.stringify({ id: last, method, params }));
  });
const page = async (body) => {
  const answer = await ask("Runtime.evaluate", { expression: `(async () => { ${body} })()`, awaitPromise: true, returnByValue: true });
  if (answer.exceptionDetails) throw new Error(answer.exceptionDetails.exception?.description ?? answer.exceptionDetails.text);
  return answer.result.value;
};
const until = async (what, body, seconds) => {
  for (const end = Date.now() + seconds * 1000; Date.now() < end; await pause(250)) if (await page(body).catch(() => false)) return true;
  tell(what, "never came", false);
  return false;
};

try {
  const began = Date.now();
  while (!socket && Date.now() - began < 180_000) {
    const pages = await fetch(`http://127.0.0.1:${port}/json`).then((answer) => answer.json()).catch(() => []);
    const window = pages.find((one) => one.type === "page" && !one.url.startsWith("devtools"));
    if (window) socket = new WebSocket(window.webSocketDebuggerUrl);
    else await pause(500);
  }
  if (!socket) throw new Error("no window in three minutes");
  await new Promise((ok, no) => Object.assign(socket, { onopen: ok, onerror: no }));
  socket.onmessage = ({ data }) => {
    const { id, error, result } = JSON.parse(data);
    const one = waiting.get(id);
    waiting.delete(id);
    if (one) error ? one.no(new Error(JSON.stringify(error))) : one.ok(result);
  };
  if (await until("the first page", `return document.querySelector(".codeform") !== null;`, 60)) {
    tell("the window", `open after ${((Date.now() - began) / 1000).toFixed(1)} s: ${flat(await page(`return document.querySelector(".hero").innerText;`)).slice(0, 160)}`);
    tell("its version", flat(await page(`return [...document.querySelectorAll(".side *")].filter((e) => !e.children.length && /\\d\\.\\d+\\.\\d+/.test(e.textContent)).map((e) => e.textContent).join(" ");`)));
    tell("its browser", await page(`return navigator.userAgent;`));
    // The look for a cable goes through Windows's list of ports, and these computers have none (2026-12-31): an empty list
    // is an answer, a refusal is not, and it was printed here and not judged while the page said that a cable is there.
    const { state, error } = await page(`return await window.__TAURI_INTERNALS__.invoke("discover_adapters");`);
    tell("the look for a cable", error ? `${state}: ${error.code}, ${error.technicalDetails}` : state, state !== "ERROR");
    tell("the window says at its top", flat(await page(`return document.querySelector(".top .status").innerText;`)));
    // Sixteen letters nobody was given: only our server can say that there is no such code.
    const before = await page(`return document.querySelector(".hero").innerText;`);
    await page(`const field = document.querySelector(".codeform input"); Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set.call(field, "AAAA-AAAA-AAAA-AAAA"); field.dispatchEvent(new Event("input", { bubbles: true })); document.querySelector(".codeform .primary").click();`);
    if (await until("an answer to a code", `const now = document.querySelector(".hero"); return now.querySelector(".codeform") !== null && now.innerText !== ${JSON.stringify(before)};`, 40)) {
      const said = flat(await page(`return document.querySelector(".hero").innerText;`));
      tell("to a code nobody was given", said.slice(0, 200), /no such code|Такого коду немає|Такого кода нет/.test(said));
    }
    writeFileSync(join(folder, "window.png"), Buffer.from((await ask("Page.captureScreenshot", { format: "png" })).data, "base64"));
  }
  const engine = spawnSync("powershell", ["-NoProfile", "-Command", "(Get-Process msedgewebview2 -ErrorAction SilentlyContinue | Select-Object -First 1).Path"]);
  tell("the browser under it is made for", madeFor(flat(engine.stdout)));
  if (isOpen) await ask("Browser.close").catch(() => {});
} catch (error) {
  tell("the look", error.message, false);
  if (shell) {
    tell("the program", shell.exitCode === null ? "is running" : `ended with ${shell.exitCode}`);
    tell("its window", flat(inPowerShell(`Get-Process prowlone-dx-shell -ErrorAction SilentlyContinue | ForEach-Object { "'" + $_.MainWindowTitle + "', answers: " + $_.Responding }`)) || "none");
    tell("what draws in it", flat(inPowerShell("Get-CimInstance Win32_Process -Filter \"Name='msedgewebview2.exe'\" | Select-Object -First 1 -ExpandProperty CommandLine")).slice(0, 700) || "nothing is running");
    tell("what Windows wrote down", flat(inPowerShell("Get-WinEvent -FilterHashtable @{ LogName = 'Application'; Level = 1, 2; StartTime = (Get-Date).AddMinutes(-6) } -ErrorAction SilentlyContinue | Select-Object -First 4 | ForEach-Object { $_.ProviderName + ': ' + $_.Message }")).slice(0, 900) || "no error");
  }
}
if (shell) {
  // The whole screen as a person has it before the eyes.
  inPowerShell(`Add-Type -AssemblyName System.Windows.Forms, System.Drawing; $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds; $p = New-Object System.Drawing.Bitmap $b.Width, $b.Height; [System.Drawing.Graphics]::FromImage($p).CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size); $p.Save('${resolve(folder, "screen.png")}')`);
  await pause(3000);
  if (shell.exitCode === null) shell.kill();
  if (isAdministrator) spawnSync("reg", ["delete", policy, "/v", name, "/f"]);
}
console.log(wrong ? `${wrong} not as they should be` : "all of it as it should be");
process.exit(wrong ? 1 : 0);
