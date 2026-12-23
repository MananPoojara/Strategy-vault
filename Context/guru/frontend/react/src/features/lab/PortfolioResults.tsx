import { dayFirst } from "./DateField";
import {useEffect,useRef,useState} from "react";
import {createLabChart,themeColors,useThemeKey} from "./charts";
import {linePoints} from "./bars";
import {drawdown,kpiItems} from "./RunResults";
import {num,pct,int} from "./format";
import {MetricTiles,Segmented,ServerLabel} from "./ui";
import {PortfolioLog} from "./PortfolioLog";
import {ReportPanel} from "./Report";
import type {PortfolioRunResult,RunResult} from "./types";
import {friendlyReason} from "./spec-model";
import {reasonLabeler,rulesSheet,type RunContext} from "./trade-explain";
import {saveBytes,xlsx,XLSX_TYPE,type CellValue,type Sheet} from "./xlsx";
import "./results.css";
import "./portfolio.css";
// the portfolio's own exit reasons; rule, stop and ATR exits read as in the single-instrument tradesheet (trade-explain.ts)
const OWN:Record<string,string>={data_end:"Data ended (closed at the last close)","execution.dead_stock: last bar":"Dead stock: last bar","not eligible":"Left the list"};
export const portfolioReason=(label:(reason:string)=>string)=>(reason:string)=>{const rank=/^rank exit \(rank (\d+) > worst_rank_held (\d+)\)$/.exec(reason);return OWN[reason]??(rank?`Rank ${rank[1]} below worst rank held ${rank[2]}`:label(reason));};
export function portfolioTradeRows(r:PortfolioRunResult,label:(reason:string)=>string=portfolioReason(friendlyReason)):string[][]{return [["Ticker","Entry","Entry signal","Order","Raw entry fill","Exit","Raw exit fill","Qty","Notional","Declared costs","Contribution / signal equity","Bars","Rank","Score","Exit reason"],...[...r.trades].reverse().map(t=>[t.ticker,dayFirst(t.entry),dayFirst(t.entry_signal),t.entry_kind,num(t.entry_px),t.open?"Open":dayFirst(t.exit),num(t.exit_px),num(t.qty),num(t.notional),num(t.costs),pct(t.ret,2),int(t.bars),int(t.rank),num(t.score),t.open?"Open":label(t.reason)])];}
/** The Excel tradesheet: oldest first as AmiBroker, numbers as numbers, readable exit reasons. */
export function portfolioExcelRows(r:PortfolioRunResult,label:(reason:string)=>string):CellValue[][]{
 const n=(x:number|null|undefined)=>typeof x==="number"&&Number.isFinite(x)?x:null;
 return [["Ticker","Entry date","Entry signal date","Order","Entry price","Exit date","Exit price","Qty","Notional","Declared costs","Contribution / signal equity %","Bars","Rank","Score","Exit reason"],
  ...r.trades.map(t=>[t.ticker,dayFirst(t.entry),dayFirst(t.entry_signal),t.entry_kind,n(t.entry_px),t.open?"Open":dayFirst(t.exit),n(t.exit_px),n(t.qty),n(t.notional),n(t.costs),typeof t.ret==="number"?Math.round(t.ret*1e6)/1e4:null,n(t.bars),n(t.rank),n(t.score),t.open?"Open":label(t.reason)])];
}
/** The Excel Rules sheet: the strategy's rules (as the single-instrument Rules sheet) and the portfolio settings the run used. */
export function portfolioRulesRows(r:PortfolioRunResult,ctx?:RunContext):CellValue[][]{
 const p=r.portfolio,ex=ctx?.spec.execution,sz=ex?.sizing as Record<string,unknown>|undefined,basket=p.universe.basket??"Custom list";
 const rules:CellValue[][]=ctx?rulesSheet(ctx,{instrument:{ticker:basket},from:r.from,to:r.to} as unknown as RunResult).map(row=>row[0]==="Instrument"?["Universe",row[1]]:row):[["STRATEGY RULES"],[],["Strategy"],["Universe",basket],["Backtest date range",`${dayFirst(r.from)} → ${dayFirst(r.to)}`]];
 const add=(k:string,v:CellValue)=>rules.push([k,v]);
 rules.push([],["Portfolio"]);
 add("Universe members",`${p.universe.admitted} of ${p.universe.members} admitted`);
 add("Reference index",r.reference.ticker);
 add("Mode",p.mode==="rotation"?`Rotation${p.rebalance?` · rebalance ${p.rebalance}`:""}`:"Signals");
 add("Backtest mode",p.backtest_mode==="regular"?"Regular (a skipped buy waits for its own exit)":"Regular raw");
 add("Maximum open positions",p.max_open);
 add("Rank",p.rank==="lowest"?"Lowest score first":"Highest score first");
 add("Worst rank held",p.worst_rank_held);
 add(`Initial capital · ${r.money.currency}`,r.money.capital);
 if(sz)add("Position size","pct_equity" in sz?`${sz.pct_equity}% of equity`:Object.entries(sz).map(([k,v])=>`${k.replace(/_/g," ")} ${v}`).join(" "));
 add("Membership",r.membership.note);
 const skipped=Object.entries(r.skipped).map(([k,v])=>`${k.replaceAll("_"," ")}: ${v}`);if(skipped.length)add("Skipped signals",skipped.join(" · "));
 for(const n of r.execution_model.notes)add("Engine note",n);
 for(const n of r.adaptations??[])add("Declared adaptation",n);
 return rules;
}
export function portfolioWorkbook(r:PortfolioRunResult,ctx?:RunContext):Sheet[]{
 const label=portfolioReason(ctx?reasonLabeler(ctx):friendlyReason);
 return [{name:"Rules",rows:portfolioRulesRows(r,ctx),layout:"form"},{name:"Trades",rows:portfolioExcelRows(r,label),autoFilter:true}];
}
const PAGE=100;
const KPI=["Net Profit %","CAR","MaxSysDD","CAR/MDD","# winners","# trades","Sharpe"];
/** `part` is one Results tab (Tradesheet, Stats & equity, Detailed log), as the single-instrument result; absent shows them all. */
export function PortfolioResults({result:r,part,explain}:{result:PortfolioRunResult;part?:"trades"|"stats"|"log";
 /** The test behind the result: exit reasons name the rule that closed each trade, as the single-instrument tradesheet. */ explain?:RunContext}){
 const eq=useRef<HTMLDivElement>(null),dd=useRef<HTMLDivElement>(null),list=useRef<HTMLDivElement>(null),theme=useThemeKey();
 const [order,setOrder]=useState<"oldest"|"newest">("oldest"),[page,setPage]=useState(0);
 useEffect(()=>setPage(0),[r]); // a new backtest starts on its first page
 useEffect(()=>{if(list.current)list.current.scrollTop=0;},[order,page,r]); // a new order or page starts at its first row, headers in view
 useEffect(()=>{
  if(!eq.current||!dd.current)return;const chart=createLabChart(eq.current,300,{rightPriceScale:{mode:1},timeScale:{minBarSpacing:.01}});
  if(chart){const{colors,chart:c}=chart;c.addAreaSeries({lineColor:colors.chart,topColor:colors.chart+"33",bottomColor:"transparent"}).setData(linePoints(r.dates,r.equity));c.addLineSeries({color:colors.bh,lineWidth:1}).setData(linePoints(r.dates,r.bh));c.timeScale().fitContent();}
  const host=dd.current;const paint=()=>{const values=drawdown(r.equity),render=window.VaultRuntime?.renderAreaChart;const empty=values.length<2||values.length!==r.dates.length||values.some(v=>!Number.isFinite(v))||!render;host.classList.toggle("lab-chart-empty",empty);/* the message centres in the chart's box, as on the single-instrument result */if(!empty){render(host,r.dates,values,{color:themeColors(host).red,fmt:v=>pct(v,2),axFmt:v=>pct(v,0),h:300,markMin:true});return;}host.textContent=values.length===1?`Drawdown ${pct(values[0],2)} · ${dayFirst(r.dates[0])}`:render?"No drawdown data for this period.":"The drawdown chart could not load. Reload the page to try again.";};paint();
  const observer=typeof ResizeObserver!=="undefined"?new ResizeObserver(paint):null;observer?.observe(host);return()=>{observer?.disconnect();chart?.dispose();host.replaceChildren();};
 },[r,theme]);
 const label=portfolioReason(explain?reasonLabeler(explain):friendlyReason),table=portfolioTradeRows(r,label),show=(p:string)=>!part||part===p;
 // portfolioTradeRows lists newest first (the CSV keeps that order); the page shows AmiBroker's oldest first unless asked
 const rows=table.slice(1),ordered=order==="newest"?rows:[...rows].reverse(),pages=Math.max(1,Math.ceil(rows.length/PAGE)),at=Math.min(page,pages-1),shown=ordered.slice(at*PAGE,(at+1)*PAGE);const download=()=>saveBytes(xlsx(portfolioWorkbook(r,explain)),`portfolio-${r.from}-${r.to}.xlsx`,XLSX_TYPE);
 return <section className="box lab-result lab-portfolio-result" data-lab-portfolio-result tabIndex={-1}>
  {show("stats")&&<>
  <h2 className="box-h">Portfolio backtest <small>{dayFirst(r.from)} → {dayFirst(r.to)} · {r.reference.ticker} reference · {r.portfolio.universe.admitted} of {r.portfolio.universe.members} names · {r.portfolio.max_open} maximum positions · {r.money.currency} {int(r.money.capital)}</small></h2><ServerLabel text={r.label}/>
  {r.membership.kind==="current_snapshot"&&<p className="rnote" data-lab-membership>{r.membership.note}</p>/* today's list: hindsight; dated lists need no note */}
  <MetricTiles items={[{label:`Final equity · ${r.money.currency}`,value:int(Math.round(r.money.final_equity))},...kpiItems(r.stats).filter(m=>KPI.includes(m.label))]}/>
  <div className="lab-result-charts"><figure className="lab-result-chart"><figcaption className="lab-chart-h"><h3>Portfolio equity growth</h3></figcaption><p className="cap">Strategy and {r.reference.ticker} buy &amp; hold · logarithmic scale · capital baseline 1×</p><div className="lwc" ref={eq} aria-label="Portfolio equity chart"/></figure><figure className="lab-result-chart"><figcaption className="lab-chart-h"><h3>Drawdown from peak</h3></figcaption><p className="cap">0% is the previous peak · initial costs included</p><div className="lwc bkc" ref={dd} aria-label="Portfolio drawdown chart"/></figure></div>
  <p className="cap">Skipped: {Object.entries(r.skipped).map(([k,v])=>`${k.replaceAll("_"," ")}: ${v}`).join(" · ")}</p>
  {/* the single run's AmiBroker report; its % profit is each trade's own return, not the contribution in the tradesheet */}
  {r.report&&<ReportPanel report={r.report} trades={r.trades.map(t=>({...t,ret:(t.qty*((t.exit_px??NaN)-(t.entry_px??NaN))-t.costs)/t.notional}))} run={{from:r.from,to:r.to,dates:r.dates,instrument:{ticker:r.reference.ticker},money:r.money,equity:r.equity,ledger:r.trades.map(t=>({entry:t.entry,qty:t.qty,notional:t.notional,costs:t.costs,pnl:t.qty*((t.exit_px??NaN)-(t.entry_px??NaN))-t.costs,open:t.open}))}} tradeRows={table}/>}
  {!!r.portfolio.universe.refused.length&&<details><summary>Unavailable members · {r.portfolio.universe.refused.length}</summary><ul>{r.portfolio.universe.refused.map(m=><li key={m.ticker}>{m.ticker}: {m.reason}</li>)}</ul></details>}
  <details><summary>Cash, invested exposure and position count by session</summary><p className="cap">Equity is normalized to initial capital; cash and invested exposure below are raw {r.money.currency}, not percentages. These counts are not a holdings snapshot.</p><div className="tblwrap"><table className="tbl"><thead><tr>{["Date","Equity ×","Cash","Exposure","Positions"].map(h=><th key={h}>{h}</th>)}</tr></thead><tbody>{r.dates.slice(-200).map((date,i)=>{const k=r.dates.length-Math.min(200,r.dates.length)+i;return <tr key={date}><td>{date}</td><td>{num(r.equity[k])}</td><td>{num(r.cash[k])}</td><td>{num(r.exposure[k])}</td><td>{int(r.positions[k])}</td></tr>;})}</tbody></table></div></details>
  </>}
  {show("trades")&&<section className="lab-trades" data-lab-portfolio-trades>
   <div className="lab-row"><h3 className="box-h">Tradesheet <small>{int(rows.length)} trades · raw fill prices · contribution is P&amp;L / total equity at the signal</small></h3>
    {rows.length>1&&<Segmented label="Trade order" value={order} onChange={v=>{setOrder(v);setPage(0);}} options={[{value:"oldest",label:"Oldest first"},{value:"newest",label:"Newest first"}]}/>}
    <button type="button" className="dbtn sm" data-lab-portfolio-xlsx onClick={download}>Download Excel</button></div>
   <div className="tlog" ref={list}><table className="tbl tl"><thead><tr>{table[0].map(h=><th key={h}>{h}</th>)}</tr></thead><tbody>{shown.map((row,i)=><tr key={at*PAGE+i}>{row.map((v,k)=><td key={k}>{v}</td>)}</tr>)}</tbody></table></div>
   {pages>1&&<div className="lab-row lab-pager" data-lab-pager><button type="button" className="dbtn sm" disabled={at===0} onClick={()=>setPage(at-1)}>‹ Previous</button>
    <span className="cap">{int(at*PAGE+1)}–{int(Math.min((at+1)*PAGE,rows.length))} of {int(rows.length)}</span>
    <button type="button" className="dbtn sm" disabled={at===pages-1} onClick={()=>setPage(at+1)}>Next ›</button></div>}
  </section>}
  {show("log")&&!!r.log?.length&&<PortfolioLog days={r.log} name={`portfolio-log-${r.from}-${r.to}.txt`}/>}
 </section>;
}
