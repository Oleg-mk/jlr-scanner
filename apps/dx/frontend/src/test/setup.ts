import { cleanup, configure } from "@testing-library/react";
import "@testing-library/jest-dom/vitest";
import { afterEach } from "vitest";

// How long a test waits for what must appear. The library's one second is
// too short for a page drawn while the machine does other work: on
// 2026-12-19 a window that came was called missing. What is there at once
// is found at once, so nothing takes longer for it.
configure({ asyncUtilTimeout: 5_000 });

afterEach(cleanup);

// The page is taken to its top when another is opened; there is no page to move here.
window.scrollTo = () => undefined;
