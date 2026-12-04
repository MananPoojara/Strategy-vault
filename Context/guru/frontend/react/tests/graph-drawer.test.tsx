import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, describe, expect, it, vi } from "vitest";
import { escapeTarget } from "../src/services/graph/cosmos";
import { GroupsDrawer } from "../src/pages/graph/GroupsDrawer";
import { enterFull, exitFull, prefFor, readStagePref, STAGE_PREF_KEY, stageDark, stageTokens, stageVars, writeStagePref } from "../src/services/graph/stage";
import { contrast, galaxyPalette, mapPalette, NIGHT_HUES, spaceColors, stageMode } from "../src/services/graph/universe";
import type { Tokens } from "../src/services/graph/visual";

let root: Root | undefined, host: HTMLDivElement | undefined;
afterEach(async () => { if (root) await act(async () => root!.unmount()); host?.remove(); root = undefined; host = undefined; });
async function mount(open: boolean, onOpen = vi.fn(), onClose = vi.fn()) {
  Object.assign(globalThis, {IS_REACT_ACT_ENVIRONMENT: true});
  host = document.createElement("div"); document.body.appendChild(host); root = createRoot(host);
  await act(async () => root!.render(<GroupsDrawer open={open} onOpen={onOpen} onClose={onClose} toggle="Groups" title={<h2>9 styles</h2>}><p>clusters</p></GroupsDrawer>));
  return {btn: host.querySelector(".kg-groups-btn") as HTMLButtonElement, aside: host.querySelector("aside#kg-groups") as HTMLElement, onOpen, onClose};
}

describe("cosmos Groups drawer", () => {
  it("closed: the stage keeps its width; the drawer is hidden from focus and the toggle opens it", async () => {
    const {btn, aside, onOpen} = await mount(false);
    expect(aside.classList.contains("open")).toBe(false);
    expect(aside.getAttribute("aria-hidden")).toBe("true");
    expect(aside.hasAttribute("inert")).toBe(true);
    expect(btn.hidden).toBe(false);
    expect(btn.getAttribute("aria-expanded")).toBe("false");
    expect(btn.getAttribute("aria-controls")).toBe("kg-groups");
    await act(async () => btn.click());
    expect(onOpen).toHaveBeenCalledTimes(1);
  });
  it("open: the panel shows its title and content, the toggle steps aside, and ✕ closes it", async () => {
    const {btn, aside, onClose} = await mount(true);
    expect(aside.classList.contains("open")).toBe(true);
    expect(aside.getAttribute("aria-hidden")).toBe("false");
    expect(aside.hasAttribute("inert")).toBe(false);
    expect(btn.hidden).toBe(true);
    expect(aside.textContent).toContain("9 styles");
    expect(aside.textContent).toContain("clusters");
    await act(async () => (aside.querySelector("button.kg-x") as HTMLButtonElement).click());
    expect(onClose).toHaveBeenCalledTimes(1);
  });
  it("Escape closes one layer at a time: filters, path, card, drawer, then the unfolded cluster", () => {
    const all = {filters: true, path: true, focus: true, drawer: true, cluster: true};
    expect(escapeTarget(all)).toBe("filters");
    expect(escapeTarget({...all, filters: false})).toBe("path");
    expect(escapeTarget({...all, filters: false, path: false})).toBe("focus");
    expect(escapeTarget({...all, filters: false, path: false, focus: false})).toBe("drawer");
    expect(escapeTarget({filters: false, path: false, focus: false, drawer: false, cluster: true})).toBe("cluster");
    expect(escapeTarget({filters: false, path: false, focus: false, drawer: false, cluster: false})).toBeNull();
  });
});

describe("cosmos stage: full screen and Light | Dark", () => {
  const light: Tokens = {bg: [242, 249, 250], panel: [255, 255, 255], ink: [11, 42, 51], ink2: [52, 82, 92], ink3: [107, 138, 147], steel: [203, 226, 231], rule: [225, 239, 242],
    blue: [6, 122, 135], chart: [10, 163, 180], green: [10, 154, 82], red: [224, 45, 60], bh: [143, 169, 179], dark: false};
  const dark: Tokens = {bg: [13, 23, 39], panel: [19, 33, 53], ink: [237, 245, 253], ink2: [189, 208, 226], ink3: [145, 172, 197], steel: [54, 81, 109], rule: [38, 61, 86],
    blue: [101, 188, 233], chart: [82, 198, 220], green: [102, 211, 167], red: [244, 130, 146], bh: [223, 178, 118], dark: true};
  afterEach(() => { try { localStorage.clear(); } catch { /* none */ } vi.restoreAllMocks(); });

  it("Escape closes the legend after the filters and before the path panel", () => {
    const base = {filters: false, path: true, focus: true, drawer: true, cluster: true};
    expect(escapeTarget({...base, legend: true})).toBe("legend");
    expect(escapeTarget({...base, filters: true, legend: true})).toBe("filters");
    expect(escapeTarget({...base, legend: false})).toBe("path");
  });
  it("Escape leaves full screen before anything else", () => {
    expect(escapeTarget({full: true, filters: true, path: true, focus: true, drawer: true, cluster: true})).toBe("full");
    expect(escapeTarget({full: false, filters: false, path: false, focus: false, drawer: true, cluster: true})).toBe("drawer");
  });
  it("full screen uses the Fullscreen API on the stage, and the fixed fallback where it is missing or refused", async () => {
    const el = document.createElement("div");
    expect(await enterFull(el)).toBe("css"); // jsdom has no Fullscreen API
    const req = vi.fn(() => Promise.resolve());
    Object.assign(el, {requestFullscreen: req});
    expect(await enterFull(el)).toBe("api");
    expect(req).toHaveBeenCalledTimes(1);
    Object.assign(el, {requestFullscreen: () => Promise.reject(new Error("no gesture"))});
    expect(await enterFull(el)).toBe("css");
    // leaving: only the API mode calls exitFullscreen, and only while something is full screen
    const exit = vi.fn(() => Promise.resolve());
    const doc = {fullscreenElement: el, exitFullscreen: exit} as unknown as Document;
    await exitFull("css", doc); expect(exit).not.toHaveBeenCalled();
    await exitFull("api", doc); expect(exit).toHaveBeenCalledTimes(1);
    await exitFull("api", {fullscreenElement: null, exitFullscreen: exit} as unknown as Document); expect(exit).toHaveBeenCalledTimes(1);
  });
  it("the stage follows the site theme by default; Light | Dark overrides it and is remembered", () => {
    expect(readStagePref()).toBe("auto");
    expect(stageDark(false, "auto")).toBe(false);
    expect(stageDark(true, "auto")).toBe(true);
    // choosing the site's own mode clears the override
    expect(prefFor(false, "light")).toBe("auto");
    expect(prefFor(false, "dark")).toBe("dark");
    expect(prefFor(true, "light")).toBe("light");
    writeStagePref("dark");
    expect(localStorage.getItem(STAGE_PREF_KEY)).toBe("dark");
    expect(readStagePref()).toBe("dark");
    writeStagePref("auto");
    expect(localStorage.getItem(STAGE_PREF_KEY)).toBeNull();
    localStorage.setItem(STAGE_PREF_KEY, "neon");
    expect(readStagePref()).toBe("auto");
  });
  it("blocked storage never breaks the stage", () => {
    vi.spyOn(Storage.prototype, "getItem").mockImplementation(() => { throw new Error("blocked"); });
    vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => { throw new Error("blocked"); });
    expect(readStagePref()).toBe("auto");
    expect(() => writeStagePref("dark")).not.toThrow();
  });
  it("the override gives the paper or night palette from the same theme", () => {
    expect(stageTokens(light, "auto")).toBe(light);
    expect(stageTokens(light, "light")).toBe(light);
    expect(stageVars(light, light)).toEqual({});
    const night = stageTokens(light, "dark"), ns = spaceColors(night);
    expect(stageMode(night)).toBe("night");
    expect(ns.mode).toBe("night");
    expect(contrast(ns.text, ns.deep)).toBeGreaterThanOrEqual(7);
    expect(stageVars(light, night)["--panel"]).toMatch(/^rgb\(/);
    const paper = stageTokens(dark, "light"), ps = spaceColors(paper);
    expect(stageMode(paper)).toBe("paper");
    expect(contrast(ps.text, ps.deep)).toBeGreaterThanOrEqual(7);
    for (const c of galaxyPalette(paper)) expect(contrast(c, ps.deep)).toBeGreaterThanOrEqual(3);
  });
  it("map colours: ten distinct hues at night on a near-black stage; on paper every hue holds 3:1", () => {
    const night = mapPalette(dark);
    expect(night.hues).toBe(NIGHT_HUES);
    expect(new Set(night.hues.map(c => c.join())).size).toBe(10);
    const ns = spaceColors(dark);
    expect(Math.max(...ns.deep)).toBeLessThan(20);
    for (const c of night.hues) expect(contrast(c, ns.deep)).toBeGreaterThanOrEqual(4.5);
    const paper = mapPalette(light), ps = spaceColors(light);
    expect(paper.hues).toHaveLength(10);
    for (const c of paper.hues) expect(contrast(c, ps.deep)).toBeGreaterThanOrEqual(3);
  });
});
