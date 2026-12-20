import { useEffect, useState, type CSSProperties } from "react";
import emblem from "../../../../look/brand/prowlone-256.png";
import { t, useLanguage } from "../i18n";
import { tileRows } from "../tileRows";
import { bodyImageUrl, type BodyType } from "../vehicleBody";
import type { SessionStep } from "../sessionReport";

export interface RailVehicle {
  title: string;
  details: string[];
  /** The body the car is drawn as, when known; its image is the fallback for `image`. */
  body: BodyType | null;
  /** The owner's picture of this model, when there is one. */
  image: string | null;
  /** The engine, once it is chosen, with the owner's picture of it where it is known which. */
  engine: { name: string; image: string | null } | null;
}

interface SessionPanelProps {
  steps: SessionStep[];
  /** Bring the section that holds this step into view. */
  onJump: (stepId: SessionStep["id"]) => void;
  /** The vehicle of the session, once described; drawn under the steps. */
  vehicle: RailVehicle | null;
}

/**
 * The owner's picture of the model; failing that, the image for the body
 * type; failing that, and until a car is chosen, the application's own
 * emblem, as ProwlOne DX has it: no manufacturer's sign stands anywhere here
 * (the owner, 2026-12-20). A source that does not load is skipped for the
 * next one.
 */
function VehicleArt({ image, body }: { image: string | null; body: BodyType | null }) {
  const sources = [image, body === null ? null : bodyImageUrl(body)].filter(
    (source): source is string => source !== null,
  );
  const [failed, setFailed] = useState<string[]>([]);
  useEffect(() => {
    setFailed([]);
  }, [image, body]);
  const source = sources.find((candidate) => !failed.includes(candidate));
  if (source !== undefined) {
    return (
      <img
        className="side-car__picture"
        src={source}
        alt=""
        onError={() => setFailed((known) => [...known, source])}
      />
    );
  }
  return <img className="side-car__emblem" src={emblem} width={116} height={116} alt="" />;
}

/**
 * The chosen engine: the owner's picture of it, and the outline of an engine
 * where SDD's word stands for two and nothing says which, as ProwlOne DX has
 * it. A picture that does not load gives way to the outline too.
 */
function EngineArt({ image }: { image: string | null }) {
  const [failed, setFailed] = useState<string | null>(null);
  if (image !== null && image !== failed) {
    return <img className="side-car__engine" src={image} alt="" onError={() => setFailed(image)} />;
  }
  return (
    <svg className="side-car__outline" viewBox="0 0 24 24" aria-hidden="true">
      <path d="M4 10v7M2 13.5h2M4 11h2.5l2-2H16l2 2.5h1.5V11H22v7h-2.5v-1.5H18L16 19H9l-2.5-2.5H4M9.5 9V6.5M7.5 6.5h6M13 9V6.5" />
    </svg>
  );
}

const stateLabel: Record<SessionStep["state"], string> = {
  done: "Done",
  next: "Next",
  todo: "To do",
};

/** The steps of the session, as the menu of the side column, and the car under them. */
export function SessionPanel({ steps, onJump, vehicle }: SessionPanelProps) {
  useLanguage();
  const next = steps.find((step) => step.state === "next");
  const inRow = tileRows(steps.length, 3);
  return (
    <>
      <nav className="side-steps" aria-labelledby="session-title">
        <h2 className="eyebrow" id="session-title">
          {t("One session, one report")}
        </h2>
        <ol className="session-steps">
          {steps.map((step, index) => (
            <li
              key={step.id}
              className={`session-step session-step--${step.state}`}
              style={{ "--of-three": 12 / inRow[index] } as CSSProperties}
            >
              <button
                type="button"
                className="session-step-button"
                onClick={() => onJump(step.id)}
                title={`${t("Go to step {index}", { index: index + 1 })}. ${step.hint}`}
              >
                <span className="session-step-index" aria-hidden="true">
                  {index + 1}
                </span>
                <span className="session-step-title">
                  {step.title}
                  {step.optional ? (
                    <span className="session-step-optional"> {t("optional")}</span>
                  ) : null}
                </span>
                {/* A tick for what is done and a word for what is next; what is
                    ahead says nothing, its ring is faint. */}
                <span
                  className="session-step-state"
                  aria-label={`${step.title}: ${stateLabel[step.state]}`}
                >
                  {step.state === "done" ? "✓" : step.state === "next" ? t(stateLabel.next) : ""}
                </span>
              </button>
            </li>
          ))}
        </ol>
        {next ? null : (
          <p className="side-steps__end">
            {t("Everything recorded. Save the report and send it with the tester programme.")}
          </p>
        )}
      </nav>
      {/* The car, and under it the engine once it is chosen: both stay (the
          owner, 2026-12-20). */}
      <div className="side-car" aria-live="polite">
        <div className="side-car__plate">
          <VehicleArt image={vehicle?.image ?? null} body={vehicle?.body ?? null} />
          {vehicle ? (
            <>
              <strong className="side-car__name">{vehicle.title}</strong>
              {vehicle.details.map((detail) => (
                <span className="side-car__detail" key={detail}>
                  {detail}
                </span>
              ))}
              {vehicle.engine === null ? null : (
                <>
                  <EngineArt image={vehicle.engine.image} />
                  <span className="side-car__detail">{vehicle.engine.name}</span>
                </>
              )}
            </>
          ) : (
            <span className="side-car__detail">{t("Not chosen yet")}</span>
          )}
        </div>
      </div>
    </>
  );
}
