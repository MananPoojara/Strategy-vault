import { comboCount, removeAt, setExecution } from "./spec-model";
import { DEFAULT_CAPITAL as SINGLE_CAPITAL } from "./execution-model";
import { foreignProblems, type ForeignScope } from "./foreign-model";
import type {Catalogue,Execution,Market,PortfolioSpec,PositionLimits,Spec} from "./types";
import type {InstrumentOption} from "./instruments";
const object=(v:unknown):v is Record<string,unknown>=>!!v&&typeof v==="object"&&!Array.isArray(v);
export const portfolioShape=(v:unknown):v is PortfolioSpec=>object(v)&&object(v.universe)&&((typeof v.universe.basket==="string"&&!Object.hasOwn(v.universe,"tickers"))||(Array.isArray(v.universe.tickers)&&v.universe.tickers.every(t=>typeof t==="string")&&!Object.hasOwn(v.universe,"basket")));
export const portfolioEnabled=(cat:Catalogue)=>!!cat.portfolio?.modes?.length;
/** execution.limits a portfolio applies to each buy (rules.rs portfolio_rules, portfolio.rs enter); interest and margin are one instrument's only. */
export const PORTFOLIO_LIMITS:readonly string[]=["min_shares","round_lot","min_value","max_value","max_volume_pct","shrink","prev_bar_equity","amibroker_precision"];
/** The limits a portfolio keeps; undefined when none is left. */
export const portfolioLimits=(l?:PositionLimits):PositionLimits|undefined=>{const kept=Object.entries(l??{}).filter(([k])=>PORTFOLIO_LIMITS.includes(k));return kept.length?Object.fromEntries(kept):undefined;};
/** "Backtest on". `kept`: the portfolio to start from when the spec has none (the one switched off earlier on the page, or the
 *  panel's default watchlist); else AmiBroker's default backtest mode, backtestRegular (a missed buy blocks its stock). */
export function withPortfolioMode(s:Spec,mode:"off"|"signals"|"rotation",kept?:PortfolioSpec):Spec {
 if(mode==="off"){
  // AmiBroker precision is a portfolio option (rules.rs): leaving portfolio mode drops it, keeping any other limits
  const r=removeAt(s,"portfolio") as Spec,l=r.execution?.limits;if(!l?.amibroker_precision)return r;
  const {amibroker_precision:_drop,...rest}=l;return setExecution(r,{limits:Object.keys(rest).length?rest:undefined});
 }
 // single-instrument AmiBroker settings the portfolio engine refuses (rules.rs portfolio_rules); their controls are hidden there. The UC/LC circuits run per member and stay
 const single=s.portfolio?s:setExecution(s,{prices:undefined,delays:undefined,reentry:undefined,limits:portfolioLimits(s.execution?.limits),tick_size:undefined,pad_align:undefined});
 const {backtest_mode,...base}=s.portfolio??kept??{universe:{tickers:[]},backtest_mode:"regular"} as PortfolioSpec;
 // backtest_mode applies to signals mode only (rules.rs portfolio)
 return {...single,portfolio:{...base,universe:base.universe??{tickers:[]},mode,...(mode==="signals"&&backtest_mode?{backtest_mode}:{})}};
}
/** Backtest parameters' defaults, one instrument vs a portfolio (owner, 09-12-2026 Q18–Q23; the desk AFL's Params): Initial Equity
 *  10,00,000 vs 1,00,00,000, % of equity 100 vs 10, DEAD STOCK NO vs YES, UC/LC, previous-bar equity and Aux1 off vs on. Crossing
 *  Single instrument ↔ Portfolio, a field still at the default of the side it leaves takes the other side's; a field the user changed
 *  is kept (Q22). `aux`: the portfolio's database fills Aux1; `deadStock`: the engine applies DEAD STOCK. */
export const PORTFOLIO_CAPITAL=10_000_000;
export function crossDefaults(s:Spec,toPortfolio:boolean,{aux,deadStock}:{aux:boolean;deadStock:boolean}):Spec{
 const ex=s.execution??{},lim=ex.limits??{},on=(v:unknown)=>v===true;
 const pct=ex.sizing&&Object.keys(ex.sizing).length===1?(ex.sizing as {pct_equity?:number}).pct_equity:undefined;
 const patch:Record<string,unknown>={};
 if(toPortfolio?ex.capital===undefined||ex.capital===SINGLE_CAPITAL:ex.capital===PORTFOLIO_CAPITAL)patch.capital=toPortfolio?PORTFOLIO_CAPITAL:SINGLE_CAPITAL;
 if(toPortfolio?ex.sizing===undefined:pct===10)patch.sizing=toPortfolio?{pct_equity:10}:undefined;
 // DEAD STOCK: a portfolio's NO is hold_delisted, kept across the switch (the engine reads it in a portfolio only), so NO stays NO
 if(deadStock&&(toPortfolio?!on(ex.dead_stock)&&!on(ex.hold_delisted):on(ex.dead_stock)))patch.dead_stock=toPortfolio?true:undefined;
 for(const k of ["skip_entry_on_circuit","defer_exit_on_circuit"] as const)if(toPortfolio!==on(ex[k]))patch[k]=toPortfolio?true:undefined;
 if(aux||!toPortfolio)if(toPortfolio!==on(ex.aux1))patch.aux1=toPortfolio?true:undefined;
 if(toPortfolio!==on(lim.prev_bar_equity)){const {prev_bar_equity:_,...rest}=lim;patch.limits=toPortfolio?{...lim,prev_bar_equity:true}:Object.keys(rest).length?rest:undefined;}
 return Object.keys(patch).length?setExecution(s,patch as Partial<NonNullable<Spec["execution"]>>):s;
}
export const portfolioIdentity=(s:Spec)=>portfolioShape(s.portfolio)&&s.portfolio.universe.basket?`portfolio:${s.portfolio.universe.basket}`:"portfolio:list";
export const portfolioMembers=(s:Spec,cat:Catalogue)=>(portfolioShape(s.portfolio)?s.portfolio.universe.tickers?.length:undefined)??cat.portfolio?.baskets.find(b=>b.id===(portfolioShape(s.portfolio)?s.portfolio.universe.basket:undefined))?.members;
export const memberOptions=(options:readonly InstrumentOption[],market:Market)=>options.filter(o=>!o.disabled&&["individual_stock","etf"].includes(o.type??"")&&(!o.market||o.market===market));
/** With per-side prices taken (catalogue.portfolio.accepts), a portfolio buys and sells at Close with delay 0 or Open with delay 1 only: the engine refuses other pairs. */
export function portfolioPriceProblems(ex:Execution):string[]{
 if(!ex.prices&&!ex.delays)return [];
 return (["buy","sell"] as const).filter(k=>{const px=ex.prices?.[k],dl=ex.delays?.[k];return (px!==undefined||dl!==undefined)&&!(px==="close"&&dl===0)&&!(px==="open"&&dl===1);})
  .map(k=>`In a portfolio, the ${k} price and delay must be Close with delay 0 or Open with delay 1.`);
}
export function portfolioProblems(s:Spec,cat:Catalogue,market:Market,options?:readonly InstrumentOption[]):string[]{
 const p=s.portfolio;if(!Object.hasOwn(s,"portfolio"))return[];if(!portfolioShape(p))return["Portfolio settings are kept as is; choose exactly one valid basket or ticker list."];const out:string[]=[];const cap=cat.portfolio;
 if(p.mode!==undefined&&!["signals","rotation"].includes(p.mode))out.push("Portfolio mode must be signals or rotation.");
 if(!cap)out.push("Portfolio mode is not advertised by this engine yet; saved settings are kept.");
 if(market==="gl")out.push("Portfolios require admitted India or US stocks and ETFs.");
 if(s.origin)out.push("portfolio + origin is unsupported; keep this book variant single-instrument or explicitly remove its origin.");
 if((s.direction??"long")!=="long"||s.short_side)out.push("Portfolio execution is long-only; change Direction and remove the short side explicitly.");
 if(!(Number.isFinite(s.execution?.capital)&&s.execution!.capital!>0))out.push("Portfolio money mode requires capital above zero in Position size, re-entry and risk.");
 const ex=s.execution??{};
 // the engine's catalogue.portfolio.accepts lists the execution settings a portfolio takes; any other single-instrument setting still blocks the run
 const takes=(k:string|undefined)=>!!k&&!!cap?.accepts?.includes(k),rate:Record<string,string>={interest_pct:"interest",margin_pct:"margin",margin_rate_pct:"margin"};
 for(const [name,value]of Object.entries({"entry.limit":s.entry.limit,"entry.stop":s.entry.stop,"entry.scale_in":s.entry.scale_in,"exit.take_profits":s.exit.take_profits?.length?true:undefined,"execution.cooldown":ex.cooldown,"execution.max_trades":ex.max_trades,"execution.risk":ex.risk&&Object.keys(ex.risk).length?ex.risk:undefined,"execution.shadow":ex.shadow,"execution.instrument":(ex.instrument as {kind?:string}|undefined)?.kind==="cash"?undefined:ex.instrument,"execution.cost_bps":ex.cost_bps,"execution.prices":takes("prices")?undefined:ex.prices,"execution.delays":takes("delays")?undefined:ex.delays,"execution.reentry":takes("reentry")?undefined:ex.reentry,"execution.limits":ex.limits&&Object.keys(ex.limits).some(k=>!PORTFOLIO_LIMITS.includes(k)&&!takes(rate[k]))?ex.limits:undefined,"execution.tick_size":takes("tick_size")?undefined:ex.tick_size||undefined,"execution.pad_align":takes("pad_align")?undefined:ex.pad_align||undefined,"entry.swing":s.entry.all?.some(n=>object(n)&&object((n as Record<string,unknown>).swing))||undefined}))if(value!==undefined)out.push(`${name} is not supported in a portfolio; settings are kept until you edit them.`);
 if((ex.delay_bars??1)!==1)out.push("Portfolio delay_bars must be 1.");
 if(takes("prices")&&takes("delays"))out.push(...portfolioPriceProblems(ex));
 const n=p.max_open??1;if(!Number.isInteger(n)||n<1||n>(cap?.max_open??50))out.push("max_open is outside the advertised whole-number limit.");
 if(p.worst_rank_held!==undefined&&(p.mode!=="rotation"||!Number.isInteger(p.worst_rank_held)||p.worst_rank_held<n||p.worst_rank_held>(cap?.max_universe??120)))out.push("worst_rank_held is rotation-only and must cover max_open within the universe limit.");
 if(p.rebalance&&p.rebalance!=="bar"&&p.mode!=="rotation")out.push("Rebalance periods apply to rotation only.");
 const names=p.universe?.tickers;
 if(names){if(names.length<2||names.length>(cap?.max_universe_list??50)||new Set(names).size!==names.length)out.push("Choose 2 to the advertised list limit of distinct actual stocks or ETFs.");
  if(options)for(const t of names)if(!memberOptions(options,market).some(o=>o.ticker===t))out.push(`${t} is not an admitted stock or ETF listed by this market.`);
 }else{const b=cap?.baskets.find(b=>b.id===p.universe?.basket);// a dated C&P list has no member cap (universe.rs load_cp, user 20-11-2026); the run's time limit bounds it
 if(!b||b.supported===false||(!["dated_aux","ami_watchlist"].includes(b.membership_kind)&&b.members>(cap?.max_universe??120)))out.push("Choose an available basket within the advertised universe limit.");}
 if(p.mode==="rotation"){
  if(!p.score)out.push("Rotation needs a score series or formula.");
  if(s.exit.any.length||[s.exit.stop_loss,s.exit.target,s.exit.trailing,s.exit.breakeven].some(x=>x!==undefined))out.push("Rotation uses rank exits: clear exit rules and price exits explicitly.");
 }
 if(p.score){const scope:ForeignScope={catalogue:cat,ticker:"",market,options:options??[]};out.push(...foreignProblems({...s,portfolio:p},scope).filter(x=>x.startsWith("portfolio.score")&&!x.includes("not listed")));}
 return out;
}
export function portfolioGridProblems(s:Spec,cat:Catalogue):string[]{
 if(!s.portfolio)return[];const dims=s.optimize??[];const combos=comboCount(dims);const out:string[]=[];const cap=cat.portfolio;
 if(combos>(cap?.max_combos??200))out.push(`Portfolio optimization allows at most ${cap?.max_combos??200} combinations.`);
 const members=portfolioMembers(s,cat);if(members===undefined)out.push("Choose a verified universe size before optimizing.");else if(members*combos>(cap?.max_work??12000))out.push(`${members.toLocaleString("en-US")} members × ${combos.toLocaleString("en-US")} combinations = ${(members*combos).toLocaleString("en-US")}. Limit: ${(cap?.max_work??12000).toLocaleString("en-US")}. Narrow the ranges.`);
 const dim=(path:string)=>dims.find(d=>d.path===path);const high=dim("portfolio.max_open")?.to??s.portfolio.max_open??1;const low=dim("portfolio.worst_rank_held")?.from??s.portfolio.worst_rank_held;
 if(low!==undefined&&high>low)out.push("Every optimized worst_rank_held must cover every max_open value.");return out;
}
