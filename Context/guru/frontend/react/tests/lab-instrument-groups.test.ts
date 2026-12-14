import { describe, expect, it } from "vitest";
import { databaseName, groupedOptions, optionsFromTickers, type InstrumentOption } from "../src/features/lab/instruments";

const o = (ticker: string, type?: string): InstrumentOption => ({ ticker, label: ticker, disabled: false, type, hasVolume: true });
const opts = [o("NIFTY 50"), o("basket:allfo:ABB", "individual_stock"), o("basket:nse500:ABB", "individual_stock"),
  o("basket:midcap100:CONCOR", "individual_stock"), o("basket:nse500:CONCOR", "individual_stock"), o("basket:nifty50:HEROMOTOCO", "individual_stock")];
const labels = (sel: string) => groupedOptions(opts, sel, "in").map((g) => [g.label, g.options.map((x) => `${x.ticker}=${x.label}`)]);

describe("instrument list", () => {
  it("shows each Indian stock once, from nse500 first, under Indices / Stocks", () => {
    expect(labels("NIFTY 50")).toEqual([["Indices", ["NIFTY 50=NIFTY 50"]],
      ["Stocks", ["basket:nse500:ABB=ABB", "basket:nse500:CONCOR=CONCOR", "basket:nifty50:HEROMOTOCO=HEROMOTOCO"]]]);
  });
  it("keeps a saved non-preferred copy selectable, named by its data", () => {
    expect(labels("basket:midcap100:CONCOR")[1][1]).toContain("basket:midcap100:CONCOR=CONCOR (midcap100 data)");
  });
  it("leaves other markets unchanged", () => {
    expect(groupedOptions(opts, "", "us")[1].options).toHaveLength(5);
  });
  it("India with AmiBroker databases: one database's stocks only, named by symbol; old lists hidden", () => {
    const rows = [["ami:cp:ABB", "cp", "C&P DATABASE DATABASE UPDATED TILL 16-10-2026"], ["ami:n50:ABB", "n50", "NIFTY 50 C&P (With Aux On - Off)_Updated Till 11-11-2026"],
      ["ami:mid100:CONCOR", "mid100", "MIDCAP100 C&P_Updated Till  16-10-2026"]].map(([ticker, basket, database]) =>
      ({ ticker, basket, database, symbol: ticker.split(":")[2], native: true, asset_type: "individual_stock", first: "", last: "", has_volume: true, series: [] }));
    const all = [...opts, ...optionsFromTickers(rows)];
    const show = (sel: string, db?: string) => groupedOptions(all, sel, "in", db).map((g) => [g.label, g.options.map((x) => `${x.ticker}=${x.label}`)]);
    expect(show("NIFTY 50")).toEqual([["Indices", ["NIFTY 50=NIFTY 50"]], ["Stocks · C&P DATABASE", ["ami:cp:ABB=ABB"]]]);
    expect(show("ami:n50:ABB")[1]).toEqual(["Stocks · NIFTY 50 C&P", ["ami:n50:ABB=ABB"]]);
    expect(show("NIFTY 50", "mid100")[1]).toEqual(["Stocks · MIDCAP100 C&P", ["ami:mid100:CONCOR=CONCOR"]]);
    expect(show("basket:allfo:ABB").at(-1)).toEqual(["Selected (old list)", ["basket:allfo:ABB=ABB (old allfo list)"]]);
  });
  it("names a database without its drop date", () => {
    expect(databaseName("NIFTY ALPHA LOW VOLALITITY C&P UPDATED TILL_16-10-2026")).toBe("NIFTY ALPHA LOW VOLALITITY C&P");
  });
});
