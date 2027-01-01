import { useEffect, useRef } from "react";
import { engineRows, enginesOf, engineWords } from "./engines";
import type { EngineChoice } from "./Overview";
import { Sign } from "./parts";
import type { Named } from "./session";
import { T } from "./words";

/** The engines the car had in its years, each a key: from the owner's table. */
export const EngineRows = ({ named, choice }: { named: Named; choice: EngineChoice }) =>
  engineRows(named.car).map(({ engine, words }) => (
    <button
      className="pickopt"
      type="button"
      key={engine.id}
      aria-current={engine.id === named.engine?.id ? "true" : undefined}
      onPointerOver={() => choice.look(engine)}
      onFocus={() => choice.look(engine)}
      onClick={() => choice.choose(engine)}
    >
      {words}
    </button>
  ));

/**
 * The engine, chosen by the person where the car's number does not settle it and the year had more than one. While it is
 * not chosen nothing else is done with the car (2026-12-27), and its key is the page's gold one.
 */
export function EngineField({ named, choice, awaited = false }: { named: Named; choice: EngineChoice; awaited?: boolean }) {
  const list = useRef<HTMLDivElement>(null);
  const { open } = choice;
  useEffect(() => {
    if (!open) return;
    const rows = [...(list.current?.querySelectorAll<HTMLElement>(".pickopt") ?? [])];
    (rows.find((row) => row.getAttribute("aria-current") === "true") ?? rows[0])?.focus();
  }, [open]);
  // A number that named its engine has settled it.
  if (enginesOf(named.car).length < 2 || (named.engine !== null && !named.chosen && named.decoded?.suggestedPowertrain != null)) return null;
  return (
    <div className="engfield">
      <div className="eyebrow lvlabel" id="engl-hero">
        {T("Двигун")}
      </div>
      <button
        className={awaited ? "pickbtn engbtn awaited" : "pickbtn engbtn"}
        type="button"
        aria-expanded={open}
        aria-controls="englist-hero"
        aria-labelledby="engl-hero engv-hero"
        onClick={choice.toggle}
      >
        <span id="engv-hero">{named.engine === null ? T("Виберіть двигун") : engineWords(named.engine)}</span>
        <span aria-hidden="true">▾</span>
      </button>
      {open ? (
        <div className="englist" id="englist-hero" role="group" aria-labelledby="engt-hero" ref={list}>
          <div className="pickhead">
            <h3 id="engt-hero">{T("Оберіть двигун")}</h3>
            <Sign className="pickclose" says={T("Закрити список")} onClick={choice.close}>
              ×
            </Sign>
          </div>
          <EngineRows named={named} choice={choice} />
        </div>
      ) : null}
    </div>
  );
}
