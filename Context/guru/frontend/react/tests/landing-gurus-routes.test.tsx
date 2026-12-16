import {expect,it,vi} from "vitest";
import {renderToStaticMarkup} from "react-dom/server";
import {resolveRoute} from "../src/app/routes";
import {GuruCard} from "../src/components/GuruCard";
vi.mock("../src/compat/runtime.js",()=>({}));
// UI 16 Dec 2026: #/ = landing page, #/gurus = the library; old #/?filters links open the library with their filters.
it("routes the landing page, the gurus library and old library links",async()=>{
 expect(resolveRoute("#/")).toMatchObject({name:"home",path:"/"});
 expect(resolveRoute("")).toMatchObject({name:"home",path:"/"});
 expect(resolveRoute("#/gurus")).toMatchObject({name:"home",path:"/gurus"});
 const old=resolveRoute("#/?library_view=books&library_q=connors");
 expect(old).toMatchObject({name:"home",path:"/gurus"});expect(old.query.get("library_q")).toBe("connors");
 expect(resolveRoute("#/guru/connors")).toMatchObject({name:"author",id:"connors"});
 const {customPages}=await import("../src/app/custom-pages");
 const landing=customPages.find(p=>p.path==="/");
 expect(landing?.needsVault).toBe(true);expect(landing?.showInNavigation).toBeFalsy();
});
it("draws the gurus card from live fields: portrait or name plate, years, covers, counts and the review notice",()=>{
 const base={curated:true,id:"x",name:"Mark Boucher",href:"#/guru/x",photo:"",initials:"MB",tagline:"Science of Trading workbook",preview:"",entries:2,catalogue:2,reading:0,families:62,available:17,status:"available",statusTitle:"Backtested",statusText:"Available computed backtests. Book rules and declared adaptations remain labelled separately.",sharpe:null,years:"1995 to 1999",firstYear:1995,person:true,covers:[{id:"a",title:"The Science of Trading",src:""},{id:"b",title:"Hedge Fund",src:"data/covers/b.jpg"}]};
 const html=renderToStaticMarkup(<GuruCard author={base}/>);
 expect(html).toContain("gc-plate");expect(html).toContain("Boucher");expect(html).toContain("1995 to 1999");
 expect(html).toContain('src="data/covers/b.jpg"');expect(html).toContain(">62<");expect(html).toContain(">17<");
 expect(html).toContain("About this author");expect(html).toContain("Book rules and declared adaptations remain labelled separately");
 expect(html).toContain('width:27.4%');
 const photo=renderToStaticMarkup(<GuruCard author={{...base,photo:"img/gurus/x.jpg",person:false}}/>);
 expect(photo).toContain('src="img/gurus/x.jpg"');expect(photo).not.toContain("gc-plate");expect(photo).toContain("Research house");
});
