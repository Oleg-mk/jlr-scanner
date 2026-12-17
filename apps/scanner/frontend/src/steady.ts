import {
  createElement,
  memo,
  useInsertionEffect,
  useRef,
  useState,
  type ComponentType,
  type ReactElement,
} from "react";

type Handler = (...args: unknown[]) => unknown;

/**
 * A panel that is drawn again only when something it was given has changed.
 *
 * The page holds every state there is, so any step of anything drew all of
 * it: for each module of a check the whole page twice, and most of the page
 * is the list of the live reading, which a check does not touch. Slowed to an
 * old laptop's pace that took longer than the modules' answers (2026-12-17).
 *
 * The page hands its panels new functions at every drawing. Each is passed on
 * as one function for as long as the panel lives, which does what the latest
 * drawing of the page said, so a handler never makes a panel draw again and
 * is never out of date. A panel that says anything takes the words from
 * `useLanguage`, and is drawn again when they change.
 */
export function steady<Props extends object, Drawn extends ReactElement | null>(
  Panel: (props: Props) => Drawn,
): (props: Props) => Drawn {
  const Kept = memo(Panel) as unknown as ComponentType<Props>;

  function Steady(props: Props) {
    const latest = useRef(props);
    // Before any effect of the panel runs: one of them may call a handler.
    useInsertionEffect(() => {
      latest.current = props;
    });
    const [handlers] = useState(() => new Map<keyof Props, Handler>());
    const given = { ...props };
    for (const name of Object.keys(props) as (keyof Props)[]) {
      if (typeof props[name] !== "function") continue;
      let handler = handlers.get(name);
      if (handler === undefined) {
        handler = (...args) => (latest.current[name] as Handler)(...args);
        handlers.set(name, handler);
      }
      given[name] = handler as Props[typeof name];
    }
    return createElement(Kept, given);
  }

  return Steady as (props: Props) => Drawn;
}

/** Whether two pieces of plain data say the same, one for one. */
export function saysTheSame(one: unknown, other: unknown): boolean {
  return JSON.stringify(one) === JSON.stringify(other);
}

/**
 * The same object for as long as it says the same. What the page puts
 * together at every drawing is a new object each time, and news to a panel
 * only when something in it is. For plain data.
 */
export function useSame<Value>(value: Value): Value {
  const held = useRef(value);
  if (!saysTheSame(held.current, value)) held.current = value;
  return held.current;
}
