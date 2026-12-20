/** The lines of a car as a drawing of its network names them, in the order the drawing has them: what stands behind a gateway comes last. */
export const LINES: Record<string, string> = {
  CAN_HS: "HS-CAN",
  CAN_MS: "MS-CAN",
  PT_HSCAN: "PT HS-CAN",
  CH_HSCAN: "CH HS-CAN",
  HY_HSCAN: "HY HS-CAN",
  CO_HSCAN: "CO HS-CAN",
  BO_MSCAN: "BO MS-CAN",
  CO_MSCAN: "CO MS-CAN",
  NGI: "NGI",
  DS2: "K-line DS2",
  DS2_PIN7: "K-line DS2 (pin 7)",
  KW2000: "K-line KWP2000",
  KW2000STAR: "K-line KWP2000*",
  KW2000STAR_PIN8: "K-line KWP2000* (pin 8)",
  ROSCO: "K-line ROSCO",
  ISO: "K-line ISO",
  CAN_HS_NVJCOM: "HS-CAN NVJCOM",
  CAN_HS_ISO14229: "HS-CAN ISO 14229",
  SCP: "SCP",
  D2B: "D2B",
  SUB_CAN1: "Sub-CAN",
  SUB_MOST: "MOST",
};

export const lineName = (line: string): string => LINES[line] ?? line;

/** The two pairs of pins a line is asked through. */
export const ROUTE_NAME: Record<string, string> = { "hs-can": "HS-CAN", "ms-can": "MS-CAN" };
