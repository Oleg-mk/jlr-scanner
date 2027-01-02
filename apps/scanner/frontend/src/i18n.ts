import { createContext, useContext } from "react";
import type { HelpLanguage } from "./helpLanguage";
import { grouped } from "./numbers";

/**
 * Interface language. The application's own words come in English, Russian
 * and Ukrainian. The vehicle data's words are shown as the loaded library has
 * them: SDD's text database carries twelve languages, Russian among them and
 * Ukrainian not. Module names follow the interface into Russian and stay
 * English for Ukrainian (see `dataLanguage`); the text SDD wrote about a
 * code — its description, its failure type, its help — follows the reader's
 * own choice between English and Russian (ADR-0034, `helpLanguage`).
 *
 * Strings are keyed by their English text, so a missing translation shows
 * the English rather than a key, and tests read the English they assert.
 * `{name}` placeholders are filled from the params.
 */
export type Language = "en" | "ru" | "uk";

export const LANGUAGE_STORAGE_KEY = "prowlone.language";

/** The name in full, and the two letters cut into the plate beside it. */
export const languages: Array<{ id: Language; label: string; short: string }> = [
  { id: "en", label: "English", short: "EN" },
  { id: "ru", label: "Русский", short: "RU" },
  { id: "uk", label: "Українська", short: "UA" },
];

/**
 * SDD's language code whose data text matches the interface language, or
 * null when SDD has none for it (Ukrainian) and English is shown instead.
 */
export function dataLanguage(language: Language): "eng" | "rus" | null {
  switch (language) {
    case "ru":
      return "rus";
    case "en":
      return "eng";
    default:
      return null;
  }
}

/**
 * Our own wording's language code for the interface language, or null for
 * English, which is the loaded data's own. Unlike `dataLanguage` this knows
 * Ukrainian, because the text is ours and not SDD's.
 */
export function productLanguage(language: Language): "ukr" | "rus" | null {
  switch (language) {
    case "uk":
      return "ukr";
    case "ru":
      return "rus";
    default:
      return null;
  }
}

/**
 * A fault code's wording: ours for the interface language when we have it
 * (the standard's codes, ADR-0025; in English only where the loaded data has
 * no words for the code, or another's); otherwise SDD's own description in the
 * language chosen for SDD's text, when the library carries it (ADR-0034,
 * amended); otherwise the loaded data's English. The English is returned as
 * well whenever something else is shown, so the caller can put it beside —
 * a tester quotes the English, and every report carries only that.
 */
export function codeText(
  texts: Record<string, string> | undefined,
  english: string | null,
  language: Language,
  sddTexts?: Record<string, string>,
  helpLanguage?: HelpLanguage,
): { shown: string | null; original: string | null } {
  const ours = texts?.[productLanguage(language) ?? "eng"];
  if (ours !== undefined) return { shown: ours, original: english };
  // A maker's code named by the data in Ukrainian is named in our words as
  // well: SDD has no Ukrainian for the reader to choose or refuse.
  const named = language === "uk" ? sddTexts?.ukr : undefined;
  if (named !== undefined) return { shown: named, original: english };
  const theirs =
    helpLanguage !== undefined && helpLanguage !== "eng" ? sddTexts?.[helpLanguage] : undefined;
  if (theirs !== undefined) return { shown: theirs, original: english };
  return { shown: english, original: null };
}

/**
 * SDD's own text in the language chosen for such text (ADR-0034): the
 * Russian when it is chosen and the library has it, otherwise the English —
 * for the failure type wording and anything else SDD wrote about a code.
 */
export function sddText(
  texts: Record<string, string> | undefined,
  fallback: string | null,
  helpLanguage: HelpLanguage,
): string | null {
  if (helpLanguage !== "eng" && texts?.[helpLanguage] !== undefined) return texts[helpLanguage];
  return texts?.eng ?? fallback;
}

/** Pick the data text for the interface language, English when SDD has none. */
export function dataText(
  texts: Record<string, string> | undefined,
  fallback: string | null,
  language: Language,
): string | null {
  const code = dataLanguage(language);
  if (texts !== undefined && code !== null && texts[code] !== undefined) return texts[code];
  return texts?.eng ?? fallback;
}

const uk: Record<string, string> = {
  // A whole-car read that has ended (2026-12-17).
  "The cable was disconnected. {done} of {total} modules were asked.": "Кабель від'єднано. Опитано {done} із {total} модулів.",
  "The check is complete": "Перевірку завершено",
  "The check stopped": "Перевірку зупинено",
  "{answered} of {asked} modules answered.": "Відповіли {answered} із {asked} модулів.",
  "Fault codes: {codes}, modules with codes: {modules}.": "Кодів несправностей: {codes}, у модулях: {modules}.",
  "No fault codes were found.": "Кодів несправностей не знайдено.",
  "No fault codes were found in the modules that gave them.": "У блоках, що дали свої коди, несправностей не знайдено.",
  "Refused to give their codes: {refused}.": "Відмовилися дати коди: {refused}.",
  "The mileage is read": "Пробіг прочитано",
  "The mileage was not read": "Пробіг не прочитано",
  "Show the mileage": "Показати пробіг",
  "The module passports are read": "Паспорти модулів прочитано",
  "The module passports were not read": "Паспорти модулів не прочитано",
  "Show the passports": "Показати паспорти",
  "The configuration is read": "Конфігурацію прочитано",
  "The configuration was not read": "Конфігурацію не прочитано",
  "Close": "Закрити",
  "behind a gateway": "за шлюзом",
  // The modules behind a gateway (ADR-0036, amendment of 2026-12-17).
  "{gateway} did not answer.": "{gateway} не відповів.",
  "The link to the adapter was lost and the reading stopped": "Зв'язок з адаптером обірвався, читання зупинено",
  "The gateway was still passing requests on and the reading stopped": "Шлюз досі передавав запити далі, читання зупинено",
  "{gateway} is left alone for a moment…": "Коротка пауза для {gateway}…",
  "The service mode is asked for first.": "Спершу буде запит на сервісний режим.",
  "Behind {gateway}": "За {gateway}",
  "behind {gateway}": "за {gateway}",
  "through {gateway}, at {address}": "через {gateway}, адреса {address}",
  "Read these modules ({count})": "Прочитати ці модулі ({count})",
  "Reading {module} through {gateway}…": "Читання {module} через {gateway}…",
  "{answered} of {asked} modules behind {gateway} answered.":
    "Відповіли {answered} із {asked} модулів за {gateway}.",
  "Read the modules behind {gateway}": "Прочитати модулі за {gateway}",
  "Read {count} modules": "Прочитати модулів: {count}",
  "Operation: read the modules behind a gateway · class SERVICE_ROUTINE":
    "Операція: читання модулів за шлюзом · клас SERVICE_ROUTINE",
  "{gateway} is told to pass the requests on to one module, the module's part number and fault codes are read, and {gateway} is told to stop. Then the next module.":
    "{gateway} отримує команду передавати запити одному модулю, читаються номер деталі й коди несправностей цього модуля, і {gateway} отримує команду припинити. Далі наступний модуль.",
  "Nothing is written to any module and no code is cleared.":
    "У жоден модуль нічого не записується, жоден код не стирається.",
  "The modules behind the gateway are not read": "Модулі за шлюзом не прочитано",
  "The module behind the gateway was not read": "Модуль за шлюзом не прочитано",
  "Behind the gateway {module}: it passes a request on only after a command. Read in the service mode, by the button of this lane.":
    "За шлюзом {module}: він передає запит далі лише за командою. Читається в сервісному режимі, кнопкою цієї лінії.",
  "Behind the gateway {module}: it passes a request on only after a command, and the loaded data gives this module no address there.":
    "За шлюзом {module}: він передає запит далі лише за командою, а завантажені дані не дають адреси цього модуля.",
  "Behind a gateway that the loaded library does not name; a library issued now names it.":
    "За шлюзом, якого завантажена бібліотека не називає; нова бібліотека його називає.",
  "These modules sit behind {module}, which passes a request on only after a command. They are read apart from the check, in the service mode.":
    "Ці модулі стоять за {module}, який передає запит далі лише за командою. Їх читають окремо від перевірки, у сервісному режимі.",
  "it gives no reason":
    "причини не каже",
  "it does not know such a request":
    "такого запиту він не знає",
  "it did not take the form of the request":
    "не прийняв форми запиту",
  "it is busy, ask again in a moment":
    "він зайнятий, спитайте ще раз за мить",
  "not in the state the car is in now":
    "не в тому стані, в якому авто зараз",
  "something else has to be done first":
    "перед цим треба зробити щось інше",
  "the module behind it does not answer":
    "модуль за ним не відповідає",
  "it keeps nothing under this address":
    "за цією адресою він нічого не тримає",
  "it asks for protected access, which ProwlOne does not open":
    "просить захищений доступ, якого ProwlOne не відкриває",
  "too many attempts at protected access were made":
    "було забагато спроб захищеного доступу",
  "it wants some time to pass first":
    "спершу має минути певний час",
  "it was still at work on the answer":
    "він ще готував відповідь",
  "not in the session it is in":
    "не в тому сеансі, в якому він зараз",
  "{gateway} did not pass the request on: {refusal}.":
    "{gateway} не передав запит далі: {refusal}.",
  "{gateway} does not see it on its network, and the car's configuration says it is not fitted.":
    "{gateway} не бачить його у своїй мережі, і за конфігурацією на цьому авто його немає.",
  "{gateway} does not see it on its network: it is not fitted, or it is not working.":
    "{gateway} не бачить його у своїй мережі: він не встановлений або не працює.",
  "{gateway} does not see it on its network, though every such car has it: it may be without power or not working.":
    "{gateway} не бачить його у своїй мережі, хоча на кожному такому авто він є: можливо, без живлення або не працює.",
  "{gateway} does not see it on its network, though the car's configuration says it is fitted: it may be without power or not working.":
    "{gateway} не бачить його у своїй мережі, хоча за конфігурацією на цьому авто він є: можливо, без живлення або не працює.",
  "Not seen by {gateway}":
    "{gateway} його не бачить",
  "4,095 is the most a counter of twelve bits holds: the true number of days may be greater":
    "4 095 — найбільше, що вміщає лічильник на дванадцять бітів: насправді днів може бути більше",
  "{gateway} did not pass the request on.": "{gateway} не передав запит далі.",
  "{gateway} answered for itself, so nothing is known of this module.":
    "{gateway} відповів за себе, тому про цей модуль нічого не відомо.",
  "Neither part number tells this module from {gateway}, so these codes may be {gateway}'s.":
    "За номерами деталей цей модуль не відрізнити від {gateway}, тому ці коди можуть належати {gateway}.",
  "Part number {number}, read through {gateway}.":
    "Номер деталі {number}, прочитано через {gateway}.",
  "Modules read through a gateway": "Модулі, прочитані через шлюз",
  "The gateway was told to pass the requests on to one module at a time, after one confirmation, and told to stop after each. Nothing was written to any module.":
    "Шлюз отримував команду передавати запити по одному модулю, після одного підтвердження, і команду припинити після кожного. У жоден модуль нічого не записано.",
  "Through": "Через",
  "Part number": "Номер деталі",
  "no fault codes": "кодів немає",
  // The line cut into the foot of the plate (2026-09-13)
  "© 2026 Oleg-mk · AGPL-3.0 · written with Claude (Anthropic)":
    "© 2026 Oleg-mk · AGPL-3.0 · написано з Claude (Anthropic)",
  "macOS and Windows, native on Apple silicon, Intel and x86 — connect it and read; the adapter needs no driver of its own.":
    "macOS і Windows, нативно на Apple silicon, Intel і x86 — під'єднайте і читайте; адаптеру не потрібен власний драйвер.",
  "Independent software. Jaguar, Land Rover, Range Rover and SDD are trademarks of Jaguar Land Rover Limited; this application is not affiliated with or endorsed by it.":
    "Незалежне програмне забезпечення. Jaguar, Land Rover, Range Rover і SDD — торгові марки Jaguar Land Rover Limited; цей застосунок не пов'язаний з нею і нею не схвалений.",
  // The language of SDD's own text (ADR-0034)
  "Text language": "Мова тексту",
  "English": "Англійська",
  "Russian": "Російська",
  "SDD's own text, in English or Russian; there is no Ukrainian version.":
    "Текст SDD як є, англійською або російською; української версії немає.",
  "This library carries no Russian text for it.":
    "У цій бібліотеці немає російського тексту для цього.",
  // Header and session
  "Simulator UI preview": "Попередній перегляд інтерфейсу (симулятор)",
  "Development preview only — no Mongoose or vehicle communication.":
    "Лише попередній перегляд для розробки — без Mongoose і без звʼязку з автомобілем.",
  "Adapter ready": "Адаптер готовий",
  "Board unverified": "Плату не перевірено",
  "Adapter found": "Адаптер знайдено",
  "Adapter error": "Помилка адаптера",
  "No adapter": "Адаптера немає",
  Library: "Бібліотека",
  "Library: failed": "Бібліотека: помилка",
  "Library: built-in": "Бібліотека: вбудована",
  "Saving…": "Збереження…",
  "Save session report": "Зберегти звіт сесії",
  "New session": "Нова сесія",
  "Start a new session?": "Розпочати нову сесію?",
  "The report, the survey and the reads of this session are dropped unless saved. The adapter stays connected and the library stays loaded.":
    "Звіт, огляд і читання цієї сесії буде втрачено, якщо їх не збережено. Адаптер лишається під'єднаним, бібліотека завантаженою.",
  "Start": "Розпочати",
  "Cancel": "Скасувати",
  Language: "Мова",
  done: "виконано",
  next: "наступний",
  "to do": "попереду",
  "One session, one report": "Одна сесія — один звіт",
  "Preparation": "Підготовка",
  "Module network": "Мережа модулів",
  "Listening and standard OBD-II": "Прослуховування і стандартне OBD-II",
  "Session report": "Звіт сесії",
  "Step {list}": "Крок {list}",
  "Steps {list}": "Кроки {list}",
  "Go to step {index}": "Перейти до кроку {index}",
  "One file with the survey, every capture and every read of this session. Send it, with a few lines about the car and the adapter, through the channel you received the build from.":
    "Один файл з оглядом, усіма захопленнями та читаннями цієї сесії. Надішліть його з кількома рядками про авто та адаптер тим каналом, яким отримали збірку.",
  Session: "Сесія",
  "Everything recorded. Save the report and send it with the tester programme.":
    "Усе записано. Збережіть звіт і надішліть його за програмою тестування.",
  Done: "Виконано",
  Next: "Далі",
  "To do": "Попереду",
  optional: "необовʼязково",
  "And also: {kinds}.": "І ще: {kinds}.",
  "Recorded in this session: {captures} capture(s), {reads} module read(s), {calibrations} calibration read(s), {standard} standard OBD-II read(s), {live} live read run(s).":
    "Записано в цій сесії: захоплень — {captures}, читань модулів — {reads}, читань калібрування — {calibrations}, стандартних читань OBD-II — {standard}, живих читань — {live}.",
  "Connect the adapter": "Підключити адаптер",
  "Detect the MongoosePro JLR and verify board communication.":
    "Знайти MongoosePro JLR і перевірити звʼязок із платою.",
  "Load the data library": "Завантажити бібліотеку даних",
  "The library that was sent to you, as it came.":
    "Бібліотека, яку вам надіслали, такою, як прийшла.",
  "Choose the vehicle": "Обрати автомобіль",
  "Programme and model years from the library; engine if known.":
    "Програма і модельні роки з бібліотеки; двигун, якщо відомий.",
  "Survey the modules": "Оглянути модулі",
  "Nothing is transmitted; every module is listed with its reach.":
    "Нічого не передається; кожен модуль показано з його досяжністю.",
  "Listen to a bus": "Прослухати шину",
  "Optional, zero-risk first contact: the adapter only listens.":
    "Необовʼязковий перший контакт без ризику: адаптер лише слухає.",
  "Read a module": "Прочитати модуль",
  "Fault codes or one identifier from a reachable module.":
    "Коди несправностей або один ідентифікатор із досяжного модуля.",
  "Save the session report": "Зберегти звіт сесії",
  "One file with everything recorded, for the tester programme.":
    "Один файл з усім записаним — для програми тестування.",
  "Run a service operation": "Виконати сервісну операцію",
  "Pick the module and read its codes: the clear and its self tests appear under them.":
    "Оберіть модуль і прочитайте його коди: стирання і самотести з'являться під ними.",
  "Saved by itself after every operation; press to save a copy where you choose.":
    "Зберігається само після кожної операції; натисніть, щоб зберегти копію, де оберете.",
  "Saved by itself after every operation: {path}":
    "Зберігається само після кожної операції: {path}",
  "Adapter connected and board communication verified.":
    "Адаптер підключено, звʼязок із платою перевірено.",
  "Adapter detected.": "Адаптер виявлено.",
  "Adapter not detected.": "Адаптер не виявлено.",
  "Live vehicle status: not yet externally validated.":
    "Стан на живому авто: ще не підтверджено зовні.",

  // Vehicle card
  Vehicle: "Автомобіль",
  "Not chosen yet": "Ще не обрано",
  "Model years": "Модельні роки",
  Engine: "Двигун",
  "not stated": "не вказано",
  VIN: "VIN",
  "17 characters from the plate or the registration": "17 символів з таблички або техпаспорта",
  "Decoding…": "Розпізнавання…",
  "Decode VIN": "Розпізнати VIN",
  "Or choose the car from what the loaded data describes. A decoded VIN pre-selects it; confirm the engine.":
    "Або оберіть авто з того, що описують завантажені дані. Розпізнаний VIN обирає його наперед; підтвердьте двигун.",
  "Until a library is loaded, describe the vehicle as SDD names it.":
    "Поки бібліотеку не завантажено, опишіть автомобіль так, як його називає SDD.",
  Programme: "Програма",
  "Choose a programme": "Оберіть програму",
  Choose: "Оберіть",
  "Not stated": "Не вказано",
  "Model year": "Модельний рік",
  "SDD breakpoint marker": "Маркер SDD (breakpoint)",
  "as SDD names it": "як його називає SDD",
  "Working…": "Виконується…",
  "Survey modules": "Оглянути модулі",
  "Survey summary": "Підсумок огляду",
  "modules known": "модулів відомо",
  // The one line under the map, and the list of what the check found (2026-09-18).
  "{known} modules known: {reachable} reachable over the adapter, {behind} behind a gateway, {unreachable} not reachable.":
    "Відомо блоків: {known}. Через адаптер досяжні {reachable}, за шлюзом {behind}, недосяжні {unreachable}.",
  "{known} modules known: {reachable} reachable over the adapter, {unreachable} not reachable.":
    "Відомо блоків: {known}. Через адаптер досяжні {reachable}, недосяжні {unreachable}.",
  "{known} modules known: {reachable} reachable over the adapter, {hypothesis} on an unverified route, {unreachable} not reachable.":
    "Відомо блоків: {known}. Через адаптер досяжні {reachable}, на неперевіреному маршруті {hypothesis}, недосяжні {unreachable}.",
  "{known} modules known: {reachable} reachable over the adapter, {hypothesis} on an unverified route, {behind} behind a gateway, {unreachable} not reachable.":
    "Відомо блоків: {known}. Через адаптер досяжні {reachable}, на неперевіреному маршруті {hypothesis}, за шлюзом {behind}, недосяжні {unreachable}.",
  "No modules are known for this vehicle in the loaded data. Check the programme name and the SDD breakpoint marker, and that a library is loaded.":
    "У завантажених даних для цього авто не відомо жодного блока. Перевірте назву програми, маркер SDD і те, чи завантажена бібліотека.",
  "What the car answered": "ЩО ВІДПОВІВ АВТОМОБІЛЬ",
  "No fault codes": "Кодів несправностей немає",
  "No module gave its fault codes": "Жоден блок не дав своїх кодів",
  "No fault codes among the modules that gave them": "Серед блоків, що дали коди, несправностей немає",
  "{read} module(s) asked, {clean} answered with nothing, {refused} refused, {failed} did not answer.":
    "Опитано блоків: {read}. Без кодів відповіли {clean}, відмовили {refused}, не відповіли {failed}.",
  "{codes} fault code(s) in {modules} module(s)": "Кодів несправностей: {codes}, у блоках: {modules}",
  "{read} module(s) asked, {clean} answered with nothing, {failed} did not answer.":
    "Опитано блоків: {read}. Без кодів відповіли {clean}, не відповіли {failed}.",
  "Hide the codes": "Сховати коди",
  "Show the codes": "Показати коди",
  "{count} code(s)": "кодів: {count}",
  "Put the passports away": "Сховати паспорти",
  "Put the readings away": "Сховати показники",
  // The session's precondition (ADR-0030, 2026-09-19).
  "The battery reads {volts} V, in SDD's low band, under {limit} V ({source}, {age}). Connect an external power supply before reading modules.":
    "Акумулятор показує {volts} В, це низька смуга за SDD, нижче {limit} В ({source}, {age}). Підключіть зовнішнє живлення, перш ніж читати модулі.",
  "from the battery monitor": "з монітора акумулятора",
  "from {year}": "з {year}",
  "from the OBD read": "зі стандартного читання OBD",
  "from the live read": "з живого читання",
  "from the live read of {module}": "з живого читання {module}",
  "read at an unknown time": "час читання невідомий",
  "Show the readings": "Показати показники",
  "Put the configuration away": "Сховати конфігурацію",
  "Show the configuration": "Показати конфігурацію",
  "Show the readings of {modules} module(s)": "Показати показники ({modules})",
  "Show the passports of {modules} module(s)": "Показати паспорти ({modules})",
  reachable: "досяжних",
  "on unverified routes": "на неперевірених маршрутах",
  "not reachable": "недосяжних",

  // Network map
  "Every module the data knows": "Кожен модуль, відомий даним",
  "Vehicle network": "Мережа автомобіля",
  "Also try unverified routes": "Також пробувати неперевірені маршрути",
  "Stop after this module ({done}/{total})": "Зупинити після цього модуля ({done}/{total})",
  "Check all modules ({count})": "Перевірити всі модулі ({count})",
  "Describe the vehicle and survey it: every module the loaded data associates with it appears here on its bus, with what the adapter can do about it. Nothing is transmitted by the survey.":
    "Опишіть автомобіль і огляньте його: кожен модуль, який завантажені дані повʼязують з ним, зʼявиться тут на своїй шині разом з тим, що адаптер може з ним зробити. Огляд нічого не передає.",
  " Connect and verify the adapter to read modules; the check sends one read-only fault-code request per module.":
    " Підключіть і перевірте адаптер, щоб читати модулі; перевірка надсилає кожному модулю один запит кодів несправностей (лише читання).",
  " The check sends one read-only fault-code request per module and marks what answered.":
    " Перевірка надсилає кожному модулю один запит кодів несправностей (лише читання) і позначає, хто відповів.",
  "{lane} modules": "Модулі шини {lane}",
  Legend: "Легенда",
  "documented route; can be read": "задокументований маршрут; можна читати",
  "route is a hypothesis; an answer confirms it": "маршрут — гіпотеза; відповідь її підтверджує",
  "not reachable from the adapter; the reason is shown": "недосяжний з адаптера; причину показано",
  "answered a read-only request": "відповів на запит читання",
  "no answer within the timeout": "немає відповіді за час очікування",
  "optional on this car and silent: likely not fitted":
    "опційний на цьому авто й мовчить: імовірно, не встановлений",
  "Optional, not fitted?": "Опційний, не встановлений?",
  "Not fitted": "Не встановлений",
  "Fitted, no answer": "Встановлений, не відповідає",
  "No answer, as the car's configuration says: {because}.":
    "Немає відповіді, як і каже конфігурація авто: {because}.",
  "No answer, though the car's configuration says this module is fitted: {because}.":
    "Немає відповіді, хоча конфігурація авто каже, що цей модуль встановлений: {because}.",
  "The car's configuration says it is not fitted ({because}): the configuration may not match the car.":
    "Конфігурація авто каже, що його не встановлено ({because}): конфігурація може не відповідати авто.",
  "silent, and the car's configuration says it is not fitted":
    "мовчить, і конфігурація авто каже, що його не встановлено",
  "silent, though the car's configuration says it is fitted":
    "мовчить, хоча конфігурація авто каже, що його встановлено",
  "{count} of the silent are optional on this car: SDD shows them as not fitted, not as faults.":
    "З тих, що мовчать, {count} — опційні на цьому авто: SDD показує їх як не встановлені, а не як несправні.",
  "No answer. SDD lists this module as optional on this car, and shows it silent as not fitted rather than as a fault.":
    "Немає відповіді. SDD зазначає цей модуль як опційний на цьому авто й показує його мовчання як «не встановлений», а не як несправність.",
  "negative response or failed read": "негативна відповідь або невдале читання",
  "No bus": "Без шини",
  "bus not recorded in the data": "шина не записана в даних",
  "unverified: {route}": "неперевірено: {route}",
  "not bound: {reason}": "не привʼязано: {reason}",
  "not bound to the adapter": "не привʼязано до адаптера",
  "no adapter route": "маршруту адаптера немає",
  "pins {pins}": "контакти {pins}",

  // Node states
  "Reading…": "Читання…",
  "A read-only request is in flight.": "Запит читання надіслано, очікуємо відповідь.",
  Declined: "Відхилено",
  "The module answered with a negative response: {response}.":
    "Модуль відповів негативною відповіддю: {response}.",
  "1 fault code": "1 код несправності",
  "{count} fault codes": "Кодів несправностей: {count}",
  Answered: "Відповів",
  "Answered from {who} with {count} fault code(s).":
    "Відповідь від {who}: кодів несправностей — {count}.",
  "Answered from {who}; no fault codes.":
    "Відповідь від {who}; кодів несправностей немає.",
  "Answered from {who}.": "Відповідь від {who}.",
  "the module": "модуля",
  "No answer": "Немає відповіді",
  "No answer on the hypothesised route. Silence does not confirm it; the report records the attempt.":
    "Немає відповіді на гіпотетичному маршруті. Мовчання його не підтверджує; спробу записано у звіт.",
  "No answer within the timeout. The module may be absent, asleep, or on another bus.":
    "Немає відповіді за час очікування. Модуля може не бути, він може спати або бути на іншій шині.",
  Failed: "Помилка",
  "The read failed before an answer.": "Читання не вдалося до отримання відповіді.",
  Reachable: "Досяжний",
  "Documented route: {route}.": "Задокументований маршрут: {route}.",
  "Unverified route": "Неперевірений маршрут",
  "Route is a hypothesis: {route}. A read-only answer confirms it; silence refutes it.":
    "Маршрут — гіпотеза: {route}. Відповідь на запит читання підтверджує його; мовчання спростовує.",
  "Not on this vehicle": "Не на цьому авто",
  "Car not fully described": "Авто описано не повністю",
  "This module's data depends on something not yet chosen in the car's description: the model years, the engine or its variant.":
    "Дані про цей модуль залежать від того, чого в описі авто ще не вибрано: модельних років, двигуна або його варіанта.",
  "The data does not associate this module with the described vehicle.":
    "Дані не повʼязують цей модуль з описаним автомобілем.",
  "Not reachable": "Недосяжний",
  "The data does not place this module on an adapter route.":
    "Дані не ставлять цей модуль на маршрут адаптера.",

  // Module details
  Module: "Модуль",
  "Choose a module": "Оберіть модуль",
  "Pick a module on the network map to see how it is reached, what it can be asked, and to read its fault codes or one identifier. Every request is read-only.":
    "Оберіть модуль на карті мережі, щоб побачити, як до нього дістатися, про що його можна запитати, і прочитати його коди несправностей або один ідентифікатор. Кожен запит — лише читання.",
  Read: "Прочитати",
  Bus: "Шина",
  "not recorded": "не записано",
  "Adapter route": "Маршрут адаптера",
  Addresses: "Адреси",
  Protocol: "Протокол",
  "Readable identifiers": "Читабельних ідентифікаторів",
  Operation: "Операція",
  "Fault codes": "Коди несправностей",
  // What the read brings back, said before the list is opened (2026-09-18).
  "One value the module holds": "Одне значення, яке зберігає модуль",
  "Which value": "Яке значення",
  "Choose a value": "Оберіть значення",
  "What the module says it is": "Що модуль каже про себе",
  Identifier: "Ідентифікатор",
  "Choose an identifier": "Оберіть ідентифікатор",
  "Save read report": "Зберегти звіт читання",
  "This module's route is an unverified hypothesis. The request is read-only; an answer confirms the route, silence refutes it. Either way, save the report.":
    "Маршрут цього модуля — неперевірена гіпотеза. Запит лише читає; відповідь підтверджує маршрут, мовчання спростовує. У будь-якому разі збережіть звіт.",
  "Connect and verify MongoosePro JLR to enable reads.":
    "Підключіть і перевірте MongoosePro JLR, щоб читання стало доступним.",
  "Technical details": "Технічні деталі",
  Parameter: "Параметр",
  Value: "Значення",
  Note: "Примітка",
  "Fault code": "Код несправності",
  "Present now": "Є зараз",
  Confirmed: "Підтверджений",
  Pending: "Очікуваний",
  Historic: "Історичний",
  "Status unknown": "Стан невідомий",
  "warning lamp on": "горить контрольна лампа",
  Description: "Опис",
  "Failure type": "Тип відмови",
  Status: "Стан",
  "No wording in the loaded data": "У завантажених даних немає опису",
  "generic wording": "загальний опис",
  "No fault codes reported.": "Кодів несправностей не повідомлено.",
  "Exchange as it happened": "Обмін так, як він відбувся",
  Request: "Запит",
  Answer: "Відповідь",
  "after {count} response-pending": "після {count} відповідей «очікуйте»",
  Data: "Дані",

  // Tools: adapter
  Adapter: "Адаптер",
  "Adapter not detected": "Адаптер не виявлено",
  "On Windows's serial driver, {port}": "На послідовному драйвері Windows, {port}",
  "On SDD's own driver (Drew Technologies)": "На власному драйвері SDD (Drew Technologies)",
  "SDD's driver": "драйвер SDD",
  Driver: "Драйвер",
  "Connect the adapter first, in Preparation above: these buttons read the car through it.":
    "Спершу підключіть адаптер у «Підготовці» вище: ці кнопки читають автомобіль через нього.",
  "Nothing has been read yet. The report fills as you read, and these buttons wake up with the first result.":
    "Поки нічого не прочитано. Звіт наповнюється читаннями, і ці кнопки оживають з першим результатом.",
  "Connect MongoosePro JLR by USB.": "Підключіть MongoosePro JLR через USB.",
  "A device of the same maker is on {port}: USB {vid}:{pid}. That is not the MongoosePro JLR this application speaks to.":
    "Пристрій того самого виробника на {port}: USB {vid}:{pid}. Це не MongoosePro JLR, з яким працює застосунок.",
  "Detect adapter": "Знайти адаптер",
  Disconnect: "Відʼєднати",
  Connected: "Підключено",
  Serial: "Серійний номер",
  "Not provided by OS": "ОС не повідомляє",
  Port: "Порт",
  Transport: "Транспорт",
  "Driver / backend": "Драйвер / бекенд",
  "Driver not reported": "Драйвер не повідомлено",
  "Board communication": "Звʼязок із платою",
  Verified: "Перевірено",
  "Board-info response": "Відповідь board-info",
  "Check the USB connection and try again.": "Перевірте USB-зʼєднання і спробуйте ще раз.",
  "Try the bench again; it needs no adapter.": "Спробуйте стенд ще раз; адаптер для нього не потрібен.",
  "The adapter state could not be updated.": "Не вдалося оновити стан адаптера.",
  "{name} detected": "Виявлено {name}",
  Connecting: "Підключення",
  "Choose adapter": "Оберіть адаптер",
  "Select a COM port": "Оберіть COM-порт",
  "Connecting…": "Підключення…",
  // What is being connected, while it is being connected (2026-09-18).
  "Connecting the bench…": "Підключення стенда…",
  "Connecting the adapter…": "Підключення адаптера…",
  "The virtual vehicle is being built from the library for the vehicle this session describes. Nothing is sent anywhere.":
    "Віртуальне авто збирається з бібліотеки для того автомобіля, який описала ця сесія. Нікуди нічого не надсилається.",
  "Opening the port and asking the board what it is.":
    "Відкриваємо порт і питаємо плату, що вона таке.",
  Connect: "Підключити",
  "Detect again": "Шукати знову",
  "Engine variant": "Варіант двигуна",
  // The bench (ADR-0020)
  "Connect the bench (virtual vehicle)": "Підʼєднати стенд (віртуальне авто)",
  "The modules are being surveyed. The bench answers for what that survey finds, so it waits for it to end.":
    "Триває огляд блоків. Стенд відповідає за те, що знайде цей огляд, тому чекає його кінця.",
  "The modules are being surveyed; the bench is built from what that finds":
    "Триває огляд блоків; стенд збирається з того, що він знайде",
  "Wait for the survey to end, then connect the bench again.":
    "Дочекайтеся кінця огляду і підключіть стенд знову.",
  "The names are SDD's own, and SDD writes them in English only; the data carries no other language for them.":
    "Назви — власні SDD, і SDD пише їх лише англійською; іншої мови для них у даних немає.",
  "No adapter and no car needed: a virtual vehicle built from the library answers instead. Every value is synthetic.":
    "Без адаптера і без авто: замість них відповідає віртуальне авто, зібране з бібліотеки. Усі значення синтетичні.",
  "Virtual vehicle (bench)": "Віртуальне авто (стенд)",
  Bench: "Стенд",
  "Scenario {scenario}": "Сценарій {scenario}",
  " — not your car · scenario {scenario}": " — не ваше авто · сценарій {scenario}",
  Scenario: "Сценарій",
  "a vehicle in good order, no fault codes": "справне авто, жодного коду",
  "The scenario decides the fault codes: 0 is a vehicle in good order with none at all, and any other number draws codes the library describes for each module — the same number always draws the same ones.":
    "Сценарій визначає коди помилок: 0 — справне авто без жодного коду, будь-яке інше число бере для кожного модуля коди, які описує бібліотека — і одне число завжди дає ті самі.",
  "Every answer comes from the library, not from a car. Nothing from this session is written to disk.":
    "Кожна відповідь походить із бібліотеки, а не з авто. Нічого з цієї сесії не записується на диск.",
  "Show the report on screen": "Показати звіт на екрані",
  "Hide the report": "Сховати звіт",
  "Bench session: the report is shown on screen only and never saved. Bench data is illustrative, never evidence.":
    "Сесія на стенді: звіт лише показується на екрані й ніколи не зберігається. Дані стенда ілюстративні, а не доказові.",
  "Session report (bench, not saved)": "Звіт сесії (стенд, не збережено)",
  "Bench: nothing is saved.": "Стенд: нічого не зберігається.",
  "Bench: virtual vehicle from the library; every value is synthetic.":
    "Стенд: віртуальне авто з бібліотеки; усі значення синтетичні.",
  "Start a new session before switching between the bench and an adapter":
    "Перш ніж перемикатися між стендом і адаптером, почніть нову сесію",
  "A session is either on the bench or on a car, never both. The report, the survey and the reads of this session are dropped unless saved.":
    "Сесія або на стенді, або на авто — ніколи разом. Звіт, огляд і читання цієї сесії буде втрачено, якщо їх не збережено.",
  "Review the report on screen": "Переглянути звіт на екрані",
  "Bench: the report is shown on screen, never saved.": "Стенд: звіт показується на екрані й не зберігається.",
  Synthetic: "Синтетичні дані",

  // Tools: library
  Loaded: "Завантажено",
  "Partially loaded": "Завантажено частково",
  "Built-in data only": "Лише вбудовані дані",
  "Diagnostic data": "Діагностичні дані",
  "Data library": "Бібліотека даних",
  "What ProwlOne knows of each car is in your library. Choose the archive as it was sent to you, without unpacking it, and leave it where it is: it is read from there at every start.":
    "Усе, що ProwlOne знає про авто, є у вашій бібліотеці. Виберіть архів таким, як вам його надіслали, без розпаковування, і залиште його на місці: застосунок читає його звідти під час кожного запуску.",
  "Library: the archive or its folder": "Бібліотека: архів або його папка",
  "Issued to {name} on {date}, copy {code}, valid until {until} ({days} days left). This copy is personal; every report carries it.":
    "Видано для {name} {date}, копія {code}, дійсна до {until} (лишилось днів: {days}). Ця копія особиста; кожен звіт її несе.",
  "This copy expires in {days} days; ask for a new one before then.":
    "Термін цієї копії спливає через {days} дн.; попросіть нову заздалегідь.",
  "This copy, issued to {name} until {until}, has expired. The library was not loaded; ask for a new copy.":
    "Термін цієї копії, виданої для {name} до {until}, минув. Бібліотеку не завантажено; попросіть нову копію.",
  "This library carries no issue stamp. The application loads only a copy issued to a named person; ask for one.":
    "У цієї бібліотеки немає штампа видачі. Застосунок завантажує лише копію, видану на ім'я; попросіть її.",
  "The stamp of this copy is not signed. The library was not loaded; ask for a new copy.":
    "Штамп цієї копії не підписано. Бібліотеку не завантажено; попросіть нову копію.",
  "The stamp's signature is not the owner's. The library was not loaded; ask for a new copy.":
    "Підпис штампа не належить власнику. Бібліотеку не завантажено; попросіть нову копію.",
  "The data does not match its stamp: issued to {name}, copy {code}. The library was not loaded; ask for a new copy.":
    "Дані не збігаються зі штампом: видано для {name}, копія {code}. Бібліотеку не завантажено; попросіть нову копію.",
  "The stamp file is missing; the data carries copy {code}. The library was not loaded; ask for a new copy.":
    "Файла штампа немає; дані несуть копію {code}. Бібліотеку не завантажено; попросіть нову копію.",
  "Behind the gateway {module}: SDD addresses this sub-network with a 29-bit layout whose composition is not in the data. It waits for a capture or a document that names it.":
    "За шлюзом {module}: SDD адресує цю підмережу 29-бітною схемою, склад якої в даних не описано. Вона чекає на запис із шини або документ, що її назве.",
  "Behind the gateway {module}, by each module's own address; no adapter route is recorded for this car.":
    "За шлюзом {module}, за власною адресою кожного модуля; для цього авто маршрут адаптера не записано.",
  "Behind the gateway {module} ({method}).":
    "За шлюзом {module} ({method}).",
  "SDD reaches this sub-network through {module} by network address on a 29-bit layout whose composition is not in the data; these modules wait for a capture or a document that names it.":
    "SDD дістає до цієї підмережі через {module} за мережевою адресою у 29-бітній схемі, склад якої в даних не описано; ці модулі чекають на запис із шини або документ, що її назве.",
  "Connection": "З'єднання",
  "ProwlOne library": "Бібліотека ProwlOne",
  "No library is open yet. Without one, ProwlOne can connect the cable and listen to a bus, but knows nothing of your car.":
    "Бібліотеку ще не відкрито. Без неї ProwlOne під'єднає кабель і послухає шину, але про ваше авто нічого не знає.",
  "There is no library here: it may have been moved or deleted. Choose it again.":
    "Бібліотеки тут немає: можливо, її перенесли або видалили. Виберіть її ще раз.",
  "There is no ProwlOne library in this folder.":
    "У цій папці немає бібліотеки ProwlOne.",
  "There is no ProwlOne library in this archive.":
    "У цьому архіві немає бібліотеки ProwlOne.",
  "This file is not a ProwlOne library, nor an archive with one.":
    "Цей файл не є ні бібліотекою ProwlOne, ні архівом із нею.",
  "This archive is damaged or was not downloaded to the end. Download it again.":
    "Цей архів пошкоджений або завантажився не до кінця. Завантажте його ще раз.",
  "This archive holds an older copy of the library. Choose the newest one, or ask for it.":
    "У цьому архіві старіша копія бібліотеки. Виберіть найновішу або попросіть її.",
  "There is more than one library in this archive.":
    "У цьому архіві більше ніж одна бібліотека.",
  "This archive is under a password. Ask for one without it.":
    "Цей архів під паролем. Попросіть архів без нього.",
  "Choose library…": "Обрати бібліотеку…",
  "Reading the library…": "Читаю бібліотеку…",
  "Reading the modules…": "Читаю модулі…",
  "the run so far": "прогін дотепер",
  "the run, every marked parameter over time": "прогін: кожен позначений параметр у часі",
  "A cell of the table colours itself only against limits you set; SDD records no normal range, so none is drawn for you.":
    "Комірка таблиці фарбується лише за межами, які задали ви; норми SDD не тримає, тому за вас їх ніхто не малює.",
  "Mark a row to see it in the table above or on the chart.":
    "Позначте рядок, щоб побачити його в таблиці вгорі або на графіку.",
  Show: "Показати",
  Table: "Таблиця",
  Chart: "Графік",
  "over the run {low} … {high}": "за прогін {low} … {high}",
  "Mark all for the chart": "Усі на графік",
  "Show all": "Показати все",
  "Only informative": "Тільки актуальні",
  "{count} rows at zero hidden": "приховано нульових: {count}",
  "Clear marks": "Скинути позначки",
  // The service mode and the clear of the codes (ADR-0036, 2026-09-18)
  "Service mode": "Сервісний режим",
  "Turn the service mode on": "Увімкнути сервісний режим",
  "Service mode lets this application change what a module holds: clear its fault codes, run its routines, drive its outputs, change its adaptations.":
    "Сервісний режим дозволяє застосунку змінювати те, що тримає модуль: стирати коди несправностей, запускати рутини, керувати виходами, змінювати адаптації.",
  "Each operation will ask you again, one at a time, and is written into the session report with what it changed. This application undoes nothing by itself.":
    "Кожна операція перепитає окремо, по одній, і буде записана в звіт сесії разом із тим, що змінила. Застосунок нічого не відкочує сам.",
  "The car stands still, the ignition is on and the engine is off unless a procedure says otherwise.":
    "Авто стоїть, запалювання увімкнене, двигун вимкнений, якщо процедура не каже інакше.",
  "What follows is your decision for the car in front of you.": "Далі це ваше рішення для авто перед вами.",
  "Clear the fault codes": "Стерти коди несправностей",
  "Clearing…": "Стираю…",
  "Clear the fault codes of {module}": "Стерти коди несправностей {module}",
  "Clear the codes of {module}": "Стерти коди {module}",
  "Run the test": "Запустити тест",
  "SERVICE_ROUTINE · takes {seconds} s": "SERVICE_ROUTINE · триває {seconds} с",
  "It takes {time} s. Once it is over the codes are read again: what is new there is what the test found.": "Триває {time} с. Після нього коди читаються ще раз: нове серед них і є тим, що знайшов тест.",
  "A module can test itself: it checks its own circuits and writes what it finds into its fault codes. The service mode starts the test; this list says which tests SDD has for the module.": "Модуль уміє перевірити себе сам: він обходить свої кола й записує знайдене у свої коди несправностей. Тест запускається в сервісному режимі; тут перелічено тести, які SDD має для цього модуля.",
  "What SDD lists for this module: values it takes, outputs it can be told to drive, routines it runs itself. From here the service mode runs the resets that carry a key, as SDD runs them, and nothing else in the list.": "Що SDD перелічує для цього модуля: значення, які він приймає, виходи, якими можна керувати, процедури, які він виконує сам. Звідси сервісний режим запускає лише скидання, біля яких є клавіша, і так само, як SDD; решту списку не чіпає.",
  "SDD opens the module's security before it runs this. ProwlOne opens no module's security, so it is not run from here.": "Перед цим SDD відкриває захист модуля. ProwlOne захисту не відкриває, тому звідси це не запускається.",
  "SDD names this and does not say how to run it, so it is not run from here.": "SDD це називає, але не каже, як запускати, тому звідси це не запускається.",
  "SDD runs this in more than one way, and the loaded data does not say which one applies.": "SDD запускає це кількома способами, і завантажені дані не кажуть, який саме тут потрібен.",
  "How SDD runs this depends on the engine. Choose the engine, and its variant where the list has one, in the vehicle description.": "Спосіб запуску залежить від двигуна. Виберіть в описі авто двигун, а де список його пропонує, і варіант двигуна.",
  "Your copy of the library is older and does not hold SDD's data for this. Ask for a new copy.": "Ваша копія бібліотеки старіша: у ній ще немає даних SDD для цього. Попросіть нову копію.",
  "SDD's own menu does not offer this, so it is not run from here.": "У власному меню SDD цього немає, тож звідси воно не запускається.",
  "SDD runs this only as one step of a larger procedure, so it is not run on its own from here.": "SDD виконує це лише як один крок більшої процедури, тож окремо звідси воно не запускається.",
  "When it is needed": "Коли це потрібно",
  "Before the reset": "Перед скиданням",
  "After the reset": "Після скидання",
  "What to do now": "Що зробити тепер",
  "After the engine oil has been changed.": "Після заміни оливи двигуна.",
  "After the gearbox oil has been changed, or when the gearbox was replaced and its control module kept.": "Після заміни оливи в коробці передач або коли коробку замінено, а її модуль керування залишено.",
  "Only when the particulate filter has been replaced: reset without a new one, the old filter can overfill and be damaged.": "Лише після заміни сажового фільтра: якщо скинути без нового, старий фільтр може переповнитися й пошкодитися.",
  "When the particulate filter's differential pressure sensor has been replaced.": "Після заміни датчика перепаду тиску сажового фільтра.",
  "When the air mass meter or another part of the fuel injection has been replaced.": "Після заміни витратоміра повітря або іншої деталі впорскування пального.",
  "After the water has been drained from the fuel system by hand.": "Після того, як воду злито з паливної системи вручну.",
  "After the short circuit this module's code points to has been found and repaired: while one remains, the routine does not complete.": "Після того, як коротке замикання, на яке вказує код цього модуля, знайдено й усунуто: поки замикання є, процедура не завершиться.",
  "When the warning lamp of the adaptive headlamps is lit.": "Коли горить лампа несправності адаптивних фар.",
  "Only when all the brake discs have been replaced.": "Лише після заміни всіх гальмівних дисків.",
  "Only when a new vehicle battery has been fitted.": "Лише після встановлення нового акумулятора.",
  "When the refrigerant circuit of the air conditioning has been opened.": "Після того, як холодильний контур кондиціонера розгерметизовували.",
  "When the air conditioning unit has been replaced or the system recharged, and every other fault has been repaired.": "Після заміни вузла кондиціонера або заправлення системи, коли всі інші несправності усунуто.",
  "When the high-pressure fuel pump has been replaced, and every other fault has been repaired.": "Після заміни паливного насоса високого тиску, коли всі інші несправності усунуто.",
  "Switch the ignition on, the engine not running.": "Увімкніть запалювання, двигун не заводьте.",
  "Switch the ignition on again.": "Знову увімкніть запалювання.",
  "Switch the ignition off.": "Вимкніть запалювання.",
  "The gear selector in Park.": "Селектор коробки в положенні P.",
  "Leave the gear selector in Park.": "Селектор коробки лишіть у положенні P.",
  "Wait 10 seconds.": "Зачекайте 10 секунд.",
  "Switch the ignition on again and clear the fault codes of this module.": "Знову увімкніть запалювання і зітріть коди несправностей цього модуля.",
  "Clear the fault codes of this module.": "Зітріть коди несправностей цього модуля.",
  "Switch the ignition on again and read the fault codes of this module: one that has come back is present.": "Знову увімкніть запалювання і прочитайте коди цього модуля: той, що повернувся, присутній.",
  "Read the fault codes of this module: one that has come back is present.": "Прочитайте коди цього модуля: той, що повернувся, присутній.",
  "Whether SDD offers this depends on the car's configuration. Read the configuration first.": "Чи пропонує це SDD, залежить від конфігурації авто. Спершу прочитайте конфігурацію.",
  "The test passed.": "Тест пройдено.",
  "The module says the test failed.": "Модуль каже, що тест не пройдено.",
  "The module broke the test off.": "Модуль перервав тест.",
  "The test has run.": "Тест виконано.",
  "The module confirms it: done.": "Модуль підтвердив: виконано.",
  "The module says it did not work.": "Модуль каже, що не вдалося.",
  "The module broke it off.": "Модуль перервав процедуру.",
  "Done: the module accepted it.": "Виконано: модуль прийняв команду.",
  "Asked for its result, the module gave none: {refusal}": "На запит результату модуль його не дав: {refusal}",
  "The module was silent while it ran: {count} time(s).": "Поки тривало, модуль мовчав: разів {count}.",
  "test passed": "тест пройдено",
  "test failed": "тест не пройдено",
  "broken off by the module": "перервано модулем",
  "Each run was confirmed by the person and is a service routine, run as SDD runs it; the bytes are the module's own answer. Found: the codes the module held once the run had ended and not before it.": "Кожен запуск підтвердила людина; це сервісна процедура, виконана так, як її виконує SDD; байти — власна відповідь модуля. Знайдено: коди, які модуль мав після завершення й не мав до нього.",
  "Run the routine": "Запустити процедуру",
  "SDD also calls this number “{names}”, so it cannot be run.": "SDD називає цей номер ще й «{names}», тому запустити його не можна.",
  "Run {name} on {module}": "Запустити {name} на {module}",
  "The module forgets what it has learned and learns it again as the car is driven; until then it may behave differently.": "Модуль забуде вивчене і вивчить знову під час їзди; до того він може поводитись інакше.",
  "The counter starts again, as after the service it counts.": "Лічильник почне спочатку, як після обслуговування, яке він рахує.",
  "The record is erased and cannot be read back.": "Запис буде стерто, прочитати його знову не вдасться.",
  "Waiting for the module's answer…": "Чекаю на відповідь модуля…",
  "The module refused the routine: {refusal}": "Модуль відмовив у процедурі: {refusal}",
  "The routine was not run.": "Процедуру не виконано.",
  "Codes after the routine that were not there before: {count}": "Кодів після процедури, яких не було раніше: {count}",
  "No new code after the routine; the module holds {count} code(s).": "Нових кодів після процедури немає; модуль тримає кодів: {count}.",
  "Found": "Знайдено",
  "What the test found: {count} code(s)": "Що знайшов тест: кодів {count}",
  "The test logged no new code; the module holds {count} code(s).": "Тест не записав нових кодів; модуль тримає кодів: {count}.",
  "Run the self test on {module}": "Запустити самотест на {module}",
  "Run the test {name} on {module}": "Запустити тест {name} на {module}",
  "Operation: run the routine {routine} · class SERVICE_ROUTINE": "Операція: запуск рутини {routine} · клас SERVICE_ROUTINE",
  "Running: {elapsed} s of {time} s": "Виконується: {elapsed} с із {time} с",
  "Stop the test": "Зупинити тест",
  "The module answered: {result}": "Модуль відповів: {result}",
  "The module refused the test: {refusal}": "Модуль відмовив у тесті: {refusal}",
  "Stopped by you.": "Зупинено вами.",
  "The module gave no result in {timeout} s.": "Модуль не дав результату за {timeout} с.",
  "The test was not run.": "Тест не виконано.",
  "Self tests run": "Виконані самотести",
  Test: "Тест",
  Seconds: "Секунди",
  completed: "виконано",
  stopped: "зупинено",
  "timed out": "час вийшов",
  "Clear the codes of all {count} modules": "Стерти коди всіх модулів ({count})",
  "Clear the fault codes of {count} modules": "Стерти коди несправностей {count} модулів",
  "Clear the codes of {count} modules": "Стерти коди {count} модулів",
  "SERVICE_ROUTINE · one question, then each module in turn; every answer is recorded.":
    "SERVICE_ROUTINE · одне запитання, далі кожен модуль по черзі; кожна відповідь записується.",
  "{codes} code(s) will be erased from {modules} module(s), one module after another; each answer is recorded. They stay in this session's report.":
    "Буде стерто кодів: {codes}, у модулях: {modules} — модуль за модулем; кожна відповідь записується. Вони лишаються у звіті цієї сесії.",
  "After a positive answer each module's codes are read again at once.":
    "Після позитивної відповіді коди кожного модуля одразу читаються знову.",
  "Clearing {module} — {done} of {total}…": "Стираю {module} — {done} з {total}…",
  "Cleared in turn: {cleared} accepted, {refused} refused, {failed} not made.":
    "Стерто по черзі: прийняли {cleared}, відмовили {refused}, не виконано {failed}.",
  "{module} refused: {refusal}": "{module} відмовив: {refusal}",
  "{module}: not made — {message}": "{module}: не виконано — {message}",
  "Operation: clear the fault codes · class SERVICE_ROUTINE": "Операція: стирання кодів несправностей · клас SERVICE_ROUTINE",
  "{count} code(s) will be erased from the module. They stay in this session's report.":
    "З модуля буде стерто кодів: {count}. Вони лишаються у звіті цієї сесії.",
  "The car stands still, the ignition is on, the engine is off.": "Авто стоїть, запалювання увімкнене, двигун вимкнений.",
  "After a positive answer the codes are read again at once.": "Після позитивної відповіді коди одразу читаються знову.",
  "SERVICE_ROUTINE · the codes above stay in this session's report; the module is read again afterwards.":
    "SERVICE_ROUTINE · коди вище лишаються у звіті цієї сесії; після стирання модуль читається знову.",
  "The module accepted the clear.": "Модуль прийняв стирання.",
  "in session {session}": "у сесії {session}",
  "bench, synthetic": "стенд, синтетично",
  "The module refused the clear: {refusal}": "Модуль відмовив у стиранні: {refusal}",
  "The clear was not made.": "Стирання не виконано.",
  "Read the module first.": "Спершу прочитайте модуль.",
  "The module's codes are not known now: read them again.": "Які коди тримає модуль зараз, невідомо: прочитайте їх знову.",
  "No answer came to the clear: whether the module cleared is not known.": "Модуль не відповів на стирання: чи стерто, невідомо.",
  "Whether the test ran is not known: the module did not answer its start, or the cable was put to the car again under it.": "Невідомо, чи тест виконався: модуль не відповів на запуск, або кабель тим часом під'єднали до авто знову.",
  "Whether the routine ran is not known: the module did not answer its start, or the cable was put to the car again under it.": "Невідомо, чи процедура виконалась: модуль не відповів на запуск, або кабель тим часом під'єднали до авто знову.",
  "The module holds {count} code(s) now; which of them are new is not known: its codes were not read before the run.": "Зараз модуль тримає кодів: {count}; які з них нові, невідомо: до запуску його коди не читали.",
  "Cleared in turn: {cleared} accepted, {refused} refused, {unknown} unanswered, {failed} not made.": "Стерто по черзі: прийняли {cleared}, відмовили {refused}, не відповіли {unknown}, не виконано {failed}.",
  "{module}: no answer to the clear — whether it cleared is not known": "{module}: немає відповіді на стирання — чи стерто, невідомо",
  "The clear is not offered": "Стирання не пропонується",
  "Read again: no codes reported.": "Прочитано знову: кодів немає.",
  "Read again: {count} code(s) returned at once.": "Прочитано знову: одразу повернулося кодів: {count}.",
  "{count} code(s) were held before the clear; they stay in this session's report.":
    "До стирання модуль тримав кодів: {count}; вони лишаються у звіті цієї сесії.",
  "Service operations": "Сервісні операції",
  "Time": "Час",
  "Codes before": "Кодів до",
  "Codes after": "Кодів після",
  "cleared": "стерто",
  "refused": "відмова",
  "not made": "не виконано",
  "Each operation was confirmed by the person and is a service routine; the codes it erased are kept in the session bundle.":
    "Кожну операцію підтвердила людина, і кожна є сервісною процедурою; стерті нею коди збережені у пакеті сесії.",
  // The instrument panel (2026-09-17)
  "Instrument panel": "Панель приладів",
  "Out of limits": "Поза межами",
  "Key readings": "Основні показники",
  "not watched": "не читається",
  "rpm × 1000": "об/хв × 1000",
  "Vehicle speed": "Швидкість",
  "Engine speed": "Оберти двигуна",
  "in the set": "у наборі",
  "Read on every round; click to leave it out.": "Читається щораунду; клацніть, щоб вилучити з набору.",
  "Not read; click to read it on every round.": "Не читається; клацніть, щоб читати щораунду.",
  Odometer: "Пробіг",
  Gearbox: "АКПП",
  "Nothing is being read yet.": "Поки нічого не читається.",
  "limits {low} … {high}": "межі {low} … {high}",
  "our suggestion": "наша підказка",
  "warn below": "увага нижче",
  "warn above": "увага вище",
  "alarm below": "тривога нижче",
  "alarm above": "тривога вище",
  "Clear limits": "Прибрати межі",
  "Your limits, kept on this machine. SDD records no normal range.":
    "Ваші межі, зберігаються на цій машині. Норми SDD не тримає.",
  "measured by the adapter at the connector": "виміряно адаптером на роз'ємі",
  "Voltage unknown: the adapter answers with the end of its scale, which is not a measurement.":
    "Напруга невідома: адаптер віддає край своєї шкали, а це не вимір.",
  "No battery at the connector: the cable is not in a car, or the battery is completely flat.":
    "На роз'ємі немає акумулятора: кабель не в авто, або акумулятор розряджений повністю.",
  "Something is running; a new session waits for its end.":
    "Щось виконується; нова сесія чекає, доки воно закінчиться.",
  "The module did not answer this request. When a module does not have what is asked, it stays silent, so this alone is not a fault of the car or of the cable. If other requests go unanswered too, check that the ignition is on.":
    "Модуль не відповів на цей запит. Коли модуль не має того, що в нього питають, він мовчить, тож саме по собі це не несправність ні авто, ні кабелю. Якщо немає відповіді й на інші запити, перевірте, чи ввімкнене запалювання.",
  Quantities: "Величини",
  Everything: "Усе",
  "Qualified to": "За SDD — для",
  "this car": "цього авто",
  "every {module}": "будь-якого {module}",
  "no module in SDD": "без модуля в SDD",
  "Other values SDD describes ({count})": "Інші значення, які описує SDD ({count})",
  "SDD ties these values to no module and offers them as this does; a module declines what it does not hold when it is read. Tick one as you tick the module's own.":
    "SDD не прив'язує ці значення до модуля й пропонує їх так само, як тут; модуль відмовляє в тому, чого не має, під час читання. Позначайте їх так само, як власні значення модуля.",
  "Filter by name or address": "Фільтр за назвою або адресою",
  "Not woken": "Не розбуджений",
  "No answer, as expected: SDD wakes this module through {module}, whose security it opens first. ProwlOne opens no module's security.":
    "Відповіді немає, і це очікувано: SDD будить цей модуль через {module}, спершу відкривши захист того модуля. ProwlOne захисту не відкриває.",
  "silent until it is woken through another module's security, which ProwlOne does not open":
    "мовчить, доки його не розбудять через захист іншого модуля, якого ProwlOne не відкриває",
  "SDD wakes this module through {module}, whose security it opens first. ProwlOne opens no module's security, so expect no answer.":
    "SDD будить цей модуль через {module}, спершу відкривши захист того модуля. ProwlOne захисту не відкриває, тому відповіді не буде.",
  "{count} of the silent SDD wakes through another module's security, which ProwlOne does not open.":
    "{count} з тих, що мовчать, SDD будить через захист іншого модуля, якого ProwlOne не відкриває.",
  "No value matches.": "Збігів немає.",
  "{own} SDD qualifies to this car, {wide} to every {module}.":
    "{own} SDD відносить саме до цього авто, {wide} — до будь-якого {module}.",
  "SDD names a speed or an engine speed for this module type in general, not for this car itself, so the dials rest. Choose a parameter by hand.":
    "Швидкість або оберти SDD називає для цього типу модуля загалом, а не для цього авто, тому стрілки стоять. Оберіть параметр вручну.",
  "Which parameters": "Які параметри",
  "Numbers with a unit — engine speed, road speed, temperatures, voltages, pressures, counters of time and distance. Addresses: {count}, in modules: {modules}.":
    "Числа з одиницею — оберти, швидкість, температури, напруги, тиски, лічильники часу й відстані. Адрес: {count}, у модулях: {modules}.",
  "Every address a module declares readable, states, raw counts, texts and blocks included. Addresses: {count}, in modules: {modules}.":
    "Кожна адреса, яку модуль оголошує читабельною, разом зі станами, сирими лічильниками, текстами й блоками. Адрес: {count}, у модулях: {modules}.",
  "Choose these": "Обрати ці",
  "Choose all": "Обрати все",
  "The set is full: {max} addresses.": "Набір повний: {max} адрес.",
  "Already in the set.": "Уже в наборі.",
  "{left} more here than the set can take: it holds {max}; tick the rest by hand.":
    "Ще {left} сюди не вміститься: набір тримає {max}, решту — галочками.",
  "Nothing was connected: a session is either on the bench or on a car, and this one already holds records. Start a new session to change over.":
    "Нічого не підключено: сесія буває або на стенді, або на авто, а ця вже має записи. Щоб перейти, почніть нову сесію.",
  "This session already holds records, and the question about starting a new one could not be asked.":
    "Ця сесія вже має записи, а запитати про початок нової не вдалося.",
  "The bench could not be connected.": "Стенд не вдалося підключити.",
  "The adapter could not be connected.": "Адаптер не вдалося підключити.",
  "Every module the data names is read from the library, with what it can be asked and what it will accept. On a full library this takes seconds, and longer on an old machine.":
    "Кожен модуль, який називають дані, читається з бібліотеки — разом з тим, що в нього можна спитати і що він прийме. На повній базі це кілька секунд, на старій машині довше.",
  "Reading the library remembered from last time…":
    "Читаю бібліотеку, запам'ятану з минулого разу…",
  "Another library can be chosen right now; the newer one wins and this reading is dropped.":
    "Можна просто зараз обрати іншу бібліотеку: переможе новіша, а це читання буде відкинуто.",
  "Another library can be chosen while this one is read.":
    "Поки читається ця, можна обрати іншу бібліотеку.",
  sec: "с",
  "A large library takes seconds on a fast machine and tens of seconds on an old one. Nothing is wrong; wait for the count to stop.":
    "Велика бібліотека читається кілька секунд на швидкій машині і десятки — на старій. Нічого не зависло: зачекайте, поки лічильник зупиниться.",
  // Why a live read dropped an entry
  "the module declined: {code}": "модуль відмовив: {code}",
  "a fault-code report answered an identifier read": "на читання ідентифікатора прийшов звіт про коди помилок",
  "the final answer was still ResponsePending": "остання відповідь усе ще була ResponsePending",
  // What the decoder says about a parameter it could not scale
  "raw counts; the catalogue records no scaling": "сирі відліки; каталог не описує масштабування",
  "raw counts; the catalogue's map converter is recorded but its scale is not established": "сирі відліки; табличний перетворювач каталогу записано, але його масштаб не встановлено",
  "the catalogue records no byte layout for this parameter": "каталог не описує розкладку байтів для цього параметра",
  "the catalogue records no byte range for this parameter": "каталог не описує діапазон байтів для цього параметра",
  "wider than 64 bits; shown as bytes": "ширше за 64 біти; показано байтами",
  "the response holds {held} byte(s); the catalogue places this parameter at bytes {from}..{to}": "відповідь містить {held} байт(ів); каталог розміщує цей параметр у байтах {from}..{to}",
  // What the mileage survey says of a reading it set against the car's own counts (ADR-0024, amended 2026-12-05)
  "the same count as {modules} other module(s); SDD's data scales it to {scaled} for this module; shown as the others read it": "те саме число, що й у {modules} інших модулів; для цього модуля дані SDD масштабують його до {scaled}; показано так, як читають інші",
  "no mileage is stored in this module": "у цьому модулі пробіг не збережено",
  "equal to the lower part of the count {modules} other module(s) hold, as a counter that begins again after 65,535 would be; not compared": "дорівнює молодшій частині числа, яке зберігають {modules} інших модулів, — як у лічильника, що після 65 535 починає спочатку; не порівнюється",
  "its three bytes stand the other way round; read so, it is the count {modules} other module(s) hold":
    "три байти цього запису стоять навпаки; прочитані так, вони дають те саме число, що й в інших модулях: {modules}",
  "its three bytes make {one} km one way round and {other} km the other; neither is the count the other modules hold; not compared":
    "три байти цього запису дають {one} км, якщо читати з одного боку, і {other} км, якщо з іншого; жодне не збігається з іншими модулями, тож не порівнюється",
  "its three bytes make {one} km one way round and {other} km the other; no count of other modules says which is right; not compared":
    "три байти цього запису дають {one} км, якщо читати з одного боку, і {other} км, якщо з іншого; інших модулів, які б показали, що правильно, немає, тож не порівнюється",
  // Standard OBD-II (ADR-0022, decision 7)
  "engine (by convention)": "двигун (за угодою)",
  "transmission (usually)": "трансмісія (зазвичай)",
  "reserved by the standard": "резерв стандарту",
  // The fault-code help SDD carries
  "What the data says about this code": "Що кажуть дані про цей код",
  "Reading it from the library…": "Читаю з бібліотеки…",
  "It could not be read from the library.": "Не вдалося прочитати з бібліотеки.",
  "The library holds nothing about this code.": "У бібліотеці про цей код нічого немає.",
  "The loaded data's own words, in its own English.": "Слова завантажених даних, їхньою англійською.",
  "the loaded data holds several help screens for this code; describe the vehicle's model year and engine to choose between them": "у завантажених даних кілька екранів допомоги для цього коду; вкажи модельний рік і двигун, щоб обрати між ними",
  // The odometer read from every module (ADR-0024)
  "Mileage": "Пробіг",
  "Day look, for bright light": "Денний вигляд, для яскравого світла",
  "Diagnostic session": "Діагностична сесія",
  "The car is not chosen yet": "Авто ще не обрано",
  "Independent diagnostic interface": "Незалежний діагностичний інтерфейс",
  "What every module says about the distance": "Що кожен модуль каже про пробіг",
  "A car keeps its mileage in dozens of modules, each counting for its own reasons. This asks every one of them the data describes, once, and puts the answers side by side. Read-only; nothing is written anywhere.": "Автомобіль зберігає пробіг у десятках блоків, і кожен рахує для власних потреб. Програма питає кожен, який описують дані, по одному разу, і ставить відповіді поруч. Лише читання; нікуди нічого не записується.",
  "{bus} (pins {pins})": "{bus} (контакти {pins})",
  "{bus}: none of the {count} modules answered.": "{bus}: жоден із {count} модулів не відповів.",
  "No request got onto this bus.": "Жоден запит не пройшов на цю шину.",
  "The requests got onto this bus.": "Запити на цю шину пройшли.",
  "It could not be listened to.": "Прослухати її не вдалося.",
  "Listened to for {seconds} s: there is traffic on it, about {rate} frames a second.": "Прослухано {seconds} с: трафік на ній є, близько {rate} кадрів за секунду.",
  "Listened to for {seconds} s: nothing was heard.": "Прослухано {seconds} с: нічого не почуто.",
  "Survey the vehicle first: the modules to ask come from it.": "Спершу огляд автомобіля: список модулів береться з нього.",
  "The model years are not chosen. The check would leave out: {modules}.": "Модельні роки не вибрано. Перевірка пропустить: {modules}.",
  "The engine is not chosen. The check would leave out: {modules}.": "Двигун не вибрано. Перевірка пропустить: {modules}.",
  "The engine variant is not chosen. The check would leave out: {modules}.": "Варіант двигуна не вибрано. Перевірка пропустить: {modules}.",
  "{named} and {more} more": "{named} і ще {more}",
  "The cable was disconnected and the check stopped: {done} of {total} modules were asked. Once the cable is connected again, start the check anew.":
    "Кабель від'єднався, і перевірка зупинилася: опитано {done} з {total} модулів. Коли кабель буде під'єднано, почніть перевірку знову.",
  "{asked} of {planned} module reads, {answered} answered": "{asked} з {planned} читань, відповіли {answered}",
  "The highest reading on this car: {value} {unit}, from {module}": "Найбільше показання на цьому авто: {value} {unit}, з {module}",
  "Reading": "Показання",
  "Difference": "Різниця",
  "the highest": "найбільше",
  "no answer": "не відповів",
  "Recorded at an event": "Зафіксовано за подією",
  "These are not running totals: each is the odometer as it stood when the module recorded something. A reading above the highest total is an event the car has not driven to.": "Це не поточні лічильники: кожне — одометр у момент, коли модуль щось записав. Показання, більше за найбільший лічильник, — це подія, до якої авто ще не доїхало.",
  "Modules disagree for honest reasons too: a replaced cluster, a gearbox or an airbag module fitted after a repair all carry their own count. These are readings, not a conclusion.": "Блоки розходяться і з чесних причин: замінений щиток, коробка чи блок подушок, поставлені після ремонту, несуть власний лічильник. Це показання, а не висновок.",
  "The mileage survey failed": "Читання пробігу не вдалося",
  "The loaded data names no mileage for this vehicle": "Завантажені дані не називають пробігу для цього авто",
  // The module passport (ADR-0027)
  "Module passport": "Паспорт модуля",
  "What every module says it is": "Що кожен модуль каже про себе",
  "The part numbers fitted, the serial, the software and hardware levels — read from the identifiers the data declares for each module, once each. The text is shown as the module holds it; nothing is compared with a catalogue. Read-only; nothing is written anywhere.": "Номери встановлених деталей, серійний номер, рівні програмного й апаратного забезпечення — читаються з ідентифікаторів, які дані оголошують для кожного модуля, по одному разу. Текст показано так, як його зберігає модуль; ні з чим не порівнюється. Лише читання; нікуди нічого не записується.",
  "Module passports": "Паспорти модулів",
  "{asked} of {planned} identifier reads over {modules} modules, {answered} answered": "{asked} з {planned} читань ідентифікаторів у {modules} модулях, відповіли {answered}",
  "What": "Що",
  "The module holds": "Модуль зберігає",
  "These are the texts the modules hold, as they hold them. Whether a software level is current is a question for a catalogue this product does not carry; nothing here says so.": "Це тексти, які зберігають модулі, такі, як вони їх зберігають. Чи актуальна версія програмного забезпечення — питання до каталогу, якого в програмі немає; тут про це нічого не сказано.",
  "Reading the module passports failed": "Читання паспортів модулів не вдалося",
  "The loaded data names no identification for these modules": "Завантажені дані не називають ідентифікації для цих модулів",
  "the module answered with no bytes": "модуль відповів без даних",
  "the module answered with padding only": "модуль відповів лише заповненням",
  "not printable text; shown as bytes": "не друкований текст; показано байтами",
  "the answer does not carry this parameter": "у відповіді немає цього параметра",
  "Save the series (CSV)": "Зберегти серію (CSV)",
  "Series written to {path}": "Серію записано у {path}",
  // The readable report (ADR-0031)
  // The self tests a module declares (ADR-0032)
  // The catalogue a part number is set against (ADR-0033)
  "JLR's catalogue": "Каталог JLR",
  "the same number": "той самий номер",
  "the catalogue names": "каталог називає",
  "the catalogue names no part here": "каталог не називає тут деталі",
  "the catalogue does not carry this assembly": "каталог не містить цього вузла",
  "unknown": "невідомо",
  "The part numbers fitted, the serial, the software and hardware levels — read from the identifiers the data declares for each module, once each. The text is shown as the module holds it. Where the loaded data carries JLR's own part lineage, each number is set against it. Read-only; nothing is written anywhere.": "Номери встановлених деталей, серійний номер, версії програмного забезпечення й апаратної частини — з ідентифікаторів, які дані називають для кожного блока, по одному разу. Текст показано так, як його зберігає блок. Там, де завантажені дані містять власний родовід деталей JLR, кожен номер звіряється з ним. Лише читання; нічого нікуди не записується.",
  "These are the texts the modules hold, as they hold them. The last column is JLR's own part lineage as SDD carries it, dated {dated}: a number that differs from it is a difference and not a fault — a replaced unit, another market, a later update all produce one. This product compares numbers and changes nothing.": "Це тексти, які зберігають блоки, такими, як вони їх зберігають. Останній стовпець — власний родовід деталей JLR, як його зберігає SDD, станом на {dated}: номер, що від нього відрізняється, — це відмінність, а не несправність: замінений блок, інший ринок, пізніше оновлення дають таку саму картину. Ця програма порівнює номери й нічого не змінює.",
  "What each module says it is, as the text it holds. The last column is JLR's own part lineage as SDD carries it: a number that differs from it is a difference, not a fault.": "Те, чим кожен блок себе називає, тим текстом, який він зберігає. Останній стовпець — власний родовід деталей JLR, як його зберігає SDD: номер, що від нього відрізняється, — це відмінність, а не несправність.",
  // A module read over a K-line (ADR-0029 slice B)
  "Fault memory": "Памʼять несправностей",
  "Identification": "Ідентифікація",
  "Self tests this module declares": "Самотести, які оголошує цей модуль",
  "What this module will accept":
    "Що цей модуль прийме",
  "service {service}":
    "сервіс {service}",
  "session {sessions}":
    "сесія {sessions}",
  "security {level}":
    "безпека {level}",
  "up to {seconds} s":
    "до {seconds} с",
  "test {id}": "тест {id}",
  "{seconds} s": "{seconds} с",
  "Readable report": "Звіт для читання",
  "The same session as a document: the car, the library, the modules and every read, in the language of this window. Print it, or save it as a web page any browser turns into a PDF. The bundle beside it stays the record.": "Той самий сеанс як документ: авто, бібліотека, модулі й кожне читання, мовою цього вікна. Надрукуйте його або збережіть як вебсторінку, яку будь-який браузер перетворить на PDF. Пакет поряд лишається записом.",
  "Mask the VIN and the adapter's serial in the document": "Сховати VIN і серійний номер адаптера в документі",
  "Prepare the document": "Підготувати документ",
  "Hide the document": "Сховати документ",
  "Print / save as PDF": "Друк / зберегти як PDF",
  "Save as a web page": "Зберегти як вебсторінку",
  "Bench session: nothing is written to disk.": "Сеанс стенда: на диск нічого не пишеться.",
  "Document written to {path}": "Документ записано у {path}",
  "Show in folder": "Показати в теці",
  "Diagnostic session report": "Звіт діагностичного сеансу",
  "ProwlOne {version} · build {build} · saved {saved}": "ProwlOne {version} · збірка {build} · збережено {saved}",
  "BENCH SESSION — a virtual vehicle answered from the data library. Every value in this document is synthetic and is evidence of nothing about any car.": "СЕАНС СТЕНДА — відповідав віртуальний автомобіль із бібліотеки даних. Кожне значення в цьому документі синтетичне і не є доказом нічого про жодне авто.",
  "Breakpoint": "Точка розділу",
  "Powertrain": "Силовий агрегат",
  "Manifests": "Маніфести",
  "Records": "Записи",
  "Sources": "Джерела",
  "Issued to": "Видано для",
  "Issue code": "Код видачі",
  "Valid until": "Дійсна до",
  "Backend": "Бекенд",
  "Identifier read": "Читання ідентифікатора",
  "Fault-code read": "Читання кодів",
  "Module reads": "Читання модулів",
  "Responder": "Відповідач",
  "When": "Коли",
  "What each module says it is, as the text it holds; nothing is compared with a catalogue.": "Те, чим модуль себе називає, тим текстом, який він тримає; ні з яким каталогом це не порівнюється.",
  "Every module that keeps a distance, as it keeps it. No verdict is drawn from a difference.": "Кожен модуль, який тримає пробіг, так, як він його тримає. З різниці не робиться жодного висновку.",
  "The values the modules hold; the rows SDD's own editor shows.": "Значення, які тримають модулі; рядки, які показує власний редактор SDD.",
  "Reads": "Читань",
  "{samples} sample(s) over {rounds} round(s); the series itself is in the bundle and the spreadsheet.": "{samples} зразків за {rounds} кіл; сама серія — у пакеті й у таблиці.",
  "Also recorded": "Також записано",
  "Count": "Кількість",
  "Bus captures": "Прослуховування шини",
  "Standard OBD-II reads": "Читання стандартного OBD-II",
  "Calibration reads": "Читання калібрування",
  "Each is in the bundle whole, with its own bytes and its own validation.": "Кожне лежить у пакеті цілим, зі своїми байтами і своїм станом перевірки.",
  "This session recorded nothing yet.": "Цей сеанс поки нічого не записав.",
  "This document shows what the modules answered. It states no threshold of its own, judges nothing, and nothing in it is vehicle-confirmed by being here: the session bundle beside it is the record.": "Цей документ показує, що відповіли модулі. Він не встановлює власних порогів, нічого не оцінює, і ніщо в ньому не стає підтвердженим на авто через те, що воно тут: записом є пакет сеансу поряд.",
  // The battery (ADR-0030)
  "Battery": "Акумулятор",
  "What the battery monitor holds": "Що тримає монітор акумулятора",
  "Every battery parameter the loaded data names for this car, module by module: how full it is, what it is doing now, what it leaks while parked, how it has aged, and what the car remembers about it. The cell on the plate carries the level and starts the read. Read-only; nothing is written anywhere.": "Кожен параметр акумулятора, який завантажені дані називають для цього авто, модуль за модулем: наскільки він заряджений, що робить зараз, скільки втрачає на стоянці, як постарів і що пам'ятає про нього авто. Комірка на листі тримає рівень і запускає зчитування. Лише читання; нікуди нічого не записується.",
  "{asked} of {planned} reads, {answered} answered": "{asked} з {planned} читань, відповіли {answered}",
  "Show the {count} rows without a value": "Показати рядки без значення: {count}",
  "This car has no battery sensor: its own configuration says so. What a module answers in its place is no measurement, so no value is shown for it.":
    "У цьому авто немає датчика акумулятора: так записано в його власній конфігурації. Те, що модуль відповідає замість нього, не є виміром, тому такі значення не показано.",
  "this car has no battery sensor, its own configuration says: the answer is no measurement":
    "у цьому авто немає датчика акумулятора, так записано в його власній конфігурації: ця відповідь не є виміром",
  "Kept silent, and so were not asked for the rest: {modules}.": "Мовчали, тому решту в них не питали: {modules}.",
  "To ask them again, check the modules again.": "Щоб запитати їх знову, перевірте модулі ще раз.",
  "Read the battery": "Прочитати акумулятор",
  "Read again": "Прочитати ще раз",
  "read just now": "щойно зчитано",
  "read {minutes} min ago": "зчитано {minutes} хв тому",
  "State of charge: not read": "Рівень заряду: не зчитано",
  "State of charge: {percent}%": "Рівень заряду: {percent}%",
  "Charge": "Заряд",
  "Voltage": "Напруга",
  "Current": "Струм",
  "Temperature": "Температура",
  "Parked drain": "Струм спокою",
  "Ageing": "Старіння",
  "What the car remembers": "Що пам'ятає авто",
  "Declared": "Заявлено",
  "Traction battery": "Тягова батарея",
  // SDD titles this one a loss of charge; JLR describes it otherwise.
  "Battery charge input before the pre-delivery inspection (PDI)":
    "Заряд, отриманий акумулятором до передпродажної підготовки",
  "Show every row ({count})": "Показати всі рядки ({count})",
  "Show what answered": "Показати лише відповіді",
  "Bench values: nothing here was measured on a car.": "Значення стенда: нічого тут не виміряно на авто.",
  "What the modules hold, as they hold it. This application states no threshold of its own and says nothing about whether the battery is good.": "Те, що тримають модулі, так, як вони це тримають. Застосунок не встановлює власних порогів і не каже, добрий акумулятор чи ні.",
  "Connect the adapter first.": "Спершу під'єднайте адаптер.",
  "Choose the vehicle first.": "Спершу оберіть автомобіль.",
  "Reading the battery failed": "Читання акумулятора не вдалося",
  "The loaded data names no battery parameter for this car": "Завантажені дані не називають жодного параметра акумулятора для цього авто",
  // The car configuration file (ADR-0028)
  "Configuration (CCF)": "Конфігурація (CCF)",
  "What the car is fitted with and how it is set": "Чим авто оснащене і як налаштоване",
  "The car configuration file says what the car is fitted with and how it is set: brand, market, engine, gearbox, every optional system. It is read block by block from the module the data names as its keeper and from the modules holding copies, then decoded with the data's own layout. Read-only; nothing is written anywhere.": "Файл конфігурації автомобіля каже, чим авто оснащене і як налаштоване: марка, ринок, двигун, коробка, кожна додаткова система. Він читається блок за блоком з модуля, який дані називають його зберігачем, і з модулів, що тримають копії, а потім розкладається за власною розкладкою даних. Лише читання; нікуди нічого не записується.",
  "{asked} of {planned} block reads, {answered} answered": "{asked} з {planned} читань блоків, відповіли {answered}",
  "Master copy read from {module}": "Головну копію прочитано з {module}",
  "Show the {count} rows SDD's editor hides": "Показати {count} рядків, які редактор SDD приховує",
  "Setting": "Параметр",
  "Block": "Блок",
  "differs in {module}: {value}": "у {module} інакше: {value}",
  "{count} parameter(s) differ between the master copy and a copy": "{count} параметр(ів) відрізняються між головною копією і копією",
  "These are the values the modules hold, as they hold them. Nothing here says what a value should be; where a copy differs from the master, both are shown.": "Це значення, які зберігають модулі, такі, як вони їх зберігають. Тут не сказано, яким значення має бути; де копія відрізняється від головної, показано обидва.",
  "Reading the configuration failed": "Читання конфігурації не вдалося",
  "The loaded data describes no configuration for this vehicle": "Завантажені дані не описують конфігурації для цього авто",
  "No module holding the configuration can be reached": "Жоден модуль із конфігурацією недосяжний",
  "not one of the options SDD lists": "не з переліку варіантів SDD",
  "padding only": "лише заповнення",
  "not binary-coded decimal; shown as bytes": "не двійково-десятковий код; показано байтами",
  // Our labels for the identification identifiers, keyed by the identifier
  "Active network configuration": "Активна конфігурація мережі",
  "Master network configuration": "Головна конфігурація мережі",
  "Vehicle build parameters": "Параметри збірки автомобіля",
  "Vehicle configuration parameters": "Параметри конфігурації автомобіля",
  "Core assembly part number": "Номер деталі основного вузла",
  "Assembly part number": "Номер деталі вузла в зборі",
  "Delivery assembly part number": "Номер деталі вузла як поставлено",
  "Vehicle information section": "Розділ відомостей про автомобіль",
  "Software part number": "Номер програмного забезпечення",
  "Software part number {n}": "Номер програмного забезпечення {n}",
  "Calibration data {n} part number": "Номер калібрувальних даних {n}",
  "Software download specification version": "Версія специфікації завантаження ПЗ",
  "Combined ECU and external hardware part number": "Спільний номер блока і зовнішнього обладнання",
  "External hardware serial number": "Серійний номер зовнішнього обладнання",
  "Boot software identification": "Ідентифікація завантажувального ПЗ",
  "Serial number": "Серійний номер",
  "VIN held by the module": "VIN, який зберігає модуль",
  "Hardware part number": "Номер апаратної частини",
  "System supplier software number": "Номер ПЗ постачальника",
  "Type approval number": "Номер схвалення типу",
  "Hardware configuration {n} part number": "Номер конфігурації апаратної частини {n}",
  "Mechatronic index number": "Індексний номер мехатроніки",
  // Live reading (ADR-0022): the panel, and the shell's reasons a run ended
  "Address": "Адреса",
  "Live reading": "Живе читання",
  "Engine speed, temperatures, voltages": "Оберти, температури, напруги",
  "Watch live readings": "Дивитися живі показники",
  "Optional: engine speed, temperatures, voltages, as they change.": "Необов'язково: оберти, температури, напруги, як вони змінюються.",
  "Live readings":
    "Живі показники",
  "Open a module below, tick what you want to watch and press Start. ProwlOne asks for each value in turn, round after round, never more than ten a second, and writes nothing. On the move only with a passenger at the computer.":
    "Відкрийте модуль нижче, позначте, за чим хочете стежити, і натисніть «Розпочати». ProwlOne запитує кожне значення по черзі, коло за колом, не більше десяти на секунду, і нічого не записує. У русі лише з пасажиром за комп'ютером.",
  "Survey the vehicle first: the set is chosen from what the data describes.": "Спершу огляд автомобіля: набір вибирається з того, що описують дані.",
  Stop: "Зупинити",
  "Clear the set": "Очистити набір",
  "{count} of {max} chosen": "вибрано {count} з {max}",
  Stopped: "Зупинено",
  "Not started": "Не запускали",
  "Min … max": "Мін … макс",
  "{rounds} round(s), {samples} reading(s), {elapsed} s": "кіл — {rounds}, читань — {samples}, {elapsed} с",
  "a round every {round}": "коло кожні {round}",
  "{count} reading(s)": "читань: {count}",
  "dropped from the set": "вилучено з набору",
  "Live read failed": "Живе читання не вдалося",
  "The live set cannot be read with the loaded data": "Набір неможливо прочитати із завантаженими даними",
  "Adapter not found": "Адаптер не знайдено",
  "stopped by the tester": "зупинив тестувальник",
  "the run reached its ten-minute cap": "вичерпано десятихвилинну межу",
  "every entry of the set was dropped": "усі пункти набору вилучено",
  "the adapter is no longer connected": "адаптер більше не підключений",
  "a new run replaced this one": "почався новий прогін",
  "no entry of the set can be read with the loaded data": "жоден пункт набору не можна прочитати із завантаженими даними",
  // The standard's own words, SAE J1979, and the module's refusals
  "Vehicle information": "Дані про автомобіль",
  "Clear the tables": "Очистити таблиці",
  "Current data": "Поточні дані",
  "Freeze frame 0": "Стоп-кадр 0",
  "at code": "за кодом",
  "no code froze the frame": "жоден код не зберіг стоп-кадр",
  "Stored fault codes": "Збережені коди помилок",
  "Pending fault codes": "Очікувані коди помилок",
  "Permanent fault codes": "Постійні коди помилок",
  "Monitor results": "Результати моніторів",
  "general reject": "загальна відмова",
  "service not supported": "сервіс не підтримується",
  "sub-function not supported": "підфункція не підтримується",
  "incorrect message length or invalid format": "неправильна довжина або формат повідомлення",
  "busy, repeat request": "зайнятий, повторіть запит",
  "conditions not correct": "умови не виконано",
  "request out of range": "запит поза діапазоном",
  "response pending": "відповідь очікується",
  "unlisted code": "код поза переліком",
  "malfunction indicator lamp": "лампа несправності (MIL)",
  "stored fault codes": "збережених кодів помилок",
  ignition: "запалювання",
  spark: "іскрове",
  compression: "від стиску (дизель)",
  complete: "завершено",
  incomplete: "не завершено",
  "monitor status since codes cleared": "стан моніторів після стирання кодів",
  "monitor status this drive cycle": "стан моніторів у цьому циклі їзди",
  "misfire monitor": "монітор пропусків запалювання",
  "fuel system monitor": "монітор паливної системи",
  "comprehensive component monitor": "монітор компонентів",
  "catalyst monitor": "монітор каталізатора",
  "heated catalyst monitor": "монітор підігрітого каталізатора",
  "evaporative system monitor": "монітор системи EVAP",
  "secondary air monitor": "монітор вторинного повітря",
  "A/C refrigerant monitor": "монітор холодоагенту кондиціонера",
  "oxygen sensor monitor": "монітор кисневого датчика",
  "oxygen sensor heater monitor": "монітор підігрівача кисневого датчика",
  "EGR / VVT monitor": "монітор EGR / VVT",
  "NMHC catalyst monitor": "монітор NMHC-каталізатора",
  "NOx / SCR aftertreatment monitor": "монітор NOx / SCR",
  "boost pressure monitor": "монітор тиску наддуву",
  "exhaust gas sensor monitor": "монітор датчика відпрацьованих газів",
  "PM filter monitor": "монітор сажового фільтра",
  "fault code that froze the frame": "код, за яким збережено стоп-кадр",
  "fuel system status": "стан паливної системи",
  "fuel system 1": "паливна система 1",
  "fuel system 2": "паливна система 2",
  "not present": "відсутній",
  "open loop, engine not yet warm": "відкритий контур, двигун не прогрітий",
  "closed loop, oxygen sensor feedback": "замкнений контур, за кисневим датчиком",
  "open loop, load or deceleration": "відкритий контур, навантаження або гальмування двигуном",
  "open loop, system fault": "відкритий контур, несправність системи",
  "closed loop, feedback fault": "замкнений контур, несправність зворотного зв'язку",
  "unlisted state": "стан поза переліком",
  "calculated engine load": "розрахункове навантаження двигуна",
  "engine coolant temperature": "температура охолоджувальної рідини",
  "short-term fuel trim, bank 1": "короткочасна паливна корекція, банк 1",
  "long-term fuel trim, bank 1": "довготривала паливна корекція, банк 1",
  "short-term fuel trim, bank 2": "короткочасна паливна корекція, банк 2",
  "long-term fuel trim, bank 2": "довготривала паливна корекція, банк 2",
  "fuel pressure, gauge": "тиск палива, манометричний",
  "intake manifold absolute pressure": "абсолютний тиск у впускному колекторі",
  "engine speed": "оберти двигуна",
  "vehicle speed": "швидкість автомобіля",
  "timing advance before top dead centre": "кут випередження запалювання до ВМТ",
  "intake air temperature": "температура повітря на впуску",
  "mass air flow rate": "масова витрата повітря",
  "throttle position": "положення дросельної заслінки",
  "commanded secondary air": "вторинне повітря за командою",
  "commanded secondary air status": "стан вторинного повітря за командою",
  upstream: "перед каталізатором",
  "downstream of catalytic converter": "після каталізатора",
  "from the outside atmosphere or off": "з атмосфери або вимкнено",
  "pump commanded on for diagnostics": "насос увімкнено для діагностики",
  "oxygen sensors present, two banks": "наявні кисневі датчики, два банки",
  "oxygen sensors present, four banks": "наявні кисневі датчики, чотири банки",
  "OBD standard this vehicle conforms to": "стандарт OBD, якому відповідає авто",
  "OBD standard": "стандарт OBD",
  "not OBD compliant": "не відповідає OBD",
  "unlisted standard": "стандарт поза переліком",
  "auxiliary input status": "стан допоміжного входу",
  "power take-off active": "відбір потужності активний",
  "run time since engine start": "час роботи від запуску двигуна",
  "distance travelled with the lamp on": "пробіг з увімкненою лампою MIL",
  "fuel rail pressure, relative to manifold vacuum": "тиск у паливній рампі відносно розрідження в колекторі",
  "fuel rail gauge pressure": "тиск у паливній рампі, манометричний",
  "commanded EGR": "EGR за командою",
  "EGR error": "похибка EGR",
  "commanded EGR and EGR error": "EGR за командою і похибка EGR",
  "commanded evaporative purge": "продувка адсорбера за командою",
  "fuel tank level": "рівень палива в баку",
  "warm-ups since codes cleared": "прогрівів після стирання кодів",
  "distance since codes cleared": "пробіг після стирання кодів",
  "evaporative system vapour pressure": "тиск парів у системі EVAP",
  "absolute barometric pressure": "абсолютний атмосферний тиск",
  "control module voltage": "напруга блока керування",
  "absolute load value": "абсолютне навантаження",
  "commanded equivalence ratio": "заданий коефіцієнт надлишку повітря (лямбда)",
  "relative throttle position": "відносне положення дросельної заслінки",
  "ambient air temperature": "температура навколишнього повітря",
  "absolute throttle position B": "абсолютне положення дроселя B",
  "absolute throttle position C": "абсолютне положення дроселя C",
  "accelerator pedal position D": "положення педалі акселератора D",
  "accelerator pedal position E": "положення педалі акселератора E",
  "accelerator pedal position F": "положення педалі акселератора F",
  "commanded throttle actuator": "привод дроселя за командою",
  "commanded throttle actuator and relative position": "привод дроселя за командою і відносне положення",
  "time run with the lamp on": "час роботи з увімкненою лампою MIL",
  "time since codes cleared": "час після стирання кодів",
  "maximum values": "максимальні значення",
  "maximum lambda": "максимальна лямбда",
  "maximum oxygen sensor voltage": "максимальна напруга кисневого датчика",
  "maximum oxygen sensor current": "максимальний струм кисневого датчика",
  "maximum intake manifold absolute pressure": "максимальний абсолютний тиск у впускному колекторі",
  "maximum mass air flow": "максимальна масова витрата повітря",
  "fuel type": "тип палива",
  gasoline: "бензин",
  methanol: "метанол",
  ethanol: "етанол",
  diesel: "дизель",
  propane: "пропан",
  electric: "електро",
  "not available": "недоступно",
  "unlisted fuel": "паливо поза переліком",
  "bifuel, gasoline": "двопаливний, бензин",
  "bifuel, methanol": "двопаливний, метанол",
  "bifuel, ethanol": "двопаливний, етанол",
  "bifuel, LPG": "двопаливний, LPG",
  "bifuel, CNG": "двопаливний, CNG",
  "bifuel, propane": "двопаливний, пропан",
  "bifuel, electricity": "двопаливний, електрика",
  "bifuel, electric and combustion": "двопаливний, електро і ДВЗ",
  "bifuel, diesel": "двопаливний, дизель",
  "hybrid gasoline": "гібрид, бензин",
  "hybrid ethanol": "гібрид, етанол",
  "hybrid diesel": "гібрид, дизель",
  "hybrid electric": "гібрид, електро",
  "hybrid electric and combustion": "гібрид, електро і ДВЗ",
  "hybrid regenerative": "гібрид, рекуперативний",
  "ethanol fuel": "частка етанолу в паливі",
  "absolute evaporative system vapour pressure": "абсолютний тиск парів у системі EVAP",
  "evaporative system vapour pressure, two sensors": "тиск парів у системі EVAP, два датчики",
  "short-term secondary oxygen sensor trim, banks 1 and 3": "короткочасна корекція за вторинним кисневим датчиком, банки 1 і 3",
  "long-term secondary oxygen sensor trim, banks 1 and 3": "довготривала корекція за вторинним кисневим датчиком, банки 1 і 3",
  "short-term secondary oxygen sensor trim, banks 2 and 4": "короткочасна корекція за вторинним кисневим датчиком, банки 2 і 4",
  "long-term secondary oxygen sensor trim, banks 2 and 4": "довготривала корекція за вторинним кисневим датчиком, банки 2 і 4",
  "fuel rail absolute pressure": "абсолютний тиск у паливній рампі",
  "relative accelerator pedal position": "відносне положення педалі акселератора",
  "hybrid battery pack remaining life": "залишковий ресурс гібридної батареї",
  "engine oil temperature": "температура моторної оливи",
  "fuel injection timing": "момент упорскування палива",
  "engine fuel rate": "витрата палива двигуном",
  "emission requirements the vehicle is designed to": "екологічні вимоги, під які спроєктовано авто",
  "driver's demand engine torque": "запит крутного моменту від водія",
  "actual engine torque": "фактичний крутний момент двигуна",
  "engine reference torque": "опорний крутний момент двигуна",
  "engine percent torque data": "крутний момент двигуна у відсотках",
  "engine percent torque, idle": "крутний момент у відсотках, холостий хід",
  "auxiliary input and output": "допоміжні вхід і вихід",
  "mass air flow sensors": "датчики масової витрати повітря",
  "mass air flow sensor A": "датчик масової витрати повітря A",
  "mass air flow sensor B": "датчик масової витрати повітря B",
  "engine coolant temperatures": "температури охолоджувальної рідини",
  "intake air temperatures": "температури повітря на впуску",
  "commanded diesel intake air flow control": "керування потоком впускного повітря дизеля за командою",
  "exhaust gas recirculation temperature": "температура рециркуляції відпрацьованих газів",
  "fuel pressure control system": "система керування тиском палива",
  "injection pressure control system": "система керування тиском упорскування",
  "turbocharger compressor inlet pressure": "тиск на вході компресора турбіни",
  "boost pressure control": "керування тиском наддуву",
  "variable geometry turbo control": "керування турбіною змінної геометрії",
  "wastegate control": "керування перепускним клапаном",
  "exhaust pressure": "тиск відпрацьованих газів",
  "turbocharger speed": "оберти турбокомпресора",
  "turbocharger temperature": "температура турбокомпресора",
  "charge air cooler temperature": "температура інтеркулера",
  "exhaust gas temperature, bank 1": "температура відпрацьованих газів, банк 1",
  "exhaust gas temperature, bank 2": "температура відпрацьованих газів, банк 2",
  "exhaust gas temperature sensor, bank 1": "датчик температури відпрацьованих газів, банк 1",
  "exhaust gas temperature sensor, bank 2": "датчик температури відпрацьованих газів, банк 2",
  "diesel particulate filter, bank 1": "сажовий фільтр, банк 1",
  "diesel particulate filter, bank 2": "сажовий фільтр, банк 2",
  "diesel particulate filter temperature": "температура сажового фільтра",
  "engine run time": "напрацювання двигуна",
  "total engine run time": "загальне напрацювання двигуна",
  "total idle run time": "загальний час на холостому ходу",
  "total run time with power take-off": "загальний час з відбором потужності",
  "manifold surface temperature": "температура поверхні колектора",
  "NOx reagent system": "система реагенту NOx (AdBlue)",
  "NOx sensor": "датчик NOx",
  "particulate matter sensor": "датчик твердих часток",
  "intake manifold absolute pressure, two banks": "абсолютний тиск у впускному колекторі, два банки",
  "hybrid or EV system data": "дані гібридної або електричної системи",
  "diesel exhaust fluid sensor": "датчик рідини AdBlue",
  "oxygen sensor data": "дані кисневих датчиків",
  "engine friction percent torque": "момент тертя двигуна у відсотках",
  "cylinder fuel rate": "витрата палива на циліндр",
  "transmission actual gear": "фактична передача КПП",
  "actual gear ratio": "фактичне передатне число",
  "commanded diesel exhaust fluid dosing": "дозування AdBlue за командою",
  odometer: "одометр",
  "engine exhaust flow rate": "витрата відпрацьованих газів",
  "fuel system percentage use": "частка використання паливних систем",
  "vehicle fuel rate": "витрата палива автомобіля",
  "fuel rates": "витрати палива",
  "glow plug lamp": "лампа свічок розжарювання",
  "ABS disable switch state": "стан вимикача ABS",
  "automatic transmission in neutral": "АКПП у нейтралі",
  "manual transmission in neutral": "МКПП у нейтралі",
  "power take-off status": "стан відбору потужності",
  "fuel level input A/B": "рівень палива, входи A/B",
  reserved: "зарезервовано",
  "OBD monitoring conditions encountered": "умов OBD-моніторингу досягнуто",
  "ignition cycles": "циклів запалювання",
  "purge flow monitor": "монітор потоку продувки",
  "boost pressure control monitor": "монітор керування наддувом",
  "misfire monitor, general": "монітор пропусків запалювання, загальний",
  "misfire monitor, the cylinder depends on the engine": "монітор пропусків запалювання, циліндр залежить від двигуна",
  "evaporative system monitor, 0.020\"": "монітор системи EVAP, 0.020\"",
  "evaporative system monitor, 0.040\"": "монітор системи EVAP, 0.040\"",
  "evaporative system monitor, 0.090\"": "монітор системи EVAP, 0.090\"",
  "evaporative system monitor, cap off / 0.150\"": "монітор системи EVAP, кришка знята / 0.150\"",
  "oxygen sensor 1": "кисневий датчик 1",
  "oxygen sensor 1, wide range": "кисневий датчик 1, широкосмуговий",
  "oxygen sensor 1, wide range, current": "кисневий датчик 1, широкосмуговий, струм",
  "oxygen sensor 1 voltage": "напруга кисневого датчика 1",
  "oxygen sensor 1 short-term fuel trim": "короткочасна корекція за кисневим датчиком 1",
  "oxygen sensor 1 lambda": "лямбда кисневого датчика 1",
  "oxygen sensor 1 current": "струм кисневого датчика 1",
  "oxygen sensor 2": "кисневий датчик 2",
  "oxygen sensor 2, wide range": "кисневий датчик 2, широкосмуговий",
  "oxygen sensor 2, wide range, current": "кисневий датчик 2, широкосмуговий, струм",
  "oxygen sensor 2 voltage": "напруга кисневого датчика 2",
  "oxygen sensor 2 short-term fuel trim": "короткочасна корекція за кисневим датчиком 2",
  "oxygen sensor 2 lambda": "лямбда кисневого датчика 2",
  "oxygen sensor 2 current": "струм кисневого датчика 2",
  "oxygen sensor 3": "кисневий датчик 3",
  "oxygen sensor 3, wide range": "кисневий датчик 3, широкосмуговий",
  "oxygen sensor 3, wide range, current": "кисневий датчик 3, широкосмуговий, струм",
  "oxygen sensor 3 voltage": "напруга кисневого датчика 3",
  "oxygen sensor 3 short-term fuel trim": "короткочасна корекція за кисневим датчиком 3",
  "oxygen sensor 3 lambda": "лямбда кисневого датчика 3",
  "oxygen sensor 3 current": "струм кисневого датчика 3",
  "oxygen sensor 4": "кисневий датчик 4",
  "oxygen sensor 4, wide range": "кисневий датчик 4, широкосмуговий",
  "oxygen sensor 4, wide range, current": "кисневий датчик 4, широкосмуговий, струм",
  "oxygen sensor 4 voltage": "напруга кисневого датчика 4",
  "oxygen sensor 4 short-term fuel trim": "короткочасна корекція за кисневим датчиком 4",
  "oxygen sensor 4 lambda": "лямбда кисневого датчика 4",
  "oxygen sensor 4 current": "струм кисневого датчика 4",
  "oxygen sensor 5": "кисневий датчик 5",
  "oxygen sensor 5, wide range": "кисневий датчик 5, широкосмуговий",
  "oxygen sensor 5, wide range, current": "кисневий датчик 5, широкосмуговий, струм",
  "oxygen sensor 5 voltage": "напруга кисневого датчика 5",
  "oxygen sensor 5 short-term fuel trim": "короткочасна корекція за кисневим датчиком 5",
  "oxygen sensor 5 lambda": "лямбда кисневого датчика 5",
  "oxygen sensor 5 current": "струм кисневого датчика 5",
  "oxygen sensor 6": "кисневий датчик 6",
  "oxygen sensor 6, wide range": "кисневий датчик 6, широкосмуговий",
  "oxygen sensor 6, wide range, current": "кисневий датчик 6, широкосмуговий, струм",
  "oxygen sensor 6 voltage": "напруга кисневого датчика 6",
  "oxygen sensor 6 short-term fuel trim": "короткочасна корекція за кисневим датчиком 6",
  "oxygen sensor 6 lambda": "лямбда кисневого датчика 6",
  "oxygen sensor 6 current": "струм кисневого датчика 6",
  "oxygen sensor 7": "кисневий датчик 7",
  "oxygen sensor 7, wide range": "кисневий датчик 7, широкосмуговий",
  "oxygen sensor 7, wide range, current": "кисневий датчик 7, широкосмуговий, струм",
  "oxygen sensor 7 voltage": "напруга кисневого датчика 7",
  "oxygen sensor 7 short-term fuel trim": "короткочасна корекція за кисневим датчиком 7",
  "oxygen sensor 7 lambda": "лямбда кисневого датчика 7",
  "oxygen sensor 7 current": "струм кисневого датчика 7",
  "oxygen sensor 8": "кисневий датчик 8",
  "oxygen sensor 8, wide range": "кисневий датчик 8, широкосмуговий",
  "oxygen sensor 8, wide range, current": "кисневий датчик 8, широкосмуговий, струм",
  "oxygen sensor 8 voltage": "напруга кисневого датчика 8",
  "oxygen sensor 8 short-term fuel trim": "короткочасна корекція за кисневим датчиком 8",
  "oxygen sensor 8 lambda": "лямбда кисневого датчика 8",
  "oxygen sensor 8 current": "струм кисневого датчика 8",
  "oxygen sensor bank 1 sensor 1 present": "кисневий датчик банк 1 датчик 1 наявний",
  "oxygen sensor monitor, bank 1 sensor 1": "монітор кисневого датчика, банк 1 датчик 1",
  "oxygen sensor heater monitor, bank 1 sensor 1": "монітор підігрівача кисневого датчика, банк 1 датчик 1",
  "oxygen sensor bank 1 sensor 2 present": "кисневий датчик банк 1 датчик 2 наявний",
  "oxygen sensor monitor, bank 1 sensor 2": "монітор кисневого датчика, банк 1 датчик 2",
  "oxygen sensor heater monitor, bank 1 sensor 2": "монітор підігрівача кисневого датчика, банк 1 датчик 2",
  "oxygen sensor bank 1 sensor 3 present": "кисневий датчик банк 1 датчик 3 наявний",
  "oxygen sensor monitor, bank 1 sensor 3": "монітор кисневого датчика, банк 1 датчик 3",
  "oxygen sensor heater monitor, bank 1 sensor 3": "монітор підігрівача кисневого датчика, банк 1 датчик 3",
  "oxygen sensor bank 1 sensor 4 present": "кисневий датчик банк 1 датчик 4 наявний",
  "oxygen sensor monitor, bank 1 sensor 4": "монітор кисневого датчика, банк 1 датчик 4",
  "oxygen sensor heater monitor, bank 1 sensor 4": "монітор підігрівача кисневого датчика, банк 1 датчик 4",
  "short-term secondary oxygen sensor trim, bank 1": "короткочасна корекція за вторинним кисневим датчиком, банк 1",
  "long-term secondary oxygen sensor trim, bank 1": "довготривала корекція за вторинним кисневим датчиком, банк 1",
  "catalyst monitor, bank 1": "монітор каталізатора, банк 1",
  "heated catalyst monitor, bank 1": "монітор підігрітого каталізатора, банк 1",
  "EGR monitor, bank 1": "монітор EGR, банк 1",
  "VVT monitor, bank 1": "монітор VVT, банк 1",
  "secondary air monitor 1": "монітор вторинного повітря 1",
  "fuel system monitor, bank 1": "монітор паливної системи, банк 1",
  "oxygen sensor bank 2 sensor 1 present": "кисневий датчик банк 2 датчик 1 наявний",
  "oxygen sensor monitor, bank 2 sensor 1": "монітор кисневого датчика, банк 2 датчик 1",
  "oxygen sensor heater monitor, bank 2 sensor 1": "монітор підігрівача кисневого датчика, банк 2 датчик 1",
  "oxygen sensor bank 2 sensor 2 present": "кисневий датчик банк 2 датчик 2 наявний",
  "oxygen sensor monitor, bank 2 sensor 2": "монітор кисневого датчика, банк 2 датчик 2",
  "oxygen sensor heater monitor, bank 2 sensor 2": "монітор підігрівача кисневого датчика, банк 2 датчик 2",
  "oxygen sensor bank 2 sensor 3 present": "кисневий датчик банк 2 датчик 3 наявний",
  "oxygen sensor monitor, bank 2 sensor 3": "монітор кисневого датчика, банк 2 датчик 3",
  "oxygen sensor heater monitor, bank 2 sensor 3": "монітор підігрівача кисневого датчика, банк 2 датчик 3",
  "oxygen sensor bank 2 sensor 4 present": "кисневий датчик банк 2 датчик 4 наявний",
  "oxygen sensor monitor, bank 2 sensor 4": "монітор кисневого датчика, банк 2 датчик 4",
  "oxygen sensor heater monitor, bank 2 sensor 4": "монітор підігрівача кисневого датчика, банк 2 датчик 4",
  "short-term secondary oxygen sensor trim, bank 2": "короткочасна корекція за вторинним кисневим датчиком, банк 2",
  "long-term secondary oxygen sensor trim, bank 2": "довготривала корекція за вторинним кисневим датчиком, банк 2",
  "catalyst monitor, bank 2": "монітор каталізатора, банк 2",
  "heated catalyst monitor, bank 2": "монітор підігрітого каталізатора, банк 2",
  "EGR monitor, bank 2": "монітор EGR, банк 2",
  "VVT monitor, bank 2": "монітор VVT, банк 2",
  "secondary air monitor 2": "монітор вторинного повітря 2",
  "fuel system monitor, bank 2": "монітор паливної системи, банк 2",
  "oxygen sensor bank 3 sensor 1 present": "кисневий датчик банк 3 датчик 1 наявний",
  "oxygen sensor monitor, bank 3 sensor 1": "монітор кисневого датчика, банк 3 датчик 1",
  "oxygen sensor heater monitor, bank 3 sensor 1": "монітор підігрівача кисневого датчика, банк 3 датчик 1",
  "oxygen sensor bank 3 sensor 2 present": "кисневий датчик банк 3 датчик 2 наявний",
  "oxygen sensor monitor, bank 3 sensor 2": "монітор кисневого датчика, банк 3 датчик 2",
  "oxygen sensor heater monitor, bank 3 sensor 2": "монітор підігрівача кисневого датчика, банк 3 датчик 2",
  "oxygen sensor bank 3 sensor 3 present": "кисневий датчик банк 3 датчик 3 наявний",
  "oxygen sensor monitor, bank 3 sensor 3": "монітор кисневого датчика, банк 3 датчик 3",
  "oxygen sensor heater monitor, bank 3 sensor 3": "монітор підігрівача кисневого датчика, банк 3 датчик 3",
  "oxygen sensor bank 3 sensor 4 present": "кисневий датчик банк 3 датчик 4 наявний",
  "oxygen sensor monitor, bank 3 sensor 4": "монітор кисневого датчика, банк 3 датчик 4",
  "oxygen sensor heater monitor, bank 3 sensor 4": "монітор підігрівача кисневого датчика, банк 3 датчик 4",
  "short-term secondary oxygen sensor trim, bank 3": "короткочасна корекція за вторинним кисневим датчиком, банк 3",
  "long-term secondary oxygen sensor trim, bank 3": "довготривала корекція за вторинним кисневим датчиком, банк 3",
  "catalyst monitor, bank 3": "монітор каталізатора, банк 3",
  "heated catalyst monitor, bank 3": "монітор підігрітого каталізатора, банк 3",
  "EGR monitor, bank 3": "монітор EGR, банк 3",
  "VVT monitor, bank 3": "монітор VVT, банк 3",
  "secondary air monitor 3": "монітор вторинного повітря 3",
  "fuel system monitor, bank 3": "монітор паливної системи, банк 3",
  "oxygen sensor bank 4 sensor 1 present": "кисневий датчик банк 4 датчик 1 наявний",
  "oxygen sensor monitor, bank 4 sensor 1": "монітор кисневого датчика, банк 4 датчик 1",
  "oxygen sensor heater monitor, bank 4 sensor 1": "монітор підігрівача кисневого датчика, банк 4 датчик 1",
  "oxygen sensor bank 4 sensor 2 present": "кисневий датчик банк 4 датчик 2 наявний",
  "oxygen sensor monitor, bank 4 sensor 2": "монітор кисневого датчика, банк 4 датчик 2",
  "oxygen sensor heater monitor, bank 4 sensor 2": "монітор підігрівача кисневого датчика, банк 4 датчик 2",
  "oxygen sensor bank 4 sensor 3 present": "кисневий датчик банк 4 датчик 3 наявний",
  "oxygen sensor monitor, bank 4 sensor 3": "монітор кисневого датчика, банк 4 датчик 3",
  "oxygen sensor heater monitor, bank 4 sensor 3": "монітор підігрівача кисневого датчика, банк 4 датчик 3",
  "oxygen sensor bank 4 sensor 4 present": "кисневий датчик банк 4 датчик 4 наявний",
  "oxygen sensor monitor, bank 4 sensor 4": "монітор кисневого датчика, банк 4 датчик 4",
  "oxygen sensor heater monitor, bank 4 sensor 4": "монітор підігрівача кисневого датчика, банк 4 датчик 4",
  "short-term secondary oxygen sensor trim, bank 4": "короткочасна корекція за вторинним кисневим датчиком, банк 4",
  "long-term secondary oxygen sensor trim, bank 4": "довготривала корекція за вторинним кисневим датчиком, банк 4",
  "catalyst monitor, bank 4": "монітор каталізатора, банк 4",
  "heated catalyst monitor, bank 4": "монітор підігрітого каталізатора, банк 4",
  "EGR monitor, bank 4": "монітор EGR, банк 4",
  "VVT monitor, bank 4": "монітор VVT, банк 4",
  "secondary air monitor 4": "монітор вторинного повітря 4",
  "fuel system monitor, bank 4": "монітор паливної системи, банк 4",
  "NOx adsorber monitor, bank 1": "монітор NOx-адсорбера, банк 1",
  "NOx catalyst monitor, bank 1": "монітор NOx-каталізатора, банк 1",
  "PM filter monitor, bank 1": "монітор сажового фільтра, банк 1",
  "engine coolant temperature, sensor 1": "температура охолоджувальної рідини, датчик 1",
  "catalyst temperature, bank 1 sensor 1": "температура каталізатора, банк 1 датчик 1",
  "catalyst temperature, bank 1 sensor 2": "температура каталізатора, банк 1 датчик 2",
  "exhaust gas temperature, bank 1 sensor 1": "температура відпрацьованих газів, банк 1 датчик 1",
  "exhaust gas temperature, bank 1 sensor 2": "температура відпрацьованих газів, банк 1 датчик 2",
  "exhaust gas temperature, bank 1 sensor 3": "температура відпрацьованих газів, банк 1 датчик 3",
  "exhaust gas temperature, bank 1 sensor 4": "температура відпрацьованих газів, банк 1 датчик 4",
  "intake air temperature, bank 1 sensor 1": "температура повітря на впуску, банк 1 датчик 1",
  "intake air temperature, bank 1 sensor 2": "температура повітря на впуску, банк 1 датчик 2",
  "intake air temperature, bank 1 sensor 3": "температура повітря на впуску, банк 1 датчик 3",
  "NOx adsorber monitor, bank 2": "монітор NOx-адсорбера, банк 2",
  "NOx catalyst monitor, bank 2": "монітор NOx-каталізатора, банк 2",
  "PM filter monitor, bank 2": "монітор сажового фільтра, банк 2",
  "engine coolant temperature, sensor 2": "температура охолоджувальної рідини, датчик 2",
  "catalyst temperature, bank 2 sensor 1": "температура каталізатора, банк 2 датчик 1",
  "catalyst temperature, bank 2 sensor 2": "температура каталізатора, банк 2 датчик 2",
  "exhaust gas temperature, bank 2 sensor 1": "температура відпрацьованих газів, банк 2 датчик 1",
  "exhaust gas temperature, bank 2 sensor 2": "температура відпрацьованих газів, банк 2 датчик 2",
  "exhaust gas temperature, bank 2 sensor 3": "температура відпрацьованих газів, банк 2 датчик 3",
  "exhaust gas temperature, bank 2 sensor 4": "температура відпрацьованих газів, банк 2 датчик 4",
  "intake air temperature, bank 2 sensor 1": "температура повітря на впуску, банк 2 датчик 1",
  "intake air temperature, bank 2 sensor 2": "температура повітря на впуску, банк 2 датчик 2",
  "intake air temperature, bank 2 sensor 3": "температура повітря на впуску, банк 2 датчик 3",
  "misfire monitor, cylinder 1": "монітор пропусків запалювання, циліндр 1",
  "misfire monitor, cylinder 2": "монітор пропусків запалювання, циліндр 2",
  "misfire monitor, cylinder 3": "монітор пропусків запалювання, циліндр 3",
  "misfire monitor, cylinder 4": "монітор пропусків запалювання, циліндр 4",
  "misfire monitor, cylinder 5": "монітор пропусків запалювання, циліндр 5",
  "misfire monitor, cylinder 6": "монітор пропусків запалювання, циліндр 6",
  "misfire monitor, cylinder 7": "монітор пропусків запалювання, циліндр 7",
  "misfire monitor, cylinder 8": "монітор пропусків запалювання, циліндр 8",
  "misfire monitor, cylinder 9": "монітор пропусків запалювання, циліндр 9",
  "misfire monitor, cylinder 10": "монітор пропусків запалювання, циліндр 10",
  "misfire monitor, cylinder 11": "монітор пропусків запалювання, циліндр 11",
  "misfire monitor, cylinder 12": "монітор пропусків запалювання, циліндр 12",
  "misfire monitor, cylinder 13": "монітор пропусків запалювання, циліндр 13",
  "misfire monitor, cylinder 14": "монітор пропусків запалювання, циліндр 14",
  "misfire monitor, cylinder 15": "монітор пропусків запалювання, циліндр 15",
  "misfire monitor, cylinder 16": "монітор пропусків запалювання, циліндр 16",
  "engine percent torque, point 1": "крутний момент у відсотках, точка 1",
  "engine percent torque, point 2": "крутний момент у відсотках, точка 2",
  "engine percent torque, point 3": "крутний момент у відсотках, точка 3",
  "engine percent torque, point 4": "крутний момент у відсотках, точка 4",
  "catalyst monitor completions": "завершень монітора каталізатора",
  "catalyst monitor completions, bank 1": "завершень монітора каталізатора, банк 1",
  "catalyst monitor completions, bank 2": "завершень монітора каталізатора, банк 2",
  "catalyst monitor conditions": "умов монітора каталізатора",
  "catalyst monitor conditions, bank 1": "умов монітора каталізатора, банк 1",
  "catalyst monitor conditions, bank 2": "умов монітора каталізатора, банк 2",
  "O2 sensor monitor completions": "завершень монітора кисневого датчика",
  "O2 sensor monitor completions, bank 1": "завершень монітора кисневого датчика, банк 1",
  "O2 sensor monitor completions, bank 2": "завершень монітора кисневого датчика, банк 2",
  "O2 sensor monitor conditions": "умов монітора кисневого датчика",
  "O2 sensor monitor conditions, bank 1": "умов монітора кисневого датчика, банк 1",
  "O2 sensor monitor conditions, bank 2": "умов монітора кисневого датчика, банк 2",
  "EGR monitor completions": "завершень монітора EGR",
  "EGR monitor completions, bank 1": "завершень монітора EGR, банк 1",
  "EGR monitor completions, bank 2": "завершень монітора EGR, банк 2",
  "EGR monitor conditions": "умов монітора EGR",
  "EGR monitor conditions, bank 1": "умов монітора EGR, банк 1",
  "EGR monitor conditions, bank 2": "умов монітора EGR, банк 2",
  "secondary air monitor completions": "завершень монітора вторинного повітря",
  "secondary air monitor completions, bank 1": "завершень монітора вторинного повітря, банк 1",
  "secondary air monitor completions, bank 2": "завершень монітора вторинного повітря, банк 2",
  "secondary air monitor conditions": "умов монітора вторинного повітря",
  "secondary air monitor conditions, bank 1": "умов монітора вторинного повітря, банк 1",
  "secondary air monitor conditions, bank 2": "умов монітора вторинного повітря, банк 2",
  "evaporative system monitor completions": "завершень монітора системи EVAP",
  "evaporative system monitor completions, bank 1": "завершень монітора системи EVAP, банк 1",
  "evaporative system monitor completions, bank 2": "завершень монітора системи EVAP, банк 2",
  "evaporative system monitor conditions": "умов монітора системи EVAP",
  "evaporative system monitor conditions, bank 1": "умов монітора системи EVAP, банк 1",
  "evaporative system monitor conditions, bank 2": "умов монітора системи EVAP, банк 2",
  "secondary O2 sensor monitor completions": "завершень монітора вторинного кисневого датчика",
  "secondary O2 sensor monitor completions, bank 1": "завершень монітора вторинного кисневого датчика, банк 1",
  "secondary O2 sensor monitor completions, bank 2": "завершень монітора вторинного кисневого датчика, банк 2",
  "secondary O2 sensor monitor conditions": "умов монітора вторинного кисневого датчика",
  "secondary O2 sensor monitor conditions, bank 1": "умов монітора вторинного кисневого датчика, банк 1",
  "secondary O2 sensor monitor conditions, bank 2": "умов монітора вторинного кисневого датчика, банк 2",
  "EGR and VVT monitor completions": "завершень монітора EGR і VVT",
  "EGR and VVT monitor completions, bank 1": "завершень монітора EGR і VVT, банк 1",
  "EGR and VVT monitor completions, bank 2": "завершень монітора EGR і VVT, банк 2",
  "EGR and VVT monitor conditions": "умов монітора EGR і VVT",
  "EGR and VVT monitor conditions, bank 1": "умов монітора EGR і VVT, банк 1",
  "EGR and VVT monitor conditions, bank 2": "умов монітора EGR і VVT, банк 2",
  "NMHC catalyst monitor completions": "завершень монітора NMHC-каталізатора",
  "NMHC catalyst monitor completions, bank 1": "завершень монітора NMHC-каталізатора, банк 1",
  "NMHC catalyst monitor completions, bank 2": "завершень монітора NMHC-каталізатора, банк 2",
  "NMHC catalyst monitor conditions": "умов монітора NMHC-каталізатора",
  "NMHC catalyst monitor conditions, bank 1": "умов монітора NMHC-каталізатора, банк 1",
  "NMHC catalyst monitor conditions, bank 2": "умов монітора NMHC-каталізатора, банк 2",
  "NOx catalyst monitor completions": "завершень монітора NOx-каталізатора",
  "NOx catalyst monitor completions, bank 1": "завершень монітора NOx-каталізатора, банк 1",
  "NOx catalyst monitor completions, bank 2": "завершень монітора NOx-каталізатора, банк 2",
  "NOx catalyst monitor conditions": "умов монітора NOx-каталізатора",
  "NOx catalyst monitor conditions, bank 1": "умов монітора NOx-каталізатора, банк 1",
  "NOx catalyst monitor conditions, bank 2": "умов монітора NOx-каталізатора, банк 2",
  "NOx adsorber monitor completions": "завершень монітора NOx-адсорбера",
  "NOx adsorber monitor completions, bank 1": "завершень монітора NOx-адсорбера, банк 1",
  "NOx adsorber monitor completions, bank 2": "завершень монітора NOx-адсорбера, банк 2",
  "NOx adsorber monitor conditions": "умов монітора NOx-адсорбера",
  "NOx adsorber monitor conditions, bank 1": "умов монітора NOx-адсорбера, банк 1",
  "NOx adsorber monitor conditions, bank 2": "умов монітора NOx-адсорбера, банк 2",
  "PM filter monitor completions": "завершень монітора сажового фільтра",
  "PM filter monitor completions, bank 1": "завершень монітора сажового фільтра, банк 1",
  "PM filter monitor completions, bank 2": "завершень монітора сажового фільтра, банк 2",
  "PM filter monitor conditions": "умов монітора сажового фільтра",
  "PM filter monitor conditions, bank 1": "умов монітора сажового фільтра, банк 1",
  "PM filter monitor conditions, bank 2": "умов монітора сажового фільтра, банк 2",
  "exhaust gas sensor monitor completions": "завершень монітора датчика відпрацьованих газів",
  "exhaust gas sensor monitor completions, bank 1": "завершень монітора датчика відпрацьованих газів, банк 1",
  "exhaust gas sensor monitor completions, bank 2": "завершень монітора датчика відпрацьованих газів, банк 2",
  "exhaust gas sensor monitor conditions": "умов монітора датчика відпрацьованих газів",
  "exhaust gas sensor monitor conditions, bank 1": "умов монітора датчика відпрацьованих газів, банк 1",
  "exhaust gas sensor monitor conditions, bank 2": "умов монітора датчика відпрацьованих газів, банк 2",
  "boost pressure monitor completions": "завершень монітора тиску наддуву",
  "boost pressure monitor completions, bank 1": "завершень монітора тиску наддуву, банк 1",
  "boost pressure monitor completions, bank 2": "завершень монітора тиску наддуву, банк 2",
  "boost pressure monitor conditions": "умов монітора тиску наддуву",
  "boost pressure monitor conditions, bank 1": "умов монітора тиску наддуву, банк 1",
  "boost pressure monitor conditions, bank 2": "умов монітора тиску наддуву, банк 2",
  "fuel system monitor completions": "завершень монітора паливної системи",
  "fuel system monitor completions, bank 1": "завершень монітора паливної системи, банк 1",
  "fuel system monitor completions, bank 2": "завершень монітора паливної системи, банк 2",
  "fuel system monitor conditions": "умов монітора паливної системи",
  "fuel system monitor conditions, bank 1": "умов монітора паливної системи, банк 1",
  "fuel system monitor conditions, bank 2": "умов монітора паливної системи, банк 2",
  "Standard OBD-II": "Стандартний OBD-II",
  "Legislated services, SAE J1979": "Законодавчі сервіси, SAE J1979",
  "What every OBD-II car answers at the same addresses, JLR or not: current data, fault codes, freeze frame, monitors and vehicle information. Read-only; nothing here clears a code.": "Те, що будь-яке авто з OBD-II відповідає за тими самими адресами, JLR чи ні: поточні дані, коди помилок, стоп-кадр, монітори і дані про авто. Лише читання; тут нічого не стирає коди.",
  "Read everything supported": "Прочитати все, що підтримується",
  "Stored codes": "Збережені коди",
  "Pending codes": "Очікувані коди",
  "Permanent codes": "Постійні коди",
  "Freeze frame": "Стоп-кадр",
  Monitors: "Монітори",
  "ECU name": "Назва блока",
  "Clear the table": "Очистити таблицю",
  "Connect and verify the adapter, or the bench, first.": "Спершу підключи і перевір адаптер або стенд.",
  "Not read yet": "Ще не читали",
  "The module declined:": "Модуль відмовив:",
  Unit: "Одиниця",
  yes: "так",
  no: "ні",
  "raw: the layout is not carried": "сирі байти: розкладка не описана",
  "No fault codes of this kind.": "Кодів помилок цього виду немає.",
  Monitor: "Монітор",
  Limits: "Межі",
  passed: "пройдено",
  "outside the limits": "поза межами",
  "Monitors the module reports:": "Монітори, які звітує модуль:",
  "Calibration ID": "Ідентифікатор калібрування",
  "Calibration verification number": "Контрольне число калібрування",
  "ECU serial number": "Серійний номер блока",
  "Standard OBD-II read failed": "Стандартне читання OBD-II не вдалося",
  "The standard OBD-II request cannot be prepared": "Стандартний запит OBD-II не вдається підготувати",
  "Load library": "Завантажити бібліотеку",

  // Tools: capture
  "Listening…": "Слухаємо…",
  "Traffic heard": "Трафік чути",
  Silent: "Тиша",
  "Not run": "Не виконувалось",
  "Listen only": "Лише прослуховування",
  "Bus capture": "Захоплення шини",
  "Opens one CAN pair of the diagnostic connector in listen-only mode and records what the vehicle broadcasts. Nothing is transmitted; the adapter stays silent on the bus, so the vehicle cannot notice. The result says whether a live bus is on that pair; it cannot say which of the vehicle's buses it is.":
    "Відкриває одну CAN-пару діагностичного розʼєму в режимі лише прослуховування і записує, що передає автомобіль. Нічого не передається; адаптер мовчить на шині, тож автомобіль цього не помітить. Результат каже, чи є на цій парі жива шина; яка саме з шин автомобіля — сказати не може.",
  Pair: "Пара",
  "Seconds (1–15)": "Секунд (1–15)",
  Listen: "Слухати",
  "Save capture": "Зберегти захоплення",
  "Connect and verify MongoosePro JLR to enable listening.":
    "Підключіть і перевірте MongoosePro JLR, щоб прослуховування стало доступним.",
  "Capture did not complete": "Захоплення не завершилось",
  "Build: quote it when you report": "Збірка: назвіть її у звіті",
  Frames: "Кадрів",
  Identifiers: "Ідентифікаторів",
  "{distinct} distinct — {standard} standard, {extended} extended frames":
    "різних — {distinct}; стандартних кадрів — {standard}, розширених — {extended}",
  Notes: "Примітки",
  "Frame cap reached.": "Досягнуто межу кількості кадрів.",
  "{count} non-data packets dropped.": "Відкинуто пакетів без даних: {count}.",
  "{frames} in {seconds} s ({perSecond}/s)": "{frames} за {seconds} с ({perSecond}/с)",
  "the route's rate": "швидкості маршруту",
  "Traffic present on {route} (pins {pins}) at {rate}: about {perSecond} frames/s, {distinct} distinct identifiers. A live bus is on this pair. Which of the vehicle's buses it is cannot be told from listening alone.":
    "На {route} (піни {pins}) на {rate} є трафік: близько {perSecond} кадрів/с, різних ідентифікаторів — {distinct}. На цій парі жива шина. Яка саме з шин автомобіля — за самим прослуховуванням сказати не можна.",
  "No frames heard on {route} (pins {pins}) at {rate} in {seconds} s. Either this pair is silent at that rate — a diagnostic-only CAN behind a gateway carries nothing until a tester speaks — or the rate does not match, or nothing is connected. Listening alone cannot tell these apart.":
    "На {route} (піни {pins}) на {rate} за {seconds} с не почуто жодного кадру. Або ця пара мовчить на цій швидкості — суто діагностична CAN за шлюзом нічого не несе, доки тестер не заговорить, — або швидкість не та, або нічого не під'єднано. Саме прослуховування цього не розрізнить.",
  "The frame cap was reached before the time was up; the counts describe the captured part only.":
    "Межі кількості кадрів досягнуто раніше, ніж минув час; підрахунки описують лише захоплену частину.",
  "{count} non-data packets from the adapter were dropped.":
    "Відкинуто пакетів адаптера без даних: {count}.",
  Width: "Ширина",

  // Tools: calibration read (F8)
  Ready: "Готово",
  Complete: "Завершено",
  "Adapter required": "Потрібен адаптер",
  "Review the adapter connection and save the report for support.":
    "Перевірте підключення адаптера і збережіть звіт для підтримки.",
  Result: "Результат",
  "Read Calibration ID": "Прочитати Calibration ID",
  "Standard OBD-II read": "Стандартне читання OBD-II",
  "Engine calibration identifier": "Ідентифікатор калібрування двигуна",
  "Asks the engine module for its calibration identifier with a standard OBD-II request (mode 09) on hs-can, the same on every car with CAN diagnostics. Nothing is transmitted until you press the button.":
    "Запитує в блока керування двигуном ідентифікатор калібрування стандартним запитом OBD-II (режим 09) по hs-can, однаковим для всіх авто з CAN-діагностикою. Нічого не передається, доки ви не натиснете кнопку.",
  "Save Diagnostic Report": "Зберегти діагностичний звіт",
  "Connect and verify MongoosePro JLR to enable the read.":
    "Підключіть і перевірте MongoosePro JLR, щоб читання стало доступним.",
};

const ru: Record<string, string> = {
  // A whole-car read that has ended (2026-12-17).
  "The cable was disconnected. {done} of {total} modules were asked.": "Кабель отсоединён. Опрошено {done} из {total} модулей.",
  "The check is complete": "Проверка завершена",
  "The check stopped": "Проверка остановлена",
  "{answered} of {asked} modules answered.": "Ответили {answered} из {asked} модулей.",
  "Fault codes: {codes}, modules with codes: {modules}.": "Кодов неисправностей: {codes}, в модулях: {modules}.",
  "No fault codes were found.": "Кодов неисправностей не найдено.",
  "No fault codes were found in the modules that gave them.": "В блоках, которые дали свои коды, неисправностей не найдено.",
  "Refused to give their codes: {refused}.": "Отказались дать коды: {refused}.",
  "The mileage is read": "Пробег прочитан",
  "The mileage was not read": "Пробег не прочитан",
  "Show the mileage": "Показать пробег",
  "The module passports are read": "Паспорта модулей прочитаны",
  "The module passports were not read": "Паспорта модулей не прочитаны",
  "Show the passports": "Показать паспорта",
  "The configuration is read": "Конфигурация прочитана",
  "The configuration was not read": "Конфигурация не прочитана",
  "Close": "Закрыть",
  "behind a gateway": "за шлюзом",
  // The modules behind a gateway (ADR-0036, amendment of 2026-12-17).
  "{gateway} did not answer.": "{gateway} не ответил.",
  "The link to the adapter was lost and the reading stopped": "Связь с адаптером оборвалась, чтение остановлено",
  "The gateway was still passing requests on and the reading stopped": "Шлюз всё ещё передавал запросы дальше, чтение остановлено",
  "{gateway} is left alone for a moment…": "Короткая пауза для {gateway}…",
  "The service mode is asked for first.": "Сначала будет запрос на сервисный режим.",
  "Behind {gateway}": "За {gateway}",
  "behind {gateway}": "за {gateway}",
  "through {gateway}, at {address}": "через {gateway}, адрес {address}",
  "Read these modules ({count})": "Прочитать эти модули ({count})",
  "Reading {module} through {gateway}…": "Чтение {module} через {gateway}…",
  "{answered} of {asked} modules behind {gateway} answered.":
    "Ответили {answered} из {asked} модулей за {gateway}.",
  "Read the modules behind {gateway}": "Прочитать модули за {gateway}",
  "Read {count} modules": "Прочитать модулей: {count}",
  "Operation: read the modules behind a gateway · class SERVICE_ROUTINE":
    "Операция: чтение модулей за шлюзом · класс SERVICE_ROUTINE",
  "{gateway} is told to pass the requests on to one module, the module's part number and fault codes are read, and {gateway} is told to stop. Then the next module.":
    "{gateway} получает команду передавать запросы одному модулю, читаются номер детали и коды неисправностей этого модуля, и {gateway} получает команду прекратить. Затем следующий модуль.",
  "Nothing is written to any module and no code is cleared.":
    "Ни в один модуль ничего не записывается, ни один код не стирается.",
  "The modules behind the gateway are not read": "Модули за шлюзом не прочитаны",
  "The module behind the gateway was not read": "Модуль за шлюзом не прочитан",
  "Behind the gateway {module}: it passes a request on only after a command. Read in the service mode, by the button of this lane.":
    "За шлюзом {module}: он передаёт запрос дальше только по команде. Читается в сервисном режиме, кнопкой этой линии.",
  "Behind the gateway {module}: it passes a request on only after a command, and the loaded data gives this module no address there.":
    "За шлюзом {module}: он передаёт запрос дальше только по команде, а загруженные данные не дают адреса этого модуля.",
  "Behind a gateway that the loaded library does not name; a library issued now names it.":
    "За шлюзом, который загруженная библиотека не называет; новая библиотека его называет.",
  "These modules sit behind {module}, which passes a request on only after a command. They are read apart from the check, in the service mode.":
    "Эти модули стоят за {module}, который передаёт запрос дальше только по команде. Их читают отдельно от проверки, в сервисном режиме.",
  "it gives no reason":
    "причины не говорит",
  "it does not know such a request":
    "такого запроса он не знает",
  "it did not take the form of the request":
    "не принял форму запроса",
  "it is busy, ask again in a moment":
    "он занят, спросите ещё раз через мгновение",
  "not in the state the car is in now":
    "не в том состоянии, в котором авто сейчас",
  "something else has to be done first":
    "перед этим нужно сделать что-то другое",
  "the module behind it does not answer":
    "модуль за ним не отвечает",
  "it keeps nothing under this address":
    "по этому адресу он ничего не хранит",
  "it asks for protected access, which ProwlOne does not open":
    "просит защищённый доступ, который ProwlOne не открывает",
  "too many attempts at protected access were made":
    "было слишком много попыток защищённого доступа",
  "it wants some time to pass first":
    "сначала должно пройти некоторое время",
  "it was still at work on the answer":
    "он ещё готовил ответ",
  "not in the session it is in":
    "не в том сеансе, в котором он сейчас",
  "{gateway} did not pass the request on: {refusal}.":
    "{gateway} не передал запрос дальше: {refusal}.",
  "{gateway} does not see it on its network, and the car's configuration says it is not fitted.":
    "{gateway} не видит его в своей сети, и по конфигурации на этом авто его нет.",
  "{gateway} does not see it on its network: it is not fitted, or it is not working.":
    "{gateway} не видит его в своей сети: он не установлен или не работает.",
  "{gateway} does not see it on its network, though every such car has it: it may be without power or not working.":
    "{gateway} не видит его в своей сети, хотя на каждом таком авто он есть: возможно, без питания или не работает.",
  "{gateway} does not see it on its network, though the car's configuration says it is fitted: it may be without power or not working.":
    "{gateway} не видит его в своей сети, хотя по конфигурации на этом авто он есть: возможно, без питания или не работает.",
  "Not seen by {gateway}":
    "{gateway} его не видит",
  "4,095 is the most a counter of twelve bits holds: the true number of days may be greater":
    "4 095 — наибольшее, что вмещает счётчик на двенадцать бит: на самом деле дней может быть больше",
  "{gateway} did not pass the request on.": "{gateway} не передал запрос дальше.",
  "{gateway} answered for itself, so nothing is known of this module.":
    "{gateway} ответил за себя, поэтому об этом модуле ничего не известно.",
  "Neither part number tells this module from {gateway}, so these codes may be {gateway}'s.":
    "По номерам деталей этот модуль не отличить от {gateway}, поэтому эти коды могут принадлежать {gateway}.",
  "Part number {number}, read through {gateway}.":
    "Номер детали {number}, прочитан через {gateway}.",
  "Modules read through a gateway": "Модули, прочитанные через шлюз",
  "The gateway was told to pass the requests on to one module at a time, after one confirmation, and told to stop after each. Nothing was written to any module.":
    "Шлюз получал команду передавать запросы по одному модулю, после одного подтверждения, и команду прекратить после каждого. Ни в один модуль ничего не записано.",
  "Through": "Через",
  "Part number": "Номер детали",
  "no fault codes": "кодов нет",
  // The line cut into the foot of the plate (2026-09-13)
  "© 2026 Oleg-mk · AGPL-3.0 · written with Claude (Anthropic)":
    "© 2026 Oleg-mk · AGPL-3.0 · написано с Claude (Anthropic)",
  "macOS and Windows, native on Apple silicon, Intel and x86 — connect it and read; the adapter needs no driver of its own.":
    "macOS и Windows, нативно на Apple silicon, Intel и x86 — подключите и читайте; адаптеру не нужен собственный драйвер.",
  "Independent software. Jaguar, Land Rover, Range Rover and SDD are trademarks of Jaguar Land Rover Limited; this application is not affiliated with or endorsed by it.":
    "Независимое программное обеспечение. Jaguar, Land Rover, Range Rover и SDD — торговые марки Jaguar Land Rover Limited; это приложение с ней не связано и ею не одобрено.",
  // The language of SDD's own text (ADR-0034)
  "Text language": "Язык текста",
  "English": "Английский",
  "Russian": "Русский",
  "SDD's own text, in English or Russian; there is no Ukrainian version.":
    "Текст SDD как есть, на английском или русском; украинской версии нет.",
  "This library carries no Russian text for it.":
    "В этой библиотеке нет русского текста для этого.",
  // Header and session
  "Simulator UI preview": "Предпросмотр интерфейса (симулятор)",
  "Development preview only — no Mongoose or vehicle communication.":
    "Только предпросмотр для разработки — без Mongoose и без связи с автомобилем.",
  "Adapter ready": "Адаптер готов",
  "Board unverified": "Плата не проверена",
  "Adapter found": "Адаптер найден",
  "Adapter error": "Ошибка адаптера",
  "No adapter": "Адаптера нет",
  Library: "Библиотека",
  "Library: failed": "Библиотека: ошибка",
  "Library: built-in": "Библиотека: встроенная",
  "Saving…": "Сохранение…",
  "Save session report": "Сохранить отчёт сеанса",
  "New session": "Новый сеанс",
  "Start a new session?": "Начать новый сеанс?",
  "The report, the survey and the reads of this session are dropped unless saved. The adapter stays connected and the library stays loaded.":
    "Отчёт, обзор и чтения этого сеанса будут потеряны, если их не сохранить. Адаптер остаётся подключённым, библиотека загруженной.",
  "Start": "Начать",
  "Cancel": "Отмена",
  Language: "Язык",
  done: "выполнено",
  next: "следующий",
  "to do": "впереди",
  "One session, one report": "Один сеанс — один отчёт",
  "Preparation": "Подготовка",
  "Module network": "Сеть модулей",
  "Listening and standard OBD-II": "Прослушивание и стандартное OBD-II",
  "Session report": "Отчёт сеанса",
  "Step {list}": "Шаг {list}",
  "Steps {list}": "Шаги {list}",
  "Go to step {index}": "Перейти к шагу {index}",
  "One file with the survey, every capture and every read of this session. Send it, with a few lines about the car and the adapter, through the channel you received the build from.":
    "Один файл с обзором, всеми захватами и чтениями этого сеанса. Отправьте его с несколькими строками об авто и адаптере тем каналом, которым получили сборку.",
  Session: "Сеанс",
  "Everything recorded. Save the report and send it with the tester programme.":
    "Всё записано. Сохраните отчёт и отправьте его по программе тестирования.",
  Done: "Выполнено",
  Next: "Далее",
  "To do": "Впереди",
  optional: "необязательно",
  "And also: {kinds}.": "И ещё: {kinds}.",
  "Recorded in this session: {captures} capture(s), {reads} module read(s), {calibrations} calibration read(s), {standard} standard OBD-II read(s), {live} live read run(s).":
    "Записано в этом сеансе: захватов — {captures}, чтений модулей — {reads}, чтений калибровки — {calibrations}, стандартных чтений OBD-II — {standard}, живых чтений — {live}.",
  "Connect the adapter": "Подключить адаптер",
  "Detect the MongoosePro JLR and verify board communication.":
    "Найти MongoosePro JLR и проверить связь с платой.",
  "Load the data library": "Загрузить библиотеку данных",
  "The library that was sent to you, as it came.":
    "Библиотека, которую вам прислали, такой, как пришла.",
  "Choose the vehicle": "Выбрать автомобиль",
  "Programme and model years from the library; engine if known.":
    "Программа и модельные годы из библиотеки; двигатель, если известен.",
  "Survey the modules": "Осмотреть модули",
  "Nothing is transmitted; every module is listed with its reach.":
    "Ничего не передаётся; каждый модуль показан с его достижимостью.",
  "Listen to a bus": "Прослушать шину",
  "Optional, zero-risk first contact: the adapter only listens.":
    "Необязательный первый контакт без риска: адаптер только слушает.",
  "Read a module": "Прочитать модуль",
  "Fault codes or one identifier from a reachable module.":
    "Коды неисправностей или один идентификатор из достижимого модуля.",
  "Save the session report": "Сохранить отчёт сеанса",
  "One file with everything recorded, for the tester programme.":
    "Один файл со всем записанным — для программы тестирования.",
  "Run a service operation": "Выполнить сервисную операцию",
  "Pick the module and read its codes: the clear and its self tests appear under them.":
    "Выберите модуль и прочитайте его коды: стирание и самотесты появятся под ними.",
  "Saved by itself after every operation; press to save a copy where you choose.":
    "Сохраняется само после каждой операции; нажмите, чтобы сохранить копию, где выберете.",
  "Saved by itself after every operation: {path}":
    "Сохраняется само после каждой операции: {path}",
  "Adapter connected and board communication verified.":
    "Адаптер подключён, связь с платой проверена.",
  "Adapter detected.": "Адаптер обнаружен.",
  "Adapter not detected.": "Адаптер не обнаружен.",
  "Live vehicle status: not yet externally validated.":
    "Состояние на живом автомобиле: ещё не подтверждено извне.",

  // Vehicle card
  Vehicle: "Автомобиль",
  "Not chosen yet": "Ещё не выбран",
  "Model years": "Модельные годы",
  Engine: "Двигатель",
  "not stated": "не указан",
  VIN: "VIN",
  "17 characters from the plate or the registration": "17 символов с таблички или из техпаспорта",
  "Decoding…": "Распознавание…",
  "Decode VIN": "Распознать VIN",
  "Or choose the car from what the loaded data describes. A decoded VIN pre-selects it; confirm the engine.":
    "Или выберите автомобиль из того, что описывают загруженные данные. Распознанный VIN выбирает его заранее; подтвердите двигатель.",
  "Until a library is loaded, describe the vehicle as SDD names it.":
    "Пока библиотека не загружена, опишите автомобиль так, как его называет SDD.",
  Programme: "Программа",
  "Choose a programme": "Выберите программу",
  Choose: "Выберите",
  "Not stated": "Не указан",
  "Model year": "Модельный год",
  "SDD breakpoint marker": "Маркер SDD (breakpoint)",
  "as SDD names it": "как его называет SDD",
  "Working…": "Выполняется…",
  "Survey modules": "Осмотреть модули",
  "Survey summary": "Итог осмотра",
  "modules known": "модулей известно",
  // The one line under the map, and the list of what the check found (2026-09-18).
  "{known} modules known: {reachable} reachable over the adapter, {behind} behind a gateway, {unreachable} not reachable.":
    "Известно блоков: {known}. Через адаптер достижимы {reachable}, за шлюзом {behind}, недостижимы {unreachable}.",
  "{known} modules known: {reachable} reachable over the adapter, {unreachable} not reachable.":
    "Известно блоков: {known}. Через адаптер достижимы {reachable}, недостижимы {unreachable}.",
  "{known} modules known: {reachable} reachable over the adapter, {hypothesis} on an unverified route, {unreachable} not reachable.":
    "Известно блоков: {known}. Через адаптер достижимы {reachable}, на непроверенном маршруте {hypothesis}, недостижимы {unreachable}.",
  "{known} modules known: {reachable} reachable over the adapter, {hypothesis} on an unverified route, {behind} behind a gateway, {unreachable} not reachable.":
    "Известно блоков: {known}. Через адаптер достижимы {reachable}, на непроверенном маршруте {hypothesis}, за шлюзом {behind}, недостижимы {unreachable}.",
  "No modules are known for this vehicle in the loaded data. Check the programme name and the SDD breakpoint marker, and that a library is loaded.":
    "В загруженных данных для этого автомобиля не известно ни одного блока. Проверьте название программы, маркер SDD и то, загружена ли библиотека.",
  "What the car answered": "ЧТО ОТВЕТИЛ АВТОМОБИЛЬ",
  "No fault codes": "Кодов неисправностей нет",
  "No module gave its fault codes": "Ни один блок не дал своих кодов",
  "No fault codes among the modules that gave them": "Среди блоков, которые дали коды, неисправностей нет",
  "{read} module(s) asked, {clean} answered with nothing, {refused} refused, {failed} did not answer.":
    "Опрошено блоков: {read}. Без кодов ответили {clean}, отказали {refused}, не ответили {failed}.",
  "{codes} fault code(s) in {modules} module(s)": "Кодов неисправностей: {codes}, в блоках: {modules}",
  "{read} module(s) asked, {clean} answered with nothing, {failed} did not answer.":
    "Опрошено блоков: {read}. Без кодов ответили {clean}, не ответили {failed}.",
  "Hide the codes": "Скрыть коды",
  "Show the codes": "Показать коды",
  "{count} code(s)": "кодов: {count}",
  "Put the passports away": "Скрыть паспорта",
  "Put the readings away": "Скрыть показания",
  // The session's precondition (ADR-0030, 2026-09-19).
  "The battery reads {volts} V, in SDD's low band, under {limit} V ({source}, {age}). Connect an external power supply before reading modules.":
    "Аккумулятор показывает {volts} В, это низкая полоса по SDD, ниже {limit} В ({source}, {age}). Подключите внешнее питание, прежде чем читать модули.",
  "from the battery monitor": "с монитора аккумулятора",
  "from {year}": "с {year}",
  "from the OBD read": "из стандартного чтения OBD",
  "from the live read": "из живого чтения",
  "from the live read of {module}": "из живого чтения {module}",
  "read at an unknown time": "время чтения неизвестно",
  "Show the readings": "Показать показания",
  "Put the configuration away": "Скрыть конфигурацию",
  "Show the configuration": "Показать конфигурацию",
  "Show the readings of {modules} module(s)": "Показать показания ({modules})",
  "Show the passports of {modules} module(s)": "Показать паспорта ({modules})",
  reachable: "достижимых",
  "on unverified routes": "на непроверенных маршрутах",
  "not reachable": "недостижимых",

  // Network map
  "Every module the data knows": "Каждый модуль, известный данным",
  "Vehicle network": "Сеть автомобиля",
  "Also try unverified routes": "Также пробовать непроверенные маршруты",
  "Stop after this module ({done}/{total})": "Остановить после этого модуля ({done}/{total})",
  "Check all modules ({count})": "Проверить все модули ({count})",
  "Describe the vehicle and survey it: every module the loaded data associates with it appears here on its bus, with what the adapter can do about it. Nothing is transmitted by the survey.":
    "Опишите автомобиль и осмотрите его: каждый модуль, который загруженные данные связывают с ним, появится здесь на своей шине вместе с тем, что адаптер может с ним сделать. Осмотр ничего не передаёт.",
  " Connect and verify the adapter to read modules; the check sends one read-only fault-code request per module.":
    " Подключите и проверьте адаптер, чтобы читать модули; проверка отправляет каждому модулю один запрос кодов неисправностей (только чтение).",
  " The check sends one read-only fault-code request per module and marks what answered.":
    " Проверка отправляет каждому модулю один запрос кодов неисправностей (только чтение) и отмечает, кто ответил.",
  "{lane} modules": "Модули шины {lane}",
  Legend: "Легенда",
  "documented route; can be read": "задокументированный маршрут; можно читать",
  "route is a hypothesis; an answer confirms it": "маршрут — гипотеза; ответ её подтверждает",
  "not reachable from the adapter; the reason is shown": "недостижим с адаптера; причина показана",
  "answered a read-only request": "ответил на запрос чтения",
  "no answer within the timeout": "нет ответа за время ожидания",
  "optional on this car and silent: likely not fitted":
    "опциональный на этом авто и молчит: вероятно, не установлен",
  "Optional, not fitted?": "Опциональный, не установлен?",
  "Not fitted": "Не установлен",
  "Fitted, no answer": "Установлен, не отвечает",
  "No answer, as the car's configuration says: {because}.":
    "Нет ответа, как и говорит конфигурация авто: {because}.",
  "No answer, though the car's configuration says this module is fitted: {because}.":
    "Нет ответа, хотя конфигурация авто говорит, что этот модуль установлен: {because}.",
  "The car's configuration says it is not fitted ({because}): the configuration may not match the car.":
    "Конфигурация авто говорит, что он не установлен ({because}): конфигурация может не соответствовать авто.",
  "silent, and the car's configuration says it is not fitted":
    "молчит, и конфигурация авто говорит, что он не установлен",
  "silent, though the car's configuration says it is fitted":
    "молчит, хотя конфигурация авто говорит, что он установлен",
  "{count} of the silent are optional on this car: SDD shows them as not fitted, not as faults.":
    "Из молчащих {count} — опциональные на этом авто: SDD показывает их как не установленные, а не как неисправные.",
  "No answer. SDD lists this module as optional on this car, and shows it silent as not fitted rather than as a fault.":
    "Нет ответа. SDD отмечает этот модуль как опциональный на этом авто и показывает его молчание как «не установлен», а не как неисправность.",
  "negative response or failed read": "отрицательный ответ или неудачное чтение",
  "No bus": "Без шины",
  "bus not recorded in the data": "шина не записана в данных",
  "unverified: {route}": "не проверено: {route}",
  "not bound: {reason}": "не привязано: {reason}",
  "not bound to the adapter": "не привязано к адаптеру",
  "no adapter route": "маршрута адаптера нет",
  "pins {pins}": "контакты {pins}",

  // Node states
  "Reading…": "Чтение…",
  "A read-only request is in flight.": "Запрос чтения отправлен, ждём ответ.",
  Declined: "Отклонено",
  "The module answered with a negative response: {response}.":
    "Модуль ответил отрицательным ответом: {response}.",
  "1 fault code": "1 код неисправности",
  "{count} fault codes": "Кодов неисправностей: {count}",
  Answered: "Ответил",
  "Answered from {who} with {count} fault code(s).":
    "Ответ от {who}: кодов неисправностей — {count}.",
  "Answered from {who}; no fault codes.":
    "Ответ от {who}; кодов неисправностей нет.",
  "Answered from {who}.": "Ответ от {who}.",
  "the module": "модуля",
  "No answer": "Нет ответа",
  "No answer on the hypothesised route. Silence does not confirm it; the report records the attempt.":
    "Нет ответа на гипотетическом маршруте. Молчание его не подтверждает; попытка записана в отчёт.",
  "No answer within the timeout. The module may be absent, asleep, or on another bus.":
    "Нет ответа за время ожидания. Модуля может не быть, он может спать или быть на другой шине.",
  Failed: "Ошибка",
  "The read failed before an answer.": "Чтение не удалось до получения ответа.",
  Reachable: "Достижим",
  "Documented route: {route}.": "Задокументированный маршрут: {route}.",
  "Unverified route": "Непроверенный маршрут",
  "Route is a hypothesis: {route}. A read-only answer confirms it; silence refutes it.":
    "Маршрут — гипотеза: {route}. Ответ на запрос чтения подтверждает его; молчание опровергает.",
  "Not on this vehicle": "Не на этом автомобиле",
  "Car not fully described": "Автомобиль описан не полностью",
  "This module's data depends on something not yet chosen in the car's description: the model years, the engine or its variant.":
    "Данные об этом модуле зависят от того, что в описании автомобиля ещё не выбрано: модельных лет, двигателя или его варианта.",
  "The data does not associate this module with the described vehicle.":
    "Данные не связывают этот модуль с описанным автомобилем.",
  "Not reachable": "Недостижим",
  "The data does not place this module on an adapter route.":
    "Данные не ставят этот модуль на маршрут адаптера.",

  // Module details
  Module: "Модуль",
  "Choose a module": "Выберите модуль",
  "Pick a module on the network map to see how it is reached, what it can be asked, and to read its fault codes or one identifier. Every request is read-only.":
    "Выберите модуль на карте сети, чтобы увидеть, как до него добраться, о чём его можно спросить, и прочитать его коды неисправностей или один идентификатор. Каждый запрос — только чтение.",
  Read: "Прочитать",
  Bus: "Шина",
  "not recorded": "не записано",
  "Adapter route": "Маршрут адаптера",
  Addresses: "Адреса",
  Protocol: "Протокол",
  "Readable identifiers": "Читаемых идентификаторов",
  Operation: "Операция",
  "Fault codes": "Коды неисправностей",
  // What the read brings back, said before the list is opened (2026-09-18).
  "One value the module holds": "Одно значение, которое хранит модуль",
  "Which value": "Какое значение",
  "Choose a value": "Выберите значение",
  "What the module says it is": "Что модуль говорит о себе",
  Identifier: "Идентификатор",
  "Choose an identifier": "Выберите идентификатор",
  "Save read report": "Сохранить отчёт чтения",
  "This module's route is an unverified hypothesis. The request is read-only; an answer confirms the route, silence refutes it. Either way, save the report.":
    "Маршрут этого модуля — непроверенная гипотеза. Запрос только читает; ответ подтверждает маршрут, молчание опровергает. В любом случае сохраните отчёт.",
  "Connect and verify MongoosePro JLR to enable reads.":
    "Подключите и проверьте MongoosePro JLR, чтобы чтение стало доступным.",
  "Technical details": "Технические подробности",
  Parameter: "Параметр",
  Value: "Значение",
  Note: "Примечание",
  "Fault code": "Код неисправности",
  "Present now": "Есть сейчас",
  Confirmed: "Подтверждённый",
  Pending: "Ожидаемый",
  Historic: "Исторический",
  "Status unknown": "Статус неизвестен",
  "warning lamp on": "горит контрольная лампа",
  Description: "Описание",
  "Failure type": "Тип отказа",
  Status: "Состояние",
  "No wording in the loaded data": "В загруженных данных нет описания",
  "generic wording": "общее описание",
  "No fault codes reported.": "Кодов неисправностей не сообщено.",
  "Exchange as it happened": "Обмен так, как он прошёл",
  Request: "Запрос",
  Answer: "Ответ",
  "after {count} response-pending": "после {count} ответов «ожидайте»",
  Data: "Данные",

  // Tools: adapter
  Adapter: "Адаптер",
  "Adapter not detected": "Адаптер не обнаружен",
  "On Windows's serial driver, {port}": "На последовательном драйвере Windows, {port}",
  "On SDD's own driver (Drew Technologies)": "На собственном драйвере SDD (Drew Technologies)",
  "SDD's driver": "драйвер SDD",
  Driver: "Драйвер",
  "Connect the adapter first, in Preparation above: these buttons read the car through it.":
    "Сначала подключите адаптер в «Подготовке» выше: эти кнопки читают автомобиль через него.",
  "Nothing has been read yet. The report fills as you read, and these buttons wake up with the first result.":
    "Пока ничего не прочитано. Отчёт наполняется чтениями, и эти кнопки оживают с первым результатом.",
  "Connect MongoosePro JLR by USB.": "Подключите MongoosePro JLR по USB.",
  "A device of the same maker is on {port}: USB {vid}:{pid}. That is not the MongoosePro JLR this application speaks to.":
    "Устройство того же производителя на {port}: USB {vid}:{pid}. Это не MongoosePro JLR, с которым работает приложение.",
  "Detect adapter": "Найти адаптер",
  Disconnect: "Отключить",
  Connected: "Подключено",
  Serial: "Серийный номер",
  "Not provided by OS": "ОС не сообщает",
  Port: "Порт",
  Transport: "Транспорт",
  "Driver / backend": "Драйвер / бэкенд",
  "Driver not reported": "Драйвер не сообщён",
  "Board communication": "Связь с платой",
  Verified: "Проверено",
  "Board-info response": "Ответ board-info",
  "Check the USB connection and try again.": "Проверьте USB-соединение и попробуйте снова.",
  "Try the bench again; it needs no adapter.": "Попробуйте стенд ещё раз; адаптер для него не нужен.",
  "The adapter state could not be updated.": "Не удалось обновить состояние адаптера.",
  "{name} detected": "Обнаружен {name}",
  Connecting: "Подключение",
  "Choose adapter": "Выберите адаптер",
  "Select a COM port": "Выберите COM-порт",
  "Connecting…": "Подключение…",
  // What is being connected, while it is being connected (2026-09-18).
  "Connecting the bench…": "Подключение стенда…",
  "Connecting the adapter…": "Подключение адаптера…",
  "The virtual vehicle is being built from the library for the vehicle this session describes. Nothing is sent anywhere.":
    "Виртуальный автомобиль собирается из библиотеки для того автомобиля, который описала эта сессия. Никуда ничего не отправляется.",
  "Opening the port and asking the board what it is.":
    "Открываем порт и спрашиваем плату, что она такое.",
  Connect: "Подключить",
  "Detect again": "Искать снова",
  "Engine variant": "Вариант двигателя",
  // The bench (ADR-0020)
  "Connect the bench (virtual vehicle)": "Подключить стенд (виртуальный автомобиль)",
  "The modules are being surveyed. The bench answers for what that survey finds, so it waits for it to end.":
    "Идёт осмотр модулей. Стенд отвечает за то, что найдёт этот осмотр, поэтому ждёт его конца.",
  "The modules are being surveyed; the bench is built from what that finds":
    "Идёт осмотр модулей; стенд собирается из того, что он найдёт",
  "Wait for the survey to end, then connect the bench again.":
    "Дождитесь конца осмотра и подключите стенд снова.",
  "The names are SDD's own, and SDD writes them in English only; the data carries no other language for them.":
    "Названия — собственные SDD, и SDD пишет их только по-английски; другого языка для них в данных нет.",
  "No adapter and no car needed: a virtual vehicle built from the library answers instead. Every value is synthetic.":
    "Без адаптера и без автомобиля: вместо них отвечает виртуальный автомобиль, собранный из библиотеки. Все значения синтетические.",
  "Virtual vehicle (bench)": "Виртуальный автомобиль (стенд)",
  Bench: "Стенд",
  "Scenario {scenario}": "Сценарий {scenario}",
  " — not your car · scenario {scenario}": " — не ваш автомобиль · сценарий {scenario}",
  Scenario: "Сценарий",
  "a vehicle in good order, no fault codes": "исправный автомобиль, ни одного кода",
  "The scenario decides the fault codes: 0 is a vehicle in good order with none at all, and any other number draws codes the library describes for each module — the same number always draws the same ones.":
    "Сценарий задаёт коды ошибок: 0 — исправный автомобиль без единого кода, любое другое число берёт для каждого модуля коды, которые описывает библиотека — и одно число всегда даёт те же самые.",
  "Every answer comes from the library, not from a car. Nothing from this session is written to disk.":
    "Каждый ответ приходит из библиотеки, а не из автомобиля. Ничего из этого сеанса не записывается на диск.",
  "Show the report on screen": "Показать отчёт на экране",
  "Hide the report": "Скрыть отчёт",
  "Bench session: the report is shown on screen only and never saved. Bench data is illustrative, never evidence.":
    "Сеанс на стенде: отчёт только показывается на экране и никогда не сохраняется. Данные стенда иллюстративные, а не доказательные.",
  "Session report (bench, not saved)": "Отчёт сеанса (стенд, не сохранён)",
  "Bench: nothing is saved.": "Стенд: ничего не сохраняется.",
  "Bench: virtual vehicle from the library; every value is synthetic.":
    "Стенд: виртуальный автомобиль из библиотеки; все значения синтетические.",
  "Start a new session before switching between the bench and an adapter":
    "Прежде чем переключаться между стендом и адаптером, начните новый сеанс",
  "A session is either on the bench or on a car, never both. The report, the survey and the reads of this session are dropped unless saved.":
    "Сеанс либо на стенде, либо на автомобиле — никогда вместе. Отчёт, обзор и чтения этого сеанса будут потеряны, если их не сохранить.",
  "Review the report on screen": "Просмотреть отчёт на экране",
  "Bench: the report is shown on screen, never saved.": "Стенд: отчёт показывается на экране и не сохраняется.",
  Synthetic: "Синтетические данные",

  // Tools: library
  Loaded: "Загружено",
  "Partially loaded": "Загружено частично",
  "Built-in data only": "Только встроенные данные",
  "Diagnostic data": "Диагностические данные",
  "Data library": "Библиотека данных",
  "What ProwlOne knows of each car is in your library. Choose the archive as it was sent to you, without unpacking it, and leave it where it is: it is read from there at every start.":
    "Всё, что ProwlOne знает об автомобилях, есть в вашей библиотеке. Выберите архив таким, как вам его прислали, не распаковывая, и оставьте его на месте: приложение читает его оттуда при каждом запуске.",
  "Library: the archive or its folder": "Библиотека: архив или его папка",
  "Issued to {name} on {date}, copy {code}, valid until {until} ({days} days left). This copy is personal; every report carries it.":
    "Выдано для {name} {date}, копия {code}, действительна до {until} (осталось дней: {days}). Эта копия личная; каждый отчёт её несёт.",
  "This copy expires in {days} days; ask for a new one before then.":
    "Срок этой копии истекает через {days} дн.; попросите новую заранее.",
  "This copy, issued to {name} until {until}, has expired. The library was not loaded; ask for a new copy.":
    "Срок этой копии, выданной для {name} до {until}, истёк. Библиотека не загружена; попросите новую копию.",
  "This library carries no issue stamp. The application loads only a copy issued to a named person; ask for one.":
    "У этой библиотеки нет штампа выдачи. Приложение загружает только копию, выданную на имя; попросите её.",
  "The stamp of this copy is not signed. The library was not loaded; ask for a new copy.":
    "Штамп этой копии не подписан. Библиотека не загружена; попросите новую копию.",
  "The stamp's signature is not the owner's. The library was not loaded; ask for a new copy.":
    "Подпись штампа не принадлежит владельцу. Библиотека не загружена; попросите новую копию.",
  "The data does not match its stamp: issued to {name}, copy {code}. The library was not loaded; ask for a new copy.":
    "Данные не совпадают со штампом: выдано для {name}, копия {code}. Библиотека не загружена; попросите новую копию.",
  "The stamp file is missing; the data carries copy {code}. The library was not loaded; ask for a new copy.":
    "Файла штампа нет; данные несут копию {code}. Библиотека не загружена; попросите новую копию.",
  "Behind the gateway {module}: SDD addresses this sub-network with a 29-bit layout whose composition is not in the data. It waits for a capture or a document that names it.":
    "За шлюзом {module}: SDD адресует эту подсеть 29-битной схемой, состав которой в данных не описан. Она ждёт записи с шины или документа, который её назовёт.",
  "Behind the gateway {module}, by each module's own address; no adapter route is recorded for this car.":
    "За шлюзом {module}, по собственному адресу каждого модуля; для этого автомобиля маршрут адаптера не записан.",
  "Behind the gateway {module} ({method}).":
    "За шлюзом {module} ({method}).",
  "SDD reaches this sub-network through {module} by network address on a 29-bit layout whose composition is not in the data; these modules wait for a capture or a document that names it.":
    "SDD достигает этой подсети через {module} по сетевому адресу в 29-битной схеме, состав которой в данных не описан; эти модули ждут записи с шины или документа, который её назовёт.",
  "Connection": "Подключение",
  "ProwlOne library": "Библиотека ProwlOne",
  "No library is open yet. Without one, ProwlOne can connect the cable and listen to a bus, but knows nothing of your car.":
    "Библиотека ещё не открыта. Без неё ProwlOne подключит кабель и послушает шину, но о вашем автомобиле ничего не знает.",
  "There is no library here: it may have been moved or deleted. Choose it again.":
    "Библиотеки здесь нет: возможно, её перенесли или удалили. Выберите её ещё раз.",
  "There is no ProwlOne library in this folder.":
    "В этой папке нет библиотеки ProwlOne.",
  "There is no ProwlOne library in this archive.":
    "В этом архиве нет библиотеки ProwlOne.",
  "This file is not a ProwlOne library, nor an archive with one.":
    "Этот файл не является ни библиотекой ProwlOne, ни архивом с ней.",
  "This archive is damaged or was not downloaded to the end. Download it again.":
    "Этот архив повреждён или загрузился не до конца. Загрузите его ещё раз.",
  "This archive holds an older copy of the library. Choose the newest one, or ask for it.":
    "В этом архиве более старая копия библиотеки. Выберите самую новую или попросите её.",
  "There is more than one library in this archive.":
    "В этом архиве больше одной библиотеки.",
  "This archive is under a password. Ask for one without it.":
    "Этот архив под паролем. Попросите архив без него.",
  "Choose library…": "Выбрать библиотеку…",
  "Reading the library…": "Читаю библиотеку…",
  "Reading the modules…": "Читаю модули…",
  "the run so far": "прогон до сих пор",
  "the run, every marked parameter over time": "прогон: каждый отмеченный параметр во времени",
  "A cell of the table colours itself only against limits you set; SDD records no normal range, so none is drawn for you.":
    "Ячейка таблицы окрашивается только по пределам, которые задали вы; нормы SDD не хранит, поэтому за вас их никто не рисует.",
  "Mark a row to see it in the table above or on the chart.":
    "Отметьте строку, чтобы увидеть её в таблице выше или на графике.",
  Show: "Показать",
  Table: "Таблица",
  Chart: "График",
  "over the run {low} … {high}": "за прогон {low} … {high}",
  "Mark all for the chart": "Все на график",
  "Show all": "Показать все",
  "Only informative": "Только актуальные",
  "{count} rows at zero hidden": "скрыто нулевых: {count}",
  "Clear marks": "Сбросить отметки",
  // The service mode and the clear of the codes (ADR-0036, 2026-09-18)
  "Service mode": "Сервисный режим",
  "Turn the service mode on": "Включить сервисный режим",
  "Service mode lets this application change what a module holds: clear its fault codes, run its routines, drive its outputs, change its adaptations.":
    "Сервисный режим позволяет приложению менять то, что хранит модуль: стирать коды неисправностей, запускать рутины, управлять выходами, менять адаптации.",
  "Each operation will ask you again, one at a time, and is written into the session report with what it changed. This application undoes nothing by itself.":
    "Каждая операция переспросит отдельно, по одной, и будет записана в отчёт сессии вместе с тем, что изменила. Приложение ничего не откатывает само.",
  "The car stands still, the ignition is on and the engine is off unless a procedure says otherwise.":
    "Автомобиль стоит, зажигание включено, двигатель выключен, если процедура не говорит иначе.",
  "What follows is your decision for the car in front of you.": "Дальше это ваше решение для автомобиля перед вами.",
  "Clear the fault codes": "Стереть коды неисправностей",
  "Clearing…": "Стираю…",
  "Clear the fault codes of {module}": "Стереть коды неисправностей {module}",
  "Clear the codes of {module}": "Стереть коды {module}",
  "Run the test": "Запустить тест",
  "SERVICE_ROUTINE · takes {seconds} s": "SERVICE_ROUTINE · длится {seconds} с",
  "It takes {time} s. Once it is over the codes are read again: what is new there is what the test found.": "Длится {time} с. После него коды читаются ещё раз: новое среди них и есть то, что нашёл тест.",
  "A module can test itself: it checks its own circuits and writes what it finds into its fault codes. The service mode starts the test; this list says which tests SDD has for the module.": "Модуль умеет проверить себя сам: он обходит свои цепи и записывает найденное в свои коды неисправностей. Тест запускается в сервисном режиме; здесь перечислены тесты, которые SDD имеет для этого модуля.",
  "What SDD lists for this module: values it takes, outputs it can be told to drive, routines it runs itself. From here the service mode runs the resets that carry a key, as SDD runs them, and nothing else in the list.": "Что SDD перечисляет для этого модуля: значения, которые он принимает, выходы, которыми можно управлять, процедуры, которые он выполняет сам. Отсюда сервисный режим запускает только сбросы, возле которых есть клавиша, и так же, как SDD; остального в списке не трогает.",
  "SDD opens the module's security before it runs this. ProwlOne opens no module's security, so it is not run from here.": "Перед этим SDD открывает защиту модуля. ProwlOne защиту не открывает, поэтому отсюда это не запускается.",
  "SDD names this and does not say how to run it, so it is not run from here.": "SDD это называет, но не говорит, как запускать, поэтому отсюда это не запускается.",
  "SDD runs this in more than one way, and the loaded data does not say which one applies.": "SDD запускает это несколькими способами, и загруженные данные не говорят, какой именно здесь нужен.",
  "How SDD runs this depends on the engine. Choose the engine, and its variant where the list has one, in the vehicle description.": "Способ запуска зависит от двигателя. Выберите в описании авто двигатель, а где список его предлагает, и вариант двигателя.",
  "Your copy of the library is older and does not hold SDD's data for this. Ask for a new copy.": "Ваша копия библиотеки старше: в ней ещё нет данных SDD для этого. Попросите новую копию.",
  "SDD's own menu does not offer this, so it is not run from here.": "В собственном меню SDD этого нет, поэтому отсюда оно не запускается.",
  "SDD runs this only as one step of a larger procedure, so it is not run on its own from here.": "SDD выполняет это только как один шаг более крупной процедуры, поэтому отдельно отсюда оно не запускается.",
  "When it is needed": "Когда это нужно",
  "Before the reset": "Перед сбросом",
  "After the reset": "После сброса",
  "What to do now": "Что сделать теперь",
  "After the engine oil has been changed.": "После замены масла двигателя.",
  "After the gearbox oil has been changed, or when the gearbox was replaced and its control module kept.": "После замены масла в коробке передач или когда коробка заменена, а её модуль управления оставлен.",
  "Only when the particulate filter has been replaced: reset without a new one, the old filter can overfill and be damaged.": "Только после замены сажевого фильтра: если сбросить без нового, старый фильтр может переполниться и повредиться.",
  "When the particulate filter's differential pressure sensor has been replaced.": "После замены датчика перепада давления сажевого фильтра.",
  "When the air mass meter or another part of the fuel injection has been replaced.": "После замены расходомера воздуха или другой детали впрыска топлива.",
  "After the water has been drained from the fuel system by hand.": "После того, как вода слита из топливной системы вручную.",
  "After the short circuit this module's code points to has been found and repaired: while one remains, the routine does not complete.": "После того, как короткое замыкание, на которое указывает код этого модуля, найдено и устранено: пока замыкание есть, процедура не завершится.",
  "When the warning lamp of the adaptive headlamps is lit.": "Когда горит лампа неисправности адаптивных фар.",
  "Only when all the brake discs have been replaced.": "Только после замены всех тормозных дисков.",
  "Only when a new vehicle battery has been fitted.": "Только после установки нового аккумулятора.",
  "When the refrigerant circuit of the air conditioning has been opened.": "После того, как холодильный контур кондиционера был разгерметизирован.",
  "When the air conditioning unit has been replaced or the system recharged, and every other fault has been repaired.": "После замены узла кондиционера или заправки системы, когда все остальные неисправности устранены.",
  "When the high-pressure fuel pump has been replaced, and every other fault has been repaired.": "После замены топливного насоса высокого давления, когда все остальные неисправности устранены.",
  "Switch the ignition on, the engine not running.": "Включите зажигание, двигатель не заводите.",
  "Switch the ignition on again.": "Снова включите зажигание.",
  "Switch the ignition off.": "Выключите зажигание.",
  "The gear selector in Park.": "Селектор коробки в положении P.",
  "Leave the gear selector in Park.": "Селектор коробки оставьте в положении P.",
  "Wait 10 seconds.": "Подождите 10 секунд.",
  "Switch the ignition on again and clear the fault codes of this module.": "Снова включите зажигание и сотрите коды неисправностей этого модуля.",
  "Clear the fault codes of this module.": "Сотрите коды неисправностей этого модуля.",
  "Switch the ignition on again and read the fault codes of this module: one that has come back is present.": "Снова включите зажигание и прочитайте коды этого модуля: вернувшийся код присутствует.",
  "Read the fault codes of this module: one that has come back is present.": "Прочитайте коды этого модуля: вернувшийся код присутствует.",
  "Whether SDD offers this depends on the car's configuration. Read the configuration first.": "Предлагает ли это SDD, зависит от конфигурации авто. Сначала прочитайте конфигурацию.",
  "The test passed.": "Тест пройден.",
  "The module says the test failed.": "Модуль говорит, что тест не пройден.",
  "The module broke the test off.": "Модуль прервал тест.",
  "The test has run.": "Тест выполнен.",
  "The module confirms it: done.": "Модуль подтвердил: выполнено.",
  "The module says it did not work.": "Модуль говорит, что не удалось.",
  "The module broke it off.": "Модуль прервал процедуру.",
  "Done: the module accepted it.": "Выполнено: модуль принял команду.",
  "Asked for its result, the module gave none: {refusal}": "На запрос результата модуль его не дал: {refusal}",
  "The module was silent while it ran: {count} time(s).": "Пока длилось, модуль молчал: раз {count}.",
  "test passed": "тест пройден",
  "test failed": "тест не пройден",
  "broken off by the module": "прервано модулем",
  "Each run was confirmed by the person and is a service routine, run as SDD runs it; the bytes are the module's own answer. Found: the codes the module held once the run had ended and not before it.": "Каждый запуск подтвердил человек; это сервисная процедура, выполненная так, как её выполняет SDD; байты — собственный ответ модуля. Найдено: коды, которые модуль имел после завершения и не имел до него.",
  "Run the routine": "Запустить процедуру",
  "SDD also calls this number “{names}”, so it cannot be run.": "SDD называет этот номер ещё и «{names}», поэтому запустить его нельзя.",
  "Run {name} on {module}": "Запустить {name} на {module}",
  "The module forgets what it has learned and learns it again as the car is driven; until then it may behave differently.": "Модуль забудет выученное и выучит заново во время езды; до тех пор он может вести себя иначе.",
  "The counter starts again, as after the service it counts.": "Счётчик начнёт сначала, как после обслуживания, которое он считает.",
  "The record is erased and cannot be read back.": "Запись будет стёрта, прочитать её снова не удастся.",
  "Waiting for the module's answer…": "Жду ответа модуля…",
  "The module refused the routine: {refusal}": "Модуль отказал в процедуре: {refusal}",
  "The routine was not run.": "Процедура не выполнена.",
  "Codes after the routine that were not there before: {count}": "Кодов после процедуры, которых не было раньше: {count}",
  "No new code after the routine; the module holds {count} code(s).": "Новых кодов после процедуры нет; модуль держит кодов: {count}.",
  "Found": "Найдено",
  "What the test found: {count} code(s)": "Что нашёл тест: кодов {count}",
  "The test logged no new code; the module holds {count} code(s).": "Тест не записал новых кодов; модуль держит кодов: {count}.",
  "Run the self test on {module}": "Запустить самотест на {module}",
  "Run the test {name} on {module}": "Запустить тест {name} на {module}",
  "Operation: run the routine {routine} · class SERVICE_ROUTINE": "Операция: запуск процедуры {routine} · класс SERVICE_ROUTINE",
  "Running: {elapsed} s of {time} s": "Выполняется: {elapsed} с из {time} с",
  "Stop the test": "Остановить тест",
  "The module answered: {result}": "Модуль ответил: {result}",
  "The module refused the test: {refusal}": "Модуль отказал в тесте: {refusal}",
  "Stopped by you.": "Остановлено вами.",
  "The module gave no result in {timeout} s.": "Модуль не дал результата за {timeout} с.",
  "The test was not run.": "Тест не выполнен.",
  "Self tests run": "Выполненные самотесты",
  Test: "Тест",
  Seconds: "Секунды",
  completed: "выполнено",
  stopped: "остановлено",
  "timed out": "время вышло",
  "Clear the codes of all {count} modules": "Стереть коды всех модулей ({count})",
  "Clear the fault codes of {count} modules": "Стереть коды неисправностей {count} модулей",
  "Clear the codes of {count} modules": "Стереть коды {count} модулей",
  "SERVICE_ROUTINE · one question, then each module in turn; every answer is recorded.":
    "SERVICE_ROUTINE · один вопрос, затем каждый модуль по очереди; каждый ответ записывается.",
  "{codes} code(s) will be erased from {modules} module(s), one module after another; each answer is recorded. They stay in this session's report.":
    "Будет стёрто кодов: {codes}, в модулях: {modules} — модуль за модулем; каждый ответ записывается. Они остаются в отчёте этой сессии.",
  "After a positive answer each module's codes are read again at once.":
    "После положительного ответа коды каждого модуля сразу читаются снова.",
  "Clearing {module} — {done} of {total}…": "Стираю {module} — {done} из {total}…",
  "Cleared in turn: {cleared} accepted, {refused} refused, {failed} not made.":
    "Стёрто по очереди: приняли {cleared}, отказали {refused}, не выполнено {failed}.",
  "{module} refused: {refusal}": "{module} отказал: {refusal}",
  "{module}: not made — {message}": "{module}: не выполнено — {message}",
  "Operation: clear the fault codes · class SERVICE_ROUTINE": "Операция: стирание кодов неисправностей · класс SERVICE_ROUTINE",
  "{count} code(s) will be erased from the module. They stay in this session's report.":
    "Из модуля будет стёрто кодов: {count}. Они остаются в отчёте этой сессии.",
  "The car stands still, the ignition is on, the engine is off.": "Автомобиль стоит, зажигание включено, двигатель выключен.",
  "After a positive answer the codes are read again at once.": "После положительного ответа коды сразу читаются снова.",
  "SERVICE_ROUTINE · the codes above stay in this session's report; the module is read again afterwards.":
    "SERVICE_ROUTINE · коды выше остаются в отчёте этой сессии; после стирания модуль читается снова.",
  "The module accepted the clear.": "Модуль принял стирание.",
  "in session {session}": "в сессии {session}",
  "bench, synthetic": "стенд, синтетически",
  "The module refused the clear: {refusal}": "Модуль отказал в стирании: {refusal}",
  "The clear was not made.": "Стирание не выполнено.",
  "Read the module first.": "Сначала прочитайте модуль.",
  "The module's codes are not known now: read them again.": "Какие коды держит модуль сейчас, неизвестно: прочитайте их заново.",
  "No answer came to the clear: whether the module cleared is not known.": "Модуль не ответил на стирание: стёрто ли, неизвестно.",
  "Whether the test ran is not known: the module did not answer its start, or the cable was put to the car again under it.": "Неизвестно, выполнился ли тест: модуль не ответил на запуск, или кабель тем временем подключили к авто заново.",
  "Whether the routine ran is not known: the module did not answer its start, or the cable was put to the car again under it.": "Неизвестно, выполнилась ли процедура: модуль не ответил на запуск, или кабель тем временем подключили к авто заново.",
  "The module holds {count} code(s) now; which of them are new is not known: its codes were not read before the run.": "Сейчас модуль держит кодов: {count}; какие из них новые, неизвестно: до запуска его коды не читали.",
  "Cleared in turn: {cleared} accepted, {refused} refused, {unknown} unanswered, {failed} not made.": "Стёрто по очереди: приняли {cleared}, отказали {refused}, не ответили {unknown}, не выполнено {failed}.",
  "{module}: no answer to the clear — whether it cleared is not known": "{module}: нет ответа на стирание — стёрто ли, неизвестно",
  "The clear is not offered": "Стирание не предлагается",
  "Read again: no codes reported.": "Прочитано снова: кодов нет.",
  "Read again: {count} code(s) returned at once.": "Прочитано снова: сразу вернулось кодов: {count}.",
  "{count} code(s) were held before the clear; they stay in this session's report.":
    "До стирания модуль хранил кодов: {count}; они остаются в отчёте этой сессии.",
  "Service operations": "Сервисные операции",
  "Time": "Время",
  "Codes before": "Кодов до",
  "Codes after": "Кодов после",
  "cleared": "стёрто",
  "refused": "отказ",
  "not made": "не выполнено",
  "Each operation was confirmed by the person and is a service routine; the codes it erased are kept in the session bundle.":
    "Каждую операцию подтвердил человек, и каждая является сервисной процедурой; стёртые ею коды сохранены в пакете сессии.",
  // The instrument panel (2026-09-17)
  "Instrument panel": "Панель приборов",
  "Out of limits": "За пределами",
  "Key readings": "Основные показатели",
  "not watched": "не читается",
  "rpm × 1000": "об/мин × 1000",
  "Vehicle speed": "Скорость",
  "Engine speed": "Обороты двигателя",
  "in the set": "в наборе",
  "Read on every round; click to leave it out.": "Читается каждый раунд; щёлкните, чтобы убрать из набора.",
  "Not read; click to read it on every round.": "Не читается; щёлкните, чтобы читать каждый раунд.",
  Odometer: "Пробег",
  Gearbox: "АКПП",
  "Nothing is being read yet.": "Пока ничего не читается.",
  "limits {low} … {high}": "пределы {low} … {high}",
  "our suggestion": "наша подсказка",
  "warn below": "внимание ниже",
  "warn above": "внимание выше",
  "alarm below": "тревога ниже",
  "alarm above": "тревога выше",
  "Clear limits": "Убрать пределы",
  "Your limits, kept on this machine. SDD records no normal range.":
    "Ваши пределы, хранятся на этой машине. Нормы SDD не хранит.",
  "measured by the adapter at the connector": "измерено адаптером на разъёме",
  "Voltage unknown: the adapter answers with the end of its scale, which is not a measurement.":
    "Напряжение неизвестно: адаптер отдаёт край своей шкалы, а это не измерение.",
  "No battery at the connector: the cable is not in a car, or the battery is completely flat.":
    "На разъёме нет аккумулятора: кабель не в автомобиле, или аккумулятор полностью разряжен.",
  "Something is running; a new session waits for its end.":
    "Что-то выполняется; новая сессия ждёт, пока оно закончится.",
  "The module did not answer this request. When a module does not have what is asked, it stays silent, so this alone is not a fault of the car or of the cable. If other requests go unanswered too, check that the ignition is on.":
    "Модуль не ответил на этот запрос. Когда у модуля нет того, о чём спрашивают, он молчит, поэтому само по себе это не неисправность ни автомобиля, ни кабеля. Если нет ответа и на другие запросы, проверьте, включено ли зажигание.",
  Quantities: "Величины",
  Everything: "Всё",
  "Qualified to": "По SDD — для",
  "this car": "этого авто",
  "every {module}": "любого {module}",
  "no module in SDD": "без модуля в SDD",
  "Other values SDD describes ({count})": "Другие значения, которые описывает SDD ({count})",
  "SDD ties these values to no module and offers them as this does; a module declines what it does not hold when it is read. Tick one as you tick the module's own.":
    "SDD не привязывает эти значения к модулю и предлагает их так же, как здесь; модуль отказывает в том, чего у него нет, при чтении. Отмечайте их так же, как собственные значения модуля.",
  "Filter by name or address": "Фильтр по названию или адресу",
  "Not woken": "Не разбужен",
  "No answer, as expected: SDD wakes this module through {module}, whose security it opens first. ProwlOne opens no module's security.":
    "Ответа нет, и это ожидаемо: SDD будит этот модуль через {module}, сначала открыв защиту того модуля. ProwlOne защиту не открывает.",
  "silent until it is woken through another module's security, which ProwlOne does not open":
    "молчит, пока его не разбудят через защиту другого модуля, которую ProwlOne не открывает",
  "SDD wakes this module through {module}, whose security it opens first. ProwlOne opens no module's security, so expect no answer.":
    "SDD будит этот модуль через {module}, сначала открыв защиту того модуля. ProwlOne защиту не открывает, поэтому ответа не будет.",
  "{count} of the silent SDD wakes through another module's security, which ProwlOne does not open.":
    "{count} из молчащих SDD будит через защиту другого модуля, которую ProwlOne не открывает.",
  "No value matches.": "Совпадений нет.",
  "{own} SDD qualifies to this car, {wide} to every {module}.":
    "{own} SDD относит именно к этому авто, {wide} — к любому {module}.",
  "SDD names a speed or an engine speed for this module type in general, not for this car itself, so the dials rest. Choose a parameter by hand.":
    "Скорость или обороты SDD называет для этого типа модуля в целом, а не для этого авто, поэтому стрелки стоят. Выберите параметр вручную.",
  "Which parameters": "Какие параметры",
  "Numbers with a unit — engine speed, road speed, temperatures, voltages, pressures, counters of time and distance. Addresses: {count}, in modules: {modules}.":
    "Числа с единицей — обороты, скорость, температуры, напряжения, давления, счётчики времени и расстояния. Адресов: {count}, в модулях: {modules}.",
  "Every address a module declares readable, states, raw counts, texts and blocks included. Addresses: {count}, in modules: {modules}.":
    "Каждый адрес, который модуль объявляет читаемым, вместе с состояниями, сырыми счётчиками, текстами и блоками. Адресов: {count}, в модулях: {modules}.",
  "Choose these": "Выбрать эти",
  "Choose all": "Выбрать все",
  "The set is full: {max} addresses.": "Набор полон: {max} адресов.",
  "Already in the set.": "Уже в наборе.",
  "{left} more here than the set can take: it holds {max}; tick the rest by hand.":
    "Ещё {left} сюда не поместится: набор держит {max}, остальное — галочками.",
  "Nothing was connected: a session is either on the bench or on a car, and this one already holds records. Start a new session to change over.":
    "Ничего не подключено: сессия бывает либо на стенде, либо на авто, а эта уже содержит записи. Чтобы перейти, начните новую сессию.",
  "This session already holds records, and the question about starting a new one could not be asked.":
    "Эта сессия уже содержит записи, а спросить о начале новой не удалось.",
  "The bench could not be connected.": "Стенд не удалось подключить.",
  "The adapter could not be connected.": "Адаптер не удалось подключить.",
  "Every module the data names is read from the library, with what it can be asked and what it will accept. On a full library this takes seconds, and longer on an old machine.":
    "Каждый модуль, который называют данные, читается из библиотеки — вместе с тем, что у него можно спросить и что он примет. На полной базе это несколько секунд, на старой машине дольше.",
  "Reading the library remembered from last time…":
    "Читаю библиотеку, запомненную с прошлого раза…",
  "Another library can be chosen right now; the newer one wins and this reading is dropped.":
    "Можно прямо сейчас выбрать другую библиотеку: победит новая, а это чтение будет отброшено.",
  "Another library can be chosen while this one is read.":
    "Пока читается эта, можно выбрать другую библиотеку.",
  sec: "с",
  "A large library takes seconds on a fast machine and tens of seconds on an old one. Nothing is wrong; wait for the count to stop.":
    "Большая библиотека читается несколько секунд на быстрой машине и десятки — на старой. Ничего не зависло: подождите, пока счётчик не остановится.",
  // Why a live read dropped an entry
  "the module declined: {code}": "модуль отказал: {code}",
  "a fault-code report answered an identifier read": "на чтение идентификатора пришёл отчёт о кодах ошибок",
  "the final answer was still ResponsePending": "последний ответ всё ещё был ResponsePending",
  // What the decoder says about a parameter it could not scale
  "raw counts; the catalogue records no scaling": "сырые отсчёты; каталог не описывает масштабирование",
  "raw counts; the catalogue's map converter is recorded but its scale is not established": "сырые отсчёты; табличный преобразователь каталога записан, но его масштаб не установлен",
  "the catalogue records no byte layout for this parameter": "каталог не описывает раскладку байтов для этого параметра",
  "the catalogue records no byte range for this parameter": "каталог не описывает диапазон байтов для этого параметра",
  "wider than 64 bits; shown as bytes": "шире 64 бит; показано байтами",
  "the response holds {held} byte(s); the catalogue places this parameter at bytes {from}..{to}": "ответ содержит {held} байт(ов); каталог размещает этот параметр в байтах {from}..{to}",
  // What the mileage survey says of a reading it set against the car's own counts (ADR-0024, amended 2026-12-05)
  "the same count as {modules} other module(s); SDD's data scales it to {scaled} for this module; shown as the others read it": "то же число, что и у {modules} других модулей; для этого модуля данные SDD масштабируют его до {scaled}; показано так, как читают остальные",
  "no mileage is stored in this module": "в этом модуле пробег не сохранён",
  "equal to the lower part of the count {modules} other module(s) hold, as a counter that begins again after 65,535 would be; not compared": "равно младшей части числа, которое хранят {modules} других модулей, — как у счётчика, который после 65 535 начинает сначала; не сравнивается",
  "its three bytes stand the other way round; read so, it is the count {modules} other module(s) hold":
    "три байта этой записи стоят наоборот; прочитанные так, они дают то же число, что и в других модулях: {modules}",
  "its three bytes make {one} km one way round and {other} km the other; neither is the count the other modules hold; not compared":
    "три байта этой записи дают {one} км, если читать с одной стороны, и {other} км, если с другой; ни одно не совпадает с другими модулями, поэтому не сравнивается",
  "its three bytes make {one} km one way round and {other} km the other; no count of other modules says which is right; not compared":
    "три байта этой записи дают {one} км, если читать с одной стороны, и {other} км, если с другой; других модулей, которые показали бы, что верно, нет, поэтому не сравнивается",
  // Standard OBD-II (ADR-0022, decision 7)
  "engine (by convention)": "двигатель (по соглашению)",
  "transmission (usually)": "трансмиссия (обычно)",
  "reserved by the standard": "резерв стандарта",
  // The fault-code help SDD carries
  "What the data says about this code": "Что данные говорят об этом коде",
  "Reading it from the library…": "Читаю из библиотеки…",
  "It could not be read from the library.": "Не удалось прочитать из библиотеки.",
  "The library holds nothing about this code.": "В библиотеке об этом коде ничего нет.",
  "The loaded data's own words, in its own English.": "Слова загруженных данных, их английским.",
  "the loaded data holds several help screens for this code; describe the vehicle's model year and engine to choose between them": "в загруженных данных несколько экранов помощи для этого кода; укажите модельный год и двигатель, чтобы выбрать между ними",
  // The odometer read from every module (ADR-0024)
  "Mileage": "Пробег",
  "Day look, for bright light": "Дневной вид, для яркого света",
  "Diagnostic session": "Диагностический сеанс",
  "The car is not chosen yet": "Автомобиль ещё не выбран",
  "Independent diagnostic interface": "Независимый диагностический интерфейс",
  "What every module says about the distance": "Что каждый модуль говорит о пробеге",
  "A car keeps its mileage in dozens of modules, each counting for its own reasons. This asks every one of them the data describes, once, and puts the answers side by side. Read-only; nothing is written anywhere.": "Автомобиль хранит пробег в десятках блоков, и каждый считает для своих нужд. Программа спрашивает каждый, который описывают данные, по одному разу, и ставит ответы рядом. Только чтение; никуда ничего не записывается.",
  "{bus} (pins {pins})": "{bus} (контакты {pins})",
  "{bus}: none of the {count} modules answered.": "{bus}: ни один из {count} модулей не ответил.",
  "No request got onto this bus.": "Ни один запрос не прошёл на эту шину.",
  "The requests got onto this bus.": "Запросы на эту шину прошли.",
  "It could not be listened to.": "Прослушать её не удалось.",
  "Listened to for {seconds} s: there is traffic on it, about {rate} frames a second.": "Прослушано {seconds} с: трафик на ней есть, около {rate} кадров в секунду.",
  "Listened to for {seconds} s: nothing was heard.": "Прослушано {seconds} с: ничего не слышно.",
  "Survey the vehicle first: the modules to ask come from it.": "Сначала осмотр автомобиля: список модулей берётся из него.",
  "The model years are not chosen. The check would leave out: {modules}.": "Модельные годы не выбраны. Проверка пропустит: {modules}.",
  "The engine is not chosen. The check would leave out: {modules}.": "Двигатель не выбран. Проверка пропустит: {modules}.",
  "The engine variant is not chosen. The check would leave out: {modules}.": "Вариант двигателя не выбран. Проверка пропустит: {modules}.",
  "{named} and {more} more": "{named} и ещё {more}",
  "The cable was disconnected and the check stopped: {done} of {total} modules were asked. Once the cable is connected again, start the check anew.":
    "Кабель отсоединился, и проверка остановилась: опрошено {done} из {total} модулей. Когда кабель будет подключён, начните проверку снова.",
  "{asked} of {planned} module reads, {answered} answered": "{asked} из {planned} чтений, ответили {answered}",
  "The highest reading on this car: {value} {unit}, from {module}": "Наибольшее показание на этом автомобиле: {value} {unit}, из {module}",
  "Reading": "Показание",
  "Difference": "Разница",
  "the highest": "наибольшее",
  "no answer": "не ответил",
  "Recorded at an event": "Зафиксировано по событию",
  "These are not running totals: each is the odometer as it stood when the module recorded something. A reading above the highest total is an event the car has not driven to.": "Это не текущие счётчики: каждое — одометр в момент, когда модуль что-то записал. Показание больше наибольшего счётчика — это событие, до которого автомобиль ещё не доехал.",
  "Modules disagree for honest reasons too: a replaced cluster, a gearbox or an airbag module fitted after a repair all carry their own count. These are readings, not a conclusion.": "Блоки расходятся и по честным причинам: заменённый щиток, коробка или блок подушек, поставленные после ремонта, несут собственный счётчик. Это показания, а не вывод.",
  "The mileage survey failed": "Чтение пробега не удалось",
  "The loaded data names no mileage for this vehicle": "Загруженные данные не называют пробега для этого автомобиля",
  // The module passport (ADR-0027)
  "Module passport": "Паспорт модуля",
  "What every module says it is": "Что каждый модуль говорит о себе",
  "The part numbers fitted, the serial, the software and hardware levels — read from the identifiers the data declares for each module, once each. The text is shown as the module holds it; nothing is compared with a catalogue. Read-only; nothing is written anywhere.": "Номера установленных деталей, серийный номер, уровни программного и аппаратного обеспечения — читаются из идентификаторов, которые данные объявляют для каждого модуля, по одному разу. Текст показан так, как его хранит модуль; ни с чем не сравнивается. Только чтение; никуда ничего не записывается.",
  "Module passports": "Паспорта модулей",
  "{asked} of {planned} identifier reads over {modules} modules, {answered} answered": "{asked} из {planned} чтений идентификаторов в {modules} модулях, ответили {answered}",
  "What": "Что",
  "The module holds": "Модуль хранит",
  "These are the texts the modules hold, as they hold them. Whether a software level is current is a question for a catalogue this product does not carry; nothing here says so.": "Это тексты, которые хранят модули, такие, как они их хранят. Актуальна ли версия программного обеспечения — вопрос к каталогу, которого в программе нет; здесь об этом ничего не сказано.",
  "Reading the module passports failed": "Чтение паспортов модулей не удалось",
  "The loaded data names no identification for these modules": "Загруженные данные не называют идентификации для этих модулей",
  "the module answered with no bytes": "модуль ответил без данных",
  "the module answered with padding only": "модуль ответил только заполнением",
  "not printable text; shown as bytes": "непечатный текст; показано байтами",
  "the answer does not carry this parameter": "в ответе нет этого параметра",
  "Save the series (CSV)": "Сохранить серию (CSV)",
  "Series written to {path}": "Серия записана в {path}",
  // The readable report (ADR-0031)
  // The self tests a module declares (ADR-0032)
  // The catalogue a part number is set against (ADR-0033)
  // The catalogue a part number is set against (ADR-0033)
  "JLR's catalogue": "Каталог JLR",
  "the same number": "тот же номер",
  "the catalogue names": "каталог называет",
  "the catalogue names no part here": "каталог не называет здесь детали",
  "the catalogue does not carry this assembly": "каталог не содержит этого узла",
  "unknown": "неизвестно",
  "The part numbers fitted, the serial, the software and hardware levels — read from the identifiers the data declares for each module, once each. The text is shown as the module holds it. Where the loaded data carries JLR's own part lineage, each number is set against it. Read-only; nothing is written anywhere.": "Номера установленных деталей, серийный номер, версии программного обеспечения и аппаратной части — из идентификаторов, которые данные называют для каждого блока, по одному разу. Текст показан так, как его хранит блок. Там, где загруженные данные содержат собственный родослов деталей JLR, каждый номер сверяется с ним. Только чтение; ничего никуда не записывается.",
  "These are the texts the modules hold, as they hold them. The last column is JLR's own part lineage as SDD carries it, dated {dated}: a number that differs from it is a difference and not a fault — a replaced unit, another market, a later update all produce one. This product compares numbers and changes nothing.": "Это тексты, которые хранят блоки, такими, как они их хранят. Последний столбец — собственный родослов деталей JLR, как его хранит SDD, по состоянию на {dated}: номер, отличающийся от него, — это отличие, а не неисправность: заменённый блок, другой рынок, более позднее обновление дают ту же картину. Эта программа сравнивает номера и ничего не меняет.",
  "What each module says it is, as the text it holds. The last column is JLR's own part lineage as SDD carries it: a number that differs from it is a difference, not a fault.": "То, чем каждый блок себя называет, тем текстом, который он хранит. Последний столбец — собственный родослов деталей JLR, как его хранит SDD: номер, отличающийся от него, — это отличие, а не неисправность.",
  // A module read over a K-line (ADR-0029 slice B)
  "Fault memory": "Память неисправностей",
  "Identification": "Идентификация",
  "Self tests this module declares": "Самотесты, которые объявляет этот модуль",
  "What this module will accept":
    "Что этот модуль примет",
  "service {service}":
    "сервис {service}",
  "session {sessions}":
    "сессия {sessions}",
  "security {level}":
    "безопасность {level}",
  "up to {seconds} s":
    "до {seconds} с",
  "test {id}": "тест {id}",
  "{seconds} s": "{seconds} с",
  "Readable report": "Отчёт для чтения",
  "The same session as a document: the car, the library, the modules and every read, in the language of this window. Print it, or save it as a web page any browser turns into a PDF. The bundle beside it stays the record.": "Тот же сеанс как документ: автомобиль, библиотека, модули и каждое чтение, на языке этого окна. Напечатайте его или сохраните как веб-страницу, которую любой браузер превратит в PDF. Пакет рядом остаётся записью.",
  "Mask the VIN and the adapter's serial in the document": "Скрыть VIN и серийный номер адаптера в документе",
  "Prepare the document": "Подготовить документ",
  "Hide the document": "Скрыть документ",
  "Print / save as PDF": "Печать / сохранить как PDF",
  "Save as a web page": "Сохранить как веб-страницу",
  "Bench session: nothing is written to disk.": "Сеанс стенда: на диск ничего не пишется.",
  "Document written to {path}": "Документ записан в {path}",
  "Show in folder": "Показать в папке",
  "Diagnostic session report": "Отчёт диагностического сеанса",
  "ProwlOne {version} · build {build} · saved {saved}": "ProwlOne {version} · сборка {build} · сохранено {saved}",
  "BENCH SESSION — a virtual vehicle answered from the data library. Every value in this document is synthetic and is evidence of nothing about any car.": "СЕАНС СТЕНДА — отвечал виртуальный автомобиль из библиотеки данных. Каждое значение в этом документе синтетическое и не является доказательством ничего ни о каком автомобиле.",
  "Breakpoint": "Точка разделения",
  "Powertrain": "Силовой агрегат",
  "Manifests": "Манифесты",
  "Records": "Записи",
  "Sources": "Источники",
  "Issued to": "Выдана для",
  "Issue code": "Код выдачи",
  "Valid until": "Действительна до",
  "Backend": "Бэкенд",
  "Identifier read": "Чтение идентификатора",
  "Fault-code read": "Чтение кодов",
  "Module reads": "Чтения модулей",
  "Responder": "Отвечающий",
  "When": "Когда",
  "What each module says it is, as the text it holds; nothing is compared with a catalogue.": "То, чем модуль себя называет, тем текстом, который он хранит; ни с каким каталогом это не сравнивается.",
  "Every module that keeps a distance, as it keeps it. No verdict is drawn from a difference.": "Каждый модуль, который хранит пробег, так, как он его хранит. Из разницы не делается никакого вывода.",
  "The values the modules hold; the rows SDD's own editor shows.": "Значения, которые хранят модули; строки, которые показывает собственный редактор SDD.",
  "Reads": "Чтений",
  "{samples} sample(s) over {rounds} round(s); the series itself is in the bundle and the spreadsheet.": "{samples} образцов за {rounds} кругов; сама серия — в пакете и в таблице.",
  "Also recorded": "Также записано",
  "Count": "Количество",
  "Bus captures": "Прослушивания шины",
  "Standard OBD-II reads": "Чтения стандартного OBD-II",
  "Calibration reads": "Чтения калибровки",
  "Each is in the bundle whole, with its own bytes and its own validation.": "Каждое лежит в пакете целиком, со своими байтами и своим состоянием проверки.",
  "This session recorded nothing yet.": "Этот сеанс пока ничего не записал.",
  "This document shows what the modules answered. It states no threshold of its own, judges nothing, and nothing in it is vehicle-confirmed by being here: the session bundle beside it is the record.": "Этот документ показывает, что ответили модули. Он не устанавливает собственных порогов, ничего не оценивает, и ничто в нём не становится подтверждённым на автомобиле оттого, что оно здесь: записью является пакет сеанса рядом.",
  // The battery (ADR-0030)
  "Battery": "Аккумулятор",
  "What the battery monitor holds": "Что хранит монитор аккумулятора",
  "Every battery parameter the loaded data names for this car, module by module: how full it is, what it is doing now, what it leaks while parked, how it has aged, and what the car remembers about it. The cell on the plate carries the level and starts the read. Read-only; nothing is written anywhere.": "Каждый параметр аккумулятора, который загруженные данные называют для этого автомобиля, модуль за модулем: насколько он заряжен, что делает сейчас, сколько теряет на стоянке, как постарел и что помнит о нём автомобиль. Ячейка на листе хранит уровень и запускает считывание. Только чтение; никуда ничего не записывается.",
  "{asked} of {planned} reads, {answered} answered": "{asked} из {planned} чтений, ответили {answered}",
  "Show the {count} rows without a value": "Показать строки без значения: {count}",
  "This car has no battery sensor: its own configuration says so. What a module answers in its place is no measurement, so no value is shown for it.":
    "В этом автомобиле нет датчика аккумулятора: так записано в его собственной конфигурации. То, что модуль отвечает вместо него, не является измерением, поэтому такие значения не показаны.",
  "this car has no battery sensor, its own configuration says: the answer is no measurement":
    "в этом автомобиле нет датчика аккумулятора, так записано в его собственной конфигурации: этот ответ не является измерением",
  "Kept silent, and so were not asked for the rest: {modules}.":
    "Молчали, поэтому остальное у них не спрашивали: {modules}.",
  "To ask them again, check the modules again.": "Чтобы спросить их снова, проверьте модули ещё раз.",
  "Read the battery": "Прочитать аккумулятор",
  "Read again": "Прочитать ещё раз",
  "read just now": "только что считано",
  "read {minutes} min ago": "считано {minutes} мин назад",
  "State of charge: not read": "Уровень заряда: не считан",
  "State of charge: {percent}%": "Уровень заряда: {percent}%",
  "Charge": "Заряд",
  "Voltage": "Напряжение",
  "Current": "Ток",
  "Temperature": "Температура",
  "Parked drain": "Ток покоя",
  "Ageing": "Старение",
  "What the car remembers": "Что помнит автомобиль",
  "Declared": "Заявлено",
  "Traction battery": "Тяговая батарея",
  // SDD titles this one a loss of charge; JLR describes it otherwise.
  "Battery charge input before the pre-delivery inspection (PDI)":
    "Заряд, полученный аккумулятором до предпродажной подготовки",
  "Show every row ({count})": "Показать все строки ({count})",
  "Show what answered": "Показать только ответы",
  "Bench values: nothing here was measured on a car.": "Значения стенда: ничего здесь не измерено на автомобиле.",
  "What the modules hold, as they hold it. This application states no threshold of its own and says nothing about whether the battery is good.": "То, что хранят модули, так, как они это хранят. Приложение не задаёт собственных порогов и не говорит, хороший аккумулятор или нет.",
  "Connect the adapter first.": "Сначала подключите адаптер.",
  "Choose the vehicle first.": "Сначала выберите автомобиль.",
  "Reading the battery failed": "Чтение аккумулятора не удалось",
  "The loaded data names no battery parameter for this car": "Загруженные данные не называют ни одного параметра аккумулятора для этого автомобиля",
  // The car configuration file (ADR-0028)
  "Configuration (CCF)": "Конфигурация (CCF)",
  "What the car is fitted with and how it is set": "Чем автомобиль оснащён и как настроен",
  "The car configuration file says what the car is fitted with and how it is set: brand, market, engine, gearbox, every optional system. It is read block by block from the module the data names as its keeper and from the modules holding copies, then decoded with the data's own layout. Read-only; nothing is written anywhere.": "Файл конфигурации автомобиля говорит, чем автомобиль оснащён и как настроен: марка, рынок, двигатель, коробка, каждая дополнительная система. Он читается блок за блоком из модуля, который данные называют его хранителем, и из модулей, держащих копии, а затем раскладывается по собственной раскладке данных. Только чтение; никуда ничего не записывается.",
  "{asked} of {planned} block reads, {answered} answered": "{asked} из {planned} чтений блоков, ответили {answered}",
  "Master copy read from {module}": "Главная копия прочитана из {module}",
  "Show the {count} rows SDD's editor hides": "Показать {count} строк, которые редактор SDD скрывает",
  "Setting": "Параметр",
  "Block": "Блок",
  "differs in {module}: {value}": "в {module} иначе: {value}",
  "{count} parameter(s) differ between the master copy and a copy": "{count} параметр(ов) отличаются между главной копией и копией",
  "These are the values the modules hold, as they hold them. Nothing here says what a value should be; where a copy differs from the master, both are shown.": "Это значения, которые хранят модули, такие, как они их хранят. Здесь не сказано, каким значение должно быть; где копия отличается от главной, показаны оба.",
  "Reading the configuration failed": "Чтение конфигурации не удалось",
  "The loaded data describes no configuration for this vehicle": "Загруженные данные не описывают конфигурации для этого автомобиля",
  "No module holding the configuration can be reached": "Ни один модуль с конфигурацией недоступен",
  "not one of the options SDD lists": "не из перечня вариантов SDD",
  "padding only": "только заполнение",
  "not binary-coded decimal; shown as bytes": "не двоично-десятичный код; показано байтами",
  // Our labels for the identification identifiers, keyed by the identifier
  "Active network configuration": "Активная конфигурация сети",
  "Master network configuration": "Главная конфигурация сети",
  "Vehicle build parameters": "Параметры сборки автомобиля",
  "Vehicle configuration parameters": "Параметры конфигурации автомобиля",
  "Core assembly part number": "Номер детали основного узла",
  "Assembly part number": "Номер детали узла в сборе",
  "Delivery assembly part number": "Номер детали узла как поставлено",
  "Vehicle information section": "Раздел сведений об автомобиле",
  "Software part number": "Номер программного обеспечения",
  "Software part number {n}": "Номер программного обеспечения {n}",
  "Calibration data {n} part number": "Номер калибровочных данных {n}",
  "Software download specification version": "Версия спецификации загрузки ПО",
  "Combined ECU and external hardware part number": "Общий номер блока и внешнего оборудования",
  "External hardware serial number": "Серийный номер внешнего оборудования",
  "Boot software identification": "Идентификация загрузочного ПО",
  "Serial number": "Серийный номер",
  "VIN held by the module": "VIN, который хранит модуль",
  "Hardware part number": "Номер аппаратной части",
  "System supplier software number": "Номер ПО поставщика",
  "Type approval number": "Номер одобрения типа",
  "Hardware configuration {n} part number": "Номер конфигурации аппаратной части {n}",
  "Mechatronic index number": "Индексный номер мехатроники",
  // Live reading (ADR-0022): the panel, and the shell's reasons a run ended
  "Address": "Адрес",
  "Live reading": "Живое чтение",
  "Engine speed, temperatures, voltages": "Обороты, температуры, напряжения",
  "Watch live readings": "Смотреть живые показания",
  "Optional: engine speed, temperatures, voltages, as they change.": "Необязательно: обороты, температуры, напряжения, как они меняются.",
  "Live readings":
    "Живые показания",
  "Open a module below, tick what you want to watch and press Start. ProwlOne asks for each value in turn, round after round, never more than ten a second, and writes nothing. On the move only with a passenger at the computer.":
    "Откройте модуль ниже, отметьте, за чем хотите следить, и нажмите «Начать». ProwlOne спрашивает каждое значение по очереди, круг за кругом, не больше десяти в секунду, и ничего не записывает. На ходу только с пассажиром за компьютером.",
  "Survey the vehicle first: the set is chosen from what the data describes.": "Сначала осмотр автомобиля: набор выбирается из того, что описывают данные.",
  Stop: "Остановить",
  "Clear the set": "Очистить набор",
  "{count} of {max} chosen": "выбрано {count} из {max}",
  Stopped: "Остановлено",
  "Not started": "Не запускали",
  "Min … max": "Мин … макс",
  "{rounds} round(s), {samples} reading(s), {elapsed} s": "кругов — {rounds}, чтений — {samples}, {elapsed} с",
  "a round every {round}": "круг каждые {round}",
  "{count} reading(s)": "чтений: {count}",
  "dropped from the set": "исключено из набора",
  "Live read failed": "Живое чтение не удалось",
  "The live set cannot be read with the loaded data": "Набор невозможно прочитать с загруженными данными",
  "Adapter not found": "Адаптер не найден",
  "stopped by the tester": "остановил тестировщик",
  "the run reached its ten-minute cap": "исчерпан десятиминутный предел",
  "every entry of the set was dropped": "все пункты набора исключены",
  "the adapter is no longer connected": "адаптер больше не подключён",
  "a new run replaced this one": "начался новый прогон",
  "no entry of the set can be read with the loaded data": "ни один пункт набора нельзя прочитать с загруженными данными",
  // The standard's own words, SAE J1979, and the module's refusals
  "Vehicle information": "Данные об автомобиле",
  "Clear the tables": "Очистить таблицы",
  "Current data": "Текущие данные",
  "Freeze frame 0": "Стоп-кадр 0",
  "at code": "по коду",
  "no code froze the frame": "ни один код не сохранил стоп-кадр",
  "Stored fault codes": "Сохранённые коды ошибок",
  "Pending fault codes": "Ожидающие коды ошибок",
  "Permanent fault codes": "Постоянные коды ошибок",
  "Monitor results": "Результаты мониторов",
  "general reject": "общий отказ",
  "service not supported": "сервис не поддерживается",
  "sub-function not supported": "подфункция не поддерживается",
  "incorrect message length or invalid format": "неверная длина или формат сообщения",
  "busy, repeat request": "занят, повторите запрос",
  "conditions not correct": "условия не выполнены",
  "request out of range": "запрос вне диапазона",
  "response pending": "ответ ожидается",
  "unlisted code": "код вне перечня",
  "malfunction indicator lamp": "лампа неисправности (MIL)",
  "stored fault codes": "сохранённых кодов ошибок",
  ignition: "зажигание",
  spark: "искровое",
  compression: "от сжатия (дизель)",
  complete: "завершено",
  incomplete: "не завершено",
  "monitor status since codes cleared": "состояние мониторов после стирания кодов",
  "monitor status this drive cycle": "состояние мониторов в этом ездовом цикле",
  "misfire monitor": "монитор пропусков зажигания",
  "fuel system monitor": "монитор топливной системы",
  "comprehensive component monitor": "монитор компонентов",
  "catalyst monitor": "монитор катализатора",
  "heated catalyst monitor": "монитор подогреваемого катализатора",
  "evaporative system monitor": "монитор системы EVAP",
  "secondary air monitor": "монитор вторичного воздуха",
  "A/C refrigerant monitor": "монитор хладагента кондиционера",
  "oxygen sensor monitor": "монитор кислородного датчика",
  "oxygen sensor heater monitor": "монитор подогревателя кислородного датчика",
  "EGR / VVT monitor": "монитор EGR / VVT",
  "NMHC catalyst monitor": "монитор NMHC-катализатора",
  "NOx / SCR aftertreatment monitor": "монитор NOx / SCR",
  "boost pressure monitor": "монитор давления наддува",
  "exhaust gas sensor monitor": "монитор датчика отработавших газов",
  "PM filter monitor": "монитор сажевого фильтра",
  "fault code that froze the frame": "код, по которому сохранён стоп-кадр",
  "fuel system status": "состояние топливной системы",
  "fuel system 1": "топливная система 1",
  "fuel system 2": "топливная система 2",
  "not present": "отсутствует",
  "open loop, engine not yet warm": "разомкнутый контур, двигатель не прогрет",
  "closed loop, oxygen sensor feedback": "замкнутый контур, по кислородному датчику",
  "open loop, load or deceleration": "разомкнутый контур, нагрузка или торможение двигателем",
  "open loop, system fault": "разомкнутый контур, неисправность системы",
  "closed loop, feedback fault": "замкнутый контур, неисправность обратной связи",
  "unlisted state": "состояние вне перечня",
  "calculated engine load": "расчётная нагрузка двигателя",
  "engine coolant temperature": "температура охлаждающей жидкости",
  "short-term fuel trim, bank 1": "краткосрочная топливная коррекция, банк 1",
  "long-term fuel trim, bank 1": "долгосрочная топливная коррекция, банк 1",
  "short-term fuel trim, bank 2": "краткосрочная топливная коррекция, банк 2",
  "long-term fuel trim, bank 2": "долгосрочная топливная коррекция, банк 2",
  "fuel pressure, gauge": "давление топлива, манометрическое",
  "intake manifold absolute pressure": "абсолютное давление во впускном коллекторе",
  "engine speed": "обороты двигателя",
  "vehicle speed": "скорость автомобиля",
  "timing advance before top dead centre": "угол опережения зажигания до ВМТ",
  "intake air temperature": "температура воздуха на впуске",
  "mass air flow rate": "массовый расход воздуха",
  "throttle position": "положение дроссельной заслонки",
  "commanded secondary air": "вторичный воздух по команде",
  "commanded secondary air status": "состояние вторичного воздуха по команде",
  upstream: "перед катализатором",
  "downstream of catalytic converter": "после катализатора",
  "from the outside atmosphere or off": "из атмосферы или выключено",
  "pump commanded on for diagnostics": "насос включён для диагностики",
  "oxygen sensors present, two banks": "наличие кислородных датчиков, два банка",
  "oxygen sensors present, four banks": "наличие кислородных датчиков, четыре банка",
  "OBD standard this vehicle conforms to": "стандарт OBD, которому соответствует автомобиль",
  "OBD standard": "стандарт OBD",
  "not OBD compliant": "не соответствует OBD",
  "unlisted standard": "стандарт вне перечня",
  "auxiliary input status": "состояние вспомогательного входа",
  "power take-off active": "отбор мощности активен",
  "run time since engine start": "время работы с запуска двигателя",
  "distance travelled with the lamp on": "пробег с включённой лампой MIL",
  "fuel rail pressure, relative to manifold vacuum": "давление в топливной рампе относительно разрежения в коллекторе",
  "fuel rail gauge pressure": "давление в топливной рампе, манометрическое",
  "commanded EGR": "EGR по команде",
  "EGR error": "ошибка EGR",
  "commanded EGR and EGR error": "EGR по команде и ошибка EGR",
  "commanded evaporative purge": "продувка адсорбера по команде",
  "fuel tank level": "уровень топлива в баке",
  "warm-ups since codes cleared": "прогревов после стирания кодов",
  "distance since codes cleared": "пробег после стирания кодов",
  "evaporative system vapour pressure": "давление паров в системе EVAP",
  "absolute barometric pressure": "абсолютное атмосферное давление",
  "control module voltage": "напряжение блока управления",
  "absolute load value": "абсолютная нагрузка",
  "commanded equivalence ratio": "заданный коэффициент избытка воздуха (лямбда)",
  "relative throttle position": "относительное положение дроссельной заслонки",
  "ambient air temperature": "температура окружающего воздуха",
  "absolute throttle position B": "абсолютное положение дросселя B",
  "absolute throttle position C": "абсолютное положение дросселя C",
  "accelerator pedal position D": "положение педали акселератора D",
  "accelerator pedal position E": "положение педали акселератора E",
  "accelerator pedal position F": "положение педали акселератора F",
  "commanded throttle actuator": "привод дросселя по команде",
  "commanded throttle actuator and relative position": "привод дросселя по команде и относительное положение",
  "time run with the lamp on": "время работы с включённой лампой MIL",
  "time since codes cleared": "время после стирания кодов",
  "maximum values": "максимальные значения",
  "maximum lambda": "максимальная лямбда",
  "maximum oxygen sensor voltage": "максимальное напряжение кислородного датчика",
  "maximum oxygen sensor current": "максимальный ток кислородного датчика",
  "maximum intake manifold absolute pressure": "максимальное абсолютное давление во впускном коллекторе",
  "maximum mass air flow": "максимальный массовый расход воздуха",
  "fuel type": "тип топлива",
  gasoline: "бензин",
  methanol: "метанол",
  ethanol: "этанол",
  diesel: "дизель",
  propane: "пропан",
  electric: "электро",
  "not available": "недоступно",
  "unlisted fuel": "топливо вне перечня",
  "bifuel, gasoline": "двухтопливный, бензин",
  "bifuel, methanol": "двухтопливный, метанол",
  "bifuel, ethanol": "двухтопливный, этанол",
  "bifuel, LPG": "двухтопливный, LPG",
  "bifuel, CNG": "двухтопливный, CNG",
  "bifuel, propane": "двухтопливный, пропан",
  "bifuel, electricity": "двухтопливный, электричество",
  "bifuel, electric and combustion": "двухтопливный, электро и ДВС",
  "bifuel, diesel": "двухтопливный, дизель",
  "hybrid gasoline": "гибрид, бензин",
  "hybrid ethanol": "гибрид, этанол",
  "hybrid diesel": "гибрид, дизель",
  "hybrid electric": "гибрид, электро",
  "hybrid electric and combustion": "гибрид, электро и ДВС",
  "hybrid regenerative": "гибрид, рекуперативный",
  "ethanol fuel": "доля этанола в топливе",
  "absolute evaporative system vapour pressure": "абсолютное давление паров в системе EVAP",
  "evaporative system vapour pressure, two sensors": "давление паров в системе EVAP, два датчика",
  "short-term secondary oxygen sensor trim, banks 1 and 3": "краткосрочная коррекция по вторичному кислородному датчику, банки 1 и 3",
  "long-term secondary oxygen sensor trim, banks 1 and 3": "долгосрочная коррекция по вторичному кислородному датчику, банки 1 и 3",
  "short-term secondary oxygen sensor trim, banks 2 and 4": "краткосрочная коррекция по вторичному кислородному датчику, банки 2 и 4",
  "long-term secondary oxygen sensor trim, banks 2 and 4": "долгосрочная коррекция по вторичному кислородному датчику, банки 2 и 4",
  "fuel rail absolute pressure": "абсолютное давление в топливной рампе",
  "relative accelerator pedal position": "относительное положение педали акселератора",
  "hybrid battery pack remaining life": "остаточный ресурс гибридной батареи",
  "engine oil temperature": "температура моторного масла",
  "fuel injection timing": "момент впрыска топлива",
  "engine fuel rate": "расход топлива двигателем",
  "emission requirements the vehicle is designed to": "экологические требования, под которые спроектирован автомобиль",
  "driver's demand engine torque": "запрос крутящего момента от водителя",
  "actual engine torque": "фактический крутящий момент двигателя",
  "engine reference torque": "опорный крутящий момент двигателя",
  "engine percent torque data": "крутящий момент двигателя в процентах",
  "engine percent torque, idle": "крутящий момент в процентах, холостой ход",
  "auxiliary input and output": "вспомогательные вход и выход",
  "mass air flow sensors": "датчики массового расхода воздуха",
  "mass air flow sensor A": "датчик массового расхода воздуха A",
  "mass air flow sensor B": "датчик массового расхода воздуха B",
  "engine coolant temperatures": "температуры охлаждающей жидкости",
  "intake air temperatures": "температуры воздуха на впуске",
  "commanded diesel intake air flow control": "управление потоком впускного воздуха дизеля по команде",
  "exhaust gas recirculation temperature": "температура рециркуляции отработавших газов",
  "fuel pressure control system": "система управления давлением топлива",
  "injection pressure control system": "система управления давлением впрыска",
  "turbocharger compressor inlet pressure": "давление на входе компрессора турбины",
  "boost pressure control": "управление давлением наддува",
  "variable geometry turbo control": "управление турбиной изменяемой геометрии",
  "wastegate control": "управление перепускным клапаном",
  "exhaust pressure": "давление отработавших газов",
  "turbocharger speed": "обороты турбокомпрессора",
  "turbocharger temperature": "температура турбокомпрессора",
  "charge air cooler temperature": "температура интеркулера",
  "exhaust gas temperature, bank 1": "температура отработавших газов, банк 1",
  "exhaust gas temperature, bank 2": "температура отработавших газов, банк 2",
  "exhaust gas temperature sensor, bank 1": "датчик температуры отработавших газов, банк 1",
  "exhaust gas temperature sensor, bank 2": "датчик температуры отработавших газов, банк 2",
  "diesel particulate filter, bank 1": "сажевый фильтр, банк 1",
  "diesel particulate filter, bank 2": "сажевый фильтр, банк 2",
  "diesel particulate filter temperature": "температура сажевого фильтра",
  "engine run time": "наработка двигателя",
  "total engine run time": "общая наработка двигателя",
  "total idle run time": "общее время на холостом ходу",
  "total run time with power take-off": "общее время с отбором мощности",
  "manifold surface temperature": "температура поверхности коллектора",
  "NOx reagent system": "система реагента NOx (AdBlue)",
  "NOx sensor": "датчик NOx",
  "particulate matter sensor": "датчик твёрдых частиц",
  "intake manifold absolute pressure, two banks": "абсолютное давление во впускном коллекторе, два банка",
  "hybrid or EV system data": "данные гибридной или электрической системы",
  "diesel exhaust fluid sensor": "датчик жидкости AdBlue",
  "oxygen sensor data": "данные кислородных датчиков",
  "engine friction percent torque": "момент трения двигателя в процентах",
  "cylinder fuel rate": "расход топлива на цилиндр",
  "transmission actual gear": "фактическая передача КПП",
  "actual gear ratio": "фактическое передаточное число",
  "commanded diesel exhaust fluid dosing": "дозирование AdBlue по команде",
  odometer: "одометр",
  "engine exhaust flow rate": "расход отработавших газов",
  "fuel system percentage use": "доля использования топливных систем",
  "vehicle fuel rate": "расход топлива автомобиля",
  "fuel rates": "расходы топлива",
  "glow plug lamp": "лампа свечей накаливания",
  "ABS disable switch state": "состояние выключателя ABS",
  "automatic transmission in neutral": "АКПП в нейтрали",
  "manual transmission in neutral": "МКПП в нейтрали",
  "power take-off status": "состояние отбора мощности",
  "fuel level input A/B": "уровень топлива, входы A/B",
  reserved: "зарезервировано",
  "OBD monitoring conditions encountered": "условий OBD-мониторинга достигнуто",
  "ignition cycles": "циклов зажигания",
  "purge flow monitor": "монитор потока продувки",
  "boost pressure control monitor": "монитор управления наддувом",
  "misfire monitor, general": "монитор пропусков зажигания, общий",
  "misfire monitor, the cylinder depends on the engine": "монитор пропусков зажигания, цилиндр зависит от двигателя",
  "evaporative system monitor, 0.020\"": "монитор системы EVAP, 0.020\"",
  "evaporative system monitor, 0.040\"": "монитор системы EVAP, 0.040\"",
  "evaporative system monitor, 0.090\"": "монитор системы EVAP, 0.090\"",
  "evaporative system monitor, cap off / 0.150\"": "монитор системы EVAP, крышка снята / 0.150\"",
  "oxygen sensor 1": "кислородный датчик 1",
  "oxygen sensor 1, wide range": "кислородный датчик 1, широкополосный",
  "oxygen sensor 1, wide range, current": "кислородный датчик 1, широкополосный, ток",
  "oxygen sensor 1 voltage": "напряжение кислородного датчика 1",
  "oxygen sensor 1 short-term fuel trim": "краткосрочная коррекция по кислородному датчику 1",
  "oxygen sensor 1 lambda": "лямбда кислородного датчика 1",
  "oxygen sensor 1 current": "ток кислородного датчика 1",
  "oxygen sensor 2": "кислородный датчик 2",
  "oxygen sensor 2, wide range": "кислородный датчик 2, широкополосный",
  "oxygen sensor 2, wide range, current": "кислородный датчик 2, широкополосный, ток",
  "oxygen sensor 2 voltage": "напряжение кислородного датчика 2",
  "oxygen sensor 2 short-term fuel trim": "краткосрочная коррекция по кислородному датчику 2",
  "oxygen sensor 2 lambda": "лямбда кислородного датчика 2",
  "oxygen sensor 2 current": "ток кислородного датчика 2",
  "oxygen sensor 3": "кислородный датчик 3",
  "oxygen sensor 3, wide range": "кислородный датчик 3, широкополосный",
  "oxygen sensor 3, wide range, current": "кислородный датчик 3, широкополосный, ток",
  "oxygen sensor 3 voltage": "напряжение кислородного датчика 3",
  "oxygen sensor 3 short-term fuel trim": "краткосрочная коррекция по кислородному датчику 3",
  "oxygen sensor 3 lambda": "лямбда кислородного датчика 3",
  "oxygen sensor 3 current": "ток кислородного датчика 3",
  "oxygen sensor 4": "кислородный датчик 4",
  "oxygen sensor 4, wide range": "кислородный датчик 4, широкополосный",
  "oxygen sensor 4, wide range, current": "кислородный датчик 4, широкополосный, ток",
  "oxygen sensor 4 voltage": "напряжение кислородного датчика 4",
  "oxygen sensor 4 short-term fuel trim": "краткосрочная коррекция по кислородному датчику 4",
  "oxygen sensor 4 lambda": "лямбда кислородного датчика 4",
  "oxygen sensor 4 current": "ток кислородного датчика 4",
  "oxygen sensor 5": "кислородный датчик 5",
  "oxygen sensor 5, wide range": "кислородный датчик 5, широкополосный",
  "oxygen sensor 5, wide range, current": "кислородный датчик 5, широкополосный, ток",
  "oxygen sensor 5 voltage": "напряжение кислородного датчика 5",
  "oxygen sensor 5 short-term fuel trim": "краткосрочная коррекция по кислородному датчику 5",
  "oxygen sensor 5 lambda": "лямбда кислородного датчика 5",
  "oxygen sensor 5 current": "ток кислородного датчика 5",
  "oxygen sensor 6": "кислородный датчик 6",
  "oxygen sensor 6, wide range": "кислородный датчик 6, широкополосный",
  "oxygen sensor 6, wide range, current": "кислородный датчик 6, широкополосный, ток",
  "oxygen sensor 6 voltage": "напряжение кислородного датчика 6",
  "oxygen sensor 6 short-term fuel trim": "краткосрочная коррекция по кислородному датчику 6",
  "oxygen sensor 6 lambda": "лямбда кислородного датчика 6",
  "oxygen sensor 6 current": "ток кислородного датчика 6",
  "oxygen sensor 7": "кислородный датчик 7",
  "oxygen sensor 7, wide range": "кислородный датчик 7, широкополосный",
  "oxygen sensor 7, wide range, current": "кислородный датчик 7, широкополосный, ток",
  "oxygen sensor 7 voltage": "напряжение кислородного датчика 7",
  "oxygen sensor 7 short-term fuel trim": "краткосрочная коррекция по кислородному датчику 7",
  "oxygen sensor 7 lambda": "лямбда кислородного датчика 7",
  "oxygen sensor 7 current": "ток кислородного датчика 7",
  "oxygen sensor 8": "кислородный датчик 8",
  "oxygen sensor 8, wide range": "кислородный датчик 8, широкополосный",
  "oxygen sensor 8, wide range, current": "кислородный датчик 8, широкополосный, ток",
  "oxygen sensor 8 voltage": "напряжение кислородного датчика 8",
  "oxygen sensor 8 short-term fuel trim": "краткосрочная коррекция по кислородному датчику 8",
  "oxygen sensor 8 lambda": "лямбда кислородного датчика 8",
  "oxygen sensor 8 current": "ток кислородного датчика 8",
  "oxygen sensor bank 1 sensor 1 present": "кислородный датчик банк 1 датчик 1 присутствует",
  "oxygen sensor monitor, bank 1 sensor 1": "монитор кислородного датчика, банк 1 датчик 1",
  "oxygen sensor heater monitor, bank 1 sensor 1": "монитор подогревателя кислородного датчика, банк 1 датчик 1",
  "oxygen sensor bank 1 sensor 2 present": "кислородный датчик банк 1 датчик 2 присутствует",
  "oxygen sensor monitor, bank 1 sensor 2": "монитор кислородного датчика, банк 1 датчик 2",
  "oxygen sensor heater monitor, bank 1 sensor 2": "монитор подогревателя кислородного датчика, банк 1 датчик 2",
  "oxygen sensor bank 1 sensor 3 present": "кислородный датчик банк 1 датчик 3 присутствует",
  "oxygen sensor monitor, bank 1 sensor 3": "монитор кислородного датчика, банк 1 датчик 3",
  "oxygen sensor heater monitor, bank 1 sensor 3": "монитор подогревателя кислородного датчика, банк 1 датчик 3",
  "oxygen sensor bank 1 sensor 4 present": "кислородный датчик банк 1 датчик 4 присутствует",
  "oxygen sensor monitor, bank 1 sensor 4": "монитор кислородного датчика, банк 1 датчик 4",
  "oxygen sensor heater monitor, bank 1 sensor 4": "монитор подогревателя кислородного датчика, банк 1 датчик 4",
  "short-term secondary oxygen sensor trim, bank 1": "краткосрочная коррекция по вторичному кислородному датчику, банк 1",
  "long-term secondary oxygen sensor trim, bank 1": "долгосрочная коррекция по вторичному кислородному датчику, банк 1",
  "catalyst monitor, bank 1": "монитор катализатора, банк 1",
  "heated catalyst monitor, bank 1": "монитор подогреваемого катализатора, банк 1",
  "EGR monitor, bank 1": "монитор EGR, банк 1",
  "VVT monitor, bank 1": "монитор VVT, банк 1",
  "secondary air monitor 1": "монитор вторичного воздуха 1",
  "fuel system monitor, bank 1": "монитор топливной системы, банк 1",
  "oxygen sensor bank 2 sensor 1 present": "кислородный датчик банк 2 датчик 1 присутствует",
  "oxygen sensor monitor, bank 2 sensor 1": "монитор кислородного датчика, банк 2 датчик 1",
  "oxygen sensor heater monitor, bank 2 sensor 1": "монитор подогревателя кислородного датчика, банк 2 датчик 1",
  "oxygen sensor bank 2 sensor 2 present": "кислородный датчик банк 2 датчик 2 присутствует",
  "oxygen sensor monitor, bank 2 sensor 2": "монитор кислородного датчика, банк 2 датчик 2",
  "oxygen sensor heater monitor, bank 2 sensor 2": "монитор подогревателя кислородного датчика, банк 2 датчик 2",
  "oxygen sensor bank 2 sensor 3 present": "кислородный датчик банк 2 датчик 3 присутствует",
  "oxygen sensor monitor, bank 2 sensor 3": "монитор кислородного датчика, банк 2 датчик 3",
  "oxygen sensor heater monitor, bank 2 sensor 3": "монитор подогревателя кислородного датчика, банк 2 датчик 3",
  "oxygen sensor bank 2 sensor 4 present": "кислородный датчик банк 2 датчик 4 присутствует",
  "oxygen sensor monitor, bank 2 sensor 4": "монитор кислородного датчика, банк 2 датчик 4",
  "oxygen sensor heater monitor, bank 2 sensor 4": "монитор подогревателя кислородного датчика, банк 2 датчик 4",
  "short-term secondary oxygen sensor trim, bank 2": "краткосрочная коррекция по вторичному кислородному датчику, банк 2",
  "long-term secondary oxygen sensor trim, bank 2": "долгосрочная коррекция по вторичному кислородному датчику, банк 2",
  "catalyst monitor, bank 2": "монитор катализатора, банк 2",
  "heated catalyst monitor, bank 2": "монитор подогреваемого катализатора, банк 2",
  "EGR monitor, bank 2": "монитор EGR, банк 2",
  "VVT monitor, bank 2": "монитор VVT, банк 2",
  "secondary air monitor 2": "монитор вторичного воздуха 2",
  "fuel system monitor, bank 2": "монитор топливной системы, банк 2",
  "oxygen sensor bank 3 sensor 1 present": "кислородный датчик банк 3 датчик 1 присутствует",
  "oxygen sensor monitor, bank 3 sensor 1": "монитор кислородного датчика, банк 3 датчик 1",
  "oxygen sensor heater monitor, bank 3 sensor 1": "монитор подогревателя кислородного датчика, банк 3 датчик 1",
  "oxygen sensor bank 3 sensor 2 present": "кислородный датчик банк 3 датчик 2 присутствует",
  "oxygen sensor monitor, bank 3 sensor 2": "монитор кислородного датчика, банк 3 датчик 2",
  "oxygen sensor heater monitor, bank 3 sensor 2": "монитор подогревателя кислородного датчика, банк 3 датчик 2",
  "oxygen sensor bank 3 sensor 3 present": "кислородный датчик банк 3 датчик 3 присутствует",
  "oxygen sensor monitor, bank 3 sensor 3": "монитор кислородного датчика, банк 3 датчик 3",
  "oxygen sensor heater monitor, bank 3 sensor 3": "монитор подогревателя кислородного датчика, банк 3 датчик 3",
  "oxygen sensor bank 3 sensor 4 present": "кислородный датчик банк 3 датчик 4 присутствует",
  "oxygen sensor monitor, bank 3 sensor 4": "монитор кислородного датчика, банк 3 датчик 4",
  "oxygen sensor heater monitor, bank 3 sensor 4": "монитор подогревателя кислородного датчика, банк 3 датчик 4",
  "short-term secondary oxygen sensor trim, bank 3": "краткосрочная коррекция по вторичному кислородному датчику, банк 3",
  "long-term secondary oxygen sensor trim, bank 3": "долгосрочная коррекция по вторичному кислородному датчику, банк 3",
  "catalyst monitor, bank 3": "монитор катализатора, банк 3",
  "heated catalyst monitor, bank 3": "монитор подогреваемого катализатора, банк 3",
  "EGR monitor, bank 3": "монитор EGR, банк 3",
  "VVT monitor, bank 3": "монитор VVT, банк 3",
  "secondary air monitor 3": "монитор вторичного воздуха 3",
  "fuel system monitor, bank 3": "монитор топливной системы, банк 3",
  "oxygen sensor bank 4 sensor 1 present": "кислородный датчик банк 4 датчик 1 присутствует",
  "oxygen sensor monitor, bank 4 sensor 1": "монитор кислородного датчика, банк 4 датчик 1",
  "oxygen sensor heater monitor, bank 4 sensor 1": "монитор подогревателя кислородного датчика, банк 4 датчик 1",
  "oxygen sensor bank 4 sensor 2 present": "кислородный датчик банк 4 датчик 2 присутствует",
  "oxygen sensor monitor, bank 4 sensor 2": "монитор кислородного датчика, банк 4 датчик 2",
  "oxygen sensor heater monitor, bank 4 sensor 2": "монитор подогревателя кислородного датчика, банк 4 датчик 2",
  "oxygen sensor bank 4 sensor 3 present": "кислородный датчик банк 4 датчик 3 присутствует",
  "oxygen sensor monitor, bank 4 sensor 3": "монитор кислородного датчика, банк 4 датчик 3",
  "oxygen sensor heater monitor, bank 4 sensor 3": "монитор подогревателя кислородного датчика, банк 4 датчик 3",
  "oxygen sensor bank 4 sensor 4 present": "кислородный датчик банк 4 датчик 4 присутствует",
  "oxygen sensor monitor, bank 4 sensor 4": "монитор кислородного датчика, банк 4 датчик 4",
  "oxygen sensor heater monitor, bank 4 sensor 4": "монитор подогревателя кислородного датчика, банк 4 датчик 4",
  "short-term secondary oxygen sensor trim, bank 4": "краткосрочная коррекция по вторичному кислородному датчику, банк 4",
  "long-term secondary oxygen sensor trim, bank 4": "долгосрочная коррекция по вторичному кислородному датчику, банк 4",
  "catalyst monitor, bank 4": "монитор катализатора, банк 4",
  "heated catalyst monitor, bank 4": "монитор подогреваемого катализатора, банк 4",
  "EGR monitor, bank 4": "монитор EGR, банк 4",
  "VVT monitor, bank 4": "монитор VVT, банк 4",
  "secondary air monitor 4": "монитор вторичного воздуха 4",
  "fuel system monitor, bank 4": "монитор топливной системы, банк 4",
  "NOx adsorber monitor, bank 1": "монитор NOx-адсорбера, банк 1",
  "NOx catalyst monitor, bank 1": "монитор NOx-катализатора, банк 1",
  "PM filter monitor, bank 1": "монитор сажевого фильтра, банк 1",
  "engine coolant temperature, sensor 1": "температура охлаждающей жидкости, датчик 1",
  "catalyst temperature, bank 1 sensor 1": "температура катализатора, банк 1 датчик 1",
  "catalyst temperature, bank 1 sensor 2": "температура катализатора, банк 1 датчик 2",
  "exhaust gas temperature, bank 1 sensor 1": "температура отработавших газов, банк 1 датчик 1",
  "exhaust gas temperature, bank 1 sensor 2": "температура отработавших газов, банк 1 датчик 2",
  "exhaust gas temperature, bank 1 sensor 3": "температура отработавших газов, банк 1 датчик 3",
  "exhaust gas temperature, bank 1 sensor 4": "температура отработавших газов, банк 1 датчик 4",
  "intake air temperature, bank 1 sensor 1": "температура воздуха на впуске, банк 1 датчик 1",
  "intake air temperature, bank 1 sensor 2": "температура воздуха на впуске, банк 1 датчик 2",
  "intake air temperature, bank 1 sensor 3": "температура воздуха на впуске, банк 1 датчик 3",
  "NOx adsorber monitor, bank 2": "монитор NOx-адсорбера, банк 2",
  "NOx catalyst monitor, bank 2": "монитор NOx-катализатора, банк 2",
  "PM filter monitor, bank 2": "монитор сажевого фильтра, банк 2",
  "engine coolant temperature, sensor 2": "температура охлаждающей жидкости, датчик 2",
  "catalyst temperature, bank 2 sensor 1": "температура катализатора, банк 2 датчик 1",
  "catalyst temperature, bank 2 sensor 2": "температура катализатора, банк 2 датчик 2",
  "exhaust gas temperature, bank 2 sensor 1": "температура отработавших газов, банк 2 датчик 1",
  "exhaust gas temperature, bank 2 sensor 2": "температура отработавших газов, банк 2 датчик 2",
  "exhaust gas temperature, bank 2 sensor 3": "температура отработавших газов, банк 2 датчик 3",
  "exhaust gas temperature, bank 2 sensor 4": "температура отработавших газов, банк 2 датчик 4",
  "intake air temperature, bank 2 sensor 1": "температура воздуха на впуске, банк 2 датчик 1",
  "intake air temperature, bank 2 sensor 2": "температура воздуха на впуске, банк 2 датчик 2",
  "intake air temperature, bank 2 sensor 3": "температура воздуха на впуске, банк 2 датчик 3",
  "misfire monitor, cylinder 1": "монитор пропусков зажигания, цилиндр 1",
  "misfire monitor, cylinder 2": "монитор пропусков зажигания, цилиндр 2",
  "misfire monitor, cylinder 3": "монитор пропусков зажигания, цилиндр 3",
  "misfire monitor, cylinder 4": "монитор пропусков зажигания, цилиндр 4",
  "misfire monitor, cylinder 5": "монитор пропусков зажигания, цилиндр 5",
  "misfire monitor, cylinder 6": "монитор пропусков зажигания, цилиндр 6",
  "misfire monitor, cylinder 7": "монитор пропусков зажигания, цилиндр 7",
  "misfire monitor, cylinder 8": "монитор пропусков зажигания, цилиндр 8",
  "misfire monitor, cylinder 9": "монитор пропусков зажигания, цилиндр 9",
  "misfire monitor, cylinder 10": "монитор пропусков зажигания, цилиндр 10",
  "misfire monitor, cylinder 11": "монитор пропусков зажигания, цилиндр 11",
  "misfire monitor, cylinder 12": "монитор пропусков зажигания, цилиндр 12",
  "misfire monitor, cylinder 13": "монитор пропусков зажигания, цилиндр 13",
  "misfire monitor, cylinder 14": "монитор пропусков зажигания, цилиндр 14",
  "misfire monitor, cylinder 15": "монитор пропусков зажигания, цилиндр 15",
  "misfire monitor, cylinder 16": "монитор пропусков зажигания, цилиндр 16",
  "engine percent torque, point 1": "крутящий момент в процентах, точка 1",
  "engine percent torque, point 2": "крутящий момент в процентах, точка 2",
  "engine percent torque, point 3": "крутящий момент в процентах, точка 3",
  "engine percent torque, point 4": "крутящий момент в процентах, точка 4",
  "catalyst monitor completions": "завершений монитора катализатора",
  "catalyst monitor completions, bank 1": "завершений монитора катализатора, банк 1",
  "catalyst monitor completions, bank 2": "завершений монитора катализатора, банк 2",
  "catalyst monitor conditions": "условий монитора катализатора",
  "catalyst monitor conditions, bank 1": "условий монитора катализатора, банк 1",
  "catalyst monitor conditions, bank 2": "условий монитора катализатора, банк 2",
  "O2 sensor monitor completions": "завершений монитора кислородного датчика",
  "O2 sensor monitor completions, bank 1": "завершений монитора кислородного датчика, банк 1",
  "O2 sensor monitor completions, bank 2": "завершений монитора кислородного датчика, банк 2",
  "O2 sensor monitor conditions": "условий монитора кислородного датчика",
  "O2 sensor monitor conditions, bank 1": "условий монитора кислородного датчика, банк 1",
  "O2 sensor monitor conditions, bank 2": "условий монитора кислородного датчика, банк 2",
  "EGR monitor completions": "завершений монитора EGR",
  "EGR monitor completions, bank 1": "завершений монитора EGR, банк 1",
  "EGR monitor completions, bank 2": "завершений монитора EGR, банк 2",
  "EGR monitor conditions": "условий монитора EGR",
  "EGR monitor conditions, bank 1": "условий монитора EGR, банк 1",
  "EGR monitor conditions, bank 2": "условий монитора EGR, банк 2",
  "secondary air monitor completions": "завершений монитора вторичного воздуха",
  "secondary air monitor completions, bank 1": "завершений монитора вторичного воздуха, банк 1",
  "secondary air monitor completions, bank 2": "завершений монитора вторичного воздуха, банк 2",
  "secondary air monitor conditions": "условий монитора вторичного воздуха",
  "secondary air monitor conditions, bank 1": "условий монитора вторичного воздуха, банк 1",
  "secondary air monitor conditions, bank 2": "условий монитора вторичного воздуха, банк 2",
  "evaporative system monitor completions": "завершений монитора системы EVAP",
  "evaporative system monitor completions, bank 1": "завершений монитора системы EVAP, банк 1",
  "evaporative system monitor completions, bank 2": "завершений монитора системы EVAP, банк 2",
  "evaporative system monitor conditions": "условий монитора системы EVAP",
  "evaporative system monitor conditions, bank 1": "условий монитора системы EVAP, банк 1",
  "evaporative system monitor conditions, bank 2": "условий монитора системы EVAP, банк 2",
  "secondary O2 sensor monitor completions": "завершений монитора вторичного кислородного датчика",
  "secondary O2 sensor monitor completions, bank 1": "завершений монитора вторичного кислородного датчика, банк 1",
  "secondary O2 sensor monitor completions, bank 2": "завершений монитора вторичного кислородного датчика, банк 2",
  "secondary O2 sensor monitor conditions": "условий монитора вторичного кислородного датчика",
  "secondary O2 sensor monitor conditions, bank 1": "условий монитора вторичного кислородного датчика, банк 1",
  "secondary O2 sensor monitor conditions, bank 2": "условий монитора вторичного кислородного датчика, банк 2",
  "EGR and VVT monitor completions": "завершений монитора EGR и VVT",
  "EGR and VVT monitor completions, bank 1": "завершений монитора EGR и VVT, банк 1",
  "EGR and VVT monitor completions, bank 2": "завершений монитора EGR и VVT, банк 2",
  "EGR and VVT monitor conditions": "условий монитора EGR и VVT",
  "EGR and VVT monitor conditions, bank 1": "условий монитора EGR и VVT, банк 1",
  "EGR and VVT monitor conditions, bank 2": "условий монитора EGR и VVT, банк 2",
  "NMHC catalyst monitor completions": "завершений монитора NMHC-катализатора",
  "NMHC catalyst monitor completions, bank 1": "завершений монитора NMHC-катализатора, банк 1",
  "NMHC catalyst monitor completions, bank 2": "завершений монитора NMHC-катализатора, банк 2",
  "NMHC catalyst monitor conditions": "условий монитора NMHC-катализатора",
  "NMHC catalyst monitor conditions, bank 1": "условий монитора NMHC-катализатора, банк 1",
  "NMHC catalyst monitor conditions, bank 2": "условий монитора NMHC-катализатора, банк 2",
  "NOx catalyst monitor completions": "завершений монитора NOx-катализатора",
  "NOx catalyst monitor completions, bank 1": "завершений монитора NOx-катализатора, банк 1",
  "NOx catalyst monitor completions, bank 2": "завершений монитора NOx-катализатора, банк 2",
  "NOx catalyst monitor conditions": "условий монитора NOx-катализатора",
  "NOx catalyst monitor conditions, bank 1": "условий монитора NOx-катализатора, банк 1",
  "NOx catalyst monitor conditions, bank 2": "условий монитора NOx-катализатора, банк 2",
  "NOx adsorber monitor completions": "завершений монитора NOx-адсорбера",
  "NOx adsorber monitor completions, bank 1": "завершений монитора NOx-адсорбера, банк 1",
  "NOx adsorber monitor completions, bank 2": "завершений монитора NOx-адсорбера, банк 2",
  "NOx adsorber monitor conditions": "условий монитора NOx-адсорбера",
  "NOx adsorber monitor conditions, bank 1": "условий монитора NOx-адсорбера, банк 1",
  "NOx adsorber monitor conditions, bank 2": "условий монитора NOx-адсорбера, банк 2",
  "PM filter monitor completions": "завершений монитора сажевого фильтра",
  "PM filter monitor completions, bank 1": "завершений монитора сажевого фильтра, банк 1",
  "PM filter monitor completions, bank 2": "завершений монитора сажевого фильтра, банк 2",
  "PM filter monitor conditions": "условий монитора сажевого фильтра",
  "PM filter monitor conditions, bank 1": "условий монитора сажевого фильтра, банк 1",
  "PM filter monitor conditions, bank 2": "условий монитора сажевого фильтра, банк 2",
  "exhaust gas sensor monitor completions": "завершений монитора датчика отработавших газов",
  "exhaust gas sensor monitor completions, bank 1": "завершений монитора датчика отработавших газов, банк 1",
  "exhaust gas sensor monitor completions, bank 2": "завершений монитора датчика отработавших газов, банк 2",
  "exhaust gas sensor monitor conditions": "условий монитора датчика отработавших газов",
  "exhaust gas sensor monitor conditions, bank 1": "условий монитора датчика отработавших газов, банк 1",
  "exhaust gas sensor monitor conditions, bank 2": "условий монитора датчика отработавших газов, банк 2",
  "boost pressure monitor completions": "завершений монитора давления наддува",
  "boost pressure monitor completions, bank 1": "завершений монитора давления наддува, банк 1",
  "boost pressure monitor completions, bank 2": "завершений монитора давления наддува, банк 2",
  "boost pressure monitor conditions": "условий монитора давления наддува",
  "boost pressure monitor conditions, bank 1": "условий монитора давления наддува, банк 1",
  "boost pressure monitor conditions, bank 2": "условий монитора давления наддува, банк 2",
  "fuel system monitor completions": "завершений монитора топливной системы",
  "fuel system monitor completions, bank 1": "завершений монитора топливной системы, банк 1",
  "fuel system monitor completions, bank 2": "завершений монитора топливной системы, банк 2",
  "fuel system monitor conditions": "условий монитора топливной системы",
  "fuel system monitor conditions, bank 1": "условий монитора топливной системы, банк 1",
  "fuel system monitor conditions, bank 2": "условий монитора топливной системы, банк 2",
  "Standard OBD-II": "Стандартный OBD-II",
  "Legislated services, SAE J1979": "Законодательные сервисы, SAE J1979",
  "What every OBD-II car answers at the same addresses, JLR or not: current data, fault codes, freeze frame, monitors and vehicle information. Read-only; nothing here clears a code.": "То, что любой автомобиль с OBD-II отвечает по тем же адресам, JLR или нет: текущие данные, коды ошибок, стоп-кадр, мониторы и данные об автомобиле. Только чтение; здесь ничего не стирает коды.",
  "Read everything supported": "Прочитать всё, что поддерживается",
  "Stored codes": "Сохранённые коды",
  "Pending codes": "Ожидающие коды",
  "Permanent codes": "Постоянные коды",
  "Freeze frame": "Стоп-кадр",
  Monitors: "Мониторы",
  "ECU name": "Имя блока",
  "Clear the table": "Очистить таблицу",
  "Connect and verify the adapter, or the bench, first.": "Сначала подключите и проверьте адаптер или стенд.",
  "Not read yet": "Ещё не читали",
  "The module declined:": "Модуль отказал:",
  Unit: "Единица",
  yes: "да",
  no: "нет",
  "raw: the layout is not carried": "сырые байты: раскладка не описана",
  "No fault codes of this kind.": "Кодов ошибок этого вида нет.",
  Monitor: "Монитор",
  Limits: "Пределы",
  passed: "пройдено",
  "outside the limits": "вне пределов",
  "Monitors the module reports:": "Мониторы, о которых сообщает модуль:",
  "Calibration ID": "Идентификатор калибровки",
  "Calibration verification number": "Контрольное число калибровки",
  "ECU serial number": "Серийный номер блока",
  "Standard OBD-II read failed": "Стандартное чтение OBD-II не удалось",
  "The standard OBD-II request cannot be prepared": "Стандартный запрос OBD-II не удаётся подготовить",
  "Load library": "Загрузить библиотеку",

  // Tools: capture
  "Listening…": "Слушаем…",
  "Traffic heard": "Трафик слышен",
  Silent: "Тишина",
  "Not run": "Не выполнялось",
  "Listen only": "Только прослушивание",
  "Bus capture": "Захват шины",
  "Opens one CAN pair of the diagnostic connector in listen-only mode and records what the vehicle broadcasts. Nothing is transmitted; the adapter stays silent on the bus, so the vehicle cannot notice. The result says whether a live bus is on that pair; it cannot say which of the vehicle's buses it is.":
    "Открывает одну CAN-пару диагностического разъёма в режиме только прослушивания и записывает, что передаёт автомобиль. Ничего не передаётся; адаптер молчит на шине, поэтому автомобиль этого не заметит. Результат говорит, есть ли на этой паре живая шина; какая именно из шин автомобиля — сказать не может.",
  Pair: "Пара",
  "Seconds (1–15)": "Секунд (1–15)",
  Listen: "Слушать",
  "Save capture": "Сохранить захват",
  "Connect and verify MongoosePro JLR to enable listening.":
    "Подключите и проверьте MongoosePro JLR, чтобы прослушивание стало доступным.",
  "Capture did not complete": "Захват не завершился",
  "Build: quote it when you report": "Сборка: назовите её в отчёте",
  Frames: "Кадров",
  Identifiers: "Идентификаторов",
  "{distinct} distinct — {standard} standard, {extended} extended frames":
    "разных — {distinct}; стандартных кадров — {standard}, расширенных — {extended}",
  Notes: "Примечания",
  "Frame cap reached.": "Достигнут предел количества кадров.",
  "{count} non-data packets dropped.": "Отброшено пакетов без данных: {count}.",
  "{frames} in {seconds} s ({perSecond}/s)": "{frames} за {seconds} с ({perSecond}/с)",
  "the route's rate": "скорости маршрута",
  "Traffic present on {route} (pins {pins}) at {rate}: about {perSecond} frames/s, {distinct} distinct identifiers. A live bus is on this pair. Which of the vehicle's buses it is cannot be told from listening alone.":
    "На {route} (пины {pins}) на {rate} есть трафик: около {perSecond} кадров/с, разных идентификаторов — {distinct}. На этой паре живая шина. Какая именно из шин автомобиля — по одному прослушиванию сказать нельзя.",
  "No frames heard on {route} (pins {pins}) at {rate} in {seconds} s. Either this pair is silent at that rate — a diagnostic-only CAN behind a gateway carries nothing until a tester speaks — or the rate does not match, or nothing is connected. Listening alone cannot tell these apart.":
    "На {route} (пины {pins}) на {rate} за {seconds} с не услышано ни одного кадра. Либо эта пара молчит на этой скорости — чисто диагностическая CAN за шлюзом ничего не несёт, пока тестер не заговорит, — либо скорость не та, либо ничего не подключено. Одно прослушивание этого не различит.",
  "The frame cap was reached before the time was up; the counts describe the captured part only.":
    "Предел количества кадров достигнут раньше, чем истекло время; подсчёты описывают только захваченную часть.",
  "{count} non-data packets from the adapter were dropped.":
    "Отброшено пакетов адаптера без данных: {count}.",
  Width: "Ширина",

  // Tools: calibration read (F8)
  Ready: "Готово",
  Complete: "Завершено",
  "Adapter required": "Нужен адаптер",
  "Review the adapter connection and save the report for support.":
    "Проверьте подключение адаптера и сохраните отчёт для поддержки.",
  Result: "Результат",
  "Read Calibration ID": "Прочитать Calibration ID",
  "Standard OBD-II read": "Стандартное чтение OBD-II",
  "Engine calibration identifier": "Идентификатор калибровки двигателя",
  "Asks the engine module for its calibration identifier with a standard OBD-II request (mode 09) on hs-can, the same on every car with CAN diagnostics. Nothing is transmitted until you press the button.":
    "Запрашивает у блока управления двигателем идентификатор калибровки стандартным запросом OBD-II (режим 09) по hs-can, одинаковым для всех авто с CAN-диагностикой. Ничего не передаётся, пока вы не нажмёте кнопку.",
  "Save Diagnostic Report": "Сохранить диагностический отчёт",
  "Connect and verify MongoosePro JLR to enable the read.":
    "Подключите и проверьте MongoosePro JLR, чтобы чтение стало доступным.",
};

const dictionaries: Record<Language, Record<string, string>> = { en: {}, ru, uk };

let current: Language = "en";

export function readStoredLanguage(): Language {
  try {
    const stored = window.localStorage.getItem(LANGUAGE_STORAGE_KEY);
    return stored === "uk" || stored === "ru" ? stored : "en";
  } catch {
    return "en";
  }
}

export function setCurrentLanguage(language: Language) {
  current = language;
  try {
    window.localStorage.setItem(LANGUAGE_STORAGE_KEY, language);
  } catch {
    // A browser that refuses storage still gets the language for this session.
  }
}

export function currentLanguage(): Language {
  return current;
}

/** Translate an English string into the current language, filling `{name}` placeholders. */
/**
 * A decoded number as this language writes it. The core hands a value over
 * as text with a decimal point, because that is how the data writes it;
 * Russian and Ukrainian write it with a comma. Only a plain number is
 * touched: an address, a code or a name that merely contains a dot is left
 * exactly as it is.
 */
export function decimalText(value: string): string {
  if (current === "en") return value;
  return /^-?\d+\.\d+$/.test(value.trim()) ? value.replace(".", ",") : value;
}

export function t(text: string, params?: Record<string, string | number>): string {
  const translated = dictionaries[current][text] ?? text;
  if (params === undefined) return translated;
  return translated.replace(/\{(\w+)\}/g, (match, name: string) =>
    name in params ? String(params[name]) : match,
  );
}

/**
 * A decoded parameter's note, in the interface's language.
 *
 * The notes come from the decoder and are this project's own words, not
 * SDD's, so they are translated. Two of them carry numbers the decoder has
 * already put in; those are matched as patterns and rebuilt around the same
 * numbers. Anything unrecognised falls back to its English, as `t` does.
 */
export function parameterNote(note: string): string {
  const bytes = /^the response holds (\d+) byte\(s\); the catalogue places this parameter at bytes (\d+)\.\.(\d+)$/.exec(
    note,
  );
  if (bytes !== null) {
    return t(
      "the response holds {held} byte(s); the catalogue places this parameter at bytes {from}..{to}",
      { held: bytes[1], from: bytes[2], to: bytes[3] },
    );
  }
  // The mileage survey's two notes carry the count of modules and, in one,
  // the figure the catalogue's scale would have given (ADR-0024, amended
  // 2026-12-05).
  const same =
    /^the same count as (\d+) other module\(s\); SDD's data scales it to (\S+)(?: (.+))? for this module; shown as the others read it$/.exec(
      note,
    );
  if (same !== null) {
    const scaled = decimalText(same[2]) + (same[3] === undefined ? "" : ` ${same[3]}`);
    return t(
      "the same count as {modules} other module(s); SDD's data scales it to {scaled} for this module; shown as the others read it",
      { modules: same[1], scaled },
    );
  }
  const lower =
    /^equal to the lower part of the count (\d+) other module\(s\) hold, as a counter that begins again after 65,535 would be; not compared$/.exec(
      note,
    );
  if (lower !== null) {
    return t(
      "equal to the lower part of the count {modules} other module(s) hold, as a counter that begins again after 65,535 would be; not compared",
      { modules: lower[1] },
    );
  }
  // The store the cluster keeps for itself (ADR-0024, amended 2026-12-20).
  const turned =
    /^its three bytes stand the other way round; read so, it is the count (\d+) other module\(s\) hold$/.exec(note);
  if (turned !== null) {
    return t("its three bytes stand the other way round; read so, it is the count {modules} other module(s) hold", {
      modules: turned[1],
    });
  }
  const eitherWay =
    /^its three bytes make (\d+) km one way round and (\d+) km the other; (.+); not compared$/.exec(note);
  if (eitherWay !== null) {
    const ways = { one: grouped(Number(eitherWay[1])), other: grouped(Number(eitherWay[2])) };
    return eitherWay[3].startsWith("neither")
      ? t(
          "its three bytes make {one} km one way round and {other} km the other; neither is the count the other modules hold; not compared",
          ways,
        )
      : t(
          "its three bytes make {one} km one way round and {other} km the other; no count of other modules says which is right; not compared",
          ways,
        );
  }
  return t(note);
}

/**
 * This project's own label for an identification identifier (ADR-0027,
 * decision 5), keyed by the identifier and said in the interface's language.
 * Only identifiers SDD names one way across the fleet have a label; an
 * identifier SDD names differently from module to module (`0xF108` is a
 * software number in one and a network-signal calibration in another) has
 * none, and the caller shows SDD's own name for the row instead.
 */
const PASSPORT_LABELS: Record<string, string> = {
  "0xF103": "Active network configuration",
  "0xF104": "Master network configuration",
  "0xF105": "Vehicle build parameters",
  "0xF106": "Vehicle configuration parameters",
  "0xF111": "Core assembly part number",
  "0xF112": "Assembly part number",
  "0xF113": "Delivery assembly part number",
  "0xF114": "Vehicle information section",
  "0xF162": "Software download specification version",
  "0xF169": "Combined ECU and external hardware part number",
  "0xF16F": "External hardware serial number",
  "0xF180": "Boot software identification",
  "0xF188": "Software part number",
  "0xF18C": "Serial number",
  "0xF190": "VIN held by the module",
  "0xF191": "Hardware part number",
  "0xF194": "System supplier software number",
  "0xF196": "Type approval number",
  "0xF199": "Software part number",
  "0xF1F0": "Mechatronic index number",
};

/** Numbered families: the number is part of the label, not of the key. */
const PASSPORT_NUMBERED: Array<[string, number, string]> = [
  ["0xF120", 2, "Software part number {n}"],
  ["0xF121", 3, "Software part number {n}"],
  ["0xF122", 4, "Software part number {n}"],
  ["0xF123", 5, "Software part number {n}"],
  ["0xF1A5", 6, "Software part number {n}"],
  ["0xF124", 1, "Calibration data {n} part number"],
  ["0xF125", 2, "Calibration data {n} part number"],
  ["0xF126", 3, "Calibration data {n} part number"],
  ["0xF127", 4, "Calibration data {n} part number"],
  ["0xF128", 5, "Calibration data {n} part number"],
  ["0xF1A9", 1, "Hardware configuration {n} part number"],
  ["0xF1AA", 2, "Hardware configuration {n} part number"],
  ["0xF1AB", 3, "Hardware configuration {n} part number"],
  ["0xF1AC", 4, "Hardware configuration {n} part number"],
  ["0xF1AD", 5, "Hardware configuration {n} part number"],
  ["0xF1AE", 6, "Hardware configuration {n} part number"],
  ["0xF1AF", 7, "Hardware configuration {n} part number"],
  ["0xF1B0", 8, "Hardware configuration {n} part number"],
];

export function passportLabel(identifier: string): string | null {
  const key = `0x${identifier.replace(/^0x/i, "").toUpperCase()}`;
  const plain = PASSPORT_LABELS[key];
  if (plain !== undefined) return t(plain);
  const numbered = PASSPORT_NUMBERED.find(([id]) => id === key);
  if (numbered !== undefined) return t(numbered[2], { n: numbered[1] });
  return null;
}

/**
 * Why a live read dropped an entry, in the interface's language. Where the
 * module refused it, `refused` puts its refusal into words (`refusals.ts`).
 */
export function liveReadReason(reason: string, refused: (name: string) => string = (name) => name): string {
  const declined = /^the module declined: (.+)$/.exec(reason);
  if (declined !== null) {
    return t("the module declined: {code}", { code: refused(declined[1]) });
  }
  return t(reason);
}

/**
 * A screen of SDD's text in the language chosen for such text (`ADR-0034`):
 * the Russian the shell sent when Russian is chosen and the library has it,
 * otherwise the English. The lists must be the same length — a screen read
 * half in one language and half in another would be worse than one read
 * wholly in English — so a mismatch falls back rather than interleaving.
 */
export function helpLines(
  texts: Record<string, string[]> | undefined,
  english: string[],
  helpLanguage: HelpLanguage,
): string[] {
  if (helpLanguage === "eng") return english;
  const theirs = texts?.[helpLanguage];
  if (theirs === undefined || theirs.length !== english.length) return english;
  return theirs;
}

export const LanguageContext = createContext<Language>("en");

/**
 * What else the words on the screen turn on: the parameter names, which come
 * after the language does, and the language chosen for SDD's own text. Any
 * other value says that they are other words now.
 */
export const WordsContext = createContext("");

/** The current language, for components that must re-render when it changes, or when the words do. */
export function useLanguage(): Language {
  useContext(WordsContext);
  return useContext(LanguageContext);
}
