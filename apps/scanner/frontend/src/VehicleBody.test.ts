import { describe, expect, it } from "vitest";
import { bodyFor, bodyImageUrl, vehicleImageUrl } from "./vehicleBody";

describe("the body a car is drawn as", () => {
  it("comes from the programme", () => {
    expect(bodyFor("X250")).toBe("sedan");
    expect(bodyFor("l319")).toBe("large-suv");
    expect(bodyFor("L538")).toBe("compact-suv");
    expect(bodyFor("L316")).toBe("defender");
    expect(bodyFor("X152")).toBe("coupe");
  });

  it("is refined by what the VIN says about the body", () => {
    expect(bodyFor("X250", [{ name: "Body style", value: "Sportbrake" }])).toBe("wagon");
    expect(bodyFor("X152", [{ name: "Body", value: "Convertible" }])).toBe("cabrio");
    expect(bodyFor("X150", [{ name: "Body", value: "Coupé" }])).toBe("coupe");
  });

  it("reads the XF's estate however the decoder spells it", () => {
    expect(bodyFor("X250", [{ name: "Body", value: "Sports Brake" }])).toBe("wagon");
    expect(bodyFor("X250", [{ name: "Body", value: "Sport Brake" }])).toBe("wagon");
  });

  it("takes SDD's later-year platform names for the model, not another body", () => {
    expect(bodyFor("X103")).toBe("coupe");
    expect(bodyFor("X404")).toBe("sedan");
  });

  it("is unknown for a programme the map does not name", () => {
    expect(bodyFor("ZZZ999")).toBeNull();
    expect(bodyFor("")).toBeNull();
  });

  it("names the image file by the body", () => {
    expect(bodyImageUrl("large-suv")).toBe("/vehicles/large-suv.png");
  });
});

describe("the owner's picture of a model", () => {
  it("is chosen by programme, and by model year where the model changed face", () => {
    expect(vehicleImageUrl("X250", 2010, "sedan")).toBe("/vehicles/X250.webp");
    expect(vehicleImageUrl("X250", 2013, "sedan")).toBe("/vehicles/X250-from2012.webp");
    expect(vehicleImageUrl("x250", null, null)).toBe("/vehicles/X250.webp");
    expect(vehicleImageUrl("L319", 2006, "large-suv")).toBe("/vehicles/L319.webp");
    expect(vehicleImageUrl("L319", 2012, "large-suv")).toBe("/vehicles/L319-from2010.webp");
    expect(vehicleImageUrl("L319", 2013, "large-suv")).toBe("/vehicles/L319-from2010.webp");
    expect(vehicleImageUrl("L319", 2014, "large-suv")).toBe("/vehicles/L319-from2014.webp");
    expect(vehicleImageUrl("L319", 2016, "large-suv")).toBe("/vehicles/L319-from2014.webp");
    expect(vehicleImageUrl("X204", 2006, "sedan")).toBe("/vehicles/X202.webp");
    expect(vehicleImageUrl("X350", 2007, "sedan")).toBe("/vehicles/X350.webp");
    expect(vehicleImageUrl("X350", 2008, "sedan")).toBe("/vehicles/X358.webp");
  });

  it("follows the body where the model came as more than one", () => {
    expect(vehicleImageUrl("X152", 2015, "coupe")).toBe("/vehicles/X152-coupe.webp");
    expect(vehicleImageUrl("X152", 2015, "cabrio")).toBe("/vehicles/X152-cabrio.webp");
    expect(vehicleImageUrl("X260", 2018, "wagon")).toBe("/vehicles/X260-wagon.webp");
    expect(vehicleImageUrl("X260", 2022, "sedan")).toBe("/vehicles/X260-from2021.webp");
  });

  it("draws the bodies the catalogue lacked until 2026-12-06", () => {
    expect(vehicleImageUrl("X100", 2001, "coupe")).toBe("/vehicles/X100.webp");
    expect(vehicleImageUrl("X100", 2001, bodyFor("X100", [{ name: "Body", value: "Convertible" }]))).toBe(
      "/vehicles/X100-cabrio.webp",
    );
    expect(vehicleImageUrl("X400", 2006, bodyFor("X400", [{ name: "Body", value: "Estate" }]))).toBe(
      "/vehicles/X400-wagon.webp",
    );
    expect(vehicleImageUrl("X250", 2013, bodyFor("X250", [{ name: "Body", value: "Sports Brake" }]))).toBe(
      "/vehicles/X250-wagon.webp",
    );
    expect(vehicleImageUrl("L538C", 2017, bodyFor("L538C"))).toBe("/vehicles/L538C.webp");
    expect(vehicleImageUrl("L538", 2017, "cabrio")).toBe("/vehicles/L538C.webp");
    expect(vehicleImageUrl("L538", 2017, "compact-suv")).toBe("/vehicles/L538.webp");
  });

  it("gives SDD's later-year platform names the model's pictures", () => {
    expect(vehicleImageUrl("X103", 2003, "coupe")).toBe("/vehicles/X100.webp");
    expect(vehicleImageUrl("X103", 2003, "cabrio")).toBe("/vehicles/X100-cabrio.webp");
    expect(vehicleImageUrl("X404", 2005, "sedan")).toBe("/vehicles/X400.webp");
    expect(vehicleImageUrl("X404", 2005, "wagon")).toBe("/vehicles/X400-wagon.webp");
  });

  it("is null for a programme without a picture", () => {
    expect(vehicleImageUrl("L550", 2016, "compact-suv")).toBe("/vehicles/L550.webp");
    expect(vehicleImageUrl("ZZZ999", 2010, "sedan")).toBeNull();
    expect(vehicleImageUrl("", null, null)).toBeNull();
  });

  it("names only files the application ships", () => {
    const shipped = new Set(
      Object.keys(import.meta.glob("../public/vehicles/*.webp")).map((path) => path.split("/").pop()),
    );
    const programmes = ["X100", "X103", "X200", "X202", "X204", "X206", "X250", "X260", "X350", "X356", "X358",
      "X351", "X150", "X152", "X400", "X404", "X760", "X761", "L316", "L663", "L322", "L405", "L460", "L320",
      "L494", "L461", "L538", "L538C", "L538JV", "L551", "L560", "L319", "L462", "L359", "L550"];
    const bodies = ["sedan", "coupe", "cabrio", "wagon", "large-suv", "compact-suv", "defender"] as const;
    for (const programme of programmes) {
      for (const year of [2000, 2008, 2010, 2012, 2016, 2021]) {
        for (const body of bodies) {
          const url = vehicleImageUrl(programme, year, body);
          expect(url, `${programme} ${year} ${body}`).not.toBeNull();
          expect(shipped.has(url?.split("/").pop())).toBe(true);
        }
      }
    }
  });
});
