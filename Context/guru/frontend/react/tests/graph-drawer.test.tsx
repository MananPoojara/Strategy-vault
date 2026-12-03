import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, describe, expect, it, vi } from "vitest";
import { escapeTarget } from "../src/services/graph/cosmos";
import { GroupsDrawer } from "../src/pages/graph/GroupsDrawer";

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
