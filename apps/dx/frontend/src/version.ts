/** The number both applications of one release carry (ADR-0047). */
export const VERSION = __APP_VERSION__;

const [year, month, date] = __BUILT_ON__.split("-").map(Number);
/** The day this one was made. */
export const BUILT = new Date(year, month - 1, date);

/** The program and its version, as the session's file names them. */
export const PROGRAM = `ProwlOne DX ${VERSION}`;
