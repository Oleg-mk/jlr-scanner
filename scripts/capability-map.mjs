// The map of SDD's functions, counted from its own rows.
//
// docs/CAPABILITY_MATRIX.md is what the product is measured by (the owner,
// 2026-12-26: «Так, від SDD»). Its numbers used to be typed by hand and its
// rows went stale beside the work. They are counted here, and the guard
// (check-architecture.mjs) fails when the page and the count disagree, when a
// cell says a word the page's own list has not got, and when a version has
// moved on without the map being gone through for it.
//
//   node scripts/capability-map.mjs           say what is wrong
//   node scripts/capability-map.mjs --write   write the count into the page
import { readFile, writeFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";

const root = new URL("../", import.meta.url);
const page = new URL("docs/CAPABILITY_MATRIX.md", root);
// What is added to SDD, in words: the page the owner asked for on 2026-12-29, and what each of its two languages says of being kept.
const registers = [
  { name: "docs/BEYOND_SDD.md", at: (version) => `**gone through for ${version}**`, rows: (count) => `**${count} rows**` },
  { name: "docs/BEYOND_SDD.uk.md", at: (version) => `**переглянуто для ${version}**`, rows: (count) => `таких рядків ${count},` },
];
const BEGIN = "<!-- map:begin -->";
const END = "<!-- map:end -->";
const HEAD = "| Function | SDD 169 | Here |";

/** The rows of the map: the section each stands in, and the word each cell begins with. */
export function rowsOf(text) {
  const rows = [];
  let section = "";
  let inMap = false;
  for (const line of text.split(/\r?\n/)) {
    if (line.startsWith("## ")) section = line.slice(3).trim();
    if (line.startsWith(HEAD)) inMap = true;
    else if (!line.startsWith("|")) inMap = false;
    else if (inMap && !line.startsWith("| ---")) {
      const cells = line.split("|").slice(1, -1).map((cell) => cell.trim());
      const word = (cell) => /^\*\*(.+?)\*\*/.exec(cell ?? "")?.[1] ?? null;
      rows.push({
        section,
        name: cells[0],
        cells: cells.length,
        sdd: word(cells[1]),
        here: word(cells[2]),
        ahead: word(cells[3]),
        ceiling: word(cells[4]),
      });
    }
  }
  return rows;
}

/** The words the page itself explains, from the list at its head. */
function wordsOf(text) {
  return new Set([...text.matchAll(/^\| `(.+?)` \| /gm)].map((found) => found[1]));
}

const SDD_HAS = new Set(["yes", "partly", "likely"]);
const COLUMNS = ["built", "partly", "shown", "no", "never"];

function columnOf(row) {
  if (row.here === "excluded" || row.ceiling === "other hardware") return "never";
  return row.here;
}

/** The rows SDD has nothing for. */
const beyondOf = (rows) => rows.filter((row) => !SDD_HAS.has(row.sdd) && row.sdd !== "JLR online services");

/** The count, as the page carries it. */
export function countOf(text) {
  const rows = rowsOf(text);
  const has = rows.filter((row) => SDD_HAS.has(row.sdd));
  const online = rows.filter((row) => row.sdd === "JLR online services");
  const beyond = beyondOf(rows);
  const line = (name, of) =>
    `| ${name} | ${of.length} | ${COLUMNS.map((column) => of.filter((row) => columnOf(row) === column).length).join(" | ")} |`;
  const sections = [...new Set(has.map((row) => row.section))];
  const all = (column) => has.filter((row) => columnOf(row) === column).length;
  return [
    "What SDD does, in the order of its own program, and how much of it is here:",
    "",
    "| Part of SDD | functions | built | partly | only shown | not here | excluded, or other hardware |",
    "| --- | ---: | ---: | ---: | ---: | ---: | ---: |",
    ...sections.map((section) => line(section, has.filter((row) => row.section === section))),
    line("**all of SDD**", has),
    "",
    `Of SDD's ${has.length} functions **${all("built")} are built, ${all("partly")} are done in part, ${all("shown")} are only told in words, ${all("no")} are not here**, and ${all("never")} are excluded by the safety rules or need other hardware. ${online.length} more live in JLR's online services. ${beyond.length} rows are beyond SDD: they are what this product does and SDD does not, and they are not counted above.`,
  ].join("\n");
}

function blockOf(text) {
  const from = text.indexOf(BEGIN);
  const to = text.indexOf(END);
  return from < 0 || to < from ? null : text.slice(from + BEGIN.length, to).replace(/\r/g, "").trim();
}

/** What is wrong with the map; empty when it is as it should be. */
export async function mapFailures() {
  const text = await readFile(page, "utf8");
  const { version } = JSON.parse(await readFile(new URL("package.json", root), "utf8"));
  const failures = [];
  const words = wordsOf(text);
  for (const row of rowsOf(text)) {
    if (row.cells !== 6) failures.push(`docs/CAPABILITY_MATRIX.md: "${row.name}" has ${row.cells} cells, not 6`);
    for (const word of [row.sdd, row.here, row.ahead, row.ceiling]) {
      if (!words.has(word)) failures.push(`docs/CAPABILITY_MATRIX.md: "${row.name}" says "${word}", which the page does not explain`);
    }
  }
  if (blockOf(text) !== countOf(text)) {
    failures.push("docs/CAPABILITY_MATRIX.md: its count is not that of its rows; node scripts/capability-map.mjs --write");
  }
  if (!text.includes(`**gone through for ${version}**`)) {
    failures.push(`docs/CAPABILITY_MATRIX.md has not been gone through for ${version}: go over its rows and name the version there`);
  }
  const beyond = beyondOf(rowsOf(text)).length;
  const lines = new Set();
  for (const { name, at, rows } of registers) {
    const register = await readFile(new URL(name, root), "utf8");
    lines.add(register.split(/\r?\n/).filter((line) => line.startsWith("| ")).length);
    if (!register.includes(at(version))) {
      failures.push(`${name} has not been gone through for ${version}: does it tell what this version adds to SDD? Then name the version there`);
    }
    if (!register.includes(rows(beyond))) {
      failures.push(`${name}: the map has ${beyond} rows beyond SDD now; see that each is told there, and say how many`);
    }
  }
  if (lines.size > 1) failures.push(`${registers.map(({ name }) => name).join(" and ")} do not tell the same: one has a line the other has not`);
  return failures;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  if (process.argv.includes("--write")) {
    const text = await readFile(page, "utf8");
    const from = text.indexOf(BEGIN) + BEGIN.length;
    await writeFile(page, `${text.slice(0, from)}\n${countOf(text)}\n${text.slice(text.indexOf(END))}`);
  }
  const failures = await mapFailures();
  if (failures.length > 0) {
    console.error(failures.join("\n"));
    process.exitCode = 1;
  } else {
    console.log("The map of SDD's functions: OK");
  }
}
