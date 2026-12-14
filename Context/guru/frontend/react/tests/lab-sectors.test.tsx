import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { act } from "react";
import { SectorsPanel, quadrant, sectorStat, shade, smoothPath, squarify, tableCells } from "../src/features/lab/Sectors";
import type { SectorsResult, SectorStock } from "../src/features/lab/client";
import { flush, mount, unmount } from "./fixtures/lab";

const stock = (symbol: string, dec: number | null, turnover = 1e8): SectorStock => ({ symbol, name: `${symbol} Ltd`, turnover,
  cells: Array.from({ length: 13 }, (_, i) => (i === 11 && dec !== null ? [dec, dec > 0 ? 70 : 30, 10, dec > 0 ? 7 : 3, dec] : i === 11 ? null : [0.1, 50, 10, 5, 0.1])) });
const fixture = (): SectorsResult => ({ label: "x", kind: "lab_sectors", data_end: "2026-10-16", stocks: 5, exclude: [], missing: ["HEGRAPHITE"], notes: ["Composites, not NSE indices."],
  window: { start: "2016-10", end: "2026-09", months: 120, years: 10, min_years: 5, latest: "2026-09" },
  industries: [{ industry: "Metals & Mining", stocks: [stock("HINDALCO", 8), stock("VEDL", 5), stock("NMDC", -1)] }, { industry: "Realty", stocks: [stock("DLF", -3), stock("GODREJPROP", null)] }],
  table: { months: ["2024-12", "2025-12", "2025-11"], nifty: [1, 2, -1], sectors: { "Metals & Mining": [3, 5, -2], Realty: [-1, 1, null] } },
  rotation: { daily: { dates: ["2026-10-15", "2026-10-16"], sectors: { "Metals & Mining": { ratio: [101, 102], mom: [100.5, 101] }, Realty: { ratio: [99, 98.5], mom: [99.5, 99] } } },
    weekly: { dates: ["2026-10-09", "2026-10-16"], sectors: {} } } });
const calls = vi.hoisted(() => ({ q: [] as unknown[] }));
vi.mock("../src/features/lab/client", async (orig) => ({ ...(await orig<typeof import("../src/features/lab/client")>()),
  sectors: (_m: string, q: unknown) => { calls.q.push(q); return Promise.resolve(fixture()); } }));
const settle = () => act(async () => { await new Promise((r) => setTimeout(r, 300)); });
beforeEach(() => { calls.q = []; vi.useRealTimers(); vi.setSystemTime(new Date("2026-12-01T10:00:00")); });
afterEach(async () => { vi.useRealTimers(); await unmount(); });

it("squarify fills the box exactly, largest first, and drops empty values", () => {
  const boxes = squarify([{ value: 6, item: "a" }, { value: 6, item: "b" }, { value: 4, item: "c" }, { value: 3, item: "d" }, { value: 0, item: "z" }], 600, 400);
  expect(boxes.map((b) => b.item)).toEqual(["a", "b", "c", "d"]);
  const area = boxes.reduce((s, b) => s + b.w * b.h, 0);
  expect(area).toBeCloseTo(600 * 400, 6);
  expect(boxes[0].w * boxes[0].h).toBeCloseTo((6 / 19) * 600 * 400, 6);
  for (const b of boxes) { expect(b.x + b.w).toBeLessThanOrEqual(600 + 1e-9); expect(b.y + b.h).toBeLessThanOrEqual(400 + 1e-9); }
});
it("a sector is its median stock; stocks without enough years do not count", () => {
  const st = sectorStat(fixture().industries[0].stocks, 11);
  expect(st).toMatchObject({ n: 3, total: 3, avg: 5, upAvg: 2, upWin: 2 });
  expect(sectorStat(fixture().industries[1].stocks, 11)).toMatchObject({ n: 1, total: 2, avg: -3 });
  expect([shade(0.1, "avg"), shade(0.3, "avg"), shade(-5, "avg"), shade(62, "win"), shade(null, "avg")]).toEqual([0, 1, -5, 2, 0]);
});
it("the table averages each calendar month and nets NIFTY 50 out when relative; rotation quadrants", () => {
  const months = ["2024-12", "2025-12", "2025-11"];
  expect(tableCells([3, 5, -2], months, [1, 2, -1], false, "avg")[11]).toBe(4);
  expect(tableCells([3, 5, -2], months, [1, 2, -1], true, "avg")[11]).toBe(2.5);
  expect(tableCells([3, 5, -2], months, [1, 2, -1], false, "win")[10]).toBe(0);
  expect(tableCells([3, 5, -2], months, [1, 2, -1], false, "avg")[0]).toBeNull();
  expect([quadrant(101, 101), quadrant(101, 99), quadrant(99, 99), quadrant(99, 101)]).toEqual(["leading", "weakening", "lagging", "improving"]);
  // a smooth tail passes through every point
  const d = smoothPath([[0, 0], [10, 5], [20, 0], [30, 5]]);
  expect(d.startsWith("M0,0 C")).toBe(true);
  expect(d.match(/ 10,5| 20,0| 30,5/g)).toEqual([" 10,5", " 20,0", " 30,5"]);
});
it("the map opens on the current month, a sector opens its stocks, and the table and rotation views render", async () => {
  const onOpenStock = vi.fn();
  const host = await mount(<SectorsPanel market="in" onOpenStock={onOpenStock} />);
  await settle(); await flush();
  expect(calls.q.at(-1)).toMatchObject({ years: 10 });
  expect(host.querySelector('.sec-months [aria-pressed="true"]')!.textContent).toBe("Dec");
  expect(host.textContent).toContain("2 NSE sectors");
  // jsdom has no layout: the tiles exist as list items even at zero size
  const metals = [...host.querySelectorAll<HTMLButtonElement>(".sec-tile")].find((b) => b.title.startsWith("Metals & Mining"));
  expect(metals?.title).toContain("median of 3 stocks +5.0%");
  await act(async () => metals!.click());
  expect(host.querySelector('[role="dialog"]')!.getAttribute("aria-label")).toBe("Metals & Mining stocks");
  const rows = [...host.querySelectorAll(".sec-stock-table tbody tr")].map((r) => r.children[1].textContent);
  expect(rows[0]).toContain("HINDALCO");
  await act(async () => host.querySelector<HTMLButtonElement>(".sec-sym")!.click());
  expect(onOpenStock).toHaveBeenCalledWith("HINDALCO");
  await act(async () => host.querySelector<HTMLButtonElement>('[aria-label="Close"]')!.click());
  await act(async () => [...host.querySelectorAll<HTMLButtonElement>("button")].find((b) => b.textContent === "Table")!.click());
  expect([...host.querySelectorAll(".sec-table tbody th")].map((t) => t.textContent)).toEqual(["Metal", "Realty", "NIFTY 50 bench"]); // short names, as the Seasonality table
  await act(async () => [...host.querySelectorAll<HTMLButtonElement>("button")].find((b) => b.textContent === "Rotation")!.click());
  expect(host.querySelector(".rq-leading")!.textContent).toContain("Leading");
  expect(host.querySelector(".sec-rrg")).not.toBeNull();
  // playback: Play turns into Pause, the date slider covers every bar
  expect(host.querySelector<HTMLInputElement>(".sec-scrub")!.max).toBe("1");
  await act(async () => host.querySelector<HTMLButtonElement>("[data-lab-rot-play]")!.click());
  expect(host.querySelector("[data-lab-rot-play]")!.textContent).toBe("Pause");
  expect(host.textContent).toContain("No prices for HEGRAPHITE");
});
it("outside India the tab says why it is empty", async () => {
  const host = await mount(<SectorsPanel market="us" />);
  expect(host.textContent).toContain("switch the market to India");
});
