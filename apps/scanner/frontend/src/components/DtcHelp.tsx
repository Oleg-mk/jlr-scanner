import { useEffect, useState } from "react";
import {
  defaultDtcHelpClient,
  type DtcHelpClient,
  type DtcHelpRequest,
  type DtcHelpSnapshot,
} from "../dtcHelp";
import { useHelpLanguage } from "../helpLanguage";
import { helpLines, t, useLanguage } from "../i18n";
import type { VehicleDescription } from "../library";
import type { DtcSummary } from "../moduleRead";
import { HelpLanguageSwitch } from "./HelpLanguageSwitch";

interface DtcHelpProps {
  dtc: DtcSummary;
  /** Whose code it is and on which car: what chooses the help. */
  ecuFamily: string;
  vehicle: VehicleDescription;
  client?: DtcHelpClient;
}

/**
 * The help asked for, once it is read: `undefined` while it is being read,
 * `null` when it could not be. Nothing is asked for while there is no request.
 */
function useReadHelp(
  request: DtcHelpRequest | null,
  client: DtcHelpClient,
): DtcHelpSnapshot | null | undefined {
  const [read, setRead] = useState<{ asked: string; help: DtcHelpSnapshot | null } | null>(null);
  const asked = request === null ? null : JSON.stringify(request);
  useEffect(() => {
    if (asked === null) return;
    let wanted = true;
    const keep = (help: DtcHelpSnapshot | null) => {
      if (wanted) setRead({ asked, help });
    };
    client.load(JSON.parse(asked) as DtcHelpRequest).then(keep, () => keep(null));
    return () => {
      wanted = false;
    };
  }, [asked, client]);
  return read !== null && read.asked === asked ? read.help : undefined;
}

/** What the fold says, whichever way it came. */
function HelpText({ said }: { said: DtcHelpSnapshot | null | undefined }) {
  const language = useLanguage();
  const [helpLanguage] = useHelpLanguage(language);
  if (said === undefined) {
    return (
      <p className="module-validation" role="status">
        {t("Reading it from the library…")}
      </p>
    );
  }
  if (said === null) {
    return (
      <p className="module-validation" role="alert">
        {t("It could not be read from the library.")}
      </p>
    );
  }
  if (said.help.length === 0) {
    return (
      <p className="module-validation">
        {t(said.helpNote ?? "The library holds nothing about this code.")}
      </p>
    );
  }
  const lines = helpLines(said.helpTexts, said.help, helpLanguage);
  const missing = helpLanguage !== "eng" && said.helpTexts?.[helpLanguage] === undefined;
  return (
    <>
      <HelpLanguageSwitch />
      {missing ? (
        <p className="module-validation">{t("This library carries no Russian text for it.")}</p>
      ) : null}
      {lines.map((line, index) => (
        <p key={`${index}-${line}`}>{line}</p>
      ))}
    </>
  );
}

/**
 * What the data says about a code, folded away. The words are SDD's own
 * (ADR-0034), in English or in Russian as the reader chooses; the library
 * decides which lines this car is given. A screen the library has no Russian
 * for is shown in English and says so. Help that was left unread is read when
 * the fold is opened. One component for every panel that shows a code, so no
 * panel can drift on its own.
 */
export function DtcHelp({ dtc, ecuFamily, vehicle, client = defaultDtcHelpClient }: DtcHelpProps) {
  const [opened, setOpened] = useState(false);
  const read = useReadHelp(
    dtc.helpPending && opened
      ? { code: dtc.code, failureType: dtc.failureType, ecuFamily, context: vehicle }
      : null,
    client,
  );
  if (!dtc.helpPending && dtc.help.length === 0) {
    return dtc.helpNote !== null ? (
      <div className="module-validation">{t(dtc.helpNote)}</div>
    ) : null;
  }
  return (
    <details className="dtc-help" onToggle={(event) => setOpened(event.currentTarget.open)}>
      <summary>{t("What the data says about this code")}</summary>
      <HelpText said={dtc.helpPending ? read : dtc} />
    </details>
  );
}
