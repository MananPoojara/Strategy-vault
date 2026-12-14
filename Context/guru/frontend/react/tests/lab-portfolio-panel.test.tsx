import {afterEach,expect,it,vi} from "vitest";
import {PortfolioPanel,dbName,scratchList} from "../src/features/lab/PortfolioPanel";
import {defaultSpec} from "../src/features/lab/spec-model";
import {catalogue7Fixture,mount,unmount} from "./fixtures/lab";
import {act,useState} from "react";
import type {Spec} from "../src/features/lab/types";
import {withPortfolioMode} from "../src/features/lab/portfolio-model";
afterEach(unmount);
it("offers advertised modes and real stocks, keeps settings until explicitly edited",async()=>{
 const onChange=vi.fn();const cat={...catalogue7Fixture,portfolio:{modes:["signals","rotation"],max_universe:120,max_universe_list:50,max_open:50,max_combos:200,max_work:12000,rebalance:["bar","W","M","Q","Y"],baskets:[]}};
 const host=await mount(<PortfolioPanel spec={defaultSpec()} catalogue={cat} market="in" options={[]} onChange={onChange}/>);
 const signals=[...host.querySelectorAll<HTMLButtonElement>('[aria-label="Strategy mode"] button')].find(b=>b.textContent==="Portfolio · entry and exit signals")!;expect(signals).toBeDefined();
 expect(host.querySelector('[aria-label="Strategy mode"] [aria-pressed="true"]')!.textContent).toBe("Single instrument"); // the default
 expect([...host.querySelectorAll('[aria-label="Strategy mode"] button')].map(b=>b.textContent)).toEqual(["Single instrument","Portfolio · entry and exit signals"]); // rotation is under Ranking
 await act(async()=>signals.click());expect(onChange.mock.calls[0][0].portfolio.mode).toBe("signals");
 expect(onChange.mock.calls[0][0].execution?.capital).toBe(10_000_000); // a portfolio's AFL Initial equity
});
it("lists dated C&P universes by name with no member cap, and explains them when picked",async()=>{
 const cap={modes:["signals","rotation"],max_universe:120,max_universe_list:50,max_open:50,max_combos:200,max_work:12000,rebalance:["bar"],
  baskets:[{id:"nse500",members:500,membership_kind:"current_snapshot",supported:false},{id:"nse500_cp",label:"NSE 500 (members by date)",members:1494,membership_kind:"dated_aux",supported:true}]};
 const spec={...defaultSpec(),portfolio:{mode:"signals",universe:{basket:"nse500_cp"},max_open:5}} as never;
 const host=await mount(<PortfolioPanel spec={spec} catalogue={{...catalogue7Fixture,portfolio:cap}} market="in" options={[]} onChange={vi.fn()}/>);
 const opt=host.querySelector<HTMLInputElement>('[aria-label="Portfolio universe"] input[value="nse500_cp"]')!;
 expect(opt.closest("label")!.textContent).toBe("NSE 500 (members by date)by date1494 names");expect(opt.disabled).toBe(false);expect(opt.checked).toBe(true);
 expect(host.textContent).toContain("bought only on days it was in it");
});
it("opens an AmiBroker database's watchlist with its Aux filters, as AmiBroker does",async()=>{
 const cap={modes:["signals"],max_universe:120,max_universe_list:50,max_open:50,max_combos:200,max_work:12000,rebalance:["bar"],
  baskets:[{id:"nse500_cp",label:"NSE 500 (members by date)",members:1494,membership_kind:"dated_aux",supported:true},
   {id:"ami-cp-currentfo",label:"CURRENT FO",database:"C&P DATABASE",members:94,membership_kind:"ami_watchlist",supported:true},
   {id:"ami-cp-nifty50cp141",label:"Nifty 50 C&P 141",database:"C&P DATABASE",members:138,membership_kind:"ami_watchlist",supported:true}]};
 const onChange=vi.fn();const spec={...defaultSpec(),portfolio:{mode:"signals",universe:{basket:"nse500_cp"},max_open:5}} as never;
 const host=await mount(<PortfolioPanel spec={spec} catalogue={{...catalogue7Fixture,portfolio:cap}} market="in" options={[]} onChange={onChange}/>);
 const db=host.querySelector<HTMLSelectElement>('select[aria-label="Database"]')!;expect([...db.options].map(o=>o.value)).toEqual(["C&P DATABASE",expect.stringContaining("Vault lists")]);
 await act(async()=>{db.value="C&P DATABASE";db.dispatchEvent(new Event("change",{bubbles:true}));});
 expect(onChange.mock.calls[0][0].portfolio.universe).toEqual({basket:"ami-cp-nifty50cp141"}); // the team's watchlist when present
 await unmount();const opened={...defaultSpec(),portfolio:{mode:"signals",universe:{basket:"ami-cp-currentfo"},max_open:5}} as never;onChange.mockClear();
 const h2=await mount(<PortfolioPanel spec={opened} catalogue={{...catalogue7Fixture,portfolio:cap}} market="in" options={[]} onChange={onChange}/>);
 expect(h2.querySelector<HTMLSelectElement>('[aria-label="Watchlist"]')!.value).toBe("ami-cp-currentfo");
 await act(async()=>h2.querySelector<HTMLInputElement>('input[aria-label="Aux1"]')!.click());expect(onChange.mock.calls[0][0].execution.aux1).toBe(true);
});
it("names databases without their folder suffix, and never lets Aux2 block every buy where it is not filled",async()=>{
 expect(dbName("C&P DATABASE DATABASE UPDATED TILL 16-10-2026")).toBe("C&P DATABASE · till 16-10-2026");
 expect(dbName("NIFTY 50 C&P (With Aux On - Off)_Updated Till 16-10-2026")).toBe("NIFTY 50 C&P (With Aux On - Off) · till 16-10-2026");
 const cap={modes:["signals"],max_universe:120,max_universe_list:50,max_open:50,max_combos:200,max_work:12000,rebalance:["bar"],
  baskets:[{id:"ami-n50-currentnifty",label:"Current Nifty",database:"NIFTY 50 C&P (With Aux On - Off)_Updated Till 16-10-2026",members:50,membership_kind:"ami_watchlist",supported:true}]};
 const spec={...defaultSpec(),portfolio:{mode:"signals",universe:{basket:"ami-n50-currentnifty"},max_open:5}} as never;
 const host=await mount(<PortfolioPanel spec={spec} catalogue={{...catalogue7Fixture,portfolio:cap}} market="in" options={[]} onChange={vi.fn()}/>);
 expect(host.querySelector('input[aria-label="Aux1"]')!.closest("label")!.textContent).toContain("in NIFTY 50 that day");
 const aux2=host.querySelector<HTMLInputElement>('input[aria-label="Aux2"]')!;expect(aux2.disabled).toBe(true);expect(aux2.closest("label")!.textContent).toContain("not filled in this database");
});
it("hides the team's scratch watchlists but keeps the research lists and one already chosen",async()=>{
 for(const n of ["123","Check","Temp_123","Temp1","temp_50","NEW STOCK CHECK(IGNORE)","WL For AFL Check","List 62"])expect(scratchList(n),n).toBe(true);
 for(const n of ["Nifty 50 C&P 141","Current Nifty","NSE 500 C&P","FO SCRIPTS C&P","MOM Symbol","new Added","C&P Stocks"])expect(scratchList(n),n).toBe(false);
 const w=(id:string,label:string)=>({id,label,database:"NIFTY 50 C&P",members:5,membership_kind:"ami_watchlist",supported:true});
 const cap={modes:["signals"],max_universe:120,max_universe_list:50,max_open:50,max_combos:200,max_work:12000,rebalance:["bar"],baskets:[w("ami-n50-check","Check"),w("ami-n50-temp123","Temp_123"),w("ami-n50-currentnifty","Current Nifty")]};
 const at=async(basket:string)=>{await unmount();const h=await mount(<PortfolioPanel spec={{...defaultSpec(),portfolio:{mode:"signals",universe:{basket},max_open:5}} as never} catalogue={{...catalogue7Fixture,portfolio:cap}} market="in" options={[]} onChange={vi.fn()}/>);
  return [...h.querySelectorAll<HTMLOptionElement>('select[aria-label="Watchlist"] option')].map(o=>o.value);};
 expect(await at("ami-n50-currentnifty")).toEqual(["ami-n50-currentnifty"]);
 expect(await at("ami-n50-check")).toEqual(["ami-n50-check","ami-n50-currentnifty"]); // a saved strategy keeps its list
});
it("ticks AmiBroker's backtestRegular: a missed buy blocks the stock until its sell (signals mode only)",async()=>{
 const cap={modes:["signals","rotation"],max_universe:120,max_universe_list:50,max_open:50,max_combos:200,max_work:12000,rebalance:["bar"],baskets:[{id:"nse500_cp",label:"NSE 500 (members by date)",members:1494,membership_kind:"dated_aux",supported:true}]};
 const onChange=vi.fn();const spec={...defaultSpec(),portfolio:{mode:"signals",universe:{basket:"nse500_cp"},max_open:5}} as never;
 const host=await mount(<PortfolioPanel spec={spec} catalogue={{...catalogue7Fixture,portfolio:cap}} market="in" options={[]} onChange={onChange}/>);
 const tab=[...host.querySelectorAll<HTMLButtonElement>("button")].find(b=>b.textContent==="Ranking");if(tab)await act(async()=>tab.click());
 const box=host.querySelector<HTMLInputElement>('input[aria-label="Missed buy blocks the stock"]')!;expect(box.checked).toBe(false);
 await act(async()=>box.click());expect(onChange.mock.calls[0][0].portfolio.backtest_mode).toBe("regular");
 await unmount();onChange.mockClear();
 const on={...defaultSpec(),portfolio:{mode:"signals",universe:{basket:"nse500_cp"},max_open:5,backtest_mode:"regular"}} as never;
 const h2=await mount(<PortfolioPanel spec={on} catalogue={{...catalogue7Fixture,portfolio:cap}} market="in" options={[]} onChange={onChange}/>);
 const t2=[...h2.querySelectorAll<HTMLButtonElement>("button")].find(b=>b.textContent==="Ranking");if(t2)await act(async()=>t2.click());
 const b2=h2.querySelector<HTMLInputElement>('input[aria-label="Missed buy blocks the stock"]')!;expect(b2.checked).toBe(true);
 await act(async()=>b2.click());expect(onChange.mock.calls[0][0].portfolio.backtest_mode).toBeUndefined();
 await unmount();
 const rot={...defaultSpec(),portfolio:{mode:"rotation",universe:{basket:"nse500_cp"},max_open:5,score:{s:"close"}}} as never;
 const h3=await mount(<PortfolioPanel spec={rot} catalogue={{...catalogue7Fixture,portfolio:cap}} market="in" options={[]} onChange={vi.fn()}/>);
 const t3=[...h3.querySelectorAll<HTMLButtonElement>("button")].find(b=>b.textContent==="Ranking");if(t3)await act(async()=>t3.click());
 expect(h3.querySelector('input[aria-label="Missed buy blocks the stock"]')).toBeNull();
});
it("keeps the watchlist and missed-buy choice through Single instrument and back; a first portfolio starts as AmiBroker does",async()=>{
 const cap={modes:["signals","rotation"],max_universe:120,max_universe_list:50,max_open:50,max_combos:200,max_work:12000,rebalance:["bar"],
  baskets:[{id:"nse500_cp",label:"NSE 500 (members by date)",members:1494,membership_kind:"dated_aux",supported:true},
   {id:"ami-n50-nifty50cp141",label:"Nifty 50 C&P 141",database:"NIFTY 50 C&P",members:142,membership_kind:"ami_watchlist",supported:true},
   {id:"ami-n50-other",label:"Other list",database:"NIFTY 50 C&P",members:50,membership_kind:"ami_watchlist",supported:true}]};
 let last=defaultSpec() as Spec;
 function Host(){const [s,setS]=useState<Spec>(defaultSpec());last=s;return <PortfolioPanel spec={s} catalogue={{...catalogue7Fixture,portfolio:cap} as never} market="in" options={[]} onChange={setS}/>;}
 const host=await mount(<Host/>);
 const mode=(t:string)=>[...host.querySelectorAll<HTMLButtonElement>('[aria-label="Strategy mode"] button')].find(b=>b.textContent===t)!;
 await act(async()=>mode("Portfolio · entry and exit signals").click());
 expect(last.portfolio).toEqual({universe:{basket:"ami-n50-nifty50cp141"},max_open:10,backtest_mode:"regular",mode:"signals"});
 const wl=host.querySelector<HTMLSelectElement>('select[aria-label="Watchlist"]')!;
 await act(async()=>{wl.value="ami-n50-other";wl.dispatchEvent(new Event("change",{bubbles:true}));});
 await act(async()=>[...host.querySelectorAll<HTMLElement>('[role="tab"]')].find(t=>t.textContent==="Ranking")!.click());
 await act(async()=>host.querySelector<HTMLInputElement>('input[aria-label="Missed buy blocks the stock"]')!.click());
 expect(last.portfolio).toEqual({universe:{basket:"ami-n50-other"},max_open:10,mode:"signals"});
 await act(async()=>mode("Single instrument").click());expect(last.portfolio).toBeUndefined();
 await act(async()=>mode("Portfolio · entry and exit signals").click());
 expect(last.portfolio).toEqual({universe:{basket:"ami-n50-other"},max_open:10,mode:"signals"}); // as the user left it, not reset
 // rotation drops the signals-only backtest mode (the engine refuses it there)
 await act(async()=>mode("Single instrument").click());
 const withRegular=defaultSpec() as Spec;
 expect(withPortfolioMode({...withRegular,portfolio:{universe:{basket:"x"},mode:"signals",backtest_mode:"regular"}},"rotation").portfolio).toEqual({universe:{basket:"x"},mode:"rotation"});
});

const deskCap={modes:["signals","rotation"],max_universe:120,max_universe_list:50,max_open:5000,max_combos:200,max_work:12000,rebalance:["bar","M"],
 baskets:[{id:"ami-cp-nifty50cp141",label:"Nifty 50 C&P 141",database:"C&P DATABASE DATABASE UPDATED TILL 16-10-2026",members:138,membership_kind:"ami_watchlist",supported:true},
  {id:"ami-n50old-nifty50cp141",label:"Nifty 50 C&P 141",database:"NIFTY 50 C&P (With Aux On - Off)_Updated Till 16-10-2026",members:142,membership_kind:"ami_watchlist",supported:true},
  {id:"ami-n50-nifty50cp141",label:"Nifty 50 C&P 141",database:"NIFTY 50 C&P (With Aux On - Off)_Updated Till 11-11-2026",members:142,membership_kind:"ami_watchlist",supported:true}]};
const deskCat={...catalogue7Fixture,portfolio:deskCap,execution:{...catalogue7Fixture.execution!,entry_gates:["dead_stock","penny_price","turnover_filter","aux1","aux2"]}} as never;
function Desk({start,seen}:{start:Spec;seen(s:Spec):void}){const [s,setS]=useState<Spec>(start);seen(s);return <PortfolioPanel spec={s} catalogue={deskCat} market="in" options={[]} onChange={setS}/>;}
it("a first portfolio opens the latest NIFTY 50 C&P (With Aux On - Off) database's Nifty 50 C&P 141 with the AFL's portfolio parameters (owner, 09-12-2026)",async()=>{
 let last=defaultSpec() as Spec;const host=await mount(<Desk start={defaultSpec()} seen={s=>{last=s;}}/>);
 await act(async()=>[...host.querySelectorAll<HTMLButtonElement>('[aria-label="Strategy mode"] button')].find(b=>b.textContent==="Portfolio · entry and exit signals")!.click());
 expect(last.portfolio).toEqual({universe:{basket:"ami-n50-nifty50cp141"},max_open:10,backtest_mode:"regular",mode:"signals"});
 expect(last.execution).toMatchObject({capital:10_000_000,sizing:{pct_equity:10},dead_stock:true,skip_entry_on_circuit:true,defer_exit_on_circuit:true,aux1:true,limits:{prev_bar_equity:true}});
 expect(host.querySelector<HTMLSelectElement>('select[aria-label="Database"]')!.value).toBe("NIFTY 50 C&P (With Aux On - Off)_Updated Till 11-11-2026");
});
it("switching Single instrument ↔ Portfolio resets only the parameters the user has not changed (owner, 09-12-2026 Q22)",async()=>{
 let last=defaultSpec() as Spec;
 const edited={...defaultSpec(),execution:{capital:2_500_000,skip_entry_on_circuit:false}} as Spec; // equity typed; UC left off
 const host=await mount(<Desk start={edited} seen={s=>{last=s;}}/>);
 const mode=(t:string)=>[...host.querySelectorAll<HTMLButtonElement>('[aria-label="Strategy mode"] button')].find(b=>b.textContent===t)!;
 await act(async()=>mode("Portfolio · entry and exit signals").click());
 expect(last.execution).toMatchObject({capital:2_500_000,sizing:{pct_equity:10},dead_stock:true,skip_entry_on_circuit:true,defer_exit_on_circuit:true,aux1:true}); // equity kept; untouched UC follows
 // in the portfolio: % of equity typed 20 and DEAD STOCK NO (hold to the end)
 last={...last,execution:{...last.execution,sizing:{pct_equity:20},dead_stock:undefined,hold_delisted:true}} as Spec;
 await unmount();const h2=await mount(<Desk start={last} seen={s=>{last=s;}}/>);
 const mode2=(t:string)=>[...h2.querySelectorAll<HTMLButtonElement>('[aria-label="Strategy mode"] button')].find(b=>b.textContent===t)!;
 await act(async()=>mode2("Single instrument").click());
 expect(last.portfolio).toBeUndefined();
 expect(last.execution).toEqual({capital:2_500_000,sizing:{pct_equity:20},hold_delisted:true}); // the edits stay; UC/LC, Aux1, previous-bar equity go back off
 await act(async()=>mode2("Portfolio · entry and exit signals").click());
 expect(last.execution).toMatchObject({sizing:{pct_equity:20},hold_delisted:true});expect(last.execution?.dead_stock).toBeUndefined(); // NO stays NO
 expect(last.portfolio?.max_open).toBe(10);
});
it("rank rotation is a Ranking type under Ranking: Signal ranking or Rank rotation; a saved rotation opens there (owner, 09-12-2026 Q20)",async()=>{
 let last=defaultSpec() as Spec;
 const rot={...defaultSpec(),execution:{capital:10_000_000},portfolio:{mode:"rotation",universe:{basket:"ami-n50-nifty50cp141"},max_open:10,score:{s:"close"},worst_rank_held:12}} as Spec;
 const host=await mount(<Desk start={rot} seen={s=>{last=s;}}/>);
 expect(host.querySelector('[aria-label="Strategy mode"] [aria-pressed="true"]')!.textContent).toBe("Portfolio · entry and exit signals");
 await act(async()=>[...host.querySelectorAll<HTMLElement>('[role="tab"]')].find(t=>t.textContent==="Ranking")!.click());
 const type=(v:string)=>host.querySelector<HTMLInputElement>(`[aria-label="Ranking type"] input[value="${v}"]`)!;
 expect(type("rotation").checked).toBe(true);expect(host.querySelector('input[aria-label="Worst rank held"]')).not.toBeNull();
 expect(host.querySelector('input[aria-label="Missed buy blocks the stock"]')).toBeNull();
 await act(async()=>type("signals").click());
 expect(last.portfolio).toMatchObject({mode:"signals",backtest_mode:"regular"});expect(host.querySelector('input[aria-label="Worst rank held"]')).toBeNull();
 await act(async()=>type("rotation").click());
 expect(last.portfolio?.mode).toBe("rotation");expect(last.portfolio?.backtest_mode).toBeUndefined();
});
