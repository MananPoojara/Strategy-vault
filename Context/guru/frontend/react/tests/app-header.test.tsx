import {expect,it,vi} from "vitest";
import {renderToStaticMarkup} from "react-dom/server";
vi.mock("../src/compat/runtime.js",()=>({}));
// Minimal header options for the user's comparison (16 Dec 2026): ?header=m1|m2, remembered in this browser, default m1.
const account={user:{id:"u",name:"Kripal Sinh",role:"admin",email:""},settings:{}} as never;
const snapshot={route:{name:"strategies"}} as never;
it("picks the header option from ?header=, remembers it, and defaults to m1",async()=>{
 const {headerVariant}=await import("../src/components/AppHeader");
 localStorage.removeItem("vault-header");history.replaceState(null,"","/#/");
 expect(headerVariant()).toBe("m1");
 history.replaceState(null,"","/?header=m2#/gurus");expect(headerVariant()).toBe("m2");
 history.replaceState(null,"","/#/gurus");expect(headerVariant()).toBe("m2");
 history.replaceState(null,"","/?header=a#/");expect(headerVariant()).toBe("m2");
 localStorage.setItem("vault-header","b");history.replaceState(null,"","/#/");expect(headerVariant()).toBe("m1");
 localStorage.removeItem("vault-header");
});
it("keeps every link, the active page, the account menu and the phone menu in each option",async()=>{
 const {AppHeader}=await import("../src/components/AppHeader");
 for(const v of ["m1","m2"]){
  localStorage.setItem("vault-header",v);history.replaceState(null,"","/#/strategies");
  const html=renderToStaticMarkup(<AppHeader account={account} snapshot={snapshot}/>);
  expect(html).toContain(`hdr-${v}`);expect(html).not.toContain('id="themes"');
  for(const t of ['href="#/"','href="#/gurus"','href="#/strategies"','href="#/saved"','href="#/research"','href="#/graph"',"YT Strategies",'href="/admin.html"',"Sign out","Kripal Sinh",">KS<",'id="saved-count"'])expect(html).toContain(t);
  expect(html).toMatch(/href="#\/strategies"[^>]*aria-current="page"|aria-current="page"[^>]*href="#\/strategies"/);
  expect(html).toContain('aria-haspopup="true"');expect(html).toContain('aria-label="Open menu"');
  expect(html).not.toContain("Meet the gurus");expect(html).not.toContain("Search strategies");expect(html).toContain(">Strategy Vault<");
 }
 localStorage.removeItem("vault-header");
 const viewer=renderToStaticMarkup(<AppHeader account={{user:{id:"v",name:"Ann",role:"viewer",email:""},settings:{}} as never} snapshot={snapshot}/>);
 expect(viewer).not.toContain("/admin.html");
});
