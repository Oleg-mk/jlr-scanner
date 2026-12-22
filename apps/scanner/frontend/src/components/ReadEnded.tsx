import { useEffect, useRef } from "react";
import type { CcfReadSnapshot } from "../ccf";
import { t, useLanguage } from "../i18n";
import type { MileageSurveySnapshot } from "../mileage";
import type { ModulePassportSnapshot } from "../passport";
import { grouped, unitLabel } from "../units";
import type { CheckEnd } from "../useNetworkCheckController";

/**
 * A read of the whole car that has ended, with what it came to.
 *
 * The rule (2026-12-17, the first tester's remark, agreed with the owner): a
 * read whose result appears out of sight of the button that began it says
 * that it has ended, and leads there. One whose answer stands beside its
 * button - the modules behind a gateway, the battery key - does not.
 */
export type EndedRead =
  | { read: "CHECK"; end: CheckEnd }
  | { read: "MILEAGE"; snapshot: MileageSurveySnapshot }
  | { read: "PASSPORTS"; snapshot: ModulePassportSnapshot }
  | { read: "CONFIGURATION"; snapshot: CcfReadSnapshot };

interface Words {
  title: string;
  lines: string[];
  /** The way to the result: the words on the key, and the panel's heading. */
  show: { label: string; heading: string } | null;
}

/** The list of what the car answered, by its heading. */
export const FAULT_SUMMARY_HEADING = "fault-summary-title";

function checkWords({ asked, answered, refused, codes, withCodes, cableLost }: CheckEnd): Words {
  const lines = [
    cableLost !== null
      ? t("The cable was disconnected. {done} of {total} modules were asked.", {
          done: cableLost.done,
          total: cableLost.total,
        })
      : t("{answered} of {asked} modules answered.", { answered, asked }),
  ];
  // A refusal gave no codes: it is not a module without them (2026-12-22).
  if (refused > 0) lines.push(t("Refused to give their codes: {refused}.", { refused }));
  if (codes > 0) {
    lines.push(t("Fault codes: {codes}, modules with codes: {modules}.", { codes, modules: withCodes }));
  } else if (answered > 0) {
    lines.push(refused > 0 ? t("No fault codes were found in the modules that gave them.") : t("No fault codes were found."));
  }
  return {
    title: cableLost !== null ? t("The check stopped") : t("The check is complete"),
    lines,
    show: codes > 0 ? { label: t("Show the codes"), heading: FAULT_SUMMARY_HEADING } : null,
  };
}

function words(ended: EndedRead): Words {
  if (ended.read === "CHECK") return checkWords(ended.end);
  const { error } = ended.snapshot;
  const why = error !== null ? [t(error.message)] : [];
  switch (ended.read) {
    case "MILEAGE": {
      const { asked, planned, answered, highest, unit, highestModule } = ended.snapshot;
      return {
        title: error !== null ? t("The mileage was not read") : t("The mileage is read"),
        lines:
          error !== null
            ? why
            : [
                t("{asked} of {planned} module reads, {answered} answered", { asked, planned, answered }),
                ...(highest !== null
                  ? [
                      t("The highest reading on this car: {value} {unit}, from {module}", {
                        value: grouped(highest),
                        unit: unitLabel(unit),
                        module: highestModule ?? "",
                      }),
                    ]
                  : []),
              ],
        show: { label: t("Show the mileage"), heading: "mileage-title" },
      };
    }
    case "PASSPORTS": {
      const { asked, planned, modules, answered } = ended.snapshot;
      return {
        title: error !== null ? t("The module passports were not read") : t("The module passports are read"),
        lines:
          error !== null
            ? why
            : [
                t("{asked} of {planned} identifier reads over {modules} modules, {answered} answered", {
                  asked,
                  planned,
                  modules,
                  answered,
                }),
              ],
        show: { label: t("Show the passports"), heading: "passport-title" },
      };
    }
    case "CONFIGURATION": {
      const { asked, planned, answered } = ended.snapshot;
      return {
        title: error !== null ? t("The configuration was not read") : t("The configuration is read"),
        lines:
          error !== null
            ? why
            : [t("{asked} of {planned} block reads, {answered} answered", { asked, planned, answered })],
        show: { label: t("Show the configuration"), heading: "ccf-title" },
      };
    }
  }
}

interface ReadEndedProps {
  ended: EndedRead;
  /** Goes to the panel with this heading. */
  onShow: (heading: string) => void;
  onClose: () => void;
}

/** One window, two keys: to the result, or away. Escape is the same as away. */
export function ReadEnded({ ended, onShow, onClose }: ReadEndedProps) {
  useLanguage();
  const first = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    first.current?.focus();
  }, []);
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  const { title, lines, show } = words(ended);
  return (
    <div className="modal-backdrop" role="presentation">
      <div className="modal" role="dialog" aria-modal="true" aria-labelledby="read-ended-title">
        <h3 id="read-ended-title" className="modal-title">
          {title}
        </h3>
        <div className="modal-body">
          {lines.map((line) => (
            <p key={line}>{line}</p>
          ))}
        </div>
        <div className="modal-actions">
          <button
            ref={show === null ? first : undefined}
            className="button button--quiet"
            type="button"
            onClick={onClose}
          >
            {t("Close")}
          </button>
          {show !== null ? (
            <button
              ref={first}
              className="button button--primary"
              type="button"
              onClick={() => onShow(show.heading)}
            >
              {show.label}
            </button>
          ) : null}
        </div>
      </div>
    </div>
  );
}
