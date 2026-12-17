/**
 * The panels as the page uses them: each drawn again only when what it is
 * given changes (`steady`). A step of a check, a poll of the adapter or a key
 * pressed in one field leaves the others as they are.
 */
import { steady } from "../steady";
import { AdapterPanel as Adapter } from "./AdapterPanel";
import { BatteryCard as BatteryKey } from "./BatteryCard";
import { BatteryPanel as Battery } from "./BatteryPanel";
import { CapturePanel as Capture } from "./CapturePanel";
import { CcfPanel as Ccf } from "./CcfPanel";
import { DiagnosticPanel as Diagnostic } from "./DiagnosticPanel";
import { FaultSummary as Faults } from "./FaultSummary";
import { LibraryPanel as Library } from "./LibraryPanel";
import { LiveReadPanel as LiveRead } from "./LiveReadPanel";
import { MileagePanel as Mileage } from "./MileagePanel";
import { ModuleDetails as Details } from "./ModuleDetails";
import { NetworkMap as Network } from "./NetworkMap";
import { PassportPanel as Passport } from "./PassportPanel";
import { ReportPanel as Report } from "./ReportPanel";
import { SessionPanel as Session } from "./SessionPanel";
import { StandardObdPanel as StandardObd } from "./StandardObdPanel";
import { VehicleCard as Vehicle } from "./VehicleCard";

export const AdapterPanel: typeof Adapter = steady(Adapter);
export const BatteryCard: typeof BatteryKey = steady(BatteryKey);
export const BatteryPanel: typeof Battery = steady(Battery);
export const CapturePanel: typeof Capture = steady(Capture);
export const CcfPanel: typeof Ccf = steady(Ccf);
export const DiagnosticPanel: typeof Diagnostic = steady(Diagnostic);
export const FaultSummary: typeof Faults = steady(Faults);
export const LibraryPanel: typeof Library = steady(Library);
export const LiveReadPanel: typeof LiveRead = steady(LiveRead);
export const MileagePanel: typeof Mileage = steady(Mileage);
export const ModuleDetails: typeof Details = steady(Details);
export const NetworkMap: typeof Network = steady(Network);
export const PassportPanel: typeof Passport = steady(Passport);
export const ReportPanel: typeof Report = steady(Report);
export const SessionPanel: typeof Session = steady(Session);
export const StandardObdPanel: typeof StandardObd = steady(StandardObd);
export const VehicleCard: typeof Vehicle = steady(Vehicle);
