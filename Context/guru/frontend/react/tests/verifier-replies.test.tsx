import { afterEach, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot } from "react-dom/client";
import { VerifyBox } from "../src/pages/CatalogueVerify";
import { filterBooks, type CatBook } from "../src/services/research-catalogue";

const book = (id: string, r?: CatBook["r"]): CatBook => ({ id, g: "G", t: id, a: "", y: "", s: ["S"], p: "", b: "read_no_rules", e: "", n: "", cb: "", c: 0, r });
const buckets = [{ key: "read_no_rules", label: "Read", done: true, explain: "" }];
afterEach(() => vi.unstubAllGlobals());

it("lists the books with a reply and the books the verifier says have rules", () => {
  const books = [book("a", { text: "x", at: "2026-12-25" }), book("b", { rules: true }), book("c")];
  const ids = (k: string) => filterBooks(books, buckets, "", k, "").map(b => b.id);
  expect(ids("reply")).toEqual(["a"]);
  expect(ids("vrules")).toEqual(["b"]);
  expect(ids("read_no_rules")).toEqual(["a", "b", "c"]);
});

async function box(checkedAt: string) {
  vi.stubGlobal("fetch", vi.fn(async () => ({ ok: true, text: async () => JSON.stringify({ v: "disagree", note: "old note", by: "V", at: checkedAt }) })));
  const host = document.createElement("div"); document.body.append(host);
  const root = createRoot(host);
  await act(async () => { root.render(<VerifyBox id="a" status="converted" me={{ name: "V", canWrite: true }} reply={{ rules: true, ask: true, text: "Which page?", at: "2026-12-25T17:00:00+05:30" }} />); });
  const text = host.textContent ?? "", btn = host.querySelector<HTMLButtonElement>(".rc-vbtn")!, label = btn.textContent;
  await act(async () => { btn.click(); });
  const note = host.querySelector("textarea")!.value;
  act(() => root.unmount()); host.remove();
  return { text, label, note };
}
it("asks the verifier to answer a reply written after the check, with an empty note", async () => {
  const x = await box("2026-12-24T10:00:00Z");
  expect(x.text).toContain("Which page?"); expect(x.text).toContain("Waiting for the verifier");
  expect(x.label).toBe("Check again and answer"); expect(x.note).toBe("");
});
it("shows a reply as answered once the check is newer", async () => {
  const x = await box("2026-12-26T10:00:00Z");
  expect(x.text).toContain("has answered this reply"); expect(x.label).toBe("Change check"); expect(x.note).toBe("old note");
});
