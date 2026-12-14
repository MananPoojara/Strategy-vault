/** Receipt sources for the cosmos gates (G4): catalogue fields by indicator id, and the frontend files by path. The rule table
 *  is looked up by its line ("  \"<id>\": {…}"), so a quote must sit on that indicator's own line. */
import type { Indicator } from "../../src/features/lab/types";
import { RULES_FILE } from "../../src/features/lab/cosmos/graph";

export function resolver(catalogue: ReadonlyMap<string, Indicator>, files: Readonly<Record<string, string>>) {
  return (ref: string): string | undefined => {
    const m = /^catalogue:indicators\[(.+?)\]\.(\w+)$/.exec(ref);
    if (m) {
      const v = (catalogue.get(m[1]) as unknown as Record<string, unknown> | undefined)?.[m[2]];
      return v === undefined ? undefined : typeof v === "string" ? v : JSON.stringify(v);
    }
    const [file, key = ""] = ref.split("#");
    const text = files[file];
    if (text === undefined) return undefined;
    if (file === RULES_FILE) return text.split("\n").find((l) => l.startsWith(`  "${key.split(".")[0]}": `));
    return text;
  };
}
