import {expect,it,vi} from "vitest";
import {renderToStaticMarkup} from "react-dom/server";
vi.mock("../src/compat/runtime.js",()=>({}));
// The app header (user picked the minimal option, 16 Dec 2026): every link, the current page, the account menu and the phone menu.
const account={user:{id:"u",name:"Kripal Sinh",role:"admin",email:""},settings:{}} as never;
const snapshot={route:{name:"strategies"}} as never;
it("keeps every link, the active page, the account menu and the phone menu",async()=>{
 const {AppHeader}=await import("../src/components/AppHeader");
 history.replaceState(null,"","/?header=m1#/strategies");
 const html=renderToStaticMarkup(<AppHeader account={account} snapshot={snapshot}/>);
 expect(html).toContain('class="topbar hdr"');expect(html).not.toContain("hdr-m");expect(html).not.toContain('id="themes"');
 for(const t of ['href="#/"','href="#/gurus"','href="#/strategies"','href="#/saved"','href="#/research"','href="#/graph"',"YT Strategies",'href="/admin.html"',"Sign out","Kripal Sinh",">KS<",'id="saved-count"',">Strategy Vault<"])expect(html).toContain(t);
 expect(html).toMatch(/href="#\/strategies"[^>]*aria-current="page"|aria-current="page"[^>]*href="#\/strategies"/);
 expect(html).toContain('aria-haspopup="true"');expect(html).toContain('aria-label="Open menu"');
 expect(html).not.toContain("Meet the gurus");expect(html).not.toContain("Search strategies");
 const viewer=renderToStaticMarkup(<AppHeader account={{user:{id:"v",name:"Ann",role:"viewer",email:""},settings:{}} as never} snapshot={snapshot}/>);
 expect(viewer).not.toContain("/admin.html");
});
it("offers the colour palettes and keeps the choice in this browser",async()=>{
 const {PALETTES,choosePalette,savedPalette}=await import("../src/app/theme");
 const {readFileSync}=await import("node:fs");
 const css=readFileSync("src/styles.css","utf8"),index=readFileSync("index.html","utf8");
 for(const p of PALETTES){expect(css).toContain(`:root[data-theme="${p.id}"] {--bg:`);expect(index).toContain(`"${p.id}"`);}
 const changeTheme=vi.fn();window.VaultRuntime={changeTheme} as never;
 localStorage.removeItem("vault-palette");expect(savedPalette()).toBe("plum");
 choosePalette("forest");expect(savedPalette()).toBe("forest");expect(changeTheme).toHaveBeenCalledWith("forest");
 localStorage.setItem("vault-palette","midnight");expect(savedPalette()).toBe("plum");localStorage.removeItem("vault-palette");
});
