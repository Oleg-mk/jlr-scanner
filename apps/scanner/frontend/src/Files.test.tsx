import { fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { LibraryPanel } from "./components/LibraryPanel";
import { hasTauriRuntime, pickLibrary, saveTextFile } from "./files";
import type { LibrarySnapshot } from "./library";

const idleLibrary: LibrarySnapshot = {
  state: "NOT_LOADED",
  directory: null,
  manifestsLoaded: 0,
  manifestsFailed: 0,
  sources: 0,
  records: 0,
  failures: [],
  message: "Built-in data only.",
  issue: null,
};

describe("saving files and choosing the library", () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("offers a download in the browser, under the suggested name", async () => {
    const click = vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(() => {});
    URL.createObjectURL = vi.fn(() => "blob:report");
    URL.revokeObjectURL = vi.fn();
    let downloadName = "";
    const originalCreate = document.createElement.bind(document);
    vi.spyOn(document, "createElement").mockImplementation((tag: string) => {
      const element = originalCreate(tag);
      if (tag === "a") {
        Object.defineProperty(element, "download", {
          set: (value: string) => {
            downloadName = value;
          },
          get: () => downloadName,
        });
      }
      return element;
    });

    expect(hasTauriRuntime()).toBe(false);
    await expect(saveTextFile("prowlone-session-1.json", "{}")).resolves.toBe(
      "prowlone-session-1.json",
    );
    expect(click).toHaveBeenCalledTimes(1);
    expect(downloadName).toBe("prowlone-session-1.json");
  });

  it("cannot choose a file in the browser, and the panel does not offer to", async () => {
    await expect(pickLibrary("ProwlOne library")).resolves.toBeNull();
    render(
      <LibraryPanel
        snapshot={idleLibrary}
        directory=""
        busy={false}
        onDirectoryChange={() => {}}
        onLoad={() => {}}
      />,
    );
    expect(screen.queryByRole("button", { name: "Choose library…" })).toBeNull();
    expect(screen.getByRole("button", { name: "Load library" })).toBeVisible();
  });

  /**
   * One key where the shell has a dialog of its own: what is chosen there is
   * opened at once. The second key is for a path written into the field.
   */
  it("offers the dialog when the shell provides one, and one key for it", () => {
    const choose = vi.fn();
    const load = vi.fn();
    render(
      <LibraryPanel
        snapshot={idleLibrary}
        directory="C:\\Downloads\\library.zip"
        busy={false}
        onDirectoryChange={() => {}}
        onChooseLibrary={choose}
        onLoad={load}
      />,
    );
    expect(screen.queryByRole("button", { name: "Load library" })).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Choose library…" }));
    expect(choose).toHaveBeenCalledTimes(1);

    fireEvent.change(screen.getByLabelText("Library: the archive or its folder"), {
      target: { value: "D:\\library.zip" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Load library" }));
    expect(load).toHaveBeenCalledTimes(1);
  });
});
