import type { PageId } from "./pages";

const SHAPES: Record<PageId, React.ReactNode> = {
  overview: (
    <>
      <rect x="3.5" y="3.5" width="17" height="17" rx="2" />
      <path d="M12 3.5v17M12 12h8.5" />
    </>
  ),
  // The engine of the check-engine lamp, every driver's sign of a fault (the owner, 2026-12-10).
  faults: (
    <>
      <path d="M7 8.5h8l2 2.5h1.5V9H21v8.5h-2.5v-2H17l-2.5 3h-6L7 16.5H5.5V10H7z" />
      <path d="M9.5 5.5h5M12 5.5v3M5.5 13.25H3M3 11v4.5" />
    </>
  ),
  // Something is looked for: a glass with the sign of a warning in it.
  cause: (
    <>
      <circle cx="10.5" cy="10.5" r="6.5" />
      <path d="M15.4 15.4 21 21M10.5 7.5v3.5M10.5 13.4v.1" />
    </>
  ),
  network: (
    <>
      <rect x="9" y="2.5" width="6" height="5" rx="1" />
      <rect x="2.5" y="16.5" width="6" height="5" rx="1" />
      <rect x="15.5" y="16.5" width="6" height="5" rx="1" />
      <path d="M12 7.5V12M5.5 16.5V12h13v4.5" />
    </>
  ),
  live: <path d="M2.5 12h4l2.5-6 4 12 2.5-6h6" />,
  tests: (
    <>
      <rect x="3" y="8" width="18" height="12" rx="1.5" />
      <path d="M9 8V5.5h6V8M3 13h18M10.5 13v2h3v-2" />
    </>
  ),
  configuration: (
    <>
      <rect x="7" y="7" width="10" height="10" rx="1.5" />
      <path d="M10 7V3.5M14 7V3.5M10 20.5V17M14 20.5V17M7 10H3.5M7 14H3.5M20.5 10H17M20.5 14H17" />
    </>
  ),
  sessions: (
    <>
      <path d="M4 12a8 8 0 1 0 2.34-5.66L4 8.5" />
      <path d="M4 4.5v4h4M12 8v4l2.8 1.8" />
    </>
  ),
  mileage: (
    <>
      <path d="M3.5 15.5a8.5 8.5 0 0 1 17 0" />
      <path d="M12 15.5l4-4.5M12 7v1.5" />
      <rect x="7" y="17.5" width="10" height="3.5" rx="1" />
    </>
  ),
  battery: (
    <>
      <rect x="2.5" y="7" width="17" height="10.5" rx="1.5" />
      <path d="M21.5 10.5v3.5M5.5 12.25h4M7.5 10.25v4M12.5 12.25h4" />
    </>
  ),
  // The lamp of the system on the instrument panel: an A in an arrow that goes round.
  stopstart: (
    <>
      <path d="M19.2 9A7.8 7.8 0 1 0 19.8 13.4" />
      <path d="M19.8 4.6V9h-4.4" />
      <path d="M9.3 15.4 12 8.6l2.7 6.8M10.3 13.1h3.4" />
    </>
  ),
  // A spark in a cylinder seen from above.
  misfire: (
    <>
      <circle cx="12" cy="12" r="8.2" />
      <path d="M13 6.9l-3.7 5.9h3.3l-1.5 4.4 4.3-6h-3.4z" />
    </>
  ),
  // The gate a gear lever goes through.
  gearbox: (
    <>
      <circle cx="5" cy="5" r="1.9" />
      <circle cx="12" cy="5" r="1.9" />
      <circle cx="19" cy="5" r="1.9" />
      <circle cx="5" cy="19" r="1.9" />
      <circle cx="12" cy="19" r="1.9" />
      <path d="M5 6.9v10.2M12 6.9v10.2M5 12h12.6a1.4 1.4 0 0 0 1.4-1.4V6.9" />
    </>
  ),
  // A drop of fuel, and what is added to it.
  fueltrim: (
    <>
      <path d="M12 3.2c3.9 4.6 6.2 7.7 6.2 11a6.2 6.2 0 0 1-12.4 0c0-3.3 2.3-6.4 6.2-11z" />
      <path d="M12 11.4v5.6M9.2 14.2h5.6" />
    </>
  ),
  // A can of the fluid, and how much of it there is.
  adblue: (
    <>
      <path d="M9.5 3.5h5v3.2L17 9.3v10.2a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1V9.3l2.5-2.6z" />
      <path d="M7 14.2c1.7-1.2 3.3-1.2 5 0s3.3 1.2 5 0" />
    </>
  ),
  // A car seen from its side.
  model: (
    <>
      <path d="M5 15.6H3a.9.9 0 0 1-.9-.9v-1.6c0-.8.5-1.4 1.3-1.6l2.2-.5 2.3-3.3a1.6 1.6 0 0 1 1.3-.7h5a1.8 1.8 0 0 1 1.3.6l3.1 3.3 2.2.7c.7.2 1.1.8 1.1 1.5v1.6a.9.9 0 0 1-.9.9h-2M9.2 15.6h5.6" />
      <circle cx="7.1" cy="15.7" r="2.1" />
      <circle cx="16.9" cy="15.7" r="2.1" />
      <path d="M5.8 11h12.2" />
    </>
  ),
};

export const PageIcon = ({ page }: { page: PageId }) => (
  <span className="ico">
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      {SHAPES[page]}
    </svg>
  </span>
);

/** Where the engine's picture will stand. */
export const EngineOutline = () => (
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.1" strokeLinejoin="round" strokeLinecap="round" aria-hidden="true">
    <path d="M4 10v7M2 13.5h2M4 11h2.5l2-2H16l2 2.5h1.5V11H22v7h-2.5v-1.5H18L16 19H9l-2.5-2.5H4M9.5 9V6.5M7.5 6.5h6M13 9V6.5" />
  </svg>
);

export const Sun = () => (
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <circle cx="12" cy="12" r="4.2" />
    <path d="M12 2.8v2.4M12 18.8v2.4M2.8 12h2.4M18.8 12h2.4M5.5 5.5l1.7 1.7M16.8 16.8l1.7 1.7M5.5 18.5l1.7-1.7M16.8 7.2l1.7-1.7" />
  </svg>
);

/** On a page of the menu that is still closed: its shape says so, and not its colour. */
export const Lock = () => (
  <svg className="lock" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
    <rect x="5.5" y="10.5" width="13" height="9.5" rx="1.5" />
    <path d="M8.5 10.5V7.8a3.5 3.5 0 0 1 7 0v2.7" />
  </svg>
);

/** The cloud the data come from, ticked or struck through: its shape says which, and not a colour. */
export const CloudMark = ({ off }: { off: boolean }) => (
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
    <path d="M7.5 18.5h9.2a4.3 4.3 0 0 0 .8-8.5A5.8 5.8 0 0 0 6.4 9.1 4.8 4.8 0 0 0 7.5 18.5Z" />
    <path d={off ? "M4 4l16 16" : "M9.3 13.4l2.1 2.1 3.7-3.9"} />
  </svg>
);
