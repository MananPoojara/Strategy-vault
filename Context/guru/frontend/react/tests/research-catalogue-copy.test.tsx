import { afterEach, describe, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { CopyPath } from "../src/pages/ResearchCatalogue";

let root: Root | undefined, host: HTMLDivElement | undefined;
afterEach(() => { act(() => root?.unmount()); host?.remove(); vi.restoreAllMocks(); });
const mount = (path: string) => { host = document.createElement("div"); document.body.append(host); root = createRoot(host); act(() => root!.render(<CopyPath path={path} />)); return host.querySelector("button")!; };
const click = async (b: HTMLButtonElement) => { await act(async () => { b.click(); }); };

describe("catalogue copy-path button", () => {
  it("copies the full share path over plain http (execCommand fallback)", async () => {
    let copied = "";
    document.execCommand = vi.fn(() => { copied = document.querySelector("textarea")?.value ?? ""; return true; });
    const path = "\\\\192.168.4.50\\Research\\USB HDD 1\\Bonus Materials\\ActiveTrading.pdf";
    const b = mount(path);
    expect(b.getAttribute("aria-label")).toBe("Copy share path");
    await click(b);
    expect(copied).toBe(path);
    expect(b.getAttribute("aria-label")).toBe("Copied");
    expect(document.querySelector("textarea")).toBeNull();
  });
  it("says so when the copy fails", async () => {
    document.execCommand = vi.fn(() => false);
    const b = mount("\\\\x\\y.pdf");
    await click(b);
    expect(b.textContent).toContain("Copy failed");
  });
});
