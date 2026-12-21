import {expect,it} from "vitest";
import {renderToStaticMarkup} from "react-dom/server";
import {HomePage} from "../src/pages/HomePage";
import type {HomeModel,ViewSnapshot} from "../src/state/store";
it("uses plain counter labels without changing supplied counts; no share-file notes on the home page (user, 18 Nov)",()=>{
 const home:HomeModel={market:"in",identifiedAuthors:77,strategiesFound:109,backtestedStrategies:58,progressCurrent:true,counts:{strategies:109,strategiesBacktested:58,variants:150,variantsWithResult:90,books:12,authors:9,grouping:'method key book:(family or id)',catalogue:{bookEntries:929,booksCoded:925,booksBacktested:734,profiles:253,profilesBacktested:221},asOf:{id:"int-1202f",when:"2 Dec 2026, 10:26 IST",text:"int-1202f 2 Dec 2026, 10:26 IST"}},implementedMethods:83,enabledVariants:162,implementedBooks:12,curatedAuthors:71,scope:"trading",inventoryGroups:4745,inventoryEntries:35712,authors:1453,entries:3827,families:15,symbol:"Nifty 50",symbolCount:3,basket:false,authorCards:[],bookCards:[],page:{page:1,pages:1,total:0,key:"library_page",label:"authors"},query:"",category:"",view:"authors",indices:[],baskets:[],symbols:[],usAvailable:false,guilloche:"",connorsLink:"#/guru/connors",strategiesLink:"#/strategies"};
 const snapshot:ViewSnapshot={revision:1,loading:false,error:null,html:"",route:null,status:"",state:{},home,reading:null};
 const html=renderToStaticMarkup(<HomePage snapshot={snapshot}/>);
 expect(html).not.toContain("still calculating");
 expect(renderToStaticMarkup(<HomePage snapshot={{...snapshot,home:{...home,symbol:"NIFTY 50",resultsPending:true}}}/>)).toContain("Backtest details for NIFTY 50 are still calculating");
 // User 2 Dec 2026: exactly four tiles, share first (share counts load from data/research-share-count.json after mount).
 expect(html).not.toContain("estimate");expect(html).not.toContain("Total Strategies");
 expect((html.match(/data-tile=/g)||[]).length).toBe(5);
 expect(html).toContain("<dt>Resources</dt>");expect(html).toContain("<dt>Authors</dt>");expect(html).toContain("<dt>Articles</dt>");expect(html).not.toContain("count-def");expect(html).not.toContain("on the research share");expect(html).toContain("<dt>Strategies coded</dt>");expect(html).toContain("<dt>Strategies backtested</dt>");
 expect(html).toContain("150 variants");expect(html).toContain("90 variants with a result");expect(html).toContain("Counts as of int-1202f 2 Dec 2026, 10:26 IST");
 expect(html).not.toContain('data-count="77"');expect(html).toContain('data-count="109"');expect(html).toContain('data-count="58"');
 expect(html).not.toContain("Book entries");expect(html).not.toContain("Author profiles");expect(html).not.toContain('data-count="929"');
 expect(html).not.toContain("Download book inventory");expect(html).not.toContain(">Larry Connors</a>");expect(html).toContain("Browse all strategies");
 expect(html).not.toContain("Implemented methods");expect(html).not.toContain("Backtest families on");
 // Q534: authors / books are exact catalogue counts (no estimate tiles).
 // User (18 Nov 2026): the explanatory notes and the Research share files strip are removed from the home page.
 expect(html).not.toContain("These estimates cover");expect(html).not.toContain("Research share files");expect(html).not.toContain("same name and size");
});
