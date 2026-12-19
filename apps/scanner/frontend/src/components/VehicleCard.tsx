import { useEffect, useState } from "react";
import { t, useLanguage } from "../i18n";
import type {
  VehicleCatalogueSnapshot,
  VehicleDescription,
  VehicleSurveySnapshot,
  VinDecodeSnapshot,
} from "../library";
import { markerLabel } from "../library";
import { variantsFor } from "../missingDetail";
import { countBehindGateway } from "../networkMap";

interface VehicleCardProps {
  vehicle: VehicleDescription;
  catalogue: VehicleCatalogueSnapshot;
  survey: VehicleSurveySnapshot | null;
  /** The modules are being read. The library panel has a flag of its own. */
  busy: boolean;
  libraryReady: boolean;
  vin: string;
  vinDecode: VinDecodeSnapshot | null;
  decodingVin: boolean;
  onVinChange: (vin: string) => void;
  onDecodeVin: () => void;
  onVehicleChange: (vehicle: VehicleDescription) => void;
  onSurvey: () => void;
}

function optionalText(value: string): string | null {
  const trimmed = value.trim();
  return trimmed === "" ? null : trimmed;
}


/** The counts stand in one row, however many of them there are to say. */
function statsWidth(counts: number): string {
  if (counts === 3) return " survey-stats--three";
  return counts === 5 ? " survey-stats--five" : "";
}

export function VehicleCard({
  vehicle,
  catalogue,
  survey,
  busy,
  libraryReady,
  vin,
  vinDecode,
  decodingVin,
  onVinChange,
  onDecodeVin,
  onVehicleChange,
  onSurvey,
}: VehicleCardProps) {
  useLanguage();
  const behindGateway = survey === null ? 0 : countBehindGateway(survey.modules);
  const canSurvey = libraryReady && !busy && vehicle.vehicleProgram.trim() !== "";
  // The seconds, counted where the person is looking: under the button they
  // pressed, not in the library panel two screens above it.
  const [elapsed, setElapsed] = useState(0);
  useEffect(() => {
    if (!busy) {
      setElapsed(0);
      return;
    }
    const started = Date.now();
    setElapsed(0);
    const timer = window.setInterval(
      () => setElapsed(Math.round((Date.now() - started) / 1000)),
      1000,
    );
    return () => window.clearInterval(timer);
  }, [busy]);
  const programme = catalogue.programmes.find((entry) => entry.program === vehicle.vehicleProgram);
  const variantOptions = variantsFor(programme, vehicle.powertrain);
  const hasCatalogue = catalogue.programmes.length > 0;
  const marker = programme?.markers.find((entry) => entry.marker === vehicle.yearBreakpoint);

  /*
   * The programme is chosen first and everything under it depends on it, so
   * it keeps the top line of the right-hand half with the button that acts on
   * the whole form beside it — the shape the VIN row on the left already has
   * (the owner, 2026-09-18: "зроби праву половину аналогічну лівій").
   */
  const programmeField = hasCatalogue ? (
    <label className="field">
      <span>{t("Programme")}</span>
      <select
        name="vehicleProgram"
        value={vehicle.vehicleProgram}
        onChange={(event) =>
          onVehicleChange({
            ...vehicle,
            vehicleProgram: event.target.value,
            yearBreakpoint: null,
            modelYear: null,
            powertrain: null,
            variant: null,
          })
        }
      >
        <option value="">{t("Choose a programme")}</option>
        {catalogue.programmes.map((entry) => (
          <option key={entry.program} value={entry.program}>
            {entry.program}
          </option>
        ))}
      </select>
    </label>
  ) : (
    <label className="field">
      <span>{t("Programme")}</span>
      <input
        type="text"
        name="vehicleProgram"
        value={vehicle.vehicleProgram}
        placeholder="X250"
        onChange={(event) => onVehicleChange({ ...vehicle, vehicleProgram: event.target.value })}
      />
    </label>
  );

  const fields = hasCatalogue ? (
    <>
      <label className="field">
        <span>{t("Model years")}</span>
        <select
          name="yearBreakpoint"
          value={vehicle.yearBreakpoint ?? ""}
          disabled={programme === undefined}
          onChange={(event) => {
            const chosen = programme?.markers.find((entry) => entry.marker === event.target.value);
            onVehicleChange({
              ...vehicle,
              yearBreakpoint: chosen?.marker ?? null,
              modelYear: chosen?.modelYearFrom ?? null,
            });
          }}
        >
          <option value="">{t("Choose")}</option>
          {(programme?.markers ?? []).map((entry) => (
            <option key={entry.marker} value={entry.marker}>
              {markerLabel(entry)}
            </option>
          ))}
        </select>
      </label>
      <label className="field">
        <span>{t("Engine")}</span>
        <select
          name="powertrain"
          value={vehicle.powertrain ?? ""}
          disabled={programme === undefined}
          onChange={(event) =>
            // Another engine has its own variants, or none: the one chosen
            // for the old engine does not carry over.
            onVehicleChange({
              ...vehicle,
              powertrain: optionalText(event.target.value),
              variant: null,
            })
          }
        >
          <option value="">{t("Not stated")}</option>
          {(programme?.powertrains ?? []).map((entry) => (
            <option key={entry} value={entry}>
              {entry}
            </option>
          ))}
        </select>
      </label>
      {variantOptions.length > 0 ? (
        <label className="field">
          <span>{t("Engine variant")}</span>
          <select
            name="variant"
            value={vehicle.variant ?? ""}
            disabled={programme === undefined}
            onChange={(event) =>
              onVehicleChange({ ...vehicle, variant: optionalText(event.target.value) })
            }
          >
            <option value="">{t("Not stated")}</option>
            {variantOptions.map((entry) => (
              <option key={entry} value={entry}>
                {entry}
              </option>
            ))}
          </select>
        </label>
      ) : null}
    </>
  ) : (
    <>
      <label className="field">
        <span>{t("Model year")}</span>
        <input
          type="number"
          name="modelYear"
          value={vehicle.modelYear ?? ""}
          placeholder="2010"
          onChange={(event) =>
            onVehicleChange({
              ...vehicle,
              modelYear: event.target.value === "" ? null : Number(event.target.value),
            })
          }
        />
      </label>
      <label className="field">
        <span>{t("SDD breakpoint marker")}</span>
        <input
          type="text"
          name="yearBreakpoint"
          value={vehicle.yearBreakpoint ?? ""}
          placeholder="MY10"
          onChange={(event) =>
            onVehicleChange({ ...vehicle, yearBreakpoint: optionalText(event.target.value) })
          }
        />
      </label>
      <label className="field">
        <span>{t("Engine")}</span>
        <input
          type="text"
          name="powertrain"
          value={vehicle.powertrain ?? ""}
          placeholder={t("as SDD names it")}
          onChange={(event) =>
            onVehicleChange({ ...vehicle, powertrain: optionalText(event.target.value) })
          }
        />
      </label>
    </>
  );

  return (
    <section className="vehicle-card" aria-labelledby="vehicle-card-title">
      <div className="section-heading">
        <div>
          <p className="eyebrow">{t("Vehicle")}</p>
          <h2 id="vehicle-card-title">
            {vehicle.vehicleProgram.trim() === "" ? t("Not chosen yet") : vehicle.vehicleProgram}
          </h2>
        </div>
      </div>
      {vehicle.vehicleProgram.trim() !== "" ? (
        <dl className="detail-list detail-list--compact vehicle-summary">
          <div>
            <dt>{t("Model years")}</dt>
            <dd>{marker !== undefined ? markerLabel(marker) : (vehicle.modelYear ?? "—")}</dd>
          </div>
          <div>
            <dt>{t("Engine")}</dt>
            <dd>{vehicle.powertrain ?? t("not stated")}</dd>
          </div>
        </dl>
      ) : null}
      <p className="operation-copy">
        {hasCatalogue
          ? t("Or choose the car from what the loaded data describes. A decoded VIN pre-selects it; confirm the engine.")
          : t("Until a library is loaded, describe the vehicle as SDD names it.")}
      </p>
      <div className="vehicle-column vehicle-column--vin">
      <div className="vin-row">
        <label className="field field--wide">
          <span>{t("VIN")}</span>
          <input
            type="text"
            name="vin"
            value={vin}
            placeholder={t("17 characters from the plate or the registration")}
            autoComplete="off"
            spellCheck={false}
            onChange={(event) => onVinChange(event.target.value)}
          />
        </label>
        <button
          className="button button--secondary"
          type="button"
          onClick={onDecodeVin}
          disabled={decodingVin || vin.replace(/[\s-]/g, "").length !== 17}
        >
          {decodingVin ? t("Decoding…") : t("Decode VIN")}
        </button>
      </div>
      {vinDecode !== null ? (
        <div className="vin-result" role="status">
          <p className={vinDecode.valid ? "vin-message" : "vin-message vin-message--invalid"}>
            {vinDecode.message}
          </p>
          {vinDecode.attributes.length > 0 ? (
            <dl className="detail-list detail-list--compact">
              {vinDecode.attributes.map((attribute) => (
                <div key={attribute.name}>
                  <dt>{attribute.name}</dt>
                  <dd>{attribute.value}</dd>
                </div>
              ))}
            </dl>
          ) : null}
          {vinDecode.tableVersion !== null ? (
            <p className="module-validation">{vinDecode.tableVersion}</p>
          ) : null}
        </div>
      ) : null}
      </div>
      <div className="vehicle-column vehicle-column--describe">
      {programmeField}
      <button
        className="button button--primary"
        type="button"
        onClick={onSurvey}
        disabled={!canSurvey}
      >
        {busy ? t("Working…") : t("Survey modules")}
      </button>
      <div className="field-stack">{fields}</div>
      {busy ? (
        <p className="library-status" role="status">
          {t("Reading the modules…")} {elapsed}&nbsp;{t("sec")}
          <br />
          <span className="button-hint">
            {t(
              "Every module the data names is read from the library, with what it can be asked and what it will accept. On a full library this takes seconds, and longer on an old machine.",
            )}
          </span>
        </p>
      ) : null}
      </div>
      {survey !== null ? (
        <ul
          className={`survey-stats${statsWidth(3 + (survey.hypothesis > 0 ? 1 : 0) + (behindGateway > 0 ? 1 : 0))}`}
          aria-label={t("Survey summary")}
        >
          <li>
            <strong>{survey.modules.length}</strong> {t("modules known")}
          </li>
          <li>
            <strong>{survey.reachable}</strong> {t("reachable")}
          </li>
          {survey.hypothesis > 0 ? (
            <li>
              <strong>{survey.hypothesis}</strong> {t("on unverified routes")}
            </li>
          ) : null}
          {behindGateway > 0 ? (
            <li>
              <strong>{behindGateway}</strong> {t("behind a gateway")}
            </li>
          ) : null}
          <li>
            <strong>{survey.unreachable - behindGateway}</strong> {t("not reachable")}
          </li>
        </ul>
      ) : null}
    </section>
  );
}
