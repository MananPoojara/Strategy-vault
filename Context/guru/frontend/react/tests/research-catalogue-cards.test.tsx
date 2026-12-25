import { expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot } from "react-dom/client";
import ResearchCatalogue from "../src/pages/ResearchCatalogue";

it("category cards show our number and Book Record's, and say why they differ", async () => {
  const group = (key: string, n: number, listed: number, ours: number) => ({ key, n, listed, ours, started: false, subs: [] });
  const doc = { schema: 3, generated_at: "2026-12-25T10:00:00+05:30", source: { name: "Book Record", url: "http://x/", catalogue_generated: "2026-12-14", books: 4, ours: 1 },
    buckets: [], books: [], groups: [group("Trading", 3, 4, 1), group("Risk", 2, 3, 0)] };
  vi.stubGlobal("fetch", vi.fn(async () => ({ ok: true, json: async () => doc })));
  const host = document.createElement("div"); document.body.append(host);
  const root = createRoot(host);
  await act(async () => { root.render(<ResearchCatalogue />); });
  const cards = [...host.querySelectorAll(".rc-card")].map(c => c.textContent);
  expect(cards[0]).toContain("3 books · 1 added by us4 in Book Record");
  expect(cards[1]).toContain("2 books3 in Book Record");
  expect(host.querySelector("[data-listed-note]")?.textContent).toContain("add up to 7");
  act(() => root.unmount()); host.remove(); vi.unstubAllGlobals();
});
