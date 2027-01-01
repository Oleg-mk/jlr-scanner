import type { Refusal } from "./cloud";
import type { SessionState, Trouble } from "./session";
import { decimal, T, W } from "./words";

/** What is missing now, and what the person does about it: the overview's plate and a closed page's step say the same. */
export interface Ask {
  title: string;
  words: string;
  /** What a key of ours does about it: asks again, or switches the model's ignition on. */
  key: "bring" | "ask" | "ignition" | null;
  /** The code of our letter is typed, on the overview. */
  code: boolean;
  /** What was asked and what came back is in the session's file: where the car is not known, we need it most (2026-12-26). */
  file: boolean;
}

/** Why our server did not give the data, and what the person does about it. */
const WHY: Record<Refusal, string> = {
  offline: W("Сервер не відповідає. Перевірте інтернет і спробуйте ще раз."),
  unknown: W("Такого коду немає. Звірте його з кодом у листі."),
  ended: W("Цей код уже не діє. Напишіть нам, і ми дамо новий."),
  clock: W("На цьому комп’ютері неправильна дата, тому дані не відкриваються. Виправте її і спробуйте ще раз."),
  disk: W("Дані не вдалося записати на цей комп’ютер. Перевірте, чи є вільне місце, і спробуйте ще раз."),
  server: W("Сервер відповів не так, як мав. Спробуйте ще раз за кілька хвилин."),
  edition: W("Сервер відповів не так, як мав. Спробуйте ще раз за кілька хвилин."),
  model: W("Цей код не відкриває даних для такого авто. Напишіть нам, якщо вони вам потрібні."),
};

/** A cable that is in the way: in a word on the top line, and on the plate with what the person does about it. */
const CABLE: Record<Exclude<Trouble, "model">, { word: string; title: string; words: string }> = {
  busy: {
    word: W("зайнятий"),
    title: W("Кабель зайнятий"),
    words: W("Ним користується інша програма. Закрийте її, далі все відбудеться само."),
  },
  silent: {
    word: W("не відповідає"),
    title: W("Кабель не відповідає"),
    words: W("Кабель є, але під’єднатися не вдалося. Вийміть його з комп’ютера і вставте знову."),
  },
  unseen: {
    word: W("не знайдено"),
    title: W("Не вдалося перевірити, чи є кабель"),
    words: W("Перезапустіть комп’ютер і відкрийте ProwlOne DX знову."),
  },
};
const inTheWay = ({ trouble }: SessionState) => (trouble === null || trouble === "model" ? null : CABLE[trouble]);

/** How the cable stands, for the top line. */
export const cableWord = (state: SessionState): string => (state.connected ? T("підключено") : T(inTheWay(state)?.word ?? W("не знайдено")));

const megabytes = (bytes: number): string => T("Завантажено {n} МБ.", { n: decimal((bytes / 1_000_000).toFixed(1)) });

/** The models a code opens, by the names a person knows them by. */
function opensOnly(programmes: string[], { cars }: SessionState): string {
  const models = [...new Set(cars.filter((car) => programmes.includes(car.programme)).map((car) => car.model))];
  return T("Ваш код відкриває: {models}. Якщо вам потрібна й ця модель, напишіть нам.", { models: models.join(", ") });
}

export function askOf(state: SessionState): Ask {
  const { data, stage, naming, model, supply, part, came, trouble } = state;
  const says = (title: string, words: string, more: Partial<Ask> = {}): Ask => ({ title, words, key: null, code: false, file: false, ...more });
  if (data.state === "absent") {
    return says(
      T("Введіть код доступу"),
      T("Код є в листі від ProwlOne. За ним застосунок завантажить дані вашого авто, і воно перевірятиметься й без інтернету. На сервер ідуть лише код, модель і версія застосунку, без VIN."),
      { code: true },
    );
  }
  if (data.state === "withheld") return says(T("Даних ще немає"), T(WHY[data.why]), { code: true });
  if (data.state === "refused") {
    return says(
      T("Даних ще немає"),
      T("Обраний файл не підійшов. Візьміть той, який ви отримали від ProwlOne, таким, як він прийшов, або введіть код доступу."),
      { code: true },
    );
  }
  if (data.state === "coming") return says(T("Завантажую дані"), `${T("Це кілька мегабайтів.")} ${megabytes(came)}`);
  if (part !== null) {
    const name = part.named.car.model;
    if (part.why === null) {
      return says(T("Завантажую дані: {model}", { model: name }), `${T("Для кожної моделі це потрібно один раз.")} ${megabytes(came)}`);
    }
    const why = part.why === "model" && part.models !== null ? opensOnly(part.models, state) : T(WHY[part.why]);
    return says(T("{model}: даних ще немає", { model: name }), why, { key: "bring" });
  }
  // The model of a car is put together of its data: the cable is not what is waited for.
  if (stage === 0 && model !== null) {
    return trouble === null
      ? says(T("Під’єдную цифрову модель"), T("Зачекайте кілька секунд."))
      : says(T("Цифрову модель не під’єднано"), T("Спробуйте ще раз або виберіть інше авто."), { key: "bring" });
  }
  if (stage === 0 || !state.connected) {
    const cable = inTheWay(state);
    if (cable !== null) return says(T(cable.title), T(cable.words));
    return says(
      T("Під’єднайте кабель"),
      T("MongoosePro JLR — у діагностичний роз’єм під панеллю з боку водія. Далі все відбудеться само."),
    );
  }
  if (naming === "stranger") {
    return says(
      T("Такого авто в даних немає"),
      T("Авто назвало свій VIN: {vin}. Якщо ви знаєте модель і рік, виберіть їх ліворуч зі списку.", { vin: state.stranger ?? "" }),
      { file: model === null },
    );
  }
  if (model === null && supply === "none") {
    return says(
      T("Вставте кабель у діагностичний роз’єм авто"),
      T("Роз’єм — під панеллю з боку водія. Якщо кабель уже там, акумулятор розряджений повністю."),
    );
  }
  if (model === null && naming === "silent") {
    return says(
      T("Увімкніть запалювання"),
      T("Авто не відповідає. Увімкніть запалювання, двигун заводити не треба, і спробуйте ще раз. Авто старше 2006 року можна вибрати ліворуч зі списку."),
      { key: "ask", file: true },
    );
  }
  // The model's is on: it is being read, and nothing is waited for from the person.
  if (model?.ignition) return says(T("Запалювання ввімкнено"), T("Читаю номер кузова."));
  return says(
    T("Увімкніть запалювання"),
    T("Двигун заводити не треба. Щойно запалювання ввімкнеться, ProwlOne DX прочитає номер кузова і конфігурацію авто."),
    { key: model === null ? null : "ignition" },
  );
}
