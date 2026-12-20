import { useEffect, useRef } from "react";
import { enginesOf, engineWords } from "./engines";
import type { EngineChoice } from "./Overview";
import type { Named } from "./session";
import { T } from "./words";

/**
 * The engine, chosen by the person where the car's number does not settle it
 * and the year had more than one. The list is the owner's table of what that
 * car had in those years.
 */
export function EngineField({ named, choice }: { named: Named; choice: EngineChoice }) {
  const list = useRef<HTMLDivElement>(null);
  const engines = enginesOf(named.car);
  const { open } = choice;
  useEffect(() => {
    if (!open) return;
    const rows = [...(list.current?.querySelectorAll<HTMLElement>(".pickopt") ?? [])];
    (rows.find((row) => row.getAttribute("aria-current") === "true" && row.dataset.engine !== "") ?? rows[1] ?? rows[0])?.focus();
  }, [open]);
  // A number that named its engine has settled it.
  if (engines.length < 2 || (named.engine !== null && !named.chosen && named.decoded?.suggestedPowertrain != null)) return null;
  const rows = [null, ...engines];
  return (
    <div className="engfield">
      <div className="eyebrow lvlabel" id="engl-hero">
        {T("Двигун")}
      </div>
      <button
        className="pickbtn engbtn"
        type="button"
        aria-expanded={open}
        aria-controls="englist-hero"
        aria-labelledby="engl-hero engv-hero"
        onClick={choice.toggle}
      >
        <span id="engv-hero">{named.engine === null ? T("не визначено") : engineWords(named.engine)}</span>
        <span aria-hidden="true">▾</span>
      </button>
      {open ? (
        <div className="englist" id="englist-hero" role="group" aria-labelledby="engt-hero" ref={list}>
          <div className="pickhead">
            <h3 id="engt-hero">{T("Оберіть двигун")}</h3>
            <button className="pickclose" type="button" aria-label={T("Закрити список")} onClick={choice.close}>
              ×
            </button>
          </div>
          {rows.map((engine) => (
            <button
              className="pickopt"
              type="button"
              key={engine?.id ?? ""}
              data-engine={engine?.id ?? ""}
              aria-current={(engine?.id ?? null) === (named.engine?.id ?? null) ? "true" : undefined}
              onPointerOver={() => choice.look(engine)}
              onFocus={() => choice.look(engine)}
              onClick={() => choice.choose(engine)}
            >
              {engine === null ? T("не визначено") : engineWords(engine)}
            </button>
          ))}
        </div>
      ) : null}
    </div>
  );
}
