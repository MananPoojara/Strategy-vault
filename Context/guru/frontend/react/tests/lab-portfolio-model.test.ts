import { expect,it } from "vitest";
import { defaultSpec } from "../src/features/lab/spec-model";
import { portfolioProblems,portfolioIdentity,portfolioMembers,withPortfolioMode,portfolioGridProblems } from "../src/features/lab/portfolio-model";
import { catalogue7Fixture } from "./fixtures/lab";
const cat={...catalogue7Fixture,portfolio:{modes:["signals","rotation"],max_universe:120,max_universe_list:50,max_open:50,max_combos:200,max_work:12000,rebalance:["bar","W","M","Q","Y"],baskets:[{id:"nifty50",members:50,membership_kind:"current_snapshot"}]}};
it("enables portfolio explicitly without changing incompatible user settings",()=>{
 const spec={...defaultSpec(),direction:"short" as const,origin:{book:"b",method:"m",template_version:1}};
 const next=withPortfolioMode(spec,"signals");expect(next.direction).toBe("short");expect(next.origin).toEqual(spec.origin);expect(next.execution?.capital).toBeUndefined();
 expect(portfolioProblems(next,cat,"in").join(" ")).toContain("capital");expect(portfolioProblems(next,cat,"in").join(" ")).toContain("origin");
 expect(withPortfolioMode(next,"off")).toEqual(spec);
});
it("validates actual-member lists, rotation invariants, and advertised limits",()=>{
 const spec={...withPortfolioMode(defaultSpec(),"rotation"),entry:{all:[]},exit:{any:[]},execution:{capital:1000}};
 spec.portfolio={...spec.portfolio!,universe:{basket:"nifty50"},score:{abs:{s:"rsi",p:{length:2}}}};
 expect(portfolioProblems(spec,cat,"in")).toEqual([]);expect(portfolioIdentity(spec)).toBe("portfolio:nifty50");expect(portfolioMembers(spec,cat)).toBe(50);
 expect(portfolioGridProblems({...spec,optimize:[{path:"portfolio.max_open",from:1,to:201,step:1}]},cat).join(" ")).toContain("200");
 expect(portfolioProblems(spec,catalogue7Fixture,"in").join(" ")).toContain("advertised");
 expect(portfolioProblems({...spec,portfolio:{...spec.portfolio!,worst_rank_held:1,max_open:2}},cat,"in").join(" ")).toContain("worst");
});
it("keeps score traversal and Cartesian rank/work limits consistent",()=>{
 const s={...withPortfolioMode(defaultSpec(),"rotation"),entry:{all:[]},exit:{any:[]},execution:{capital:1000}};s.portfolio={...s.portfolio!,universe:{basket:"nifty50"},score:{count:{lhs:{s:"close"},op:"rising",bars:2},bars:3},max_open:2};
 const bad={...s,optimize:[{path:"portfolio.max_open",from:2,to:6,step:2},{path:"portfolio.worst_rank_held",from:4,to:8,step:2}]};expect(portfolioGridProblems(bad,cat).join(" ")).toContain("Every optimized");
 expect(portfolioProblems({...s,portfolio:null} as never,cat,"in").join(" ")).toContain("kept as is");
});

it("refuses the single-instrument AmiBroker fields in a portfolio, like the engine, and strips them on switching", () => {
 const port={...defaultSpec(),execution:{capital:1e6},portfolio:{universe:{basket:"nifty50"},mode:"signals" as const}};
 const cat={...catalogue7Fixture,portfolio:{modes:["signals","rotation"],max_open:50,max_universe:120,max_universe_list:50,max_combos:200,max_work:12000,baskets:[{id:"nifty50",members:50}]}} as never;
 for(const[key,value]of[["reentry",{stop_loss:3}],["prices",{buy:"close"}],["delays",{buy:0}],["limits",{interest_pct:4}],["tick_size",0.05],["pad_align",true]] as const){
  const msg=portfolioProblems({...port,execution:{...port.execution,[key]:value}},cat,"in");
  expect(msg).toContain(`execution.${key} is not supported in a portfolio; settings are kept until you edit them.`);
 }
 const single={...defaultSpec(),execution:{capital:1e6,reentry:{stop_loss:3},prices:{buy:"close" as const},delays:{buy:0},limits:{margin_pct:50},tick_size:0.05,pad_align:true}};
 expect(withPortfolioMode(single,"signals").execution).toEqual({capital:1e6});
 // AmiBroker's previous-bar equity and an N-monthly-candle (since-entry) exit run in a portfolio and survive the switch
 const dated={...catalogue7Fixture,portfolio:{modes:["signals","rotation"],max_open:50,max_universe:120,max_universe_list:50,max_combos:200,max_work:12000,baskets:[{id:"nifty50_cp-n500",members:128,membership_kind:"dated_aux"},{id:"big",members:121}]}} as never;
 expect(portfolioProblems({...port,portfolio:{...port.portfolio,universe:{basket:"nifty50_cp-n500"}}},dated,"in")).toEqual([]);
 expect(portfolioProblems({...port,portfolio:{...port.portfolio,universe:{basket:"big"}}},dated,"in")).toContain("Choose an available basket within the advertised universe limit.");
 const monthly={lhs:{since_entry:"count",when:{lhs:{s:"period_end",out:"m"},op:">",rhs:{value:0}}},op:">=",rhs:{value:1}};
 expect(portfolioProblems({...port,exit:{any:[monthly]},execution:{...port.execution,limits:{prev_bar_equity:true}}} as never,cat,"in")).toEqual([]);
 // AmiBroker's position limits run in a portfolio; interest and margin are one instrument's only
 expect(withPortfolioMode({...single,execution:{...single.execution,limits:{round_lot:10,prev_bar_equity:true,interest_pct:4,margin_pct:50}}},"signals").execution).toEqual({capital:1e6,limits:{round_lot:10,prev_bar_equity:true}});
 expect(portfolioProblems({...port,execution:{...port.execution,limits:{min_value:1000,max_value:5e4,shrink:false,round_lot:5,min_shares:1,max_volume_pct:5,amibroker_precision:true}}} as never,cat,"in")).toEqual([]);
 expect(portfolioProblems({...port,execution:{...port.execution,limits:{interest_pct:4}}} as never,cat,"in")).toContain("execution.limits is not supported in a portfolio; settings are kept until you edit them.");
});

it("lets a portfolio run the Dual ATR and Dual Line exits (each member steps its own stop, like one instrument)", () => {
 const port={...defaultSpec(),execution:{capital:1e6},portfolio:{universe:{basket:"nifty50"},mode:"signals" as const}};
 const cat={...catalogue7Fixture,portfolio:{modes:["signals","rotation"],max_open:50,max_universe:120,max_universe_list:50,max_combos:200,max_work:12000,baskets:[{id:"nifty50",members:50}]}} as never;
 const dual={...port,exit:{...port.exit,dual_atr:{initial:{period:5,mult:2},favour:{period:5,mult:4}},dual_line:{initial:{value:10},favour:{value:12}}}} as never;
 expect(portfolioProblems(dual,cat,"in").join(" ")).not.toContain("dual");
});

it("takes the settings catalogue.portfolio.accepts lists; buy and sell then fill at Close + 0 or Open + 1 only", () => {
 const port={...defaultSpec(),execution:{capital:1e6},portfolio:{universe:{basket:"nifty50"},mode:"signals" as const}};
 const accepts=["prices","delays","exit_at_stop","activate_stops_immediately","nbar_has_priority","allow_same_bar_exit","reentry","reenter_on_exit_bar","bars_held_from"];
 const cap={modes:["signals","rotation"],max_open:50,max_universe:120,max_universe_list:50,max_combos:200,max_work:12000,baskets:[{id:"nifty50",members:50}]};
 const listed={...catalogue7Fixture,portfolio:{...cap,accepts}} as never, none={...catalogue7Fixture,portfolio:cap} as never;
 const run=(execution:object,c:never)=>portfolioProblems({...port,execution:{...port.execution,...execution}} as never,c,"in");
 expect(run({reentry:{stop_loss:2},prices:{buy:"close",sell:"open"},delays:{buy:0,sell:1}},listed)).toEqual([]);
 expect(run({reentry:{stop_loss:2}},none)).toContain("execution.reentry is not supported in a portfolio; settings are kept until you edit them.");
 // not on the engine's list: tick size, pad & align, interest and margin still block
 for(const ex of [{tick_size:0.05},{pad_align:true},{limits:{interest_pct:4}},{limits:{margin_pct:50}}])expect(run(ex,listed).join(" ")).toContain("is not supported in a portfolio");
 expect(run({prices:{buy:"close",sell:"high"},delays:{buy:1,sell:1}},listed)).toEqual(["In a portfolio, the buy price and delay must be Close with delay 0 or Open with delay 1.","In a portfolio, the sell price and delay must be Close with delay 0 or Open with delay 1."]);
});
