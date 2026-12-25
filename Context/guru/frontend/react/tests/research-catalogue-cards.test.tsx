import { expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot } from "react-dom/client";
import ResearchCatalogue from "../src/pages/ResearchCatalogue";

it("category cards and the headline show one total number only", async () => {
  const group = (key: string, n: number, ours: number) => ({ key, n, ours, started: false, subs: [] });
  const doc = { schema: 3, generated_at: "2026-12-25T10:00:00+05:30", source: { name: "Book Record", url: "http://x/", catalogue_generated: "2026-12-14", books: 4, ours: 1 },
    buckets: [], books: [], groups: [group("Trading", 3, 1), group("Risk", 2, 0)] };
  vi.stubGlobal("fetch", vi.fn(async () => ({ ok: true, json: async () => doc })));
  const host = document.createElement("div"); document.body.append(host);
  const root = createRoot(host);
  await act(async () => { root.render(<ResearchCatalogue />); });
  const cards = [...host.querySelectorAll(".rc-card")].map(c => c.textContent);
  expect(cards[0]).toBe("Trading3 booksQueued, not started");
  expect(cards[1]).toBe("Risk2 booksQueued, not started");
  expect(host.querySelector(".rc-src")?.textContent).toContain("5 books in 2 main categories");
  act(() => root.unmount()); host.remove(); vi.unstubAllGlobals();
});
