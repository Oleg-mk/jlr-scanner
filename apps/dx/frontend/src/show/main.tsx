import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { putOn, storedLook } from "../../../../look/day";
import { startFrame } from "../../../../look/frame";
import "../../../../look/look.css";
import { App } from "../App";
import "../dx.css";
import { CarSession } from "../session";
import { language, LANGUAGES, setLanguage, T } from "../words";
import { Narrow } from "./Narrow";
import { recordedCore, unfolded } from "./recorded";
import { beShow, isShown, type Show } from "./show";
import "./show.css";

/**
 * The show (ADR-0066): the window of the program on a page of the site. The page says where the recording is, for it is not in
 * the public repository, and in which language it is itself.
 */
putOn(storedLook());
startFrame();
// On paper the day, as in the program.
window.addEventListener("beforeprint", () => putOn("day"));
window.addEventListener("afterprint", () => putOn(storedLook()));
const root = document.getElementById("root");
if (root === null) throw new Error("Root element not found");
const spoken = LANGUAGES.find(({ id }) => id === document.documentElement.lang);
if (spoken !== undefined) setLanguage(spoken.id);

type Written = Parameters<typeof unfolded>[0] & { show: Show };

async function begin(at: HTMLElement): Promise<void> {
  const answer = await fetch(at.dataset.recording ?? "");
  if (!answer.ok) throw new Error(String(answer.status));
  const written = (await answer.json()) as Written;
  beShow(written.show);
  const session = new CarSession(recordedCore(unfolded(written)));
  // The model is put on by itself, with its ignition on: what is seen first is its check.
  const leave = session.subscribe(() => {
    const { data, cars } = session.getState();
    const car = cars.find(isShown);
    if (data.state !== "ready" || car === undefined) return;
    leave();
    void session.connectModel(car);
    void session.switchIgnition(true);
  });
  // Each language has its own page of the site, and the window changes the language by itself.
  new MutationObserver(() => {
    document.title = T("ProwlOne DX у браузері");
    window.history.replaceState(null, "", `/${language()}/try`);
  }).observe(document.documentElement, { attributeFilter: ["lang"] });
  createRoot(at).render(
    <StrictMode>
      <App session={session} />
      <Narrow />
    </StrictMode>,
  );
}

begin(root).catch(() => {
  const words = document.createElement("p");
  words.textContent = T("Показ не завантажився. Оновіть сторінку.");
  root.replaceChildren(words);
});
