import { expect, it } from "vitest";
import { definitions, layerGuide } from "../src/services/graph/bookGuide";
import type { UiNode } from "../src/services/graph/model";

it("covers all book styles and rule concepts, including unmatched rules", () => {
  for (const id of [
    "breakout",
    "trend_following",
    "mean_reversion",
    "momentum",
    "volatility",
    "pattern",
    "breadth_intermarket",
    "seasonality",
    "unclassified",
  ]) {
    expect(definitions["style:" + id]).toBeTruthy();
  }
  for (const id of [
    "stop_loss",
    "scale_in",
    "profit_target",
    "time_exit",
    "post_pub_decay",
    "limit_entry",
    "trailing_stop",
    "volatility_compression",
  ]) {
    expect(definitions["concept:" + id]).toBeTruthy();
  }
});

it("describes the actual branches and keeps author-only guidance separate", () => {
  const style = { id: "style:trend_following", kind: "style" } as UiNode;
  const book = { id: "book:test", kind: "book" } as UiNode;
  expect(layerGuide(undefined, true, ["guru"]).heading).toBe("1 author");
  expect(layerGuide(undefined, false, Array(9).fill("style")).heading).toBe("9 categories");
  expect(layerGuide(style, false, ["concept", "guru", "guru"]).heading).toBe("1 subconcept · 2 authors");
  expect(layerGuide(book, true, ["method", "method"]).heading).toBe("2 strategies");
  expect(layerGuide(book, false, []).heading).toBe("End of branch");
});
