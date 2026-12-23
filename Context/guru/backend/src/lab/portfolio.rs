//! Shared-cash portfolio simulation; book strategy calculations remain untouched.
use super::{ledger::{self, Fill as MoneyFill}, rules::{Fill, LabError, Limits, Mode, MoneyCosts, Sizing}, series::Compiled, universe::Member};
use crate::connors::{Leg, Trade};
use std::{sync::atomic::{AtomicBool,Ordering},time::Instant};

pub struct Lane<'a> { pub m: &'a Member, pub c: Compiled, pub score: Option<Vec<f64>> }
pub struct Book {
    pub capital: f64, pub mode: Mode, pub max_open: usize, pub worst_rank_held: usize,
    pub rebalance: Option<usize>, pub lowest: bool, pub fill: Fill, pub exit_fill: Fill,
    pub size: Sizing, pub costs: MoneyCosts,
    /// AmiBroker UsePrevBarEquityForPosSizing (execution.limits.prev_bar_equity): size on the equity at the close before the fill bar.
    pub prev_bar_equity: bool,
    /// AmiBroker SetBacktestMode(backtestRegular), portfolio.backtest_mode "regular": a buy skipped for no free position or no cash
    /// still blocks its stock until the stock's own exit would have closed it (as the AFLs' bar loops, whose Buy/Sell do not know
    /// the portfolio), and tied signals sort by AmiBroker's symbol names. Off = backtestRegularRaw: a later buy may be taken.
    pub regular: bool,
    /// Write AmiBroker's "Detailed log" (Ledger.log); runs only, an optimization leaves it off.
    pub log: bool,
    /// AmiBroker's single precision (execution.limits.amibroker_precision): AmiBroker 6.40 works out share counts and order values in
    /// float32 (an AFL 1000000.01 prints 1000000.000000). Ritik's RSI Parabolic portfolio, 03-12-2026: double precision reproduced
    /// 2,001 of 2,428 AmiBroker quantities; float32 counts and values reproduced 2,426 of 2,429 in a replay of AmiBroker's own log.
    /// Cash stays in double. Off: Strategy Vault's double-precision sizing, as before.
    pub ami_precision: bool,
    /// AmiBroker's position limits (execution.limits): Round lot size, Min. shares, Min. / Max. pos. value, Limit trade size as % of
    /// entry bar volume and Allow position size shrinking, applied to each buy (enter). [`Limits::none`] without execution.limits:
    /// whole shares, no caps, a cash shortfall shrinks the buy, as before these settings ran in a portfolio.
    pub limits: Limits,
}
/// float32 product and quotient, rounded as AmiBroker's AFL engine rounds them (each operand to f32, the result to f32)
fn mul32(a:f64,b:f64)->f64 {((a as f32)*(b as f32)) as f64}
fn div32(a:f64,b:f64)->f64 {((a as f32)/(b as f32)) as f64}
/// What an order of `qty` shares at `px` moves in cash: float32 under AmiBroker precision, else the exact product.
fn order_value(b:&Book,qty:f64,px:f64)->f64 {if b.ami_precision {mul32(qty,px)} else {qty*px}}
/// AmiBroker values a held stock at its current sale value less the estimated exit brokerage.
fn marked_value(b:&Book,qty:f64,px:f64)->(f64,f64) {
    let gross=qty*px;
    let reserve=b.costs.per_order+b.costs.per_unit*qty+b.costs.pct/100.*gross;
    (gross-reserve,reserve)
}
pub struct PTrade {
    pub lane: usize, pub signal_i: usize, pub exit_signal_i: usize, pub entry_i: usize, pub exit_i: usize,
    pub entry_px: f64, pub exit_px: f64, pub qty: f64, pub entry_cost: f64, pub exit_cost: f64,
    pub equity_at_signal: f64, pub rank: usize, pub score: f64, pub reason: String, pub open: bool, pub kind: &'static str,
    pub entry: MoneyFill, pub exit: Option<MoneyFill>,
}
impl PTrade {
    pub fn pnl(&self) -> f64 { self.qty*(self.exit_px-self.entry_px)-self.entry_cost-self.exit_cost }
    /// Statistics use effective prices; API fills remain observed prices. Both use the SAME actual quantities.
    pub fn as_trade(&self, net: bool) -> Trade {
        let entry=self.entry_px+if net {self.entry_cost/self.qty} else {0.};
        let exit=self.exit_px-if net {self.exit_cost/self.qty} else {0.};
        Trade {dir:1.,legs:vec![Leg {i:self.entry_i,px:entry,w:self.qty*entry/self.equity_at_signal}],exit_i:self.exit_i,exit_px:exit,reason:self.reason.clone(),entry_kind:self.kind,signal_i:self.exit_signal_i,open:self.open,exits:vec![]}
    }
}
#[derive(Default,Debug,PartialEq)]
pub struct Skipped { pub no_slot: usize, pub no_cash: usize, pub no_bar: usize, pub data_end: usize, pub final_bar: usize,
    /// buys a position limit refused: Max. pos. value or % of bar volume without shrinking, under Min. shares or Min. pos. value
    pub limits: usize }
pub struct Ledger {
    pub equity: Vec<f64>, pub gross_equity: Vec<f64>, pub cash: Vec<f64>, pub invested: Vec<f64>, pub positions: Vec<usize>,
    pub trades: Vec<PTrade>, pub skipped: Skipped, pub events: Vec<String>, pub costs_total: f64,
    /// AmiBroker's Detailed log: per reference bar with activity, its lines (signals, fills, skips, open positions).
    pub log: Vec<(usize, Vec<String>)>,
}
/// Detailed log lines kept per run; a longer log ends with a note (AmiBroker has no limit; this bounds the response).
pub const MAX_LOG_LINES: usize = 200_000;

struct Held {
    qty:f64, entry:MoneyFill, entry_k:usize, signal_i:usize, equity:f64, rank:usize, score:f64,
    kind:&'static str, position:super::simulate::PortfolioPosition,
    /// backtestRegular: a skipped buy kept as a position with no shares, no cash and no slot, only to block the stock until its exit
    ghost:bool,
}
/// An exit due on the next bar: at its open, or (`at_close`, an ExitAtStop 2 stop with a close exit price) at its close.
struct PendingExit { signal_i:usize, entry_i:usize, reason:String, at_close:bool }
#[derive(Clone)]
struct Candidate {
    lane:usize, signal_i:usize, signal_k:usize, equity:f64, qty:f64, requested:f64, score:f64, key:f64, rank:usize,
}
struct Account {
    cash:f64, paid:f64, held:Vec<Option<Held>>, pending:Vec<Option<PendingExit>>, marks:Vec<f64>, count:usize,
    /// Detailed log: member names, this bar's signal lines and action lines (empty when Book.log is off).
    names:Vec<String>, head:Vec<String>, body:Vec<String>,
    /// A buy on this bar found too little cash for one share: AmiBroker opens nothing more on the bar (Book2: none of the 46
    /// lower-ranked buys Strategy Vault took after such a skip is an AmiBroker trade; 2,082 of its other 2,104 are)
    broke:bool,
    /// each member's latest exit (reference bar, reason), for execution.reentry
    last_exit:Vec<Option<(usize,String)>>,
}
fn invalid(message:impl Into<String>)->LabError {LabError::Invalid(message.into())}
fn pulse(deadline:Instant,stop:Option<&AtomicBool>)->Result<(),LabError> {
    if stop.is_some_and(|s|s.load(Ordering::Relaxed)) {return Err(invalid("portfolio computation cancelled after another combination failed; no result is published"));}
    if Instant::now()>=deadline {return Err(invalid("portfolio run stopped after 90 s; use fewer members or a shorter window"));} Ok(())
}
fn finite(x:f64,at:&str)->Result<f64,LabError> {if x.is_finite(){Ok(x)}else{Err(invalid(format!("portfolio {at} is not finite; no result is published")))}}
impl Account {
    fn value(&self,b:&Book,order:&[usize])->Result<(f64,f64,f64),LabError> {
        let (mut invested,mut reserve)=(0.,0.);
        for &m in order {if let Some(h)=self.held[m].as_ref().filter(|h|!h.ghost) {
            let (value,commission)=marked_value(b,h.qty,self.marks[m]);
            invested=finite(invested+value,"invested value")?;
            reserve=finite(reserve+commission,"estimated exit brokerage")?;
        }}
        Ok((invested,finite(self.cash+invested,"equity")?,reserve))
    }
    /// Cash plus net market value at the latest marks (the entry price before a first mark).
    fn equity_now(&self,b:&Book)->f64 {self.cash+self.held.iter().zip(&self.marks).filter_map(|(h,m)|h.as_ref().filter(|h|!h.ghost).map(|h|marked_value(b,h.qty,if m.is_nan(){h.entry.px}else{*m}).0)).sum::<f64>()}
    fn skip(&mut self,b:&Book,lane:usize,why:String) {if b.log {self.body.push(format!("Skipped {}: {why}",self.names[lane]));}}
    fn open(&mut self,out:&mut Ledger,b:&Book,ln:&Lane,c:&Candidate,i:usize,k:usize,raw:f64,kind:&'static str)->Result<(),LabError> {
        if self.held[c.lane].is_some(){return Ok(());}
        let missed=|o:&Ledger|o.skipped.no_slot+o.skipped.no_cash+o.skipped.limits;
        let skipped=missed(out);
        self.enter(out,b,ln,c,i,k,raw,kind)?;
        if b.regular&&b.mode==Mode::Signals&&missed(out)>skipped {
            self.held[c.lane]=Some(Held {qty:0.,entry:ledger::fill(&b.costs,&ledger::CASH,i,raw,1.,true,true),entry_k:k,signal_i:c.signal_i,equity:c.equity,rank:c.rank,score:c.score,kind,
                position:super::simulate::PortfolioPosition::new(&ln.c,k,raw,c.signal_k,kind),ghost:true});
            if b.log {self.body.push(format!("{} blocked until its own exit (backtestRegular)",self.names[c.lane]));}
        }
        Ok(())
    }
    fn enter(&mut self,out:&mut Ledger,b:&Book,ln:&Lane,c:&Candidate,i:usize,k:usize,raw:f64,kind:&'static str)->Result<(),LabError> {
        if self.count>=b.max_open {out.skipped.no_slot+=1;self.skip(b,c.lane,format!("no free position ({} of {} open), rank {}",self.count,b.max_open,c.rank));return Ok(());}
        if self.broke {out.skipped.no_cash+=1;self.skip(b,c.lane,format!("not enough cash: no buy after an unaffordable one on this bar (AmiBroker), rank {}",c.rank));return Ok(());}
        let (l,shrink)=(&b.limits,b.limits.shrink.unwrap_or(true));let lots=|q:f64|(q/l.round_lot).floor()*l.round_lot;
        if lots(c.qty)<1. {out.skipped.no_cash+=1;self.skip(b,c.lane,format!("size rounds to 0 shares, rank {}",c.rank));return Ok(());}
        // Max. pos. value and % of bar volume cap the requested size; the volume is the last bar complete at the fill, as ledger.rs:
        // a close fill's own bar, a next-open fill's signal bar. A bar with no volume does not cap (AmiBroker's default).
        let vol=ln.m.frames.d.volume.as_ref().map_or(0.,|v|v[if kind=="close" {k} else {k.saturating_sub(1)}]);
        let by_value=l.max_value.map_or(f64::INFINITY,|v|v/raw);
        let by_volume=match l.max_volume_pct {Some(p) if vol>0. => p/100.*vol, _ => f64::INFINITY};
        let capped=lots(c.qty.min(by_value).min(by_volume));
        if capped<lots(c.qty)&&(!shrink||capped<1.) {out.skipped.limits+=1;
            self.skip(b,c.lane,format!("{} caps the size{}, rank {}",if by_volume<by_value {"% of entry bar volume"} else {"Max. pos. value"},if shrink {" to 0 shares"} else {" and position size shrinking is off"},c.rank));return Ok(());}
        let unit=ledger::fill(&b.costs,&ledger::CASH,i,raw,1.,true,true);
        let unit_cost=finite(unit.costs()-b.costs.per_order,"per-unit entry costs")?;
        let room=finite((self.cash-b.costs.per_order).max(0.)/(raw+unit_cost),"affordable quantity")?.floor();
        let mut qty=lots(capped.min(room));
        // AmiBroker without shrinking: a buy the cash cannot pay for in full is skipped, not cut (a cheaper buy after it may still fill)
        let short=|a:&mut Self,out:&mut Ledger|{out.skipped.no_cash+=1;a.skip(b,c.lane,format!("not enough cash ({:.2}) for the full size and position size shrinking is off, rank {}",a.cash,c.rank));};
        if !shrink&&qty<capped {short(self,out);return Ok(());}
        if qty<1. {out.skipped.no_cash+=1;self.broke=true;self.skip(b,c.lane,format!("not enough cash ({:.2}), rank {}",self.cash,c.rank));return Ok(());}
        let mut entry=ledger::fill(&b.costs,&ledger::CASH,i,raw,qty,true,true);
        let mut debit=finite(order_value(b,qty,raw)+entry.costs(),"entry debit")?;
        // Affine affordability solves once. At a floating-point boundary, reduce once rather than loop per share.
        if debit>self.cash {
            if !shrink {short(self,out);return Ok(());}
            let reduced=qty-l.round_lot;if reduced==qty {return Err(invalid("portfolio whole-share affordability exceeds numeric precision"));}
            qty=reduced;
            if qty<1. {out.skipped.no_cash+=1;self.broke=true;self.skip(b,c.lane,format!("not enough cash ({:.2}), rank {}",self.cash,c.rank));return Ok(());}
            entry=ledger::fill(&b.costs,&ledger::CASH,i,raw,qty,true,true);debit=finite(order_value(b,qty,raw)+entry.costs(),"entry debit")?;
        }
        if debit>self.cash {return Err(invalid("portfolio entry would exceed available cash; no result is published"));}
        // Min. shares and Min. pos. value judge the size actually bought, after shrinking (ledger.rs)
        if qty<l.min_shares||qty*raw<l.min_value {out.skipped.limits+=1;
            self.skip(b,c.lane,format!("{qty} shares ({:.2}) is under {}, rank {}",qty*raw,if qty<l.min_shares {"Min. shares"} else {"Min. pos. value"},c.rank));return Ok(());}
        self.cash-=debit;self.paid=finite(self.paid+entry.costs(),"paid costs")?;
        self.held[c.lane]=Some(Held {qty,entry,entry_k:k,signal_i:c.signal_i,equity:c.equity,rank:c.rank,score:c.score,kind,
            position:super::simulate::PortfolioPosition::new(&ln.c,k,raw,c.signal_k,kind),ghost:false});
        self.count+=1;
        if b.log {self.body.push(format!("Enter Long, {}, Price: {raw:.2}, Shares: {qty}, Commission: {:.2}, Rank: {}, Equity {:.2}, Margin Loan: 0, Fx rate: 1",self.names[c.lane],self.held[c.lane].as_ref().unwrap().entry.costs(),c.rank,c.equity));}
        Ok(())
    }
    fn close(&mut self,out:&mut Ledger,b:&Book,m:usize,i:usize,raw:f64,signal_i:usize,reason:String)->Result<(),LabError> {
        let Some(h)=self.held[m].take() else {self.pending[m]=None;return Ok(());};
        self.last_exit[m]=Some((i,reason.clone()));
        if h.ghost {self.pending[m]=None;return Ok(());} // a blocked stock's would-be exit: frees it, no trade
        let exit=ledger::fill(&b.costs,&ledger::CASH,i,raw,h.qty,false,!reason.starts_with("exit.target"));
        let costs=finite(exit.costs(),"exit costs")?;
        self.cash=finite(self.cash+order_value(b,h.qty,raw)-costs,"cash after exit")?;
        if self.cash<0. {return Err(invalid("portfolio declared exit costs exhaust available cash; no result is published"));}
        self.paid=finite(self.paid+costs,"paid costs")?;
        self.pending[m]=None;self.count-=1;let t=finish(b,m,h,i,raw,signal_i,reason,Some(exit));
        if b.log {
            let basis=t.qty*t.entry_px+t.entry_cost;
            self.body.push(format!("Exit Long, {}, Price: {raw:.2}, (Avg. exit pr. {raw:.2}), Shares: {}, Commission: {:.2}, (Total comm.: {:.2}), Long trade profit {:.2} ({:.2} %), Entry rank:{}, Equity: {:.2}, Fx rate: 1, Reason: {}",
                self.names[m],t.qty,t.exit_cost,t.entry_cost+t.exit_cost,t.pnl(),100.*t.pnl()/basis,t.rank,self.equity_now(b),t.reason));
        }
        out.trades.push(t);Ok(())
    }
}
fn finish(b:&Book,lane:usize,h:Held,i:usize,raw:f64,signal_i:usize,reason:String,exit:Option<MoneyFill>)->PTrade {
    PTrade {lane,signal_i:h.signal_i,exit_signal_i:signal_i,entry_i:h.entry.i,exit_i:i,entry_px:h.entry.px,exit_px:raw,qty:h.qty,
        entry_cost:h.entry.costs(),exit_cost:exit.as_ref().map_or_else(||marked_value(b,h.qty,raw).1,MoneyFill::costs),equity_at_signal:h.equity,rank:h.rank,score:h.score,
        reason,open:exit.is_none(),kind:h.kind,entry:h.entry,exit}
}
/// The exit rules' anchor: bars held from the fill bar, or from the signal bar (execution.bars_held_from "signal").
fn held_at(ln:&Lane,h:&Held)->super::series::At {super::series::At {held:if ln.c.exec.held_from_signal {h.position.signal()} else {h.entry_k},entry:h.entry_k,px:h.entry.px}}
fn level(ln:&Lane,k:usize)->bool {ln.c.entry.iter().all(|r|r.holds(k,None))}
fn fires(ln:&Lane,k:usize)->bool {level(ln,k)&&(!ln.c.exec.edge||k==0||!level(ln,k-1))}
fn quantity(b:&Book,ln:&Lane,k:usize,equity:f64)->Result<(f64,f64),LabError> {
    let px=ln.m.frames.d.close[k];
    let stop=ln.c.exec.stop_loss.map_or(f64::NAN,|d|ln.c.dist_at(d,px,k,k));
    // AmiBroker precision: shares = floor(f32(f32(pct/100) * f32(equity)) / f32(price)), as AmiBroker's float32 sizing
    let pct=|p:f64|if b.ami_precision {div32(mul32(p/100.,equity),px)} else {equity*p/100./px};
    let (qty,requested)=match b.size {
        Sizing::Full => {let p=100./b.max_open as f64;(pct(p),p)},
        Sizing::PctEquity(p)=>(pct(p),p),Sizing::Value(v)=>(if b.ami_precision {div32(v,px)} else {v/px},v),Sizing::Units(n)=>(n,n),
        Sizing::RiskPct(_) if !stop.is_finite()||stop<=0. => (0.,0.),
        Sizing::RiskPct(r)=>{let q=if b.ami_precision {div32(mul32(r/100.,equity),stop)} else {equity*r/100./stop};(q,q*px)},
    };
    Ok((finite(qty,"requested quantity")?.floor().max(0.),finite(requested,"requested ranking size")?))
}
fn candidate(ln:&Lane,m:usize,i:usize,k:usize,equity:f64,b:&Book)->Result<Option<Candidate>,LabError> {
    if !ln.m.can_enter(k){return Ok(None);} // not in its dated list (C&P Aux) on the signal bar
    let score=ln.score.as_ref().map_or(0.,|s|s[k]);if !score.is_finite(){return Ok(None);}
    let (qty,requested)=quantity(b,ln,k,equity)?;
    Ok(Some(Candidate {lane:m,signal_i:i,signal_k:k,equity,qty,requested,score,key:if b.lowest {-score}else{score},rank:0}))
}
fn rank(candidates:&mut[Candidate],lanes:&[Lane],ami:bool) {
    // AmiBroker names: the converters wrote a space as _ ("HDFC 12072023" → HDFC_12072023), and a space sorts before letters.
    // shortcut: the rare + → _ (SRERAYHY+H 290200) reads as a space too; carry the AmiBroker symbol on Member if such names ever tie.
    let name=|t:&str|t.bytes().map(|c|if ami&&c==b'_'{b' '}else{c}).collect::<Vec<u8>>();
    candidates.sort_by(|a,b|b.key.total_cmp(&a.key).then(b.requested.total_cmp(&a.requested)).then(name(&lanes[a.lane].m.ticker).cmp(&name(&lanes[b.lane].m.ticker))));
    for (i,c) in candidates.iter_mut().enumerate(){c.rank=i+1;}
}
fn check_inputs(lanes:&[Lane],b:&Book,dates:&[String],from:usize,to:usize,deadline:Instant,stop:Option<&AtomicBool>)->Result<Vec<usize>,LabError> {
    pulse(deadline,stop)?;
    if lanes.is_empty()||lanes.len()>super::rules::MAX_UNIVERSE&&lanes.iter().any(|l|l.m.eligible.is_none())||from>to||to>=dates.len(){return Err(invalid("portfolio members/window are outside their bounds"));}
    if !b.capital.is_finite()||b.capital<=0.||b.capital>super::rules::MAX_CAPITAL||b.max_open==0||b.max_open>super::rules::MAX_OPEN||b.worst_rank_held<b.max_open||b.worst_rank_held>super::rules::MAX_RANK||b.rebalance.is_some_and(|r|!(1..=4).contains(&r)){return Err(invalid("portfolio capital/slots/rebalance are outside their bounds"));}
    super::foreign::validate_dates(dates,"portfolio reference calendar")?;
    let c=&b.costs;
    if [c.per_order,c.per_unit,c.pct,c.slip_bps,c.slip_ticks].iter().any(|v|!v.is_finite()||*v<0.)||c.taxes.iter().any(|t|!t.1.is_finite()||t.1<0.)||c.borrow_pct_year.is_some_and(|v|!v.is_finite()||v<0.) {return Err(invalid("portfolio costs must be finite and nonnegative"));}
    if c.slip_ticks!=0. {return Err(LabError::Unsupported("portfolio cash fills do not have admitted tick slippage".into()));}
    match b.size {Sizing::Full=>{},Sizing::PctEquity(p)|Sizing::RiskPct(p) if !p.is_finite()||p<=0.||p>100.=>return Err(invalid("portfolio percentage sizing must be in (0,100]")),Sizing::Value(v)|Sizing::Units(v) if !v.is_finite()||v<=0.=>return Err(invalid("portfolio quantity/value sizing must be positive and finite")),_=>{}}
    let mut order:Vec<_>=(0..lanes.len()).collect();order.sort_by(|&a,&z|lanes[a].m.ticker.cmp(&lanes[z].m.ticker));
    if order.windows(2).any(|w|lanes[w[0]].m.ticker==lanes[w[1]].m.ticker){return Err(invalid("portfolio members must have distinct identities"));}
    for &m in &order {
        pulse(deadline,stop)?;let ln=&lanes[m];let d=&ln.m.frames.d;let n=d.len();
        if !matches!(ln.m.kind,"individual_stock"|"etf"){return Err(invalid(format!("{} is not an actual stock or ETF",ln.m.ticker)));}
        if n==0||d.date.len()!=n||[d.open.len(),d.high.len(),d.low.len()].iter().any(|&len|len!=n)||ln.m.at.len()!=dates.len()||ln.score.as_ref().is_some_and(|s|s.len()!=n){return Err(invalid(format!("{}: portfolio series/calendar lengths disagree",ln.m.ticker)));}
        super::foreign::validate_dates(&d.date,&ln.m.ticker)?;
        for r in ln.c.entry.iter().chain(ln.c.exit.iter()){for val in [&r.lhs,&r.rhs] {if matches!(val,super::series::Val::Arr(a) if a.len()!=n){return Err(invalid(format!("{}: compiled rule length disagrees with member bars",ln.m.ticker)));}}}
        let x=&ln.c.exec;
        if x.short||ln.c.other.is_some()||ln.c.has_order()||x.scale_in.is_some()||!x.take_profits.is_empty()||x.cooldown.is_some()||x.max_trades.is_some()||x.risk!=super::rules::Risk::default()||x.futures.is_some()||x.delay!=1 {return Err(LabError::Unsupported("portfolio execution contains a setting not supported by its long cash model".into()));}
        if matches!(b.size,Sizing::RiskPct(_))&&x.stop_loss.is_none(){return Err(invalid("portfolio risk sizing requires exit.stop_loss"));}
        if b.mode==Mode::Rotation&&(ln.score.is_none()||!ln.c.exit.is_empty()||x.stop_loss.is_some()||x.target.is_some()||x.trailing.is_some()||x.trail_activate.is_some()||x.breakeven.is_some()||x.dual_atr.is_some()||x.dual_line.is_some()){return Err(LabError::Unsupported("rotation requires score and rank exits only".into()));}
        for (i,at) in ln.m.at.iter().enumerate() {
            if i%1024==0{pulse(deadline,stop)?;}
            if let Some(k)=at {
                if *k>=n||d.date[*k]!=dates[i]{return Err(invalid(format!("{}: reference/member alignment points to a different or missing date",ln.m.ticker)));}
                if i>=from&&i<=to && (![d.open[*k],d.high[*k],d.low[*k],d.close[*k]].iter().all(|x|x.is_finite()&&*x>0.)||d.low[*k]>d.high[*k]||d.open[*k]<d.low[*k]||d.open[*k]>d.high[*k]||d.close[*k]<d.low[*k]||d.close[*k]>d.high[*k]){return Err(LabError::NeedsData(format!("{}: invalid bar on {}; no portfolio result is published",ln.m.ticker,dates[i])));}
            }
        }
    }
    Ok(order)
}

/// One money ledger, using observed fills and already-known signals. No partial ledger is returned on error.
pub fn run(lanes:&[Lane],b:&Book,dates:&[String],from:usize,to:usize,deadline:Instant,stop:Option<&AtomicBool>)->Result<Ledger,LabError> {
    let order=check_inputs(lanes,b,dates,from,to,deadline,stop)?;
    let n=to-from+1;
    let mut out=Ledger {equity:Vec::with_capacity(n),gross_equity:Vec::with_capacity(n),cash:Vec::with_capacity(n),invested:Vec::with_capacity(n),positions:Vec::with_capacity(n),trades:vec![],skipped:Skipped::default(),events:vec![],costs_total:0.,log:vec![]};
    let mut log_lines=0usize;
    let mut a=Account {cash:b.capital,paid:0.,held:lanes.iter().map(|_|None).collect(),pending:lanes.iter().map(|_|None).collect(),marks:vec![f64::NAN;lanes.len()],count:0,names:lanes.iter().map(|l|l.m.ticker.clone()).collect(),head:vec![],body:vec![],broke:false,last_exit:lanes.iter().map(|_|None).collect()};
    // Coverage end is a declared historical adaptation, not the final quote BEFORE a selected window's holiday.
    let terminal:Vec<_>=lanes.iter().map(|ln| {
        pulse(deadline,stop)?;
        let last=ln.m.at.iter().rposition(Option::is_some);
        Ok(last.filter(|&i|i<to&&ln.m.frames.d.date.last().is_some_and(|d|d<=&dates[to])))
    }).collect::<Result<_,LabError>>()?;
    // A member whose data ends on `to` while others go on is delisted there (AFL DEAD STOCK: no buy, forced sell); ending with
    // the whole database is only where the data stops, so AmiBroker keeps that position open and may still buy on it.
    let db_end=lanes.iter().filter_map(|ln|ln.m.at.iter().rposition(Option::is_some)).max().unwrap_or(to);
    let dead_on_to=|m:usize|db_end>to&&lanes[m].m.at[to].is_some_and(|k|k+1==lanes[m].m.frames.d.len());
    // execution.hold_delisted (AFL DEAD STOCK BACKTEST OFF): a member's last bar is an ordinary bar, no forced sell and no blocked buy
    let ends=|m:usize,i:usize|!lanes[m].c.exec.hold_delisted&&(terminal[m]==Some(i)||i==to&&dead_on_to(m));
    let mut queued=Vec::<Candidate>::new();
    // execution.reentry (AmiBroker re-entry delay): no new buy while its fill bar is that close to the member's exit of a delayed kind
    let waiting=|a:&Account,m:usize,k:usize|lanes[m].c.exec.reentry.is_some_and(|n|a.last_exit[m].as_ref().is_some_and(|(xi,why)|
        lanes[m].m.at[*xi].zip(super::simulate::reentry_kind(&lanes[m].c,why)).is_some_and(|(xk,kind)|k+usize::from(b.fill==Fill::NextOpen)-xk<n[kind])));
    // execution.defer_exit_on_circuit: a rule exit on a lower-circuit close waits for the next unlocked close (simulate.rs `locked`)
    let mut deferred:Vec<Option<String>>=vec![None;lanes.len()];
    let locked=|ln:&Lane,k:usize|ln.c.exec.defer_exit_on_circuit&&k>0&&{let d=&ln.m.frames.d;super::rules::circuit_close(d.close[k-1],d.close[k],d.low[k],false,ln.c.exec.circuit_real)};
    // backtestRegular: AmiBroker runs each stock's AFL loop from its first bar, so a signal trade still open when the range starts
    // blocks that stock until its own exit; its buy, before the range, is not a trade (Book2 07-01-2000: the six stocks
    // AmiBroker passed over each held a December-1999 signal trade, the nine it bought held none)
    if b.regular&&b.mode==Mode::Signals {
        for (m,ln) in lanes.iter().enumerate() {
            pulse(deadline,stop)?;
            let Some(kf)=(from..=to).find_map(|i|ln.m.at[i]).filter(|&k|k>0) else {continue;};
            let d=&ln.m.frames.d;
            let Some(t)=super::simulate::simulate(&ln.c,d,0,kf-1).pop().filter(|t|t.open) else {continue;};
            let (k0,raw)=(t.legs[0].i,t.legs[0].px);
            let mut position=super::simulate::PortfolioPosition::new(&ln.c,k0,raw,k0,t.entry_kind);
            for k in k0..kf {position.observe_completed_bar(d,k);}
            a.held[m]=Some(Held {qty:0.,entry:ledger::fill(&b.costs,&ledger::CASH,from,raw,1.,true,true),entry_k:k0,signal_i:from,equity:b.capital,rank:0,score:0.,kind:t.entry_kind,position,ghost:true});
            if b.log {a.body.push(format!("{} blocked until its own exit: signal trade from {} still open (backtestRegular, AFL from the first bar)",a.names[m],d.date[k0]));}
        }
    }
    // Setup/trigger rules (AFL loop flags such as Below %B's freshb): each member's armed state runs from its first bar, so the
    // bars before the range are replayed with that member's own trades there; next_k[m] is the member bar to step next.
    let mut next_k=vec![0usize;lanes.len()];
    for (m,ln) in lanes.iter().enumerate().filter(|(_,ln)|ln.c.has_setups()) {
        pulse(deadline,stop)?;ln.c.reset_setups();
        let Some(kf)=(from..=to).find_map(|i|ln.m.at[i]) else {continue;};
        let warm=if kf>0 {super::simulate::simulate(&ln.c,&ln.m.frames.d,0,kf-1)} else {vec![]};
        ln.c.reset_setups();
        // (entry signal bar, exit signal bar or none while open); a next-open fill was signalled on the bar before
        let span:Vec<(usize,Option<usize>)>=warm.iter().map(|t|(t.legs[0].i.saturating_sub(usize::from(b.fill==Fill::NextOpen)),(!t.open).then_some(t.signal_i))).collect();
        for k in 0..kf {
            let held=span.iter().any(|&(s,e)|s<k&&e.is_none_or(|e|k<=e));
            let traded=span.iter().any(|&(s,e)|s==k||e==Some(k));
            ln.c.step_setups(k,|_|traded,!held);
        }
        next_k[m]=kf;
    }
    for i in from..=to {
        pulse(deadline,stop)?;let mut exited=vec![false;lanes.len()];a.broke=false;
        // AFL LongPosition == 0 at the start of this bar: no held (or ghost) position, or one whose exit was signalled on the
        // bar before; an entry signalled on the bar before (queued for this open) is already held
        let flat_start:Vec<bool>=(0..lanes.len()).map(|m|(a.held[m].is_none()||a.pending[m].as_ref().is_some_and(|p|!p.at_close))&&!queued.iter().any(|c|c.lane==m)).collect();
        // a member that sold at this bar's open ("Allow same bar exit / entry signal" off: no buy fills on it this bar)
        let mut sold_at_open=vec![false;lanes.len()];
        // Open exits precede ranked entries; a missing quote keeps an exit but cancels an entry.
        for &m in &order {pulse(deadline,stop)?;let Some(k)=lanes[m].m.at[i] else {continue;};
            let Some(p)=a.pending[m].take() else {continue;};
            if p.at_close {a.pending[m]=Some(p);continue;}
            let Some(h)=a.held[m].as_mut().filter(|h|h.entry.i==p.entry_i) else {continue;};
            let at=held_at(&lanes[m],h);let d=&lanes[m].m.frames.d;
            let (px,sig,why)=match h.position.stop_before_open_exit(&lanes[m].c,d,k,at) {Some((px,w))=>(px,i,w),None=>(d.open[k],p.signal_i,p.reason)};
            a.close(&mut out,b,m,i,px,sig,why)?;sold_at_open[m]=true;
        }
        for c in std::mem::take(&mut queued) {
            pulse(deadline,stop)?;
            if !lanes[c.lane].c.exec.same_bar&&sold_at_open[c.lane] {a.skip(b,c.lane,"sold at this open and Allow same bar exit / entry signal is off".into());continue;}
            if ends(c.lane,i) {out.skipped.data_end+=1;out.events.push(format!("{}: entry skipped on coverage-ending {}",lanes[c.lane].m.ticker,dates[i]));continue;}
            let Some(k)=lanes[c.lane].m.at[i] else {out.skipped.no_bar+=1;continue;};
            a.open(&mut out,b,&lanes[c.lane],&c,i,k,lanes[c.lane].m.frames.d.open[k],"next_open")?;
        }
        for &m in &order {pulse(deadline,stop)?;let Some(k)=lanes[m].m.at[i] else {continue;};
            let hit=a.held[m].as_mut().and_then(|h|{let at=held_at(&lanes[m],h);h.position.price_exit(&lanes[m].c,&lanes[m].m.frames.d,k,at,b.exit_fill==Fill::NextOpen).map(|x|(x,h.entry.i))});
            match hit {
                Some((Ok((px,reason)),_))=>{a.close(&mut out,b,m,i,px,i,reason)?;exited[m]=true;},
                // ExitAtStop 2: sells on the next bar at the regular exit price (an exit already due keeps its bar)
                Some((Err(reason),entry_i)) if i<to&&a.pending[m].is_none()=>a.pending[m]=Some(PendingExit {signal_i:i,entry_i,reason,at_close:b.exit_fill==Fill::Close}),
                _=>{},
            }
            a.marks[m]=lanes[m].m.frames.d.close[k];
        }
        for &m in &order {pulse(deadline,stop)?;if terminal[m]==Some(i)&&a.held[m].as_ref().is_some_and(|h|!h.ghost){
            if lanes[m].c.exec.hold_delisted {out.events.push(format!("{}: data ends {}; held to the end at its last close, keeping its slot (DEAD STOCK BACKTEST off)",lanes[m].m.ticker,dates[i]));continue;}
            let k=lanes[m].m.at[i].unwrap();a.close(&mut out,b,m,i,lanes[m].m.frames.d.close[k],i,"data_end".into())?;exited[m]=true;
            out.events.push(format!("{}: data ends {}; closed at the last close (historical coverage-end adaptation)",lanes[m].m.ticker,dates[i]));
        }}
        // AFL DEAD STOCK BACKTEST YES: a member delisted on the final bar sells at its close, not an open mark
        if i==to {for &m in &order {pulse(deadline,stop)?;if let (Some(k),true)=(lanes[m].m.at[i],a.held[m].is_some()&&lanes[m].c.exec.dead_stock&&dead_on_to(m)){
            a.close(&mut out,b,m,i,lanes[m].m.frames.d.close[k],i,"execution.dead_stock: last bar".into())?;exited[m]=true;
        }}}
        if b.mode==Mode::Signals {
            for &m in &order {pulse(deadline,stop)?;if a.held[m].is_none(){deferred[m]=None;} // a stop or data end closed it first
                let (Some(k),Some(h))=(lanes[m].m.at[i],a.held[m].as_mut()) else {continue;};
                let (at,entry_i,d,x)=(held_at(&lanes[m],h),h.entry.i,&lanes[m].m.frames.d,&lanes[m].c.exec);
                // a close exit due now (ExitAtStop 2 set on an earlier bar) fills at this close, unless a lower circuit defers it
                if let Some(p)=a.pending[m].as_ref().filter(|p|p.at_close&&p.signal_i<i) {
                    if !(locked(&lanes[m],k)&&i<to) {let (sig,why)=(p.signal_i,p.reason.clone());a.close(&mut out,b,m,i,d.close[k],sig,why)?;exited[m]=true;}
                    continue;
                }
                let next_stop=a.pending[m].as_ref().is_some_and(|p|p.at_close);
                if a.pending[m].is_some()&&!next_stop {continue;}
                // ExitAtStop 0 on a close exit price: the stop tested on the close, before the rule exits
                if let Some(w)=(b.exit_fill==Fill::Close).then(||h.position.close_stop(&lanes[m].c,d,k,at)).flatten() {a.close(&mut out,b,m,i,d.close[k],i,w.into())?;exited[m]=true;continue;}
                if k-h.entry_k<x.min_bars {continue;}
                // "Allow same bar exit / entry signal" off: no close exit on the entry bar
                if !x.same_bar&&b.exit_fill==Fill::Close&&k==h.entry_k {continue;}
                // rule exits first, then exit.dual_atr / exit.dual_line, at the rule exits' fill (simulate.rs, in the same order)
                let why=deferred[m].take().or_else(||lanes[m].c.exit.iter().find(|r|r.holds(k,Some(at))).map(|r|r.label.clone()))
                    .or_else(||h.position.dual_exit(&lanes[m].c,&lanes[m].m.frames.d,k).map(String::from));
                // an N-bar stop in ExitAtStop 2 sells on the next bar at the exit price (simulate.rs)
                let nbar_next=|why:&str|x.exit_at_stop[3]==2&&lanes[m].c.exit.iter().any(|r|r.label==why&&super::simulate::nbar(r));
                let Some(reason)=why else {continue;};
                if next_stop&&nbar_next(&reason) {continue;} // the stop set on this bar keeps its fill
                if b.log&&!h.ghost {a.head.push(format!("Exit signal: {}=Sell ({reason})",a.names[m]));}
                match b.exit_fill {
                    Fill::Close if nbar_next(&reason)=>if i<to {a.pending[m]=Some(PendingExit {signal_i:i,entry_i,reason,at_close:true});},
                    Fill::Close if locked(&lanes[m],k)&&i<to=>{a.pending[m]=None;deferred[m]=Some(reason)},
                    Fill::Close=>{a.close(&mut out,b,m,i,d.close[k],i,reason)?;exited[m]=true;},
                    Fill::NextOpen if i<to=>a.pending[m]=Some(PendingExit {signal_i:i,entry_i,reason,at_close:false}),_=>{},
                }
            }
        }
        let rebalance=b.mode==Mode::Rotation&&b.rebalance.map_or(true,|anchor|i<to&&super::resample::period_key(&dates[i],anchor)!=super::resample::period_key(&dates[i+1],anchor));
        let mut ranked=vec![];
        if rebalance {
            let (_,equity,_)=a.value(b,&order)?;
            for &m in &order {pulse(deadline,stop)?;let Some(k)=lanes[m].m.at[i] else {continue;};if level(&lanes[m],k) {if let Some(c)=candidate(&lanes[m],m,i,k,equity,b)?{ranked.push(c);}}}
            rank(&mut ranked,lanes,false);
            for &m in &order {pulse(deadline,stop)?;let (Some(k),Some(h))=(lanes[m].m.at[i],a.held[m].as_ref()) else {continue;};
                if a.pending[m].is_some()||k-h.entry_k<lanes[m].c.exec.min_bars {continue;}
                let reason=match ranked.iter().find(|c|c.lane==m) {None=>Some("not eligible".into()),Some(c) if c.rank>b.worst_rank_held=>Some(format!("rank exit (rank {} > worst_rank_held {})",c.rank,b.worst_rank_held)),_=>None};
                if let Some(reason)=reason {match b.exit_fill {Fill::Close=>{a.close(&mut out,b,m,i,lanes[m].m.frames.d.close[k],i,reason)?;exited[m]=true;},Fill::NextOpen if i<to=>a.pending[m]=Some(PendingExit {signal_i:i,entry_i:h.entry.i,reason,at_close:false}),_=>{}}}
            }
        }
        // Observe completed highs only AFTER price checks and BEFORE any close-filled new position exists.
        for &m in &order {pulse(deadline,stop)?;if let (Some(k),Some(h))=(lanes[m].m.at[i],a.held[m].as_mut()){h.position.observe_completed_bar(&lanes[m].m.frames.d,k);}}
        let (_,mut signal_equity,_)=a.value(b,&order)?;
        // previous-bar equity: a close fill sizes on the prior bar's closing equity; a next-open fill's prior bar is this one
        if b.prev_bar_equity&&b.fill==Fill::Close {signal_equity=out.equity.last().copied().unwrap_or(b.capital);}
        // AmiBroker also buys on the final bar at its close (kept open, marked there); a next-open fill has no later bar
        // a member whose buy signal passed its own gates this bar (taken, ghost or no slot): the AFL Buy that clears its setups
        let mut signalled=vec![false;lanes.len()];
        if b.mode==Mode::Signals&&(i<to||b.fill==Fill::Close)||rebalance&&i<to {
            let mut entries=vec![];
            if b.mode==Mode::Signals {
                let mut outside=vec![];
                for &m in &order {pulse(deadline,stop)?;let Some(k)=lanes[m].m.at[i] else {continue;};
                    let flat=a.held[m].is_none()||(b.fill==Fill::NextOpen&&a.pending[m].as_ref().is_some_and(|p|!p.at_close));
                    if !flat||!fires(&lanes[m],k)||waiting(&a,m,k){continue;}
                    // a close buy on a bar this member sold: only with "Re-enter on exit bar" and same-bar exits allowed
                    let x=&lanes[m].c.exec;if b.fill==Fill::Close&&(exited[m]&&!(x.reenter_on_exit_bar&&x.same_bar)||sold_at_open[m]&&!x.same_bar){continue;}
                    // AFL DEAD STOCK BACKTEST NO (execution.hold_delisted): Buy AND BarIndex() != 0, no buy on a stock's first bar
                    if k==0&&lanes[m].c.exec.hold_delisted {continue;}
                    if b.log&&!lanes[m].m.can_enter(k){outside.push(a.names[m].as_str());}
                    if let Some(c)=candidate(&lanes[m],m,i,k,signal_equity,b)?{entries.push(c);}
                }
                rank(&mut entries,lanes,b.regular);
                if b.log&&!outside.is_empty(){let line=format!("Buy ignored, not in the list that day (Aux): {}",outside.join(", "));a.head.push(line);}
            } else {
                // Preserve ranks in the full eligible universe, including held/non-edge names.
                for mut c in ranked {let m=c.lane;let k=c.signal_k;
                    let flat=a.held[m].is_none()||(b.fill==Fill::NextOpen&&a.pending[m].as_ref().is_some_and(|p|!p.at_close));
                    if !flat||(b.fill==Fill::Close&&exited[m])||!fires(&lanes[m],k){continue;}
                    let (qty,requested)=quantity(b,&lanes[m],k,signal_equity)?;c.qty=qty;c.requested=requested;c.equity=signal_equity;entries.push(c);
                }
            }
            for c in &entries {signalled[c.lane]=true;}
            // AmiBroker: "Entry signals(score):" in rank order; without a rank score its PositionScore is 1
            if b.log&&!entries.is_empty(){let line=format!("Entry signals(score): {}",entries.iter().map(|c|format!("{}=Buy({})",a.names[c.lane],if lanes[c.lane].score.is_some(){format!("{:.4}",c.score)}else{"1".into()})).collect::<Vec<_>>().join(", "));a.head.insert(0,line);}
            match b.fill {
                Fill::NextOpen=>queued=entries,
                Fill::Close=>for c in entries {pulse(deadline,stop)?;let m=c.lane;let k=c.signal_k;
                    if ends(m,i){out.skipped.data_end+=1;out.events.push(format!("{}: close entry skipped on coverage-ending {}",lanes[m].m.ticker,dates[i]));continue;}
                    a.open(&mut out,b,&lanes[m],&c,i,k,lanes[m].m.frames.d.close[k],"close")?;
                },
            }
        }
        for (m,ln) in lanes.iter().enumerate().filter(|(_,ln)|ln.c.has_setups()) {let Some(k)=ln.m.at[i] else {continue;};
            for kk in next_k[m]..k {ln.c.step_setups(kk,|_|false,flat_start[m]);} // member bars with no portfolio date
            ln.c.step_setups(k,|_|signalled[m]||exited[m]||sold_at_open[m],flat_start[m]);next_k[m]=k+1;
        }
        let (invested,equity,reserve)=a.value(b,&order)?;
        if equity<=0. {return Err(invalid("calculation_unavailable: nonpositive portfolio equity; no result is published"));}
        if a.cash<0.||a.count>b.max_open||invested>equity+1e-8*equity.abs().max(1.){return Err(invalid("portfolio cash/slot accounting identity failed; no result is published"));}
        if b.log&&(!a.head.is_empty()||!a.body.is_empty()) {
            let mut lines=std::mem::take(&mut a.head);lines.append(&mut a.body);
            let held:Vec<_>=order.iter().filter_map(|&m|a.held[m].as_ref().filter(|h|!h.ghost).map(|h|format!("{} (+{})",a.names[m],h.qty))).collect();
            lines.push(format!("{} Open Positions: {}, Market Value: {invested:.2}, Equity: {equity:.2}, Cash: {:.2}",held.len(),held.join(", "),a.cash));
            log_lines+=lines.len();
            if log_lines<=MAX_LOG_LINES {out.log.push((i,lines));} else if out.log.last().is_none_or(|l|l.0!=usize::MAX) {out.log.push((usize::MAX,vec![format!("Log stopped after {MAX_LOG_LINES} lines; use a shorter window for the rest")]));}
        }
        out.cash.push(a.cash);out.invested.push(invested);out.equity.push(equity);out.gross_equity.push(finite(equity+a.paid+reserve,"same-fills gross equity")?);out.positions.push(a.count);
        out.costs_total=finite(a.paid+reserve,"total marked costs")?;
    }
    pulse(deadline,stop)?;
    for &m in &order {if let Some(h)=a.held[m].take().filter(|h|!h.ghost){out.trades.push(finish(b,m,h,to,a.marks[m],to,"open".into(),None));}}
    out.trades.sort_by(|a,b|a.entry_i.cmp(&b.entry_i).then(lanes[a.lane].m.ticker.cmp(&lanes[b.lane].m.ticker)).then(a.exit_i.cmp(&b.exit_i)));
    Ok(out)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::{run, Book, Lane, Ledger};
    use crate::lab::{rules::{Dist, Fill, Limits, Mode, MoneyCosts, Op, Sizing, TaxSide},series::{Compiled,Frames,RCond,Val},testdata::from_ohlc,universe::{Member,calendar_map}};
    use std::{sync::atomic::AtomicBool,time::{Duration,Instant}};
    pub(crate) fn dates(n:usize)->Vec<String> {(0..n).map(|i|crate::lab::resample::civil(crate::lab::resample::day_number("2024-01-01")+i as i64)).collect()}
    pub(crate) fn member(t:&str,base:f64,n:usize,gaps:&[usize])->Member {
        let all=dates(n);let keep:Vec<_>=(0..n).filter(|i|!gaps.contains(i)).collect();
        let mut d=from_ohlc(&keep.iter().map(|&i|{let o=base+i as f64;(o,o+1.,o-1.,o+0.5)}).collect::<Vec<_>>());
        d.date=keep.iter().map(|&i|all[i].clone()).collect();let at=calendar_map(&all,&d.date);
        Member {ticker:t.into(),kind:"individual_stock",frames:Frames::new(d),at,eligible:None}
    }
    pub(crate) fn lane<'a>(m:&'a Member,on:&[usize],off:&[usize],score:Option<Vec<f64>>)->Lane<'a> {
        let sig=|r:&[usize]| {let mut v=vec![0.;m.frames.d.len()];for &i in r {if let Some(k)=m.at[i] {v[k]=1.;}} v};
        let rule=|v:Vec<f64>|RCond {lhs:Val::Arr(v),op:Op::Gt,rhs:Val::Const(0.5),label:"rule".into()};
        Lane {m,c:Compiled::new(vec![rule(sig(on))],if off.is_empty(){vec![]}else{vec![rule(sig(off))]}),score}
    }
    pub(crate) fn book(max_open:usize,size:Sizing)->Book {
        Book {capital:10_000.,mode:Mode::Signals,max_open,worst_rank_held:max_open,rebalance:None,lowest:false,fill:Fill::NextOpen,exit_fill:Fill::NextOpen,size,costs:MoneyCosts::default(),prev_bar_equity:false,regular:false,log:true,ami_precision:false,limits:Limits::none()}
    }
    pub(crate) fn go(lanes:&[Lane],b:&Book,n:usize)->Ledger {let l=run(lanes,b,&dates(n),0,n-1,Instant::now()+Duration::from_secs(30),None).unwrap();invariants(&l,b);l}
    pub(crate) fn invariants(l:&Ledger,b:&Book) {
        for i in 0..l.equity.len() {let tol=1e-8*l.equity[i].abs().max(1.);assert!((l.equity[i]-l.cash[i]-l.invested[i]).abs()<tol);assert!(l.cash[i]>=-tol);assert!(l.positions[i]<=b.max_open);assert!(l.gross_equity[i]>=l.equity[i]-tol);}
        for t in &l.trades {assert!(t.qty>=1.&&t.qty.fract()==0.);assert!(t.entry_px.is_finite()&&t.exit_px.is_finite());}
    }
    fn close_book(max:usize,size:Sizing)->Book {Book {fill:Fill::Close,exit_fill:Fill::Close,..book(max,size)}}
    fn rotation(max:usize,worst:usize,period:Option<usize>)->Book {Book {mode:Mode::Rotation,worst_rank_held:worst,rebalance:period,..book(max,Sizing::PctEquity(100./max as f64))}}
    fn constant(t:&str,price:f64,n:usize)->Member {let mut m=member(t,price,n,&[]);m.frames.d=from_ohlc(&vec![(price,price+1.,price-1.,price);n]);m.frames.d.date=dates(n);m.frames=Frames::new(m.frames.d);m}

    #[test] fn detailed_log_lists_signals_fills_skips_and_open_positions_like_amibroker() {
        let (a,b)=(member("A",100.,10,&[]),member("B",50.,10,&[]));
        let l=go(&[lane(&a,&[2],&[5],None),lane(&b,&[2],&[],None)],&close_book(1,Sizing::PctEquity(50.)),10);
        let day=|i:usize|l.log.iter().find(|d|d.0==i).map(|d|d.1.clone()).unwrap_or_default();
        assert_eq!(day(2),["Entry signals(score): A=Buy(1), B=Buy(1)","Enter Long, A, Price: 102.50, Shares: 48, Commission: 0.00, Rank: 1, Equity 10000.00, Margin Loan: 0, Fx rate: 1",
            "Skipped B: no free position (1 of 1 open), rank 2","1 Open Positions: A (+48), Market Value: 4920.00, Equity: 10000.00, Cash: 5080.00"]);
        assert_eq!(day(5)[..2],["Exit signal: A=Sell (rule)".to_string(),"Exit Long, A, Price: 105.50, (Avg. exit pr. 105.50), Shares: 48, Commission: 0.00, (Total comm.: 0.00), Long trade profit 144.00 (2.93 %), Entry rank:1, Equity: 10144.00, Fx rate: 1, Reason: rule".to_string()]);
        assert!(day(3).is_empty(),"a bar with no activity is not logged");
        let mut quiet=close_book(1,Sizing::PctEquity(50.));quiet.log=false;
        assert!(go(&[lane(&a,&[2],&[5],None)],&quiet,10).log.is_empty());
    }
    #[test] fn amibroker_precision_sizes_and_books_in_float32() {
        // 10 % of 10,02,339.19 / 9.44 is 10,617.99989 in double (10,617 shares) and 10,618.000977 in float32 (AmiBroker buys 10,618)
        let a=constant("A",9.44,6);
        let run=|ami:bool|{let bk=Book {capital:1_002_339.19,ami_precision:ami,..close_book(1,Sizing::PctEquity(10.))};go(&[lane(&a,&[2],&[4],None)],&bk,6)};
        let (dbl,ami)=(run(false),run(true));
        assert_eq!((dbl.trades[0].qty,ami.trades[0].qty),(10_617.,10_618.));
        // cash moves by the float32 order value under AmiBroker precision, by the exact product otherwise
        assert_eq!(ami.cash[2],1_002_339.19-((10_618f32*9.44f32) as f64));
        assert_eq!(dbl.cash[2],1_002_339.19-10_617.*9.44);
        assert_eq!(ami.invested[2],10_618.*9.44,"without brokerage, the existing marked market value is unchanged");
        assert_eq!(ami.cash[4],ami.cash[2]+((10_618f32*9.44f32) as f64),"the sale credits the same float32 value");
    }
    #[test] fn no_buy_after_one_the_cash_cannot_cover_on_the_same_bar() {
        // name order A, B, C on bar 2: A takes 90 % of 10,000; B (5,000 a share) cannot get one share; C (50) could, but
        // AmiBroker opens nothing more on that bar
        let (a,b,c)=(constant("A",100.,6),constant("B",5000.,6),constant("C",50.,6));
        let l=go(&[lane(&a,&[2],&[],None),lane(&b,&[2],&[],None),lane(&c,&[2],&[],None)],&close_book(3,Sizing::PctEquity(90.)),6);
        assert_eq!(l.trades.iter().map(|t|t.lane).collect::<Vec<_>>(),[0]);
        assert_eq!(l.skipped.no_cash,2);
        let day2=&l.log.iter().find(|d|d.0==2).unwrap().1;
        assert!(day2.iter().any(|x|x.starts_with("Skipped C: not enough cash: no buy after an unaffordable one")),"{day2:?}");
    }
    #[test] fn backtest_regular_carries_a_signal_trade_still_open_when_the_range_starts() {
        // A signals on bar 1, before the range (bars 3..9), and its own exit is bar 6; its signal on 4 falls inside that trade
        let a=member("A",100.,10,&[]);
        let lanes=[lane(&a,&[1,4,8],&[6,9],None)];
        let trades=|regular:bool|{let bk=Book {regular,..close_book(1,Sizing::PctEquity(50.))};
            run(&lanes,&bk,&dates(10),3,9,Instant::now()+Duration::from_secs(30),None).unwrap().trades.iter().map(|t|(t.entry_i,t.exit_i)).collect::<Vec<_>>()};
        assert_eq!(trades(false),[(4,6),(8,9)]); // regular raw: the run starts flat
        assert_eq!(trades(true),[(8,9)]); // AmiBroker: the AFL is still in the bar-1 trade on bar 4
    }
    #[test] fn backtest_regular_blocks_a_skipped_buy_until_its_own_exit_and_sorts_ties_by_amibroker_names() {
        // one slot. A buys on 2 and sells on 4; B's buy on 2 is skipped, its own exit is 6, it signals again on 5 and 8
        let (a,b)=(member("A",100.,12,&[]),member("B",50.,12,&[]));
        let entries=|regular:bool|{let bk=Book {regular,..close_book(1,Sizing::PctEquity(50.))};
            let l=go(&[lane(&a,&[2],&[4],None),lane(&b,&[2,5,8],&[6,10],None)],&bk,12);
            (l.trades.iter().map(|t|(t.lane,t.entry_i,t.exit_i)).collect::<Vec<_>>(),l.log)};
        // regular raw (off): B takes its buy on 5 once A has sold
        assert_eq!(entries(false).0,[(0,2,4),(1,5,6),(1,8,10)]);
        // regular: B stays blocked by the skipped buy until bar 6, so its buy on 5 is ignored and 8 is taken
        let (trades,log)=entries(true);assert_eq!(trades,[(0,2,4),(1,8,10)]);
        let day=|i:usize|log.iter().find(|d|d.0==i).map(|d|d.1.clone()).unwrap_or_default();
        assert_eq!(day(2)[2..],["Skipped B: no free position (1 of 1 open), rank 2".to_string(),"B blocked until its own exit (backtestRegular)".into(),"1 Open Positions: A (+48), Market Value: 4920.00, Equity: 10000.00, Cash: 5080.00".into()]);
        assert!(day(5).is_empty()&&day(6).is_empty(),"the blocked buy and its would-be exit are not trades: {:?} {:?}",day(5),day(6));
        // ties: AmiBroker's "HDFC 12072023" sorts before HDFCBANK; the converted HDFC_12072023 sorts after it unless regular
        let (h,k)=(member("HDFC_12072023",100.,6,&[]),member("HDFCBANK",100.,6,&[]));
        let first=|regular:bool|{let l=go(&[lane(&k,&[2],&[],None),lane(&h,&[2],&[],None)],&Book {regular,..close_book(1,Sizing::PctEquity(50.))},6);l.trades[0].lane};
        assert_eq!((first(false),first(true)),(0,1));
    }
    /// A setup/trigger entry in a portfolio, as the Below %B AFL's fresh flag: setup on bars 1, 5 (the exit bar) and 8,
    /// trigger on 2, 6, 9 and 10, exit signals on 5 and 12, Aux blocks bar 9.
    fn fresh_lane(m:&Member,when_flat:bool)->Lane<'_> {
        let at=|bars:&[usize]|{let mut v=vec![0.;m.frames.d.len()];for &i in bars {v[m.at[i].unwrap()]=1.;}v};
        let setup=crate::lab::series::SetupVal::new(at(&[1,5,8]),at(&[2,6,9,10]),None,when_flat);
        let entry=RCond {lhs:Val::Setup(Box::new(setup)),op:Op::Gt,rhs:Val::Const(0.5),label:"fresh".into()};
        let exit=RCond {lhs:Val::Arr(at(&[5,12])),op:Op::Gt,rhs:Val::Const(0.5),label:"exit".into()};
        Lane {m,c:Compiled::new(vec![entry],vec![exit]),score:None}
    }
    #[test] fn when_flat_setup_arms_only_on_flat_bars_and_survives_a_blocked_buy() {
        let mut a=member("A",100.,14,&[]);a.eligible=Some((0..14).map(|k|k!=9).collect());
        let entries=|when_flat:bool,regular:bool|go(&[fresh_lane(&a,when_flat)],&Book {regular,..close_book(1,Sizing::PctEquity(50.))},14).trades.iter().map(|t|t.entry_i).collect::<Vec<_>>();
        for regular in [false,true] {
            // AFL: bar 5 began held, so its setup does not arm and 6 does not buy; 8 arms (flat), the Aux-blocked 9 keeps it, 10 buys
            assert_eq!(entries(true,regular),[2,10],"regular {regular}");
            // the plain setup arms on the exit bar too and buys again on 6, then holds until 12
            assert_eq!(entries(false,regular),[2,6],"regular {regular}");
        }
    }
    #[test] fn when_flat_setup_replays_the_bars_before_the_range() {
        // the range starts on 2: bar 1's setup (before the range) is replayed, so 2 buys; without it 2 would not, 5 would arm
        // (flat) and 6 would buy instead
        let a=member("A",100.,14,&[]);
        let l=run(&[fresh_lane(&a,true)],&Book {regular:true,..close_book(1,Sizing::PctEquity(50.))},&dates(14),2,13,Instant::now()+Duration::from_secs(30),None).unwrap();
        assert_eq!(l.trades.iter().map(|t|t.entry_i).collect::<Vec<_>>(),[2,9]);
    }
    #[test] fn previous_bar_equity_sizes_a_close_fill_on_the_prior_close() {
        let (a,b)=(member("A",100.,10,&[]),member("B",50.,10,&[]));
        let qty=|prev:bool|{let mut bk=close_book(2,Sizing::PctEquity(100.));bk.prev_bar_equity=prev;
            let l=go(&[lane(&a,&[1],&[3],None),lane(&b,&[3],&[],None)],&bk,10);l.trades.iter().find(|t|t.lane==1).unwrap().qty};
        // A: 98 shares at 101.5, cash 53. Bar 3 equity 53 + 98 × 103.5 = 10196 → B 190 at 53.5; bar 2's 10098 → 188
        assert_eq!((qty(false),qty(true)),(190.,188.));
    }
    #[test] fn dead_stock_sells_a_member_delisted_on_the_final_bar_but_not_one_whose_data_simply_ends() {
        // A's data ends on bar 9; B goes on to 11, so A is delisted on 9 when the run stops there
        let a={let mut m=member("A",100.,10,&[]);m.at.extend([None;2]);m};let b=member("B",50.,12,&[]);
        let end=|dead:bool|{let mut ln=lane(&a,&[2],&[],None);ln.c.exec.dead_stock=dead;
            run(&[ln,lane(&b,&[],&[],None)],&close_book(1,Sizing::Full),&dates(12),0,9,Instant::now()+Duration::from_secs(30),None).unwrap().trades};
        assert!(end(false)[0].open);
        let t=&end(true)[0];assert_eq!((t.open,t.exit_i,t.exit_px,t.reason.as_str()),(false,9,109.5,"execution.dead_stock: last bar"));
        // every member's data ends on bar 9 (the database's last day): AmiBroker keeps the position open
        let m=member("A",100.,10,&[]);let mut ln=lane(&m,&[2],&[],None);ln.c.exec.dead_stock=true;
        let t=&go(&[ln],&close_book(1,Sizing::Full),10).trades[0];assert_eq!((t.open,t.exit_i,t.reason.as_str()),(true,9,"open"));
    }
    #[test] fn a_rule_exit_on_a_lower_circuit_close_waits_for_the_next_unlocked_close() {
        let mut m=member("A",100.,10,&[]);
        let mut rows:Vec<_>=(0..10).map(|i|{let o=100.+i as f64;(o,o+1.,o-1.,o+0.5)}).collect();rows[5]=(105.,105.5,104.,104.); // closes on its low, below the 4th's 104.5
        m.frames.d=from_ohlc(&rows);m.frames.d.date=dates(10);m.frames=Frames::new(m.frames.d);
        let exit=|defer:bool|{let mut ln=lane(&m,&[2],&[5],None);ln.c.exec.defer_exit_on_circuit=defer;go(&[ln],&close_book(1,Sizing::Full),10).trades[0].exit_i};
        assert_eq!((exit(false),exit(true)),(5,6));
    }
    #[test] fn dual_atr_and_dual_line_exit_a_member_exactly_as_the_single_instrument_run() {
        // an oscillating, rising member: the Dual ATR stops and the Dual Line levels are hit many times
        let n=80;let px:Vec<(f64,f64,f64,f64)>=(0..n).map(|i|{let c=100.+10.*(i as f64*0.45).sin()+0.3*i as f64;(c-0.5,c+1.5,c-1.5,c)}).collect();
        let mut m=member("A",100.,n,&[]);let mut d=from_ohlc(&px);d.date=dates(n);m.frames=Frames::new(d);
        for exit in [r#"{"any":[],"dual_atr":{"initial":{"period":3,"mult":1},"favour":{"period":3,"mult":2}}}"#,r#"{"any":[],"dual_line":{"initial":{"value":98},"favour":{"value":108}}}"#] {
            let spec=crate::lab::rules::parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{{"lhs":{{"s":"close"}},"op":">","rhs":{{"value":0}}}}]}},"exit":{exit}}}"#)).unwrap();
            let c=crate::lab::series::compile(&spec,&m.frames,&mut crate::lab::series::Cache::new()).unwrap();
            let single:Vec<_>=crate::lab::simulate::simulate(&c,&m.frames.d,0,n-1).into_iter().filter(|t|!t.open).map(|t|(t.legs[0].i,t.exit_i,t.reason)).collect();
            let l=go(&[Lane {m:&m,c,score:None}],&book(1,Sizing::PctEquity(100.)),n);
            let port:Vec<_>=l.trades.iter().filter(|t|!t.open).map(|t|(t.entry_i,t.exit_i,t.reason.clone())).collect();
            assert!(single.len()>=3&&single.iter().all(|t|t.2.starts_with("exit.dual")),"{exit}: {single:?}");
            assert_eq!(port,single,"{exit}");
        }
    }
    #[test] fn advance_stop_and_trade_settings_exit_a_member_exactly_as_the_single_instrument_run() {
        // gapping, oscillating member; always-on entry so every exit is followed by a re-entry decision
        let n=140;let cl=|i:usize|100.+8.*(i as f64*0.5).sin()+0.2*i as f64;
        let px:Vec<(f64,f64,f64,f64)>=(0..n).map(|i|{let (o,c)=(if i==0 {cl(0)} else {cl(i-1)+0.8*(i as f64*1.3).sin()},cl(i));(o,o.max(c)+1.2,o.min(c)-1.2,c)}).collect();
        let mut m=member("A",100.,n,&[]);let mut d=from_ohlc(&px);d.date=dates(n);m.frames=Frames::new(d);
        let fills=[r#""fill":"close","exit_fill":"close""#,r#""fill":"next_open","exit_fill":"next_open""#,
            r#""prices":{"buy":"close","sell":"open"},"delays":{"buy":0,"sell":1}"#,r#""prices":{"buy":"open","sell":"close"},"delays":{"buy":1,"sell":0}"#];
        let options=["",r#","exit_at_stop":{"stop_loss":0,"target":0,"trailing":0,"bars":0}"#,r#","exit_at_stop":{"stop_loss":2,"target":2,"trailing":2,"bars":2}"#,
            r#","activate_stops_immediately":false"#,r#","nbar_has_priority":true"#,r#","allow_same_bar_exit":false"#,r#","reentry":{"stop_loss":3,"target":2,"trailing":1,"bars":2}"#,
            r#","reenter_on_exit_bar":true"#,r#","bars_held_from":"signal""#,
            r#","exit_at_stop":{"stop_loss":2,"target":0,"trailing":1,"bars":2},"activate_stops_immediately":false,"nbar_has_priority":true,"reentry":{"stop_loss":2,"bars":1}"#];
        let mut checked=0;
        for fill in fills {let mut seen=std::collections::BTreeSet::new();for opt in options {
            let spec=crate::lab::rules::parse_spec(&format!(r#"{{"v":1,"entry":{{"all":[{{"lhs":{{"s":"close"}},"op":">","rhs":{{"value":0}}}}]}},"exit":{{"stop_loss":{{"pct":3}},"target":{{"pct":6}},"trailing":{{"pct":4}},"any":[{{"lhs":{{"s":"bars_held"}},"op":">=","rhs":{{"value":7}}}}]}},"execution":{{{fill}{opt}}}}}"#)).unwrap();
            let c=crate::lab::series::compile(&spec,&m.frames,&mut crate::lab::series::Cache::new()).unwrap();
            let single:Vec<_>=crate::lab::simulate::simulate(&c,&m.frames.d,0,n-1).into_iter().filter(|t|!t.open).map(|t|(t.legs[0].i,t.exit_i,format!("{:.4}",t.exit_px),t.reason)).collect();
            let x=&spec.exec;let b=Book {fill:x.market.map_or(x.fill,|m|Fill::of(m[0])),exit_fill:x.market.map_or(x.exit_fill,|m|Fill::of(m[1])),..book(1,Sizing::Units(1.))};
            let l=go(&[Lane {m:&m,c,score:None}],&b,n);
            let port:Vec<_>=l.trades.iter().filter(|t|!t.open).map(|t|(t.entry_i,t.exit_i,format!("{:.4}",t.exit_px),t.reason.clone())).collect();
            assert!(single.len()>=8,"{fill}{opt}: {single:?}");
            assert_eq!(port,single,"{fill}{opt}");checked+=1;seen.insert(format!("{port:?}"));
        }
        // the settings change the trades (the comparison is not of ten identical runs)
        assert!(seen.len()>=6,"{fill}: {} distinct trade lists",seen.len());}
        assert_eq!(checked,40);
    }
    #[test] fn one_member_uses_identifiable_fills_and_signal_close_quantity() {
        let m=member("A",100.,10,&[]);let lanes=[lane(&m,&[2],&[5],None)];let l=go(&lanes,&book(1,Sizing::PctEquity(50.)),10);let t=&l.trades[0];
        assert_eq!((t.signal_i,t.entry_i,t.entry_px,t.exit_signal_i,t.exit_i,t.exit_px,t.qty,t.open),(2,3,103.,5,6,106.,48.,false));assert_eq!(l.equity[9],10_144.);
    }
    #[test] fn slots_and_cash_are_shared_and_open_exits_free_them_before_entries() {
        let (a,b,c)=(member("A",100.,12,&[]),member("B",200.,12,&[]),member("C",300.,12,&[]));
        let lanes=[lane(&a,&[2],&[5],None),lane(&b,&[2],&[],None),lane(&c,&[4,5],&[],None)];let l=go(&lanes,&book(2,Sizing::PctEquity(50.)),12);
        assert_eq!(l.trades.iter().map(|t|(t.lane,t.entry_i)).collect::<Vec<_>>(),[(0,3),(1,3),(2,6)]);assert_eq!(l.skipped.no_slot,1);
    }
    #[test] fn close_fills_do_not_reenter_the_close_that_exited() {
        let m=member("A",100.,10,&[]);let l=go(&[lane(&m,&[2,4],&[4],None)],&close_book(1,Sizing::Full),10);
        assert_eq!(l.trades.iter().map(|t|(t.entry_i,t.entry_px,t.exit_i)).collect::<Vec<_>>(),[(2,102.5,4)]);
    }
    #[test] fn fixed_value_units_and_risk_quantities_are_not_the_ranking_measure() {
        let m=member("A",100.,10,&[]);
        for (size,qty) in [(Sizing::Value(2000.),19.),(Sizing::Units(5.),5.),(Sizing::RiskPct(1.),19.)] {
            let mut ln=lane(&m,&[2],&[],None);ln.c.exec.stop_loss=Some(Dist::Pct(5.));let l=go(&[ln],&book(1,size),10);assert_eq!(l.trades[0].qty,qty);
        }
    }
    #[test] fn costs_shrink_whole_shares_and_gross_uses_the_same_booked_quantities() {
        let (a,b)=(constant("A",100.,6),constant("B",100.,6));let lanes=[lane(&a,&[1],&[],None),lane(&b,&[1],&[],None)];
        let cfg=Book {capital:1000.,costs:MoneyCosts {per_order:20.,..MoneyCosts::default()},..book(2,Sizing::Units(5.))};let l=go(&lanes,&cfg,6);
        assert_eq!(l.trades.iter().map(|t|t.qty).collect::<Vec<_>>(),[5.,4.]);assert_eq!((l.cash[2],l.invested[2],l.equity[2],l.gross_equity[2]),(60.,860.,920.,1000.));assert_eq!(l.costs_total,80.);
        assert!(l.trades.iter().all(|t|t.open&&t.exit.is_none()&&t.exit_cost==20.));
    }
    #[test] fn previous_bar_equity_reserves_exit_brokerage_and_releases_it_at_sale() {
        let (a,b)=(constant("A",100.,6),constant("B",2.,6));
        let cfg=Book {capital:1000.,prev_bar_equity:true,costs:MoneyCosts {pct:1.,..MoneyCosts::default()},..close_book(2,Sizing::PctEquity(40.))};
        let l=go(&[lane(&a,&[1],&[3],None),lane(&b,&[2],&[],None)],&cfg,6);
        assert_eq!((l.cash[1],l.invested[1],l.equity[1],l.gross_equity[1]),(596.,396.,992.,1000.));
        let t=l.trades.iter().find(|t|t.lane==1).unwrap();assert_eq!(t.equity_at_signal,992.);
        assert_eq!(t.qty,198.);assert!(t.open&&t.exit.is_none());assert!((t.exit_cost-3.96).abs()<1e-9);
        // The actual sale of A charges brokerage once; B is still marked with its estimated brokerage.
        assert!((l.cash[3]-592.04).abs()<1e-9);
        assert!((l.equity[3]-984.08).abs()<1e-9);
        assert!((l.costs_total-15.92).abs()<1e-9);
    }
    #[test] fn position_limits_round_cap_shrink_or_skip_each_buy_like_amibroker() {
        // A and B both ask for 600 of a 100 stock on capital 1000 (next-open fill): A takes 6 shares, B can pay for 4 of its 6
        let (a,b)=(constant("A",100.,6),constant("B",100.,6));
        let run=|a:&Member,l:Limits|go(&[lane(a,&[1],&[],None),lane(&b,&[1],&[],None)],&Book {capital:1000.,limits:l,..book(2,Sizing::Value(600.))},6);
        let qty=|l:&Ledger|l.trades.iter().map(|t|t.qty).collect::<Vec<_>>();
        assert_eq!(qty(&run(&a,Limits::none())),[6.,4.],"no limits: the short buy shrinks to the cash, as before");
        assert_eq!(qty(&run(&a,Limits {prev_bar_equity:true,..Limits::default()})),[6.,4.],"shrink unset keeps the portfolio's shrinking");
        let off=run(&a,Limits {shrink:Some(false),..Limits::default()});assert_eq!((qty(&off),off.skipped.no_cash),(vec![6.],1),"shrinking off: skipped, not cut");
        assert_eq!(qty(&run(&a,Limits {round_lot:5.,..Limits::none()})),[5.,5.]);
        for (l,why) in [(Limits {min_value:500.,..Limits::none()},"Min. pos. value"),(Limits {min_shares:5.,..Limits::none()},"Min. shares")] {
            let r=run(&a,l);assert_eq!((qty(&r),r.skipped.limits),(vec![6.],1),"{why}");assert!(r.log.iter().flat_map(|d|&d.1).any(|x|x.contains(why)),"{why}");}
        assert_eq!(qty(&run(&a,Limits {max_value:Some(300.),..Limits::none()})),[3.,3.],"Max. pos. value caps with shrinking");
        let capped=run(&a,Limits {max_value:Some(300.),shrink:Some(false),..Limits::default()});assert_eq!((capped.trades.len(),capped.skipped.limits),(0,2),"and skips without it");
        // % of bar volume reads the signal bar (40) for a next-open fill, not the fill bar (1000): no look-ahead; 0 volume = no cap
        let mut v=a.frames.d.clone();v.volume=Some(vec![0.,40.,1000.,1000.,1000.,1000.]);let mut a2=constant("A",100.,6);a2.frames=Frames::new(v.clone());
        assert_eq!(qty(&run(&a2,Limits {max_volume_pct:Some(10.),..Limits::none()})),[4.,6.],"B has no volume: not capped");
        v.volume=Some(vec![0.;6]);a2.frames=Frames::new(v);assert_eq!(qty(&run(&a2,Limits {max_volume_pct:Some(10.),..Limits::none()})),[6.,4.]);
    }
    #[test] fn effective_trades_reconcile_declared_costs_without_changing_observed_fill_prices() {
        let a=constant("A",100.,6);let cfg=Book {costs:MoneyCosts {per_order:2.,slip_bps:10.,taxes:vec![("Declared".into(),0.1,TaxSide::Sell)],..MoneyCosts::default()},..book(1,Sizing::Units(10.))};
        let l=go(&[lane(&a,&[1],&[3],None)],&cfg,6);let t=&l.trades[0];assert_eq!((t.entry_px,t.exit_px),(100.,100.));assert!((t.pnl()+7.).abs()<1e-9);assert!((t.as_trade(true).ret(0.)-t.pnl()/t.equity_at_signal).abs()<1e-12);assert_eq!(t.as_trade(false).ret(0.),0.);assert_eq!(t.as_trade(true).signal_i,3);
    }
    #[test] fn score_ranks_then_ticker_ties_independent_of_price_and_input_order() {
        let (a,z)=(member("AAA",100.,10,&[]),member("ZZZ",10.,10,&[]));
        let l=go(&[lane(&z,&[2],&[],Some(vec![1.;10])),lane(&a,&[2],&[],Some(vec![1.;10]))],&book(1,Sizing::Value(2000.)),10);
        assert_eq!(l.trades[0].lane,1);assert_eq!((l.trades[0].qty,l.trades[0].rank),(19.,1));
        let l=go(&[lane(&a,&[2],&[],Some(vec![40.;10])),lane(&z,&[2],&[],Some(vec![20.;10]))],&Book {lowest:true,..book(1,Sizing::PctEquity(25.))},10);assert_eq!(l.trades[0].lane,1);assert_eq!(l.trades[0].qty,200.);
    }
    #[test] fn p1_lower_rsi_prefers_b_then_c_with_real_percentage_quantities() {
        let members:Vec<_>=["A","B","C","D"].iter().enumerate().map(|(i,t)|member(t,100.+i as f64*50.,10,&[])).collect();
        let lanes:Vec<_>=members.iter().zip([40.,20.,35.,60.]).map(|(m,score)|lane(m,&[2],&[],Some(vec![score;10]))).collect();
        let l=go(&lanes,&Book {lowest:true,..book(2,Sizing::PctEquity(25.))},10);
        assert_eq!(l.trades.iter().map(|t|lanes[t.lane].m.ticker.as_str()).collect::<Vec<_>>(),["B","C"]);
        assert_eq!(l.trades.iter().map(|t|(t.rank,t.qty)).collect::<Vec<_>>(),[(1,16.),(2,12.)]);assert_eq!(l.skipped.no_slot,2);
    }
    #[test] fn nan_and_infinite_scores_never_replace_finite_candidates() {
        let members:Vec<_>=["A","B","C","D"].iter().map(|t|constant(t,100.,6)).collect();
        for lowest in [false,true] {let lanes:Vec<_>=members.iter().zip([f64::NAN,f64::INFINITY,f64::NEG_INFINITY,0.]).map(|(m,s)|lane(m,&[1],&[],Some(vec![s;6]))).collect();let l=go(&lanes,&Book {lowest,..book(1,Sizing::Units(1.))},6);assert_eq!(l.trades.len(),1);assert_eq!(l.trades[0].lane,3);}
    }
    #[test] fn rotation_tries_lower_ranks_when_the_best_name_has_no_cash_or_no_bar() {
        for fill in [Fill::Close,Fill::NextOpen] {
            let (a,b)=(constant("A",2000.,6),constant("B",100.,6));let lanes=[lane(&a,&[1],&[],Some(vec![2.;6])),lane(&b,&[1],&[],Some(vec![1.;6]))];
            let l=go(&lanes,&Book {capital:1000.,fill,exit_fill:fill,..rotation(1,1,None)},6);assert_eq!(l.trades[0].lane,1);assert!(l.skipped.no_cash>=1);
        }
        let (a,b)=(member("A",100.,6,&[2]),member("B",100.,6,&[]));let lanes=[lane(&a,&[1],&[],Some(vec![2.;5])),lane(&b,&[1],&[],Some(vec![1.;6]))];let l=go(&lanes,&rotation(1,1,None),6);assert_eq!(l.trades[0].lane,1);assert_eq!(l.skipped.no_bar,1);
    }
    #[test] fn rotation_keeps_holdings_until_worst_rank_and_preserves_full_universe_rank() {
        let members:Vec<_>=["A","B","C","D"].iter().map(|t|member(t,100.,12,&[])).collect();let mut scores=vec![vec![4.;12],vec![3.;12],vec![2.;12],vec![1.;12]];
        for i in 5..12 {scores[0][i]=2.;scores[1][i]=1.;scores[2][i]=4.;scores[3][i]=3.;}for i in 8..12 {scores[0][i]=0.5;}
        let all:Vec<_>=(0..12).collect();let lanes:Vec<_>=members.iter().zip(scores).map(|(m,s)|lane(m,&all,&[],Some(s))).collect();let l=go(&lanes,&rotation(2,3,None),12);
        let held=|i| {let mut out:Vec<_>=l.trades.iter().filter(|t|t.entry_i<=i&&(t.open||t.exit_i>i)).map(|t|lanes[t.lane].m.ticker.as_str()).collect();out.sort();out};
        assert_eq!(held(1),["A","B"]);assert_eq!(held(6),["A","C"]);assert_eq!(held(9),["C","D"]);assert!(l.trades.iter().any(|t|t.reason.starts_with("rank exit (rank 4 > worst_rank_held 3)")));
    }
    #[test] fn rotation_edge_gates_new_entries_without_making_held_levels_ineligible() {
        let (a,b)=(constant("A",100.,8),constant("B",100.,8));let all:Vec<_>=(0..8).collect();let mut sa=vec![1.;8];for v in &mut sa[3..] {*v=3.;}
        let mut x=lane(&a,&all,&[],Some(sa));x.c.exec.edge=true;let mut y=lane(&b,&all,&[],Some(vec![2.;8]));y.c.exec.edge=true;
        let l=go(&[x,y],&rotation(1,1,None),8);assert_eq!(l.trades.len(),1);assert_eq!(l.trades[0].lane,1);assert_eq!((l.trades[0].entry_i,l.trades[0].exit_i),(1,4));assert!(l.trades[0].reason.starts_with("rank exit"));assert_eq!(l.positions[5],0,"a flat non-edge name still ranks but cannot replace the ranked-out holding");
    }
    #[test] fn monthly_rotation_waits_for_completed_reference_months() {
        let (a,b)=(member("A",100.,70,&[]),member("B",100.,70,&[]));let all:Vec<_>=(0..70).collect();let first:Vec<_>=(0..40).collect();
        let l=go(&[lane(&a,&first,&[],Some(vec![2.;70])),lane(&b,&all,&[],Some(vec![1.;70]))],&rotation(1,1,Some(2)),70);
        assert_eq!((l.trades[0].signal_i,l.trades[0].entry_i,l.trades[0].exit_signal_i,l.trades[0].exit_i),(30,31,59,60));assert_eq!(l.trades[1].lane,1);
    }
    #[test] fn daily_rotation_realizes_final_close_rank_exits_but_never_final_entries() {
        let (a,b)=(member("A",100.,6,&[]),member("B",100.,6,&[]));let all:Vec<_>=(0..6).collect();let mut score=vec![2.;6];score[5]=0.5;
        let l=go(&[lane(&a,&all,&[],Some(score)),lane(&b,&all,&[],Some(vec![1.;6]))],&Book {exit_fill:Fill::Close,..rotation(1,1,None)},6);
        assert_eq!(l.trades.len(),1);assert!(!l.trades[0].open);assert_eq!((l.trades[0].exit_i,l.trades[0].exit_px),(5,105.5));assert_eq!(l.positions[5],0);
    }
    #[test] fn unfinished_final_calendar_periods_do_not_rotate() {
        for (anchor,n,entry) in [(1,12,7),(2,40,31),(3,100,91),(4,380,366)] {
            let (a,b)=(member("A",100.,n,&[]),member("B",100.,n,&[]));let all:Vec<_>=(0..n).collect();let mut score=vec![2.;n];score[n-1]=0.5;
            let l=go(&[lane(&a,&all,&[],Some(score)),lane(&b,&all,&[],Some(vec![1.;n]))],&Book {exit_fill:Fill::Close,..rotation(1,1,Some(anchor))},n);
            assert_eq!(l.trades.len(),1);assert!(l.trades[0].open);assert_eq!(l.trades[0].entry_i,entry);
        }
    }
    #[test] fn rotation_min_bars_counts_member_sessions_without_freezing_other_lanes() {
        let (a,b,c)=(member("A",100.,10,&[2,3,5,6]),member("B",100.,10,&[]),member("C",100.,10,&[]));
        let all:Vec<_>=(1..10).collect();let until:Vec<_>=(0..4).collect();let mut a_lane=lane(&a,&[1],&[],Some(vec![3.,3.,0.,0.,0.,0.]));a_lane.c.exec.min_bars=2;
        let b_lane=lane(&b,&until,&[],Some(vec![2.;10]));let c_lane=lane(&c,&all,&[],Some(vec![1.;10]));
        let l=go(&[a_lane,b_lane,c_lane],&Book {fill:Fill::Close,exit_fill:Fill::Close,..rotation(2,2,None)},10);
        assert_eq!(l.trades.iter().find(|t|t.lane==0).unwrap().exit_i,7,"entry Jan2 ownbar1: min2 bars reached Jan8 ownbar3, not Jan5 ownbar2");assert_eq!(l.trades.iter().find(|t|t.lane==1).unwrap().exit_i,4);assert_eq!(l.trades.iter().find(|t|t.lane==2).unwrap().entry_i,4);
    }
    #[test] fn replacement_sizing_uses_equity_after_same_close_exit_taxes() {
        let (a,b)=(constant("A",100.,6),constant("B",100.,6));let lanes=[lane(&a,&[1],&[3],None),lane(&b,&[3],&[],None)];
        let cfg=Book {capital:1000.,costs:MoneyCosts {taxes:vec![("Declared".into(),10.,TaxSide::Sell)],..MoneyCosts::default()},..close_book(1,Sizing::PctEquity(100.))};let l=go(&lanes,&cfg,6);assert_eq!(l.trades[1].qty,9.);assert_eq!(l.trades[0].exit_cost,100.);
    }
    #[test] fn missing_member_days_keep_the_last_mark_cancel_entries_and_retain_exits() {
        let a=member("A",100.,10,&[5]);let l=go(&[lane(&a,&[2],&[4],None)],&book(1,Sizing::Units(10.)),10);
        assert_eq!((l.trades[0].exit_signal_i,l.trades[0].exit_i),(4,6));assert_eq!(l.invested[5],1045.);
        let l=go(&[lane(&a,&[4],&[],None)],&book(1,Sizing::Units(10.)),10);assert!(l.trades.is_empty());assert_eq!(l.skipped.no_bar,1);
    }
    #[test] fn price_exit_levels_anchor_raw_fills_and_targets_pay_no_exit_slippage() {
        let mut a=constant("A",100.,8);a.frames.d.low[4]=94.;let mut ln=lane(&a,&[1],&[],None);ln.c.exec.stop_loss=Some(Dist::Pct(5.));
        let b=Book {costs:MoneyCosts {slip_bps:50.,..MoneyCosts::default()},..book(1,Sizing::Units(10.))};let l=go(&[ln],&b,8);assert_eq!((l.trades[0].entry_px,l.trades[0].exit_px),(100.,95.));assert_eq!(l.trades[0].entry.slippage,5.);
        a.frames.d.low[4]=99.;a.frames.d.high[4]=106.;let mut ln=lane(&a,&[1],&[],None);ln.c.exec.target=Some(Dist::Pct(5.));let l=go(&[ln],&b,8);assert_eq!(l.trades[0].exit_px,105.);assert_eq!(l.trades[0].exit.as_ref().unwrap().slippage,0.);
    }
    #[test] fn price_exit_uses_completed_highs_and_never_checks_a_close_entry_preentry_range() {
        let mut a=constant("A",100.,8);a.frames.d.high[2]=150.;a.frames.d.low[3]=99.;let mut ln=lane(&a,&[2],&[],None);ln.c.exec.trailing=Some(Dist::Pct(2.));
        let l=go(&[ln],&close_book(1,Sizing::Units(1.)),8);assert!(l.trades[0].open,"entryclose must not inherit that day's high beforeentry");
        a.frames.d.high[3]=106.;a.frames.d.low[3]=99.;let mut ln=lane(&a,&[2],&[],None);ln.c.exec.trailing=Some(Dist::Pct(2.));ln.c.exec.trail_activate=Some(Dist::Pct(3.));let l=go(&[ln],&close_book(1,Sizing::Units(1.)),8);assert!(l.trades[0].exit_i>=4);
    }
    #[test] fn data_end_closes_positions_and_never_opens_a_terminal_close_entry() {
        let gone={let mut m=member("GONE",100.,6,&[]);m.at.extend([None;6]);m};let next=member("NEXT",100.,12,&[]);
        let l=go(&[lane(&gone,&[1],&[],None),lane(&next,&[7],&[],None)],&book(1,Sizing::Full),12);assert_eq!((l.trades[0].exit_i,l.trades[0].exit_px,l.trades[0].reason.as_str()),(5,105.5,"data_end"));assert_eq!(l.trades[1].entry_i,8);assert!(l.events.iter().any(|e|e.contains("GONE: data ends")));
        let l=go(&[lane(&gone,&[5],&[],None),lane(&next,&[5],&[],None)],&close_book(1,Sizing::Full),12);assert_eq!(l.trades.len(),1);assert_eq!(l.trades[0].lane,1);assert_eq!(l.skipped.data_end,1);
    }
    #[test] fn hold_delisted_keeps_a_dead_members_position_slot_and_cash_to_the_end_like_amibroker_dead_stock_off() {
        let gone={let mut m=member("GONE",100.,6,&[]);m.at.extend([None;6]);m};let next=member("NEXT",100.,12,&[]);
        let held=|on:usize|{let mut ln=lane(&gone,&[on],&[],None);ln.c.exec.hold_delisted=true;ln};
        // bought at bar 2's open, data ends bar 5: never sold, NEXT's bar-7 buy finds no free slot, marked at GONE's last close
        let l=go(&[held(1),lane(&next,&[7],&[],None)],&book(1,Sizing::Full),12);
        assert_eq!(l.trades.len(),1);let t=&l.trades[0];
        assert_eq!((t.lane,t.entry_i,t.open,t.exit_i,t.exit_px,t.reason.as_str()),(0,2,true,11,105.5,"open"));
        assert_eq!((l.skipped.no_slot,l.positions[11]),(1,1));assert!((l.invested[11]-t.qty*105.5).abs()<1e-9);
        assert!(l.events.iter().any(|e|e.contains("GONE: data ends")&&e.contains("held to the end")));
        // a buy on its last bar is allowed (AFL deadstocksellsig = 0) and stays open
        let l=go(&[held(5),lane(&next,&[5],&[],None)],&close_book(1,Sizing::Full),12);
        assert_eq!((l.trades.len(),l.trades[0].lane,l.trades[0].entry_i,l.trades[0].open,l.skipped.data_end),(1,0,5,true,0));
    }
    #[test] fn dead_stock_off_buys_nothing_on_a_members_first_bar_like_the_afl() {
        // LATE lists at bar 3; with hold_delisted (AFL DEAD STOCK NO) its bar-3 signal is not a buy, the bar-5 one is
        let late=member("LATE",100.,8,&[0,1,2]);
        let entries=|hold:bool|{let mut ln=lane(&late,&[3,5],&[],None);ln.c.exec.hold_delisted=hold;go(&[ln],&close_book(1,Sizing::Full),8).trades.iter().map(|t|t.entry_i).collect::<Vec<_>>()};
        assert_eq!((entries(false),entries(true)),(vec![3],vec![5]));
    }
    #[test] fn a_window_ending_on_a_member_holiday_is_not_a_data_end_liquidation() {
        let a=member("A",100.,10,&[5]);let lanes=[lane(&a,&[1],&[],None)];let cfg=book(1,Sizing::Units(1.));
        let l=run(&lanes,&cfg,&dates(10),0,5,Instant::now()+Duration::from_secs(30),None).unwrap();
        assert!(l.trades[0].open);assert_eq!(l.trades[0].exit_i,5);assert_eq!(l.trades[0].exit_px,104.5);assert!(l.events.is_empty());assert_eq!(l.positions[5],1);
    }
    #[test] fn queued_entries_never_open_on_actual_member_coverage_end() {
        let gone={let mut m=member("GONE",100.,6,&[]);m.at.extend([None;6]);m};let next=member("NEXT",100.,12,&[]);
        let l=go(&[lane(&gone,&[4],&[],None),lane(&next,&[4],&[],None)],&book(1,Sizing::Full),12);
        assert_eq!(l.trades.len(),1);assert_eq!((l.trades[0].lane,l.trades[0].entry_i),(1,5));assert_eq!(l.skipped.data_end,1);
    }
    #[test] fn entries_fill_on_the_final_bar_as_amibroker_except_on_a_delisted_members_last_bar() {
        // next open: bar 4's signal fills at bar 5's open, the last bar, and stays open there
        let a=member("A",100.,6,&[]);let l=go(&[lane(&a,&[4],&[],None)],&book(1,Sizing::Full),6);
        assert_eq!((l.trades.len(),l.trades[0].entry_i,l.trades[0].open,l.skipped.final_bar),(1,5,true,0));
        // close fill: a signal on the last bar buys at its close (AmiBroker's zero-profit open trade)
        let l=go(&[lane(&a,&[5],&[],None)],&close_book(1,Sizing::Full),6);
        assert_eq!((l.trades[0].entry_i,l.trades[0].exit_i,l.trades[0].entry_px,l.trades[0].exit_px,l.trades[0].open),(5,5,105.5,105.5,true));
        // A delisted on bar 5 (B goes on): no buy on its last bar, with either fill
        let gone={let mut m=member("A",100.,6,&[]);m.at.extend([None;2]);m};let b=member("B",50.,8,&[]);
        for (on,bk) in [(4,book(1,Sizing::Full)),(5,close_book(1,Sizing::Full))] {
            let l=run(&[lane(&gone,&[on],&[],None),lane(&b,&[],&[],None)],&bk,&dates(8),0,5,Instant::now()+Duration::from_secs(30),None).unwrap();
            assert!(l.trades.is_empty());assert_eq!(l.skipped.data_end,1);
        }
    }
    #[test] fn risk_quantity_and_stop_levels_use_signal_atr_not_fill_bar_atr() {
        let mut a=member("A",100.,8,&[]);a.frames.d.low[4]=90.;let mut ln=lane(&a,&[2],&[],None);
        ln.c.exec.stop_loss=Some(Dist::Atr {mult:1.,length:3});ln.c.atr.insert(3,vec![f64::NAN,f64::NAN,5.,50.,50.,50.,50.,50.]);
        let l=go(&[ln],&book(1,Sizing::RiskPct(1.)),8);assert_eq!((l.trades[0].qty,l.trades[0].entry_i,l.trades[0].exit_i,l.trades[0].exit_px),(20.,3,4,98.));
    }
    #[test] fn next_open_may_reenter_after_a_price_exit_but_close_fill_may_not() {
        let mut a=constant("A",100.,8);a.frames.d.low[4]=90.;
        for (fill,count) in [(Fill::NextOpen,2),(Fill::Close,1)] {let mut ln=lane(&a,&[1,4],&[],None);ln.c.exec.stop_loss=Some(Dist::Pct(5.));let l=go(&[ln],&Book {fill,..book(1,Sizing::Units(1.))},8);assert_eq!(l.trades.len(),count);}
    }
    #[test] fn edge_only_looks_at_the_members_previous_session() {
        let a=member("A",100.,10,&[3]);let mut ln=lane(&a,&[1,2,4,5,6,7,8],&[4],None);ln.c.exec.edge=true;
        let l=go(&[ln],&book(1,Sizing::Units(1.)),10);assert_eq!(l.trades.len(),1);
    }
    #[test] fn stopped_or_expired_requests_publish_no_partial_result() {
        let m=member("A",100.,10,&[]);let lanes=[lane(&m,&[2],&[],None)];let b=book(1,Sizing::Full);let stop=AtomicBool::new(true);
        for (deadline,cancel) in [(Instant::now()-Duration::from_secs(1),None),(Instant::now()+Duration::from_secs(10),Some(&stop))] {assert_eq!(run(&lanes,&b,&dates(10),0,9,deadline,cancel).err().unwrap().status(),"invalid");}
    }
    #[test] fn malformed_alignment_and_score_lengths_refuse_before_indexing() {
        let mut m=member("A",100.,10,&[]);m.at[2]=Some(99);assert!(run(&[lane(&m,&[1],&[],None)],&book(1,Sizing::Full),&dates(10),0,9,Instant::now()+Duration::from_secs(10),None).is_err());
        let m=member("A",100.,10,&[]);assert!(run(&[lane(&m,&[1],&[],Some(vec![1.;2]))],&book(1,Sizing::Full),&dates(10),0,9,Instant::now()+Duration::from_secs(10),None).is_err());
    }
    #[test] fn shuffled_universes_have_identical_named_trades_and_curves() {
        let (a,b)=(member("A",100.,10,&[]),member("B",200.,10,&[]));let cfg=book(2,Sizing::PctEquity(40.));
        let x=[lane(&a,&[2],&[5],None),lane(&b,&[2],&[6],None)];let y=[lane(&b,&[2],&[6],None),lane(&a,&[2],&[5],None)];let l=go(&x,&cfg,10);let r=go(&y,&cfg,10);
        let named=|l:&Ledger,lanes:&[Lane]|l.trades.iter().map(|t|(lanes[t.lane].m.ticker.clone(),t.entry_i,t.entry_px,t.qty,t.exit_i,t.exit_px)).collect::<Vec<_>>();assert_eq!(named(&l,&x),named(&r,&y));assert_eq!(l.equity,r.equity);assert_eq!(l.cash,r.cash);
    }
    #[test] fn future_prices_and_scores_never_change_already_closed_trades() {
        let n=50;let all:Vec<_>=(1..40).collect();let exits:Vec<_>=(4..45).step_by(5).collect();let a=member("A",100.,n,&[]);let b=member("B",120.,n,&[]);let cfg=book(1,Sizing::PctEquity(25.));
        let lanes=[lane(&a,&all,&exits,Some(vec![1.;n])),lane(&b,&all,&exits,Some(vec![0.;n]))];let base=go(&lanes,&cfg,n);assert!(base.trades.iter().filter(|t|!t.open).count()>=3,"nonvacuous");
        for cut in [10,20,30] {let mut a=member("A",100.,n,&[]);let mut b=member("B",120.,n,&[]);let mut sa=vec![1.;n];let mut sb=vec![0.;n];for i in cut+1..n {for m in [&mut a,&mut b] {m.frames.d.open[i]*=2.;m.frames.d.high[i]*=2.;m.frames.d.low[i]*=2.;m.frames.d.close[i]*=2.;}sa[i]=-1.;sb[i]=5.;}
            let changed=go(&[lane(&a,&all,&exits,Some(sa)),lane(&b,&all,&exits,Some(sb))],&cfg,n);let closed=|l:&Ledger|l.trades.iter().filter(|t|!t.open&&t.exit_i<=cut).map(|t|(t.lane,t.entry_i,t.entry_px,t.qty,t.exit_i,t.exit_px)).collect::<Vec<_>>();assert_eq!(closed(&base),closed(&changed));}
    }
    fn named_closed(l:&Ledger,lanes:&[Lane],cut:usize)->Vec<String> {
        l.trades.iter().filter(|t|!t.open&&t.exit_i<=cut).map(|t|format!("{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",lanes[t.lane].m.ticker,t.signal_i,t.entry_i,t.exit_signal_i,t.exit_i,t.entry_px.to_bits(),t.exit_px.to_bits(),t.qty.to_bits(),t.entry_cost.to_bits(),t.exit_cost.to_bits(),t.rank,t.score.to_bits(),t.equity_at_signal.to_bits(),t.reason)).collect()
    }
    fn causal_members(n:usize)->Vec<Member> {
        (0..5).map(|j| {
            let gaps:Vec<_>=(0..n).filter(|i|i%13==j+2).collect();
            let mut m=member(&format!("M{j}"),100.+j as f64*7.,n,&gaps);
            for k in 0..m.frames.d.len() {
                let d=&mut m.frames.d;let wave=((k*(j+3))%11) as f64-5.;d.close[k]+=wave;
                d.high[k]=d.high[k].max(d.close[k])+1.;d.low[k]=d.low[k].min(d.close[k])-1.;
            }
            m.frames=Frames::new(m.frames.d);m
        }).collect()
    }
    fn causal_lanes<'a>(members:&'a [Member],mode:Mode,n:usize)->Vec<Lane<'a>> {
        members.iter().map(|m| {
            let d=&m.frames.d;
            let on:Vec<_>=(0..n).filter(|&i|m.at[i].is_some_and(|k|d.close[k]>d.open[k])).collect();
            let off:Vec<_>=(0..n).filter(|i|i%5==0).collect();
            let mut ln=lane(m,&on,if mode==Mode::Signals {&off}else{&[]},Some(d.close.clone()));
            ln.c.exec.min_bars=2;ln
        }).collect()
    }
    #[test] fn every_mode_and_fill_keeps_the_full_ledger_prefix_when_future_member_prices_change() {
        let n=80;let members=causal_members(n);
        for (mode,fill) in [(Mode::Signals,Fill::NextOpen),(Mode::Signals,Fill::Close),(Mode::Rotation,Fill::NextOpen),(Mode::Rotation,Fill::Close)] {
            let cfg=Book {mode,fill,exit_fill:fill,worst_rank_held:3,costs:MoneyCosts {per_order:0.75,per_unit:0.01,pct:0.03,slip_bps:7.,taxes:vec![("Buy".into(),0.01,TaxSide::Buy),("Sell".into(),0.02,TaxSide::Sell)],..MoneyCosts::default()},..book(2,Sizing::PctEquity(40.))};
            let lanes=causal_lanes(&members,mode,n);let full=go(&lanes,&cfg,n);
            assert!(full.trades.iter().filter(|t|!t.open).count()>=4,"{mode:?}/{fill:?} fixture must actually close positions");
            for t in full.trades.iter().filter(|t|!t.open) {
                let at=&lanes[t.lane].m.at;
                assert!(at[t.exit_signal_i].unwrap()-at[t.entry_i].unwrap()>=2,"minimum hold uses member sessions, not reference holes");
            }
            for cut in [20,47,63] {
                let changed:Vec<_>=members.iter().enumerate().map(|(j,m)| {
                    let mut d=m.frames.d.clone();
                    for (r,at) in m.at.iter().enumerate().skip(cut+1) {if let Some(k)=at {
                        let scale=1.3+((r+j*3)%7) as f64*0.05;
                        let o=d.open[*k]*scale;let c=(d.close[*k]+((r*(j+2))%9) as f64-4.)*scale;
                        d.open[*k]=o;d.close[*k]=c;d.high[*k]=d.high[*k].mul_add(scale,3.).max(o).max(c)+1.;d.low[*k]=(d.low[*k]*scale-3.).min(o).min(c)-1.;
                    }}
                    Member {ticker:m.ticker.clone(),kind:m.kind,frames:Frames::new(d),at:m.at.clone(),eligible:m.eligible.clone()}
                }).collect();
                let changed_lanes=causal_lanes(&changed,mode,n);let part=go(&changed_lanes,&cfg,n);
                assert_eq!(&full.equity[..=cut],&part.equity[..=cut],"{mode:?}/{fill:?} net through{cut}");
                assert_eq!(&full.gross_equity[..=cut],&part.gross_equity[..=cut],"{mode:?}/{fill:?} gross through{cut}");
                assert_eq!(&full.cash[..=cut],&part.cash[..=cut],"{mode:?}/{fill:?} cash through{cut}");
                assert_eq!(&full.invested[..=cut],&part.invested[..=cut],"{mode:?}/{fill:?} marks through{cut}");
                assert_eq!(&full.positions[..=cut],&part.positions[..=cut],"{mode:?}/{fill:?} holdings through{cut}");
                assert!(!named_closed(&full,&lanes,cut).is_empty(),"nonvacuous closed-trade prefix");
                assert_eq!(named_closed(&full,&lanes,cut),named_closed(&part,&changed_lanes,cut),"{mode:?}/{fill:?} trades through{cut}");
            }
        }
    }
    #[test] fn all_modes_emit_the_same_named_trade_order_and_ledger_for_shuffled_universes() {
        let n=40;let members:Vec<_>=["B","A","C"].iter().enumerate().map(|(j,t)|member(t,100.,n,&[j*3+1])).collect();
        for (mode,fill) in [(Mode::Signals,Fill::NextOpen),(Mode::Signals,Fill::Close),(Mode::Rotation,Fill::NextOpen),(Mode::Rotation,Fill::Close)] {
            let cfg=Book {mode,fill,exit_fill:fill,costs:MoneyCosts {per_order:1.,pct:0.01,..MoneyCosts::default()},..book(2,Sizing::PctEquity(40.))};
            let make=|order:&[usize]|order.iter().map(|&j|lane(&members[j],&[2,9,15,23],if mode==Mode::Signals {&[6,12,19,28]}else{&[]},Some(vec![1.;members[j].frames.d.len()]))).collect::<Vec<_>>();
            let base_lanes=make(&[0,1,2]);let base=go(&base_lanes,&cfg,n);
            assert!(base.trades.iter().any(|t|!t.open));
            for order in [[2,1,0],[1,0,2],[1,2,0]] {
                let lanes=make(&order);let part=go(&lanes,&cfg,n);
                // Do not sort the projection: the emitted ordering itself is part of determinism.
                assert_eq!(named_closed(&base,&base_lanes,n-1),named_closed(&part,&lanes,n-1));
                let all=|l:&Ledger,ls:&[Lane]|l.trades.iter().map(|t|(ls[t.lane].m.ticker.clone(),t.entry_i,t.exit_i,t.qty.to_bits(),t.open)).collect::<Vec<_>>();
                assert_eq!(all(&base,&base_lanes),all(&part,&lanes));
                assert_eq!(base.equity,part.equity);assert_eq!(base.gross_equity,part.gross_equity);assert_eq!(base.cash,part.cash);assert_eq!(base.invested,part.invested);assert_eq!(base.positions,part.positions);assert_eq!(base.skipped,part.skipped);assert_eq!(base.events,part.events);assert_eq!(base.costs_total,part.costs_total);
            }
        }
    }
    #[test] fn queued_entry_existence_rank_and_signal_quantity_do_not_read_fill_bar_prices_when_cash_is_ample() {
        for missing in [false,true] {
            let n=10;let original=[member("A",100.,n,&[]),member("B",200.,n,if missing {&[3]}else{&[]})];
            let cfg=Book {capital:1_000_000.,..book(2,Sizing::PctEquity(1.))};
            let ls:Vec<_>=original.iter().map(|m|lane(m,&[2],&[6],Some(vec![1.;m.frames.d.len()]))).collect();let full=go(&ls,&cfg,n);
            let altered:Vec<_>=original.iter().map(|m| {let mut d=m.frames.d.clone();if let Some(k)=m.at[3] {d.open[k]*=8.;d.close[k]*=7.;d.high[k]*=9.;d.low[k]*=6.;}Member {ticker:m.ticker.clone(),kind:m.kind,frames:Frames::new(d),at:m.at.clone(),eligible:m.eligible.clone()}}).collect();
            let ls2:Vec<_>=altered.iter().map(|m|lane(m,&[2],&[6],Some(vec![1.;m.frames.d.len()]))).collect();let part=go(&ls2,&cfg,n);
            let entries=|l:&Ledger,ls:&[Lane]|l.trades.iter().map(|t|(ls[t.lane].m.ticker.clone(),t.signal_i,t.entry_i,t.qty,t.rank)).collect::<Vec<_>>();
            let mut expected=vec![("A".into(),2,3,97.,1)];if !missing {expected.push(("B".into(),2,3,49.,2));}
            assert_eq!(entries(&full,&ls),expected);assert_eq!(entries(&part,&ls2),expected);
            assert_eq!(full.skipped.no_bar,usize::from(missing));assert_eq!(part.skipped.no_bar,usize::from(missing));
            assert_eq!(&full.equity[..=2],&part.equity[..=2]);assert_eq!(&full.cash[..=2],&part.cash[..=2]);
            assert_ne!(full.trades[0].entry_px,part.trades[0].entry_px,"actual observed fill price is allowed to change");
        }
    }

    #[test] fn exhausted_equity_is_a_typed_refusal_before_statistics() {
        let m=constant("A",100.,8);
        let lanes=[lane(&m,&[1],&[3],None)];
        let cfg=Book {capital:200.,costs:MoneyCosts {per_order:100.,..MoneyCosts::default()},..book(1,Sizing::Units(1.))};
        let result=run(&lanes,&cfg,&dates(8),0,7,Instant::now()+Duration::from_secs(10),None);
        assert!(matches!(result,Err(ref error) if error.status()=="invalid"&&error.message().contains("nonpositive")), "zero equity cannot produce ratio statistics");
    }

}
