import { expect, it } from "vitest";
import { breadthBaskets, breadthCounted, usesBreadth } from "../src/features/lab/BreadthBasket";
import type { Catalogue, Spec } from "../src/features/lab/types";

const cat = { indicators: [{ id: "ad_ratio", needs: { breadth: true } }, { id: "rsi", needs: { breadth: false } }],
  portfolio: { baskets: [{ id: "nifty50", membership_kind: "current_snapshot" }, { id: "nifty50_cp", label: "NIFTY 50 (members by date)", membership_kind: "dated_aux" },
    { id: "midcap100_cp", label: "NIFTY MIDCAP 100 (members by date)", membership_kind: "dated_aux" }, { id: "midcap100_cp-fo", label: "x", membership_kind: "dated_aux" }] } } as unknown as Catalogue;
const spec = (s: string) => ({ v: 1, entry: { all: [{ lhs: { s }, op: ">", rhs: { value: 1 } }] }, exit: { any: [] } }) as unknown as Spec;

it("offers the dated C&P lists only, and only when a rule reads breadth", () => {
  expect(breadthBaskets(cat)).toEqual([["nifty50_cp", "NIFTY 50"], ["midcap100_cp", "NIFTY MIDCAP 100"]]);
  expect(usesBreadth(spec("ad_ratio"), cat)).toBe(true);
  expect(usesBreadth(spec("rsi"), cat)).toBe(false);
});

it("names the stocks counted: the index's own list, NIFTY 50 for a stock, and says when an index has no list", () => {
  expect(breadthCounted(cat, "NIFTYMIDCAP100")).toBe("NIFTY MIDCAP 100 members, by date");
  expect(breadthCounted(cat, "NIFTY 50")).toBe("NIFTY 50 members, by date");
  expect(breadthCounted(cat, "ami:cp:RELIANCE")).toBe("NIFTY 50 members, by date");
  expect(breadthCounted(cat, "NIFTYBANK")).toBe("NIFTY 50 members, by date (no member list for NIFTYBANK yet)");
});
