import { describe, expect, it } from "vitest";
import { dataKind, dataNeeded, VERIFY } from "../src/pages/CatalogueVerify";

describe("catalogue verifier helpers", () => {
  it("reads the data a needs-data note names", () => {
    expect(dataNeeded("Still needs 5- and 15-minute spot FX bars; not held, nothing coded")).toBe("5- and 15-minute spot FX bars");
    expect(dataNeeded("needs single-stock option chains and earnings announcement dates (pages 4-9)")).toBe("single-stock option chains and earnings announcement dates");
    expect(dataNeeded("Lead audit verdict: complete rule")).toBe("");
  });
  it("groups needs by kind of data", () => {
    expect(dataKind("Still needs 1-minute spot FX bars; x")).toBe("Intraday forex (spot FX bars)");
    expect(dataKind("Still needs single-stock option chains; x")).toBe("Option chains / implied volatility");
    expect(dataKind("Still needs dividend yields and dated Dow membership; x")).toBe("Fundamentals, dividends, earnings, index membership");
    expect(dataKind("something unrelated")).toBe("Other data");
  });
  it("offers a check only for held, needs-data and no-rules books", () => {
    expect([...VERIFY].sort()).toEqual(["coded_held", "read_no_rules", "rules_need_data", "verified_no_rules"]);
  });
});
