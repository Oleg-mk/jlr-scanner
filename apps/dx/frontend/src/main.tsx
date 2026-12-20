import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { putOn, storedLook } from "../../../look/day";
import { startFrame } from "../../../look/frame";
import "../../../look/look.css";
import { App } from "./App";
import { core } from "./core";
import "./dx.css";
import { CarSession } from "./session";

putOn(storedLook());
startFrame();
// On paper the day, whatever the screen wears: a dark page prints its light words on white.
window.addEventListener("beforeprint", () => putOn("day"));
window.addEventListener("afterprint", () => putOn(storedLook()));

const root = document.getElementById("root");
if (root === null) throw new Error("Root element not found");

createRoot(root).render(
  <StrictMode>
    <App session={new CarSession(core)} />
  </StrictMode>,
);
