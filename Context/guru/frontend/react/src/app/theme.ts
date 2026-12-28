/** Colour palettes in the header picker (user, 28 Dec 2026). The id is the data-theme in styles.css; "plum" holds the navy default.
 *  The choice is kept in this browser. The theme on the account is still ignored: old accounts carry one nobody picked. */
export const PALETTES = [
  { id: "plum", name: "Navy", color: "#24406B" },
  { id: "cobalt", name: "Blue", color: "#315AD6" },
  { id: "lagoon", name: "Teal", color: "#00697A" },
  { id: "forest", name: "Green", color: "#357552" },
  { id: "sand", name: "Copper", color: "#AE582C" },
] as const;
const KEY = "vault-palette";
export function savedPalette(): string {
  try { const id = localStorage.getItem(KEY); if (PALETTES.some(p => p.id === id)) return id!; } catch { /* storage blocked */ }
  return "plum";
}
export function choosePalette(id: string) {
  try { localStorage.setItem(KEY, id); } catch { /* storage blocked: lasts until reload */ }
  window.VaultRuntime.changeTheme?.(id);
}
