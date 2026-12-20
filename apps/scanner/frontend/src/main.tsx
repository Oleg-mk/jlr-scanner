import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { putOn, storedLook } from "../../../look/day";
import { App } from "./App";

putOn(storedLook());

const root = document.getElementById("root");

if (root === null) {
  throw new Error("Root element not found");
}

createRoot(root).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
