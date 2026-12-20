import { useEffect, useState } from "react";
import { dataText, t, useLanguage } from "../i18n";
import type { ModuleSurveyEntry } from "../library";
import {
  createSubNetworkSnapshot,
  type SubNetworkModuleRead,
  type SubNetworkReadSnapshot,
} from "../subNetworkRead";
import { notListed, type ConfigurationWord } from "../networkMap";
import { refusalText } from "../refusals";
import { ConfirmDialog } from "./ConfirmDialog";

interface GatewayReadingProps {
  /** The modules of one lane that sit behind a gateway this can open. */
  modules: ModuleSurveyEntry[];
  snapshot: SubNetworkReadSnapshot;
  /** What the car's configuration says of a module, once it is read (ADR-0046). */
  configuration?: (ecuFamily: string) => ConfigurationWord | undefined;
  adapterReady: boolean;
  /** Something else is using the adapter. */
  busy: boolean;
  /** The service mode of this session (ADR-0036). */
  serviceMode: boolean;
  /** Its consent is being asked for. */
  consentOpen: boolean;
  /** Asks for the service mode's own consent. */
  onAskServiceMode: () => void;
  /** Reads the sub-network of these modules, as the data names it. */
  onStart: (subNetwork: string) => void;
  onStop: () => void;
}

/** Why one module of the run has nothing to show, in a sentence; none where it has. */
function nothingRead(
  row: SubNetworkModuleRead,
  module: ModuleSurveyEntry | undefined,
  configuration: ConfigurationWord | undefined,
): string | null {
  const gateway = row.gateway;
  switch (row.outcome) {
    case "NOT_PASSED_ON":
      return row.refusal !== null
        ? t("{gateway} did not pass the request on: {refusal}.", { gateway, refusal: refusalText(row.refusal) })
        : t("{gateway} did not pass the request on.", { gateway });
    case "GATEWAY_SILENT":
      return t("{gateway} did not answer.", { gateway });
    case "GATEWAY_ANSWERED":
      return t("{gateway} answered for itself, so nothing is known of this module.", { gateway });
    case "NOT_LISTED":
      return module === undefined ? null : notListed(module, gateway, configuration).detail;
    case "FAILED":
      return row.read.error !== null ? t(row.read.error.message) : t("The read failed before an answer.");
    default:
      return null;
  }
}

/**
 * The modules behind a gateway, read from the lane they stand in (ADR-0036,
 * amendment of 2026-12-17). No check reaches them: the gateway passes a
 * request on only when it is told to, so reading them is an operation of the
 * service mode with a question of its own. Without the service mode the same
 * button asks for it first and goes on once it is given.
 */
export function GatewayReading({
  modules,
  snapshot: latest,
  configuration,
  adapterReady,
  busy,
  serviceMode,
  consentOpen,
  onAskServiceMode,
  onStart,
  onStop,
}: GatewayReadingProps) {
  const language = useLanguage();
  // The person wants this read; the question itself waits for the mode, and a
  // consent that was declined takes the wish with it.
  const [wanted, setWanted] = useState(false);
  const [asking, setAsking] = useState(false);
  useEffect(() => {
    if (!wanted) return;
    if (serviceMode) {
      setWanted(false);
      setAsking(true);
    } else if (!consentOpen) {
      setWanted(false);
    }
  }, [consentOpen, serviceMode, wanted]);

  // A car may have more than one such network: each lane tells of its own run.
  const subNetwork = modules[0]?.logicalNetwork ?? "";
  const snapshot = latest.subNetwork === subNetwork ? latest : createSubNetworkSnapshot();
  const running = snapshot.state === "RUNNING";
  const gateway = Array.from(
    new Set(modules.map((module) => module.gateway?.gatewayFamily ?? "").filter((name) => name !== "")),
  ).join(", ");
  const count = modules.length;
  const said = snapshot.modules
    .map((row) => ({
      ecuFamily: row.ecuFamily,
      why: nothingRead(
        row,
        modules.find((module) => module.ecuFamily === row.ecuFamily),
        configuration?.(row.ecuFamily),
      ),
    }))
    .filter((row): row is { ecuFamily: string; why: string } => row.why !== null);

  const status = (): string => {
    if (running) {
      // The gateway itself is read first, as any module is.
      if (snapshot.current === null && snapshot.asked === 0) return t("Reading…");
      return snapshot.current !== null
        ? t("Reading {module} through {gateway}…", { module: snapshot.current, gateway })
        : t("{gateway} is left alone for a moment…", { gateway });
    }
    const why = snapshot.error !== null ? `${t(snapshot.error.message)}.` : null;
    if (snapshot.asked > 0) {
      const answered = t("{answered} of {asked} modules behind {gateway} answered.", {
        answered: snapshot.answered,
        asked: snapshot.asked,
        gateway,
      });
      return why === null ? answered : `${answered} ${why}`;
    }
    if (why !== null) return why;
    return serviceMode ? "" : t("The service mode is asked for first.");
  };

  return (
    <div className="lane-operation">
      <div className="mode-operation">
        {running ? (
          <button className="button button--secondary" type="button" onClick={onStop}>
            {t("Stop after this module ({done}/{total})", { done: snapshot.asked, total: snapshot.planned })}
          </button>
        ) : (
          <button
            className="button button--service"
            type="button"
            disabled={!adapterReady || busy || latest.state === "RUNNING"}
            onClick={() => {
              if (serviceMode) {
                setAsking(true);
              } else {
                setWanted(true);
                onAskServiceMode();
              }
            }}
          >
            {t("Read these modules ({count})", { count })}
          </button>
        )}
        <span className="button-hint" role="status">
          {status()}
        </span>
      </div>
      {said.length > 0 ? (
        <ul className="clear-outcome-codes">
          {said.map((row) => (
            <li key={row.ecuFamily}>
              <strong>{row.ecuFamily}</strong> — {row.why}
            </li>
          ))}
        </ul>
      ) : null}
      {asking ? (
        <ConfirmDialog
          title={t("Read the modules behind {gateway}", { gateway })}
          confirmLabel={t("Read {count} modules", { count })}
          cancelLabel={t("Cancel")}
          onConfirm={() => {
            setAsking(false);
            onStart(subNetwork);
          }}
          onCancel={() => setAsking(false)}
        >
          <p>{t("Operation: read the modules behind a gateway · class SERVICE_ROUTINE")}</p>
          <ul className="clear-outcome-codes">
            {modules.map((module) => {
              const name = dataText(module.names, module.name, language);
              return (
                <li key={module.ecuFamily}>
                  <strong>{module.ecuFamily}</strong>
                  {name !== null ? ` — ${name}` : ""}
                </li>
              );
            })}
          </ul>
          <p>
            {t(
              "{gateway} is told to pass the requests on to one module, the module's part number and fault codes are read, and {gateway} is told to stop. Then the next module.",
              { gateway },
            )}
          </p>
          <p>{t("Nothing is written to any module and no code is cleared.")}</p>
          <p>{t("The car stands still, the ignition is on, the engine is off.")}</p>
        </ConfirmDialog>
      ) : null}
    </div>
  );
}
