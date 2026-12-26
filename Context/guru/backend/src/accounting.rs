//! Explicit execution-cost and normalized-allocation ledger. Test fixtures are arithmetic, not market claims.
use crate::{connors::{Ctx,Trade},day_number,esc,num};
use std::collections::BTreeMap;

#[derive(Clone,Copy,Debug,Default)]
pub struct Costs { pub fees_bps:f64,pub slippage_bps:f64,pub rollover_bps:f64 }
impl Costs {
    pub fn parse(q:&BTreeMap<String,String>)->Result<Self,String>{
        if q.contains_key("capital") {return Err("Capital sizing is not supported by this percentage-based report".into());}
        let value=|key:&str|->Result<f64,String>{
            match q.get(key) {
                None=>Ok(0.),
                Some(raw)=>raw.parse::<f64>().ok().filter(|n|n.is_finite()&&*n>=0.&&*n<=5000.).ok_or_else(||format!("{key} must be a finite number from 0 to 5000 bps"))
            }
        };
        let c=Self{fees_bps:value("cost")?,slippage_bps:value("slippage")?,rollover_bps:value("rollover")?};
        if c.fees_bps+c.slippage_bps>5000. {return Err("Combined cost and slippage cannot exceed 5000 bps per side".into());}
        Ok(c)
    }
    /// Cost 0 means gross everywhere, so a run whose only cost is the rollover (carry.rs) returns the smallest positive rate instead.
    pub fn side_rate(self)->f64{let r=(self.fees_bps+self.slippage_bps)/10000.;if r==0.&&crate::carry::on(){f64::MIN_POSITIVE}else{r}}
    pub fn rollover_issue(self)->Option<&'static str>{
        (self.rollover_bps>0.).then_some("Rollover costs require verified futures contract identities, expiry/roll dates, held quantities and traded roll prices. The loaded cash/index OHLC does not provide a supported roll-event mapping; no roll dates or charges are invented.")
    }
    pub fn ensure_rollover(self)->Result<(),String>{self.rollover_issue().map_or(Ok(()),|note|Err(format!("needs_data: {note}")))}
    pub fn json(self)->String{
        format!("{{\"fees_bps\":{},\"slippage_bps\":{},\"rollover_bps\":{},\"total_side_bps\":{},\"taxes\":null,\"rolls\":null,\"basis\":\"User-entered execution fees and slippage, each in bps per side of deployed normalized allocation. Fees are not a verified statutory tax schedule.\",\"rollover_status\":\"No verified contract roll-event mapping\",\"slippage_status\":\"User-entered return deduction; fill prices are not rewritten\",\"money_status\":\"No position quantities or monetary sizing supplied; monetary P&L and taxes remain unavailable\",\"open_trade_cost_basis\":\"Legacy equity includes estimated exit costs on marked-open trades\"}}",num(self.fees_bps),num(self.slippage_bps),num(self.rollover_bps),num(self.fees_bps+self.slippage_bps))
    }
    pub fn source_account_json(self)->String {
        self.json().replace("Legacy equity includes estimated exit costs on marked-open trades","Protected source account charges actual entry costs on open marks; no exit transaction or liquidation fee is invented")
    }
}

/// Excursion status / plain-English basis shared by every report that publishes MAE/MFE.
pub const EXCURSION_STATUS:&str="fill_aware_ohlc_path";
pub const EXCURSION_BASIS:&str="MAE = lowest price the position lived through / entry - 1, MFE = highest / entry - 1 (shorts mirrored; gross, on the trade's allocation; not clamped, so MAE can be above 0 and MFE below 0). Window: an entry at the close starts with the next bar; an entry at the open counts its whole bar; a stop/limit entry inside a bar counts only its fill price on that bar (a gap fill counts as the open). An exit at the close or an end-of-data mark counts its whole bar; an exit at the open or by a stop/limit counts only its fill price on that bar. When 1-minute bars exist for a stop/limit fill day, the minutes after the fill (before the exit) are used instead. A minute bar that trades outside the day's daily low..high is treated as missing (never altered); a day where more than a tenth of its bars do so is not used (daily bars instead).";

#[derive(Clone,Copy,PartialEq,Debug)]
enum Fill { Close, Open, At(f64) }

/// The one MAE/MFE rule for every strategy (research-team verified 2026-10-26): the price points the position lived
/// through, as (bar, price). See EXCURSION_BASIS for the window.
pub fn path_points(ctx:&Ctx,t:&Trade)->Vec<(usize,f64)> {path_points_with(ctx,t,true)}

/// T1 18 Nov 2026 (R4 #361 (2), lead decision): a 1-minute bar is read through the DAILY bar the engine trades on. A minute bar whose high/low lies outside the
/// day's daily low..high by more than the fills' tolerance (R4 #824) is dropped (missing: NIFTY 50 15:20-15:29 spikes from Aug 2026, source-C stress days); a day with more than a tenth
/// of its bars outside (wrong-day or source-mismatched minutes) is rejected and the daily-bar convention is used for it. Fills, trades and equity do not change.
/// R4 #349 (unified 17 Nov 2026, lanes W1+W2+W3, ALL cards): `level` = the trade's stop / target / reversal exit is a
/// price-LEVEL fill, never a close fill, even when that level equals the exit bar's close or open (the close-fill test below is by price and
/// signal_i == exit_i, which a stop on its own bar also satisfies). Then (1) an exit at the bar's open counts only its fill price (the minute file's
/// first open differs from the daily open on some days), and (2) a level no minute reaches (daily and minute highs/lows differ by a tick or two)
/// is placed on the minute that came nearest to it instead of dropping the whole minute path.
pub fn path_points_with(ctx:&Ctx,t:&Trade,level:bool)->Vec<(usize,f64)> {path_marked(ctx,t,level).0}
const LEVEL_WORDS:[&str;7]=["stop","target","reversal","trail","break-even","limit","take profit"];
/// The path, and the index of its first exit-day point from which the first scale-out piece could have left (0 unless a card registered that minute).
fn path_marked(ctx:&Ctx,t:&Trade,level:bool)->(Vec<(usize,f64)>,usize) {
    let (e,x,epx)=(t.legs[0].i,t.exit_i,t.legs[0].px);
    let xpx=t.exits.last().map_or(t.exit_px,|p|p.1);
    // lane F3 (lead review): a futures trade is priced on the unadjusted contract (futures::raw_basis); read the context's
    // back-adjusted bars on the same footing. off = 0 on every other context, so nothing else changes.
    let off=crate::futures::trade_offset(ctx,t);
    let o=|k:usize|ctx.o[k]+off; let h=|k:usize|ctx.h[k]+off; let l=|k:usize|ctx.l[k]+off; let c=|k:usize|ctx.c[k]+off;
    // R4 #605: a trade filled on the futures series is read from that series only; the index day range is no filter there
    let fm=ctx.fut.filter(|_|!ctx.extra.contains_key(crate::fut1::VIEW_OFF)&&crate::intraday::on_fut(&ctx.r[e].ticker,t));
    // K8: a level named anywhere in any case ("Target 2X", "protective Stop") counts only when the price is neither the open nor the close of the exit bar
    // R4 #918 (5): a clause describing the entry ("limit 5% below that close filled") names no exit level, and a price outside the exit bar
    // is not this instrument's (a pair spread, a basket stock): neither is a level by the new words
    let why=t.reason.to_ascii_lowercase().split(';').filter(|p|!p.contains("close filled")).collect::<Vec<_>>().join(";");
    let inbar=||{let (lo,hi)=(l(x),h(x));let tol=ctx.minutes.map_or(1e-9*hi.abs(),|m|m.tolerance(&ctx.r[x].date,(lo,hi)));fm.is_some()||xpx>=lo-tol&&xpx<=hi+tol};
    let at=|p:f64|(xpx-p).abs()<=1e-9*p.abs(); // K5, REV-1226-k8-918: an open/close fill with rounding noise is no level exit
    // R4 #916: "reverse(d)" names a level only for the trade whose opposite entry, on this bar at this price, was a stop or limit order
    let rev=why.contains("reverse").then(||crate::intraday::reversed_by_stop(&ctx.r[e].ticker,t)).flatten();
    let gap=why.contains("gap filled"); // only the five resting-target cards (andgap, lgap, tlhf) write it
    let level=level&&!t.open&&(["stop","target","reversal"].iter().any(|w|t.reason.starts_with(w))
        ||!at(o(x))&&!at(c(x))&&!crate::intraday::left_at_close(&ctx.r[e].ticker,t)&&(rev.is_some()||gap||LEVEL_WORDS.iter().any(|w|why.contains(w)))&&inbar());
    // R4 #918: a stop is reached from the side the position is alive on, a target from the other. Some(true) = alive above the level; None = the reason names neither or both
    // K5: a reversal takes the opposite entry's order kind first ("reversed on the opposite target" whose entry is a stop)
    let has=|words:&[&str]|words.iter().any(|w|why.contains(w));
    let above=rev.filter(|_|level).map(|stop|stop==(t.dir>0.)).or_else(||level.then(||(has(&["stop","trail","break-even"]),has(&["target","take profit","limit","profit stop"]))).filter(|(stop,target)|stop!=target).map(|(stop,_)|stop==(t.dir>0.)))
        // no word names the side: a gap fill is a target
        .or((level&&gap).then_some(t.dir<0.));
    let pday=|k:usize|->Option<Vec<crate::intraday::Bar1>>{
        if let Some(f)=fm {return f.price_day(&ctx.r[k].date);} // R4 #651: blank volume does not hide a day's prices
        let mut m=ctx.minutes.and_then(|m|m.day(&ctx.r[k].date))?;
        // Q561 (R4 #460): FUT1 ledger view: day k's raw futures minutes on the contract held at the trade's entry
        if let Some(of)=ctx.extra.get(crate::fut1::VIEW_OFF) {let d=of[k]-of[e];for b in &mut m {b.o+=d;b.h+=d;b.l+=d;b.c+=d;}}
        ctx.minutes?.through(&ctx.r[k].date,m,(l(k),h(k))) // R4 #824: the fills' tolerance
    };
    let entry=if t.entry_kind=="open"&&epx==o(e) {Fill::Open} else if t.entry_kind=="close"&&epx==c(e) {Fill::Close} else {Fill::At(epx)};
    let exit=if level {if x>e&&xpx==o(x) {Fill::Open} else {Fill::At(xpx)}} else if t.open||(xpx==c(x)&&t.signal_i==x)||crate::intraday::left_at_close(&ctx.r[e].ticker,t) {Fill::Close} else {Fill::At(xpx)};
    // W3 17 Nov (R4 #349): trades that registered their fill minutes (kftsm_zones) count only the minutes after the entry fill and up to the exit fill
    if let Some((em,xm,xc))=crate::intraday::fill_minutes(&ctx.r[e].ticker,t) {
        let mut p=Vec::new();let mut ok=true;
        let pm=crate::intraday::piece_minute(&ctx.r[e].ticker,t);let mut ready=None;
        for k in e..=x {
            // R4 #634 (1): a held day is read from minutes only when its session is complete, else the daily bar of the same series
            // R4 #651: a futures-filled trade takes whatever futures minutes the day has (never the index bar), complete or not
            let day=pday(k).filter(|_|k==e||k==x||fm.is_some()||ctx.minutes.map_or(true,|m|m.complete_day(&ctx.r[k].ticker,&ctx.r[k].date)));
            match day {
                Some(m)=>{
                    if k==e {p.push((k,epx));}
                    for b in m.iter().filter(|b|(k!=e||b.m>em)&&(k!=x||if xc {b.m<=xm} else {b.m<xm})) {if k==x&&ready.is_none()&&pm.is_some_and(|v|b.m>=v) {ready=Some(p.len());} p.push((k,b.l));p.push((k,b.h));}
                    if k==x {p.push((k,xpx));}
                }
                // R4 #605 (2) / #651: no futures prices on a day = the fill prices only, never index prices
                None if fm.is_some()=>{if k==e {p.push((k,epx));} if k==x {p.push((k,xpx));}}
                None if k!=e&&k!=x=>{p.push((k,l(k)));p.push((k,h(k)));}
                None=>{ok=false;break;}
            }
        }
        if ok {let r=if pm.is_some() {ready.unwrap_or(p.len().saturating_sub(1))} else {0};return (p,r);}
    }
    let mut pts=Vec::new();
    for k in e..=x {
        let start=if k==e {entry} else {Fill::Open};
        let end=if k==x {exit} else {Fill::Close};
        if start==Fill::Close {if k==x {pts.push((k,c(k)));} continue;} // entered at this close: nothing after it on this bar
        if k==x&&end==Fill::Open&&start==Fill::Open {pts.push((k,o(k)));continue;} // level exit at the open (gap through the stop): only its fill price
        // W3 17 Nov: entered at the open and left at that same open (a reversal that fires on the entry bar; an exit AT THE CLOSE of a doji bar is not this): the position never lived
        // through the bar, so only the fill price counts (the minute search below would count every minute before the open price traded again)
        if k==e&&k==x&&start==Fill::Open&&exit!=Fill::Close&&xpx==o(k) {pts.push((k,xpx));continue;}
        if start==Fill::Open&&end==Fill::Close {pts.push((k,l(k)));pts.push((k,h(k)));continue;}
        // part of a bar: 1-minute bars between the fill(s) when they exist, else only the fill prices
        // the minute that traded at px; else (a fill price between two ticks, e.g. a 3%-below-close limit, or a price the minutes jump over) the first
        // minute whose open lies beyond px from the previous close; None = no minute path, the fill prices only
        // returns (minute, gap): gap = no minute traded at px, the minute opened beyond it (its whole range lies after a start fill)
        let minute=pday(k).and_then(|m|{
            let (lo,gapped,mut p)=match start {Fill::At(px)=>{let (j,gap)=if t.entry_kind=="limit" {first_touch(&m,px,t.dir>0.,o(k)).or_else(||inside(&m,0,px))?} else {inside(&m,0,px)?};(if gap {j} else {j+1},gap,vec![px])},_=>(0,false,vec![])};
            let hi=match end {Fill::At(px)=>{let from=lo.saturating_sub(1);let j=match above {
                // the first minute at or past the level ends the path (nothing past it was lived through); never reached = the nearest minute within 0.1 %
                // of the level (tick differences, #349), farther = the minutes do not show the touch: the fill price only
                Some(a)=>{let (from,eps)=(if gapped {lo} else {from},1e-12*px.abs());match m.iter().skip(from).position(|b|if a {b.l<=px+eps} else {b.h>=px-eps}) {Some(i)=>from+i,None=>nearest(&m,from,px).filter(|&j|(if a {m[j].l-px} else {px-m[j].h})<=1e-3*px.abs())?}}
                None=>inside(&m,from,px)?.0};p.push(px);j.max(lo)},_=>m.len()};
            for b in &m[lo..hi] {p.push(b.l);p.push(b.h);}
            Some(p)
        });
        let daily=||{
            let mut p=vec![];
            match start {Fill::At(px)=>p.push(px),_ if k==e=>p.push(o(k)),_=>{}}
            if k==x {p.push(match end {Fill::At(px)=>px,_=>c(k)});}
            p
        };
        pts.extend(minute.unwrap_or_else(daily).into_iter().map(|px|(k,px)));
    }
    (pts,0)
}

/// First minute from `from` on that holds `px` (false), else the first that opened beyond it from the previous close (true).
/// R4 #726 (1): a back-adjusted fill can sit a float step off the minute it touched (11830.000000000002 against a high of 11830.0).
fn inside(m:&[crate::intraday::Bar1],from:usize,px:f64)->Option<(usize,bool)> {
    let eps=1e-12*px.abs();
    m.iter().skip(from).position(|b|b.l<=px+eps&&px-eps<=b.h).map(|j|(j+from,false)).or_else(||
        (from.max(1)..m.len()).find(|&j|(m[j-1].c-px)*(m[j].o-px)<0.).map(|j|(j,true)))
}

#[cfg(test)]
mod touch_tests {
    #[test]
    fn a_fill_a_float_step_above_the_high_is_still_that_minute() {
        let b=|h:f64|crate::intraday::Bar1{m:616,o:11825.5,h,l:11825.5,c:11826.0};
        let m=[b(11830.0),b(11834.4)];
        assert_eq!(super::inside(&m,0,11830.000000000002),Some((0,false)));
        assert_eq!(super::inside(&m,0,11830.01),Some((1,false)));
    }
}

/// The minute whose range lies nearest to `px` (first on ties), from `from` on; used only for level exits no minute reaches.
fn nearest(m:&[crate::intraday::Bar1],from:usize,px:f64)->Option<usize> {
    let d=|b:&crate::intraday::Bar1|if b.l<=px&&px<=b.h {0.} else {(b.l-px).abs().min((b.h-px).abs())};
    (from..m.len()).fold(None,|best:Option<(usize,f64)>,j|{let dj=d(&m[j]);if best.map_or(true,|(_,db)|dj<db){Some((j,dj))}else{best}}).map(|b|b.0)
}

/// The minute where a LIMIT entry at `px` was first touched: a buy limit (`buy`) when a low is <= px, a sell limit when a high is >= px; a minute that
/// opened beyond px is a gap (its whole range lies after the fill). The old "first minute whose range holds px" came later than a minute that jumped
/// over px, so a rebound after the jump was left out of MFE (r3r4 limit 5735.804 on 18-01-2008: touched 14:52, found 15:03). R4 #349 (2).
fn first_touch(m:&[crate::intraday::Bar1],px:f64,buy:bool,day_open:f64)->Option<(usize,bool)> {
    // W4 (R4 #351 (3)): a first touch at the session's FIRST minute that already opens beyond px means the order was not live at the open (an intraday-placed limit: stad7_fibret,
    // twsifp_cci); a live-from-open limit would have filled at that open. No order time is known here, so keep the old reading (first minute that trades px) for those.
    m.iter().position(|b|if buy {b.l<=px} else {b.h>=px}).map(|j|(j,if buy {m[j].o<px} else {m[j].o>px}))// V10 20 Nov (tracker r3r4_bigcap_deck 22-01-2008): when the DAILY open lies on the far side of px the order was live at the open, so a first valid minute that already
    // opens through px (the minutes before it dropped as outside the daily range, e.g. a stale first print) is a real gap fill, not a late-placed order.
    .filter(|&(j,gap)|!(j==0&&gap)||(if buy {day_open>px} else {day_open<px}))
}

/// (MAE, MFE, bars counted) as fractions of the trade's allocation, gross; None when no finite point exists.
/// One leg of weight 1: MAE = min(price) / entry - 1 and MFE = max(price) / entry - 1 (shorts mirrored).
/// Scale-ins count from their fill bar on (the whole bar for an open fill, else the next bar); scale-out pieces
/// stay banked at their fill price from their bar on.
pub fn excursion(ctx:&Ctx,t:&Trade)->Option<(f64,f64,usize)> {excursion_with(ctx,t,true)}
pub fn excursion_with(ctx:&Ctx,t:&Trade,level:bool)->Option<(f64,f64,usize)> {
    let (pts,ready)=path_marked(ctx,t,level);
    let off=crate::futures::trade_offset(ctx,t); // lane F3: 0 off futures contexts
    let mut out:Option<(f64,f64)>=None;
    // T1 18 Nov 2026 (R4 #361, scale-outs): a piece that leaves on the FINAL bar is banked at its fill price from the point the path reaches that price
    // (at once for a gap fill at the open); before that the whole position is still open. A piece filled at the close is never banked inside its bar
    // (the position lived through the whole bar). Points are in time order, minutes before the exit fill.
    let x=t.exit_i;
    // R4 #662 (4): one full exit is not a scale-out. path_points lists a level exit's price right after the entry, so banking it "once reached" hid the whole path.
    let pieces:&[(usize,f64,f64)]=if let [(i,_,f)]=t.exits[..] {if i==x&&(f-1.).abs()<1e-9 {&[]} else {&t.exits}} else {&t.exits};
    // R4 #754.1: a registered last exit at the close is the last piece's fill; touching its price earlier banks nothing
    let fills=crate::intraday::fill_minutes(&ctx.r[t.legs[0].i].ticker,t);
    let at_close=fills.map_or(false,|f|f.2);
    let lots=crate::intraday::close_lots(&ctx.r[t.legs[0].i].ticker,t);
    // a registered trade's last lot leaves where the path ends: an earlier touch of its price banks nothing
    let late=|n:usize|fills.is_some()&&n+lots>=pieces.len();
    let mut reached:Vec<bool>=pieces.iter().enumerate().map(|(n,&(i,q,_))|!late(n)&&i==x&&x>t.legs[0].i&&q==ctx.o[x]+off).collect();
    let mut prev:Option<f64>=None;
    for (at,&(k,px)) in pts.iter().enumerate() {
        if k!=x {prev=None;}
        else {
            for (n,&(i,q,_)) in pieces.iter().enumerate() {
                if i==x&&!reached[n]&&!late(n)&&(n>0||at>=ready)&&(at_close||q!=ctx.c[x]+off)&&(px==q||prev.map_or(false,|v|(v-q)*(px-q)<=0.)) {reached[n]=true;}
            }
            prev=Some(px);
        }
        let (mut mark,mut done)=(0.,0.);
        for (n,&(i,q,f)) in pieces.iter().enumerate() {if i<k||(i==k&&(k<x||reached[n])) {mark+=f*q;done+=f;}}
        let mark=mark+(1.-done)*px;
        let r:f64=t.legs.iter().enumerate().filter(|(n,l)|l.i<k||l.i==k&&(*n==0||t.entry_kind=="open"&&l.px==ctx.o[k]+off)).map(|(_,l)|l.w*t.dir*(mark/l.px-1.)).sum();
        if !r.is_finite() {return None;}
        out=Some(out.map_or((r,r),|(a,b)|(a.min(r),b.max(r))));
    }
    // Q411 (K1, 25 Nov 2026): the realised gross return is a price the position actually lived at (a same-bar MOC / stop / scale-out blend is not always a point of the
    // path above: a stop entry counts only its fill on its bar, an exit at the close counts the next bars), so MAE <= return <= MFE must hold; widen the range to it.
    // Fills, trades, returns and equity do not change - only the observed MAE/MFE columns.
    let rr=t.ret(0.);
    // scale-out trades are excluded: R4 #361 (T1 18 Nov) deliberately keeps a final-bar blend that no single price of the path equals out of MAE/MFE
    if rr.is_finite()&&pieces.is_empty() {if let Some((a,b))=out {out=Some((a.min(rr),b.max(rr)));}}
    let bars=pts.iter().map(|p|p.0).collect::<std::collections::BTreeSet<_>>().len();
    out.map(|(a,b)|(a,b,bars))
}

pub struct TradeLedger {
    symbol:String,side:&'static str,open:bool,
    pub gross_pnl:f64,pub fees:f64,pub slippage:f64,pub net_pnl:f64,
    pub gross_ret:f64,pub net_ret:f64,pub fee_ret:f64,pub slippage_ret:f64,pub rollover_ret:f64,pub pts:f64,pub days_held:i64,
    pub observed_mae:Option<f64>,pub observed_mfe:Option<f64>,pub excursion_bars:usize,allocation:f64,entry_only_open:bool
}
impl TradeLedger {
    pub fn new(ctx:&Ctx,t:&Trade,allocation:f64,costs:Costs)->Self{
        Self::with_open_cost_basis(ctx,t,allocation,costs,false)
    }
    pub fn source_account(ctx:&Ctx,t:&Trade,allocation:f64,costs:Costs)->Self{
        Self::with_open_cost_basis(ctx,t,allocation,costs,true)
    }
    fn with_open_cost_basis(ctx:&Ctx,t:&Trade,allocation:f64,costs:Costs,entry_only_open:bool)->Self{
        let (gross_ret,net_ret)=(t.ret(0.),t.ret(costs.side_rate()));
        let sides=if entry_only_open && t.open {1.}else{2.};
        let fee_ret=sides*t.deployed()*costs.fees_bps/10000.;let slippage_ret=sides*t.deployed()*costs.slippage_bps/10000.;
        let net_ret=if entry_only_open && t.open {gross_ret-fee_ret-slippage_ret}else{net_ret};
        let (observed_mae,observed_mfe,excursion_bars)=match excursion(ctx,t) {
            Some((mae,mfe,bars))=>(Some(mae*allocation),Some(mfe*allocation),bars),
            None=>(None,None,0),
        };
        Self{symbol:ctx.r[t.legs[0].i].ticker.clone(),side:if t.dir>0.{"Long"}else{"Short"},open:t.open,gross_pnl:allocation*gross_ret,fees:allocation*fee_ret,slippage:allocation*slippage_ret,net_pnl:allocation*net_ret,
            gross_ret,net_ret,fee_ret,slippage_ret,rollover_ret:crate::carry::charge(t,t.exit_i),pts:t.dir*(t.exit_px-t.avg_px()),days_held:day_number(&ctx.r[t.exit_i].date)-day_number(&ctx.r[t.legs[0].i].date),observed_mae,observed_mfe,excursion_bars,allocation,entry_only_open}
    }
    pub fn json(&self)->String{
        let pct=|v:Option<f64>|v.map_or("null".into(),|n|crate::full_precision_trade_return(n/self.allocation));
        format!("{{\"symbol\":\"{}\",\"signal_side\":\"{}\",\"pts\":{},\"days_held\":{},\"gross_ret\":{},\"net_ret\":{},\"fee_ret\":{},\"slippage_ret\":{}{},\"gross_pnl\":null,\"fees\":null,\"slippage\":null,\"taxes\":null,\"net_pnl\":null,\"money_status\":\"No position quantities or monetary sizing supplied\",\"return_basis\":\"Existing normalized allocation and actual filled leg weights; not contract quantities\",\"pts_basis\":\"Direction-adjusted effective exit price minus weighted average entry price; not monetary profit\",\"cost_status\":\"{}\",\"mae\":null,\"mfe\":null,\"mae_ret_observed\":{},\"mfe_ret_observed\":{},\"excursion_bars\":{},\"excursion_status\":\"{}\",\"excursion_basis\":\"{}\"}}",
            esc(&self.symbol),self.side,num(self.pts),self.days_held,num(self.gross_ret),num(self.net_ret),num(self.fee_ret),num(self.slippage_ret),if crate::carry::on(){format!(",\"rollover_ret\":{}",num(self.rollover_ret))}else{String::new()},if self.open&&self.entry_only_open{"actual_entry_cost_only_open_mark"}else if self.open{"open_liquidation_estimate"}else{"modeled_round_trip_cost"},pct(self.observed_mae),pct(self.observed_mfe),self.excursion_bars,if self.excursion_bars>0{EXCURSION_STATUS}else{"unavailable"},EXCURSION_BASIS)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{connors::{Ctx,Leg,Trade},Row};
    use std::collections::BTreeMap;
    #[test]
    fn protected_source_open_mark_has_one_actual_cost_side_and_preserves_legacy_estimate(){
        let r=rows();let x=Ctx::new(&r,&r,&[]);let t=Trade{dir:1.,legs:vec![Leg{i:0,px:100.,w:0.4}],exit_i:2,exit_px:110.,reason:"actual_open_holding_mark".into(),entry_kind:"open",signal_i:2,open:true,exits:vec![]};
        let c=Costs{fees_bps:3.,slippage_bps:2.,rollover_bps:0.};let source=TradeLedger::source_account(&x,&t,1.,c);let legacy=TradeLedger::new(&x,&t,1.,c);
        assert!((source.net_ret-(0.04-0.4*0.0005)).abs()<1e-12);assert!((legacy.net_ret-(0.04-0.4*0.001)).abs()<1e-12);assert!(source.json().contains("actual_entry_cost_only_open_mark"));assert!(legacy.json().contains("open_liquidation_estimate"));
        assert!((source.gross_pnl-source.fees-source.slippage-source.net_pnl).abs()<1e-12);
    }
    fn inputs(values:&[(&str,&str)]) -> Costs { Costs::parse(&values.iter().map(|(k,v)|(k.to_string(),v.to_string())).collect()).unwrap() }
    fn rows()->Vec<Row>{
        [(100.,120.,70.),(80.,120.,60.),(90.,110.,70.),(100.,120.,80.)].iter().enumerate().map(|(i,&(c,h,l))|Row{ticker:"TEST".into(),date:format!("2020-01-0{}",i+1),open:c,high:h,low:l,close:c,volume:Some(100.)}).collect()
    }
    fn trade()->Trade{Trade{dir:1.,legs:vec![Leg{i:0,px:100.,w:0.25},Leg{i:1,px:80.,w:0.75}],exit_i:3,exit_px:100.,reason:"arithmetic exit".into(),entry_kind:"close",signal_i:3,open:false,exits:vec![]}}
    fn near(a:f64,b:f64){assert!((a-b).abs()<1e-8,"{a} != {b}");}
    #[test]
    fn costs_are_explicit_finite_and_added_exactly_once(){
        let c=inputs(&[("cost","3"),("slippage","2")]);near(c.side_rate(),0.0005);
        for (key,value) in [("cost","NaN"),("slippage","-1"),("rollover","inf"),("cost","5001")]{
            assert!(Costs::parse(&BTreeMap::from([(key.to_string(),value.to_string())])).is_err(),"{key} {value}");
        }
        assert!(Costs::parse(&BTreeMap::from([("cost".into(),"4000".into()),("slippage".into(),"2000".into())])).is_err());
    }
    #[test]
    fn nonzero_rollover_has_no_invented_roll_events(){
        let c=inputs(&[("rollover","4")]);assert!(c.rollover_issue().unwrap().contains("contract"));assert!(inputs(&[]).rollover_issue().is_none());
    }
    #[test]
    fn weighted_leg_ledger_reconciles_actual_net_allocation_and_costs(){
        let r=rows();let ctx=Ctx::new(&r,&r,&[]);let t=trade();let c=inputs(&[("cost","3"),("slippage","2")]);
        let a=TradeLedger::new(&ctx,&t,10000.,c);
        near(a.gross_pnl,1875.);near(a.fees,6.);near(a.slippage,4.);near(a.net_pnl,1865.);near(a.gross_pnl-a.fees-a.slippage,a.net_pnl);
        near(a.net_ret,t.ret(c.side_rate()));near(a.pts,15.);assert_eq!(a.days_held,3);
    }
    #[test]
    fn excursions_weight_scale_in_legs_and_reverse_for_short(){
        // close entry: bar 0 is not counted; the add-on leg (close fill on bar 1) counts from bar 2; exit at the close counts bar 3
        let r=rows();let ctx=Ctx::new(&r,&r,&[]);let t=trade();let a=TradeLedger::new(&ctx,&t,10000.,inputs(&[]));
        near(a.observed_mae.unwrap(),-1687.5);near(a.observed_mfe.unwrap(),4250.);assert_eq!(a.excursion_bars,3);
        let s=Trade{dir:-1.,..t};let b=TradeLedger::new(&ctx,&s,10000.,inputs(&[]));near(b.observed_mae.unwrap(),-4250.);near(b.observed_mfe.unwrap(),1687.5);
        assert!(a.json().contains("\"mae\":null"));assert!(a.json().contains(EXCURSION_STATUS));
    }
    #[test]
    fn scale_out_bank_is_retained_and_same_close_trade_is_flat(){
        let mut r=rows();r[2].high=120.;r[2].low=80.;let ctx=Ctx::new(&r,&r,&[]);
        let t=Trade{legs:vec![Leg{i:0,px:100.,w:1.}],exits:vec![(1,110.,0.5),(3,90.,0.5)],..trade()};
        let a=TradeLedger::new(&ctx,&t,10000.,inputs(&[]));near(a.observed_mae.unwrap(),-1500.);near(a.observed_mfe.unwrap(),1500.);
        let same=Trade{exit_i:0,signal_i:0,exit_px:100.,exits:vec![],..t};let b=TradeLedger::new(&ctx,&same,10000.,inputs(&[]));near(b.observed_mae.unwrap(),0.);near(b.observed_mfe.unwrap(),0.);assert_eq!(b.days_held,0);
    }
    // distinct open/high/low/close so every fill type is visible
    fn path_rows()->Vec<Row>{
        [(100.,110.,90.,105.),(104.,112.,95.,100.),(101.,108.,100.5,103.),(102.,115.,99.,110.)].iter().enumerate()
            .map(|(i,&(o,h,l,c))|Row{ticker:"TEST".into(),date:format!("2020-01-0{}",i+1),open:o,high:h,low:l,close:c,volume:None}).collect()
    }
    fn one(dir:f64,i:usize,px:f64,kind:&'static str,xi:usize,xpx:f64,signal:usize)->Trade{
        Trade{dir,legs:vec![Leg{i,px,w:1.}],exit_i:xi,exit_px:xpx,reason:"fixture".into(),entry_kind:kind,signal_i:signal,open:false,exits:vec![]}
    }
    #[test]
    fn a_reversal_is_a_level_exit_only_when_the_opposite_entry_rested_at_that_price(){
        let mut t=one(1.,0,100.,"limit",1,101.,1);t.reason="reversed by the opposite entry".into();
        let mut u=one(-1.,1,101.,"stop",2,99.,2);
        crate::intraday::clear_fills();
        crate::intraday::note_reversals("T",&[t.clone(),u.clone()]);
        assert_eq!(crate::intraday::reversed_by_stop("T",&t),Some(true));
        u.entry_kind="open";crate::intraday::clear_fills();
        crate::intraday::note_reversals("T",&[t.clone(),u]);
        assert_eq!(crate::intraday::reversed_by_stop("T",&t),None);
    }
    fn ex(ctx:&Ctx,t:&Trade)->(f64,f64){let e=excursion(ctx,t).unwrap();(e.0,e.1)}
    fn pair(a:(f64,f64),b:(f64,f64)){near(a.0,b.0);near(a.1,b.1);}
    #[test]
    fn close_entry_starts_next_bar_and_close_exit_counts_its_whole_bar(){
        let r=path_rows();let x=Ctx::new(&r,&r,&[]);
        pair(ex(&x,&one(1.,0,105.,"close",3,110.,3)),(95./105.-1.,115./105.-1.));
        // 1-day trade: only the exit bar (was blank)
        pair(ex(&x,&one(1.,0,105.,"close",1,100.,1)),(95./105.-1.,112./105.-1.));
        // no clamp: the lowest low stayed above the entry, so MAE is positive
        pair(ex(&x,&one(1.,1,100.,"close",2,103.,2)),(100.5/100.-1.,108./100.-1.));
    }
    #[test]
    fn level_exit_equal_to_its_bar_close_or_open_counts_only_its_fill_price(){
        let r=path_rows();let x=Ctx::new(&r,&r,&[]);
        let stop=|xpx:f64,why:&str|Trade{reason:why.into(),..one(1.,1,100.,"close",2,xpx,2)};
        let lv=|t:&Trade|{let e=excursion_with(&x,t,true).unwrap();(e.0,e.1)};
        // stop filled at 103 = bar 2's close: the legacy test reads a close exit (whole bar 100.5..108); level mode counts only 103
        let legacy=|t:&Trade|{let e=excursion_with(&x,t,false).unwrap();(e.0,e.1)};
        pair(legacy(&stop(103.,"stop")),(100.5/100.-1.,108./100.-1.));pair(lv(&stop(103.,"stop")),(0.03,0.03));
        // gap through the stop at bar 2's open (101): only that price
        pair(lv(&stop(101.,"target")),(0.01,0.01));
        // other reasons keep the legacy reading even in level mode
        pair(lv(&stop(103.,"time (close)")),(100.5/100.-1.,108./100.-1.));
        // a close fill with rounding noise, named by a later word of the reason, is still a close exit
        let noisy=stop(103.+1e-10,"profit target");
        assert_eq!(lv(&noisy),legacy(&noisy));
    }
    #[test]
    fn open_entry_counts_its_bar_and_open_exit_counts_only_the_open(){
        let r=path_rows();let x=Ctx::new(&r,&r,&[]);
        pair(ex(&x,&one(1.,1,104.,"open",3,102.,2)),(95./104.-1.,112./104.-1.));
        // same-bar open entry, close exit: the whole bar
        pair(ex(&x,&one(1.,3,102.,"open",3,110.,3)),(99./102.-1.,115./102.-1.));
    }
    #[test]
    fn entered_and_left_at_the_same_open_lived_through_nothing(){
        // W3 17 Nov (pbwts_seasonal NIFTYBANK 3 Feb 2012): a reversal at the open on the entry bar; the bar's low is not its MAE, with or without minutes
        let dir=std::env::temp_dir().join(format!("mae-zero-{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();
        let day="2020-01-04,09:30,99,103,98,102\n2020-01-04,09:31,102,104,101,103\n2020-01-04,09:32,102,102.5,90,95\n";
        std::fs::write(dir.join("TEST.m1.csv"),day).unwrap();
        std::fs::write(dir.join("TEST.m1idx.csv"),format!("Date,offset,bytes\n2020-01-04,0,{}\n",day.len())).unwrap();
        let r=path_rows();let mut x=Ctx::new(&r,&r,&[]);
        pair(ex(&x,&one(1.,3,102.,"open",3,102.,2)),(0.,0.));
        x.minutes=crate::intraday::Minutes::load(dir.to_str().unwrap(),"TEST").map(|m|&*Box::leak(Box::new(m)));
        pair(ex(&x,&one(1.,3,102.,"open",3,102.,2)),(0.,0.));
        let _=std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn one_full_exit_sees_the_same_path_as_no_exit_list() { // R4 #662 (4)
        let r=path_rows();let x=Ctx::new(&r,&r,&[]);
        let t=one(1.,1,104.,"stop",3,102.,2);
        let mut s=one(1.,1,104.,"stop",3,102.,2);s.exits=vec![(3,102.,1.)];
        assert_eq!(ex(&x,&t),ex(&x,&s));
    }
    #[test]
    fn registered_fill_minutes_cut_the_excursion_at_the_fills(){
        // W3 17 Nov (kftsm_zones): short filled at the close of the 09:31 minute (price 104.5); the minutes before it and the exit minute do not count
        let dir=std::env::temp_dir().join(format!("mae-fm-{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();
        let day="2020-01-02,09:30,104,110,103,104\n2020-01-02,09:31,104,104.6,104,104.5\n2020-01-02,09:32,104.5,104.8,103,103.5\n2020-01-02,09:33,103.5,104,102,102.5\n2020-01-02,09:34,102.5,112,95,100\n";
        std::fs::write(dir.join("TEST.m1.csv"),day).unwrap();
        std::fs::write(dir.join("TEST.m1idx.csv"),format!("Date,offset,bytes\n2020-01-02,0,{}\n",day.len())).unwrap();
        let r=path_rows();let mut x=Ctx::new(&r,&r,&[]);
        x.minutes=crate::intraday::Minutes::load(dir.to_str().unwrap(),"TEST").map(|m|&*Box::leak(Box::new(m)));
        let t=one(-1.,1,104.5,"close",1,101.,1);
        crate::intraday::note_fill("TEST",&t,(9*60+31,9*60+34,false));
        // after 09:31: 09:32 high 104.8 (adverse), 09:33 low 102 (favourable), the exit at 101; minute 09:34 itself is not counted
        pair(ex(&x,&t),(-(104.8/104.5-1.),1.-101./104.5));
        let _=std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn a_last_exit_at_the_close_is_never_banked_early(){
        // R4 #754.1 (ftrut): half leaves at 106 (09:31), the rest at the 09:33 close (105). The path passes 105 before it runs to 108: still half open there.
        let dir=std::env::temp_dir().join(format!("mae-754-{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();
        let day="2020-01-02,09:30,104,104,104,104\n2020-01-02,09:31,104,106,104,106\n2020-01-02,09:32,106,106,104.5,105\n2020-01-02,09:33,105,108,105,105\n";
        std::fs::write(dir.join("TEST.m1.csv"),day).unwrap();
        std::fs::write(dir.join("TEST.m1idx.csv"),format!("Date,offset,bytes\n2020-01-02,0,{}\n",day.len())).unwrap();
        let r=path_rows();let mut x=Ctx::new(&r,&r,&[]);
        x.minutes=crate::intraday::Minutes::load(dir.to_str().unwrap(),"TEST").map(|m|&*Box::leak(Box::new(m)));
        let mut t=one(1.,1,104.,"close",1,105.5,1);t.exits=vec![(1,106.,0.5),(1,105.,0.5)];
        crate::intraday::note_fill("TEST",&t,(9*60+30,9*60+33,true));
        assert!((ex(&x,&t).1-(0.5*106.+0.5*108.)/104.+1.).abs()<1e-12);
        // both lots at the close, listed one per lot (dturbo_ft): neither is banked when the path passes 105
        let mut t=one(1.,1,104.,"close",1,105.,1);t.exits=vec![(1,105.,0.5),(1,105.,0.5)];
        crate::intraday::note_fill("TEST",&t,(9*60+30,9*60+33,true));crate::intraday::note_close_lots("TEST",&t,2);
        assert!((ex(&x,&t).1-(108./104.-1.)).abs()<1e-12);
        // a target earlier in the day at the price that is also the close is banked when reached
        crate::intraday::note_close_lots("TEST",&t,1);
        assert!((ex(&x,&t).1-((0.5*105.+0.5*108.)/104.-1.)).abs()<1e-12);
        let _=std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn a_stop_or_target_last_lot_and_a_late_trail_piece_are_not_banked_early(){
        let dir=std::env::temp_dir().join(format!("mae-piece-{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();
        let day="2020-01-02,09:30,104,104,104,104\n2020-01-02,09:31,104,106,104,106\n2020-01-02,09:32,106,108,104.5,105\n2020-01-02,09:33,106,106,105,105\n";
        std::fs::write(dir.join("TEST.m1.csv"),day).unwrap();
        std::fs::write(dir.join("TEST.m1idx.csv"),format!("Date,offset,bytes\n2020-01-02,0,{}\n",day.len())).unwrap();
        let r=path_rows();let mut x=Ctx::new(&r,&r,&[]);
        x.minutes=crate::intraday::Minutes::load(dir.to_str().unwrap(),"TEST").map(|m|&*Box::leak(Box::new(m)));
        // half at 106 (09:31), the rest on a level at 105 in the 09:33 minute: the 09:31 pass through 105 banks nothing, so both halves see 108
        let mut t=one(1.,1,104.,"close",1,105.5,1);t.exits=vec![(1,106.,0.5),(1,105.,0.5)];
        crate::intraday::note_fill("TEST",&t,(9*60+30,9*60+33,false));
        assert!((ex(&x,&t).1-((0.5*106.+0.5*108.)/104.-1.)).abs()<1e-12);
        // the first piece's order only exists from 09:33: the 09:31 touch of 106 does not bank it
        crate::intraday::note_piece_minute("TEST",&t,9*60+33);
        assert!((ex(&x,&t).1-(108./104.-1.)).abs()<1e-12);
        let _=std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn a_us_minute_half_a_cent_outside_the_daily_bar_counts_for_mae_as_for_fills(){
        let dir=std::env::temp_dir().join(format!("mae-824-{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();
        // bar 2 of path_rows is 100.5..108: 100.496 is within half a cent, 100.49 is not
        for (low,want) in [(100.496,100.496),(100.49,101.)] {
            let day=format!("2020-01-03,09:30,101,101,101,101\n2020-01-03,09:31,101,101,{low},101\n{}",(32..45).map(|m|format!("2020-01-03,09:{m},101,101,101,101\n")).collect::<String>());
            std::fs::write(dir.join("TEST.m1.csv"),&day).unwrap();
            std::fs::write(dir.join("TEST.m1idx.csv"),format!("Date,offset,bytes\n2020-01-03,0,{}\n",day.len())).unwrap();
            let r=path_rows();let mut x=Ctx::new(&r,&r,&[]);
            x.minutes=crate::intraday::Minutes::load(dir.to_str().unwrap(),"TEST").map(|m|&*Box::leak(Box::new(m)));
            let t=one(1.,2,101.,"stop",2,101.,2);
            crate::intraday::note_fill("TEST",&t,(9*60+29,9*60+44,true));
            assert!((ex(&x,&t).0-(want/101.-1.)).abs()<1e-12,"{low}");
        }
        let _=std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn futures_held_days_keep_their_prices_when_volume_is_blank_and_count_nothing_when_absent(){
        // R4 #651: entry 01-01 09:31, exit 01-04; 01-02 has blank volume (prices count), 01-03 is not in the file (nothing counts, not the index bar)
        let dir=std::env::temp_dir().join(format!("mae-651-{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();
        let f=dir.join("TEST.FUT1.m1.csv");
        std::fs::write(&f,"Date,Time,Open,High,Low,Close,Volume,OI\n2020-01-01,09:31,100,100,100,100,5,0\n2020-01-02,09:31,100,101,80,90,,0\n2020-01-04,09:31,100,100,100,100,5,0\n2020-01-04,09:32,100,100,100,100,5,0\n").unwrap();
        let r=path_rows();let mut x=Ctx::new(&r,&r,&[]);
        x.fut=crate::intraday::Minutes::scan_fut(f.to_str().unwrap()).map(|m|&*Box::leak(Box::new(m)));
        assert!(x.fut.unwrap().fut_day("2020-01-02").is_none(),"the volume rule is unchanged for signals and fills");
        let t=one(1.,0,100.,"close",3,100.,3);
        let t=crate::intraday::filled_on(true,"TEST",t,(9*60+31,crate::intraday_ep::Fill::Close),(9*60+32,crate::intraday_ep::Fill::Close));
        pair(ex(&x,&t),(80./100.-1.,101./100.-1.));
        let _=std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn stop_fills_count_only_their_price_and_gap_fills_count_as_the_open(){
        let r=path_rows();let x=Ctx::new(&r,&r,&[]);
        // stop entry 106 inside bar 1, stop exit 100 inside bar 3: bar 2 whole, the fill bars only their fills
        pair(ex(&x,&one(1.,1,106.,"stop",3,100.,3)),(100./106.-1.,108./106.-1.));
        // gap-through stop entry at bar 1's open, limit exit gapping at bar 3's open
        pair(ex(&x,&one(1.,1,104.,"stop",3,102.,3)),(100.5/104.-1.,108./104.-1.));
        // same-bar stop entry and stop exit: just the two fills
        pair(ex(&x,&one(1.,1,106.,"stop",1,96.,1)),(96./106.-1.,0.));
    }
    #[test]
    fn a_capitalised_level_reason_is_a_level_unless_it_fills_at_the_open_or_close(){
        let dir=std::env::temp_dir().join(format!("mae-words-{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();
        let day="2020-01-02,09:30,104,105,103,104.5\n2020-01-02,09:31,104.5,106.5,104,106\n2020-01-02,09:32,106,107,105,105.5\n2020-01-02,09:33,105.5,105.6,99.5,100\n2020-01-02,09:34,100,111,100,110\n";
        std::fs::write(dir.join("TEST.m1.csv"),day).unwrap();
        std::fs::write(dir.join("TEST.m1idx.csv"),format!("Date,offset,bytes\n2020-01-02,0,{}\n",day.len())).unwrap();
        let r=path_rows();let mut x=Ctx::new(&r,&r,&[]);
        x.minutes=crate::intraday::Minutes::load(dir.to_str().unwrap(),"TEST").map(|m|&*Box::leak(Box::new(m)));
        let named=|why:&str,mut t:Trade|{t.reason=why.into();t};
        // no minute reaches 111.05 (0.05 % above the highest): the nearest minute (09:34) ends the path, the minutes before it count
        pair(ex(&x,&named("Target 2X",one(1.,1,106.,"stop",1,111.05,1))),(99.5/106.-1.,111.05/106.-1.));
        // the same words on a close fill: the whole exit bar, as for any close exit
        pair(ex(&x,&named("Trailing Stop",one(1.,0,105.,"close",3,110.,3))),(95./105.-1.,115./105.-1.));
        // and on an open fill (bar 1's open 104, first reached by the second minute here): the minutes before it still count
        let day="2020-01-02,09:30,105,106,104.5,105\n2020-01-02,09:31,105,105,104,104.5\n";
        std::fs::write(dir.join("TEST.m1.csv"),day).unwrap();
        std::fs::write(dir.join("TEST.m1idx.csv"),format!("Date,offset,bytes\n2020-01-02,0,{}\n",day.len())).unwrap();
        x.minutes=crate::intraday::Minutes::load(dir.to_str().unwrap(),"TEST").map(|m|&*Box::leak(Box::new(m)));
        pair(ex(&x,&named("Stop, gapped: out on the open",one(1.,0,105.,"close",1,104.,1))),(104./105.-1.,106./105.-1.));
        let _=std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn a_level_passed_before_the_first_kept_minute_counts_only_the_fill() { // R4 #918
        let dir=std::env::temp_dir().join(format!("mae-918-{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();
        // every minute above 103: a short stopped at 103 left before any of them; a later touch changes nothing
        let day="2020-01-02,09:30,104,105,103.5,104.5\n2020-01-02,09:31,104.5,111,103,106\n";
        std::fs::write(dir.join("TEST.m1.csv"),day).unwrap();
        std::fs::write(dir.join("TEST.m1idx.csv"),format!("Date,offset,bytes\n2020-01-02,0,{}\n",day.len())).unwrap();
        let r=path_rows();let mut x=Ctx::new(&r,&r,&[]);
        x.minutes=crate::intraday::Minutes::load(dir.to_str().unwrap(),"TEST").map(|m|&*Box::leak(Box::new(m)));
        let named=|why:&str,mut t:Trade|{t.reason=why.into();t};
        pair(ex(&x,&named("N% stop",one(-1.,0,105.,"close",1,103.,0))),(1.-103./105.,1.-103./105.));
        // no side to tell and no minute holds the level: the fill only
        pair(ex(&x,&named("Reversal",one(-1.,0,105.,"close",1,102.,0))),(1.-102./105.,1.-102./105.));
        let _=std::fs::remove_dir_all(&dir);
    }
    /// A context whose only minute day is 2020-01-02 = bar 1 (open 104, high 112, low 95, close 100).
    fn with_minutes<'a>(tag:&str,r:&'a [Row],day:&str)->Ctx<'a>{
        let dir=std::env::temp_dir().join(format!("mae-{tag}-{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("TEST.m1.csv"),day).unwrap();
        std::fs::write(dir.join("TEST.m1idx.csv"),format!("Date,offset,bytes\n2020-01-02,0,{}\n",day.len())).unwrap();
        let mut x=Ctx::new(r,r,&[]);
        x.minutes=crate::intraday::Minutes::load(dir.to_str().unwrap(),"TEST").map(|m|&*Box::leak(Box::new(m)));
        x
    }
    fn named(why:&str,mut t:Trade)->Trade{t.reason=why.into();t}
    #[test]
    fn a_reversal_takes_the_opposite_entrys_side_not_the_word_in_its_reason() { // K5, #916
        let r=path_rows();let x=with_minutes("916-side",&r,"2020-01-02,09:30,104,105,103,104.5\n2020-01-02,09:31,104.5,111,104,106\n2020-01-02,09:32,106,106,101,101\n");
        let t=named("reversed on the opposite target",one(1.,0,105.,"close",1,102.,0));
        let mut u=one(-1.,1,102.,"stop",2,99.,1);u.signal_i=0;
        crate::intraday::clear_fills();crate::intraday::note_reversals("TEST",&[t.clone(),u]);
        // the long is stopped out on the way down: the 09:31 high of 111 was lived through
        pair(ex(&x,&t),(102./105.-1.,111./105.-1.));
        crate::intraday::clear_fills();
    }
    #[test]
    fn a_price_outside_the_exit_bar_or_an_entry_word_is_no_level_exit() { // R4 #918 (5)
        let r=path_rows();let x=with_minutes("918-5",&r,"2020-01-02,09:30,104,105,103,104.5\n2020-01-02,09:31,104.5,111,104,106\n");
        let close=ex(&x,&one(1.,0,105.,"close",1,220.,1));
        pair(ex(&x,&named("pair spread: stop",one(1.,0,105.,"close",1,220.,1))),close);
        let close=ex(&x,&one(1.,0,105.,"close",1,103.5,1));
        pair(ex(&x,&named("set up on D; limit 5% below that close filled; sold",one(1.,0,105.,"close",1,103.5,1))),close);
    }
    #[test]
    fn a_level_no_minute_reaches_uses_the_nearest_only_within_a_tenth_percent() { // R4 #918 (6), (8)
        let r=path_rows();let x=with_minutes("918-6",&r,"2020-01-02,09:30,104,105,103,104.5\n2020-01-02,09:31,104.5,111,104,106\n");
        pair(ex(&x,&named("target",one(1.,0,105.,"close",1,111.1,1))),(103./105.-1.,111.1/105.-1.));
        pair(ex(&x,&named("target",one(1.,0,105.,"close",1,111.5,1))),(111.5/105.-1.,111.5/105.-1.));
    }
    #[test]
    fn the_path_ends_at_the_first_minute_past_the_level_though_a_later_one_holds_it() { // R4 #918 (7)
        let r=path_rows();let x=with_minutes("918-7",&r,"2020-01-02,09:30,104,105,103,104.5\n2020-01-02,09:31,101,101,99,100\n2020-01-02,09:32,100,111,100,102\n");
        // long stopped at 102: 09:31 is already wholly below it, so 09:32 (which holds 102 and runs to 111) is never counted
        pair(ex(&x,&named("Stop",one(1.,0,105.,"close",1,102.,1))),(102./105.-1.,0.));
    }
    #[test]
    fn shorts_take_mae_from_highs_and_mfe_from_lows(){
        let r=path_rows();let x=Ctx::new(&r,&r,&[]);
        pair(ex(&x,&one(-1.,0,105.,"close",3,110.,3)),(1.-115./105.,1.-95./105.));
        pair(ex(&x,&one(-1.,1,106.,"stop",3,100.,3)),(1.-108./106.,1.-100./106.));
    }
    #[test]
    fn stop_fill_days_with_minute_bars_use_the_minutes_between_fill_and_exit(){
        let dir=std::env::temp_dir().join(format!("mae-minutes-{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();
        let day="2020-01-02,09:30,104,105,103,104.5\n2020-01-02,09:31,104.5,106.5,104,106\n2020-01-02,09:32,106,107,105,105.5\n2020-01-02,09:33,105.5,105.6,99.5,100\n2020-01-02,09:34,100,111,100,110\n";
        std::fs::write(dir.join("TEST.m1.csv"),day).unwrap();
        std::fs::write(dir.join("TEST.m1idx.csv"),format!("Date,offset,bytes\n2020-01-02,0,{}\n",day.len())).unwrap();
        let r=path_rows();let mut x=Ctx::new(&r,&r,&[]);
        x.minutes=crate::intraday::Minutes::load(dir.to_str().unwrap(),"TEST").map(|m|&*Box::leak(Box::new(m)));
        // fill at 106 in 09:31, stop at 101 in 09:33: only 09:32 lies between
        pair(ex(&x,&one(1.,1,106.,"stop",1,101.,1)),(101./106.-1.,107./106.-1.));
        // held to bar 3's close: every minute after the fill, bar 2 and bar 3 whole
        pair(ex(&x,&one(1.,1,106.,"stop",3,110.,3)),(99./106.-1.,115./106.-1.));
        // a day without minutes (bar 3) falls back to the daily rule
        pair(ex(&x,&one(1.,2,103.,"close",3,107.,3)),(107./103.-1.,107./103.-1.));
        let _=std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn scale_out_pieces_on_the_final_bar_are_banked_from_their_fill(){
        // T1 18 Nov 2026 (stad13_tripleplay NIFTYBANK 2023-08-02): half leaves at the open of the exit bar (gap through the stop), the rest at the stop: the stop level
        // is not a price the whole position lived through. Bar 2 opens at 101; pieces 101 (0.5, the open) and 100.5 (0.5, the stop, final fill).
        let r=path_rows();let x=Ctx::new(&r,&r,&[]);
        let t=Trade{dir:1.,legs:vec![Leg{i:1,px:100.,w:1.}],exit_i:2,exit_px:100.75,reason:"stop fixture".into(),entry_kind:"close",signal_i:1,open:false,exits:vec![(2,101.,0.5),(2,100.5,0.5)]};
        pair(ex(&x,&t),(100.75/100.-1.,100.75/100.-1.));
        // a piece filled at the bar's close was open the whole bar: not banked, the stop mark stays the full-position mark
        let t=Trade{exits:vec![(2,103.,0.5),(2,100.5,0.5)],..t};
        pair(ex(&x,&t),(100.5/100.-1.,100.5/100.-1.));
    }
    #[test]
    fn minute_bars_outside_the_daily_bar_are_dropped_and_mismatched_days_rejected(){
        // T1 18 Nov 2026 (lead decision): a minute bar outside the day's daily low..high is missing (never clamped); a day with more than a tenth of its bars outside is not used
        let dir=std::env::temp_dir().join(format!("mae-clamp-{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();
        let fill:String=(0..12).map(|i|format!("{{d}},09:{:02},104,105,103,104\n",i)).collect();
        let mk=|d:&str,up:f64|{
            let mut s=fill.replace("{d}",d);
            for (m,o,h,l,c) in [("09:30",104.,105.,103.,104.5),("09:31",104.5,106.5,104.,106.),("09:32",106.,113.,102.,105.5),("09:33",105.5,105.6,99.5,100.)] {s+=&format!("{d},{m},{},{},{},{}\n",o+up,h+up,l+up,c+up);}
            s};
        let (a,b)=(mk("2020-01-02",0.),mk("2026-08-12",50.));
        std::fs::write(dir.join("TEST.m1.csv"),format!("{a}{b}")).unwrap();
        std::fs::write(dir.join("TEST.m1idx.csv"),format!("Date,offset,bytes\n2020-01-02,0,{}\n2026-08-12,{},{}\n",a.len(),a.len(),b.len())).unwrap();
        let r=path_rows();let mut x=Ctx::new(&r,&r,&[]);
        x.minutes=crate::intraday::Minutes::load(dir.to_str().unwrap(),"TEST").map(|m|&*Box::leak(Box::new(m)));
        // bar 1 daily high is 112: the 09:32 bar (high 113) is missing, so only 09:33 follows the 106 entry fill, and the 101 exit fill lies in it: nothing between
        pair(ex(&x,&one(1.,1,106.,"stop",1,101.,1)),(101./106.-1.,0.));
        let rn:Vec<Row>=[(100.,110.,90.,105.),(104.,112.,95.,100.)].iter().zip(["2026-08-11","2026-08-12"]).map(|(&(o,h,l,c),d)|Row{ticker:"TEST".into(),date:d.into(),open:o,high:h,low:l,close:c,volume:None}).collect();
        let mut y=Ctx::new(&rn,&rn,&[]);
        y.minutes=crate::intraday::Minutes::load(dir.to_str().unwrap(),"TEST").map(|m|&*Box::leak(Box::new(m)));
        // 2026-08-12: every bar is outside the daily bar, the day is rejected: only the fill prices count
        pair(ex(&y,&one(1.,1,106.,"stop",1,101.,1)),(101./106.-1.,0.));
        let _=std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn fill_price_between_ticks_still_finds_its_minute(){
        // E5: a limit at 105.5 (e.g. 3% under a close) lies in no minute's range: the price jumped from 104.5 to 106; the minutes after the jump count
        let dir=std::env::temp_dir().join(format!("mae-gap-{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();
        let day="2020-01-02,09:30,104,104.5,103,104.5\n2020-01-02,09:31,106,106.2,105.9,106\n2020-01-02,09:32,106,108,105.9,107\n2020-01-02,09:33,107,107.5,105.6,105.7\n";
        std::fs::write(dir.join("TEST.m1.csv"),day).unwrap();
        std::fs::write(dir.join("TEST.m1idx.csv"),format!("Date,offset,bytes\n2020-01-02,0,{}\n",day.len())).unwrap();
        let r=path_rows();let mut x=Ctx::new(&r,&r,&[]);
        x.minutes=crate::intraday::Minutes::load(dir.to_str().unwrap(),"TEST").map(|m|&*Box::leak(Box::new(m)));
        pair(ex(&x,&one(1.,1,105.5,"stop",1,100.,1)),(100./105.5-1.,108./105.5-1.)); // Q411: the fixture's own exit mark (100) is now a point of the path; the minute path itself still gives MFE 108 (the daily fallback gives MFE 0)
        let _=std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn a_limit_whose_first_touch_is_the_session_open_keeps_the_old_reading(){
        // W4 (R4 #351 (3); stad7_fibret NIFTYBANK 2018-10-31): the session's first minute already opens through the limit, so the order was placed later in the day;
        // the minutes before the first minute that trades the price (09:31) are not the position's path
        let dir=std::env::temp_dir().join(format!("mae-late-{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();
        let day="2020-01-02,09:30,104,104.5,103,103.5\n2020-01-02,09:31,104,106,104,105.8\n2020-01-02,09:32,105.8,107,105.6,106.5\n";
        std::fs::write(dir.join("TEST.m1.csv"),day).unwrap();
        std::fs::write(dir.join("TEST.m1idx.csv"),format!("Date,offset,bytes\n2020-01-02,0,{}\n",day.len())).unwrap();
        let r=path_rows();let mut x=Ctx::new(&r,&r,&[]);
        x.minutes=crate::intraday::Minutes::load(dir.to_str().unwrap(),"TEST").map(|m|&*Box::leak(Box::new(m)));
        pair(ex(&x,&one(1.,1,105.5,"limit",1,106.5,1)),(0.,106.5/105.5-1.));
        let _=std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn a_limit_live_at_the_daily_open_and_gapped_through_at_the_first_valid_minute_counts_that_minute(){
        // V10 (tracker r3r4_bigcap_deck 22-01-2008): the daily open (104) is above the buy limit 103, the first valid minute already opens through it (101): a real gap fill, the position
        // lived through that minute's low (100); the old reading dropped the minute and counted the fill price only
        let dir=std::env::temp_dir().join(format!("mae-live-{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();
        let day="2020-01-02,09:30,101,102,100,101.5\n2020-01-02,09:31,101.5,106,101,105\n";
        std::fs::write(dir.join("TEST.m1.csv"),day).unwrap();
        std::fs::write(dir.join("TEST.m1idx.csv"),format!("Date,offset,bytes\n2020-01-02,0,{}\n",day.len())).unwrap();
        let r=path_rows();let mut x=Ctx::new(&r,&r,&[]);
        x.minutes=crate::intraday::Minutes::load(dir.to_str().unwrap(),"TEST").map(|m|&*Box::leak(Box::new(m)));
        pair(ex(&x,&one(1.,1,103.,"limit",1,105.,1)),(100./103.-1.,105./103.-1.));
        let _=std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn a_limit_reached_by_a_gap_counts_from_that_minute_not_from_a_later_minute_that_holds_the_price(){
        // W2 (r3r4 18-01-2008): price jumps from 108.2 to 105.4 (through the limit 105.5), later a minute holds 105.5 again;
        // the position lived through the low of the jump minute (104), not only what followed the later minute (low 106)
        let dir=std::env::temp_dir().join(format!("mae-reach-{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();
        let day="2020-01-02,09:30,108,108.5,107.9,108.2\n2020-01-02,09:31,105.4,105.4,104,104.5\n2020-01-02,09:32,104.5,107,104.5,106.5\n2020-01-02,09:33,106.5,108.2,106,107\n";
        std::fs::write(dir.join("TEST.m1.csv"),day).unwrap();
        std::fs::write(dir.join("TEST.m1idx.csv"),format!("Date,offset,bytes\n2020-01-02,0,{}\n",day.len())).unwrap();
        let r=path_rows();let mut x=Ctx::new(&r,&r,&[]);
        x.minutes=crate::intraday::Minutes::load(dir.to_str().unwrap(),"TEST").map(|m|&*Box::leak(Box::new(m)));
        pair(ex(&x,&one(1.,1,105.5,"limit",1,100.,1)),(100./105.5-1.,108.2/105.5-1.)); // Q411: the fixture's exit mark 100 widens MAE (the jump minute's low 104 is still counted)
        let _=std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn a_stop_that_ends_at_the_days_close_price_is_still_an_intrabar_fill(){
        // W2 (lwlts_vb_sp_tdw 05-12-2017): stop 100 equals bar 1's close by coincidence; the low after the stop (99) is not part of the trade
        let dir=std::env::temp_dir().join(format!("mae-stopclose-{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();
        let day="2020-01-02,09:30,104,105,103,104\n2020-01-02,09:31,104,104.5,99.9,100.5\n2020-01-02,09:32,100.5,101,99,100\n";
        std::fs::write(dir.join("TEST.m1.csv"),day).unwrap();
        std::fs::write(dir.join("TEST.m1idx.csv"),format!("Date,offset,bytes\n2020-01-02,0,{}\n",day.len())).unwrap();
        let r=path_rows();let mut x=Ctx::new(&r,&r,&[]);
        x.minutes=crate::intraday::Minutes::load(dir.to_str().unwrap(),"TEST").map(|m|&*Box::leak(Box::new(m)));
        let mut t=one(1.,1,104.5,"stop",1,100.,1);t.reason="stop".into();
        pair(ex(&x,&t),(100./104.5-1.,0.)); // stop at 100 = the bar close
        let _=std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn gap_minute_own_high_counts_after_a_fill_inside_the_gap(){
        // review 1116d: the minute that opens beyond the fill (106, high 110) lies wholly after the fill; its own high is the MFE
        let dir=std::env::temp_dir().join(format!("mae-gap2-{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();
        let day="2020-01-02,09:30,104,104.5,103,104.5\n2020-01-02,09:31,106,110,105.9,106\n2020-01-02,09:32,106,107,105.9,106.5\n";
        std::fs::write(dir.join("TEST.m1.csv"),day).unwrap();
        std::fs::write(dir.join("TEST.m1idx.csv"),format!("Date,offset,bytes\n2020-01-02,0,{}\n",day.len())).unwrap();
        let r=path_rows();let mut x=Ctx::new(&r,&r,&[]);
        x.minutes=crate::intraday::Minutes::load(dir.to_str().unwrap(),"TEST").map(|m|&*Box::leak(Box::new(m)));
        pair(ex(&x,&one(1.,1,105.5,"stop",1,100.,1)),(100./105.5-1.,110./105.5-1.)); // Q411: MAE is the fixture's exit mark
        let _=std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn zero_slippage_retains_legacy_cost_and_open_trade_is_labeled_estimate(){
        let r=rows();let ctx=Ctx::new(&r,&r,&[]);let c=inputs(&[("cost","5")]);let mut t=trade();t.open=true;
        let a=TradeLedger::new(&ctx,&t,1.,c);near(a.net_ret,t.ret(0.0005));assert!(a.json().contains("open_liquidation_estimate"));
    }
}
