import {afterEach,expect,it,vi} from "vitest";
import {act} from "react";
import {PortfolioResults,portfolioExcelRows,portfolioReason,portfolioTradeRows} from "../src/features/lab/PortfolioResults";
import {friendlyReason} from "../src/features/lab/spec-model";
import {mount,unmount,runFixture} from "./fixtures/lab";
import type {PortfolioRunResult} from "../src/features/lab/types";
const runtime=window.VaultRuntime;afterEach(async()=>{await unmount();window.VaultRuntime=runtime;});
import {portfolioResultFixture as result} from "./fixtures/portfolio";
it("keeps ticker-qualified raw fills and cash units distinct from normalized equity",async()=>{
 const render=vi.fn();window.VaultRuntime={renderAreaChart:render} as never;
 const host=await mount(<PortfolioResults result={result}/>);
 expect(host.textContent).toContain("Today's membership has survivorship bias.");expect(host.textContent).toContain("MISSING");expect(host.textContent).toContain("ACTUAL");expect(host.textContent).toContain("Cash");
 expect(portfolioTradeRows(result)[1][0]).toBe("ACTUAL");
 expect(render.mock.calls.some(c=>c[2][1]===-.010000000000000009&&c[3].markMin===true)).toBe(true);
 expect(host.textContent).toContain("Contribution / signal equity");
});
it("shows AmiBroker's detailed log, finds a stock or a day-first date, and keeps every session for the download",async()=>{
 window.VaultRuntime={renderAreaChart:vi.fn()} as never;
 const log=[{date:"2008-04-30",lines:["Entry signals(score): INFY=Buy(1), TCS=Buy(1)","Enter Long, INFY, Price: 219.14, Shares: 375","Skipped TCS: no free position (1 of 1 open), rank 2","1 Open Positions: INFY (+375)"]},{date:"2008-05-30",lines:["Exit Long, INFY, Price: 245.35","0 Open Positions: "]}];
 const host=await mount(<PortfolioResults result={{...result,log} as PortfolioRunResult}/>);
 const pre=()=>host.querySelector("[data-lab-portfolio-log] pre")?.textContent??"";
 expect(host.querySelector("[data-lab-portfolio-log] summary")?.textContent).toBe("Detailed log · 2 sessions with signals or trades");
 expect(pre()).toContain("30-04-2008\n   Entry signals(score): INFY=Buy(1), TCS=Buy(1)");
 const find=host.querySelector<HTMLInputElement>("[aria-label='Find in the detailed log']")!;
 const type=async(v:string)=>{const set=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,"value")!.set!;await act(async()=>{set.call(find,v);find.dispatchEvent(new Event("input",{bubbles:true}));});};
 await type("30-05");expect(pre()).toContain("Exit Long, INFY");expect(pre()).not.toContain("TCS");
 await type("tcs");expect(pre()).toContain("Skipped TCS");expect(pre()).not.toContain("30-05-2008");
 await type("NOPE");expect(host.textContent).toContain("No session matches");
});
it("has no detailed log section when the run returns none",async()=>{
 window.VaultRuntime={renderAreaChart:vi.fn()} as never;
 const host=await mount(<PortfolioResults result={result}/>);expect(host.querySelector("[data-lab-portfolio-log]")).toBeNull();
});
it("splits into the single-instrument tabs: a Tradesheet oldest first with Newest first and pages, Stats & equity apart",async()=>{
 const one=result.trades[0];const trades=Array.from({length:150},(_,i)=>({...one,ticker:`T${String(i).padStart(3,"0")}`,entry:`2024-01-${String(1+i%28).padStart(2,"0")}`}));
 const big={...result,trades} as PortfolioRunResult;
 const host=await mount(<PortfolioResults result={big} part="trades"/>);
 const first=()=>host.querySelector("[data-lab-portfolio-trades] tbody tr td")!.textContent;
 expect(first()).toBe("T000");expect(host.querySelector("[data-lab-pager]")!.textContent).toContain("1–100 of 150");
 expect(host.textContent).not.toContain("Final equity");
 await act(async()=>[...host.querySelectorAll<HTMLButtonElement>('[aria-label="Trade order"] button')].find(b=>b.textContent==="Newest first")!.click());
 expect(first()).toBe("T149");
 await act(async()=>[...host.querySelectorAll<HTMLButtonElement>("[data-lab-pager] button")].find(b=>b.textContent==="Next ›")!.click());
 expect(host.querySelector("[data-lab-pager]")!.textContent).toContain("101–150 of 150");
 await unmount();const stats=await mount(<PortfolioResults result={big} part="stats"/>);
 expect(stats.textContent).toContain("Final equity");expect(stats.querySelector("[data-lab-portfolio-trades]")).toBeNull();
});
it("reads exit reasons in words and gives Excel rows oldest first with numbers as numbers",()=>{
 const label=portfolioReason(friendlyReason);
 expect(label("data_end")).toBe("Data ended (closed at the last close)");expect(label("exit.dual_atr")).toBe("Dual ATR stop");
 expect(label("exit.any[0]: bars_held >= 10")).toBe("Exit rule 1: bars_held >= 10");expect(label("rank exit (rank 12 > worst_rank_held 10)")).toBe("Rank 12 below worst rank held 10");
 const t={...result.trades[0],reason:"data_end",open:false,ret:0.0123,entry_px:101.5};const rows=portfolioExcelRows({...result,trades:[t,{...t,ticker:"LATER"}]} as PortfolioRunResult,label);
 expect(rows[0].at(-1)).toBe("Exit reason");expect(rows[1][0]).toBe(t.ticker);expect(rows[2][0]).toBe("LATER");
 expect(rows[1][4]).toBe(101.5);expect(rows[1][10]).toBe(1.23);expect(rows[1].at(-1)).toBe("Data ended (closed at the last close)");
});
it("shows the single run's AmiBroker report on Stats & equity when the engine sends one, with the portfolio's capital and reference",async()=>{
 window.VaultRuntime={renderAreaChart:vi.fn()} as never;
 const g={count:1,pct:.5,total:.1,avg:.1,avg_bars:11,largest:.1,bars_in_largest:11,max_consecutive:1};
 const side={trades:2,avg:.02,avg_bars:11,profit_factor:2,payoff:1.5,winners:g,losers:{...g,total:-.05,avg:-.05,largest:-.05}};
 const report={all:side,long:side,short:{...side,trades:0},system:{net_profit:-.01,max_sys_dd:-.2},buy_hold:{net_profit:.3},notes:["portfolio note"]};
 const host=await mount(<PortfolioResults result={{...result,report} as PortfolioRunResult} part="stats"/>);
 const rep=host.querySelector("[data-lab-report]")!;expect(rep).not.toBeNull();
 expect(rep.textContent).toContain("Initial capital");expect(rep.textContent).toContain("1,000.00");expect(rep.textContent).toContain("990.00");
 expect(rep.textContent).toContain("Buy&Hold (NIFTY 50)");
 await unmount();const none=await mount(<PortfolioResults result={result} part="stats"/>);expect(none.querySelector("[data-lab-report]")).toBeNull();
});

it("the Excel download carries a Rules sheet: the strategy's rules and the portfolio settings that ran",async()=>{
 const {portfolioRulesRows}=await import("../src/features/lab/PortfolioResults");
 const {catalogueFixture}=await import("./fixtures/lab");
 const spec={entry:{all:[{indicator:"rsi",params:{period:14},output:"rsi",op:"crosses_above",value:30}]},exit:{any:[{n_candle:5}]},execution:{capital:1000,sizing:{pct_equity:10},aux1:true,dead_stock:true,turnover_filter:true,limits:{prev_bar_equity:true,shrink:false,amibroker_precision:true,round_lot:5},costs:{commission:{pct:0.65}},skip_entry_on_circuit:true}} as never;
 const rows=portfolioRulesRows(result,{spec,own:spec,catalogue:catalogueFixture,tf:"D"});
 const get=(k:string)=>rows.find(r=>r[0]===k)?.[1];
 expect(get("Universe")).toBe(result.portfolio.universe.basket??"Custom list");
 expect(get("Maximum open positions")).toBe(result.portfolio.max_open);
 expect(get("Position size")).toBe("10% of equity");
 expect(Object.fromEntries(rows.filter(r=>r.length===2) as [string,string][])).toMatchObject({Aux1:"On",Aux2:"Off","Dead stock backtest":"Yes","Turnover filter":"Yes","Brokerage (%)":"0.65","Use previous bar equity for position sizing":"Yes","AmiBroker precision for share counts":"Yes","Allow position size shrinking":"No","Round lot":"5","UC: skip entry on an upper-circuit close":"Yes","LC: hold a long's exit on a lower-circuit close":"No"});
 expect(rows.some(r=>r[0]==="Entry 1")).toBe(true);
 // without the test behind it, the portfolio settings still print
 expect(portfolioRulesRows(result).some(r=>r[0]==="Worst rank held")).toBe(true);
});
