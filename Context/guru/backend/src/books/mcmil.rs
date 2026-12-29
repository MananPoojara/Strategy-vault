//! Lawrence G. McMillan, "Profit with Options" (Wiley 2002), Ch.4 System Trading, "Treasury Notes Opposite S&Ps" (pdf pp.140-143, Table 4.1 rules, Table 4.2 example);
//! catalogue book D055167, audit report authors/catalog-1214/audit-reads/reports/D055167.md. Book id `mcmil`. Lane K2 (catalogue 1214, 21 Dec 2026).
//! Independent reference authors/catalog-1214/K2w/mcmil_ref.py (no mismatch; it takes the same readings, so it checks the coding only); #175 share K2w/mcmil_bothlevels_share.txt; HELD. Daily rule on the Norgate E-mini S&P 500 continuous contract (&ES) and the big S&P (&SP) with the Norgate T-bond contract (&ZB)
//! joined by exact date as the second series (same join as rgc_im_sp_tbond); registered in futures.rs.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::{mcmop, rbtie::mk};

pub const REVIEWED: &[&str] = &["mcmil_tbond_sp", PCR];
pub const PCR: &str = "mcmil_pcr";

const PCR_NOTE: &str = "[3 unstated choices, UNVERIFIED] The book says to read any local maximum of the moving average as a buy signal and any local minimum as a sell signal (pdf p.119), with the 21-day average of the equity-only ratio (55-day for the longer view, p.115; Figure 3.8). Choices: (1) a turn counts once the average has not been passed for 10 days (p.129 speaks of waiting 'a full 10 days'), higher or lower than the 10 days before as well; (2) the order fills at the next open; (3) the position is held until the opposite signal, which reverses it. The book's computer forecast of an impending turn (pp.129-130) is not covered. Data: CBOE equity-only put/call ratio, 17 Oct 2003 to 4 Oct 2019 only. The book trades the index or its options; here the index itself, long or short. No performance figures are printed for the ratio.";
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Held, no results published (R4 #516, REV-1221d): the stop in force and the new trailing level fall inside the same daily bar on far more than 5 percent of the trades, and the order chosen moves the result by a factor that is not small (saved share and both orders: authors/catalog-1214/K2w/mcmil_bothlevels_share.txt, #175/#494); and six card-specific unstated choices are counted, over the four allowed (R4 #339, #400).] Declared readings, numbered one per item: (1) the stop in force at the open of a day is tested first (a gap through it fills at the open, otherwise at the stop) and the trailing stop is raised from that day's extreme only after that test: the book gives no intraday order and a daily bar cannot show it; (2) Norgate's daily open and close stand for the day-session open and close of Table 4.1; (3) the text says the 10-year T-note (TY) but Table 4.1 says the T-bond: the T-bond (&ZB) is used (the T-note &ZN is held and would be a second reading); (4) the six-day change needs a T-bond bar on both dates (exact-date join); (5) a position held when the OPPOSITE divergence appears is closed at that close and reversed at the next open (the book says only exit if in agreement, hold if still opposite); (6) after a same-day stop-out the position is re-entered at the next open if the two are still divergent (the book never says to re-enter). Book-printed results, Table 4.4 (3/20/96 to 1/26/98, two S&P contracts, printed drawdown): the big S&P (&SP_CCB, 1982-2020) is held and covers that window; a private reference run there lines up on most printed dates (stop days -2,500 against the printed -2,522, which includes 20 cents slippage) with some magnitudes apart, and the printed rows do not settle the order of the stop and the trail alone; no own totals are published while the card is held. The card is registered on &ES (Sep 1997 on) and on &SP.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "mcmil_tbond_sp", name: "McMillan T-Bonds Trending Opposite S&Ps: buy/sell S&P futures at the open when the six-day changes diverge, 5-point stop then 5-point trailing stop", group: "Profit with Options (Systems Examples)",
        session: 0, dir: "Long/Short", status: Status::NotTestable("held (R4 #516, REV-1221d): the order of the stop and the trailing level inside a daily bar decides the result on far more than 5 percent of the trades (#175/#494), and six unstated choices are counted, over the four allowed; no results are published"), needs_volume: false, needs_vix: false, needs_series: &[], book: "mcmil", rules: &[
            "E|\"compare the T-bond front month futures closing prices with the closing prices six trading days ago. Make the same comparison for S&P front month futures. ... T-bonds have risen over the six days, and S&Ps have fallen, then buy S&Ps at the day session open. ... T-bonds have fallen over the six days, and S&Ps have risen, then sell S&Ps at the day session open.\" (Table 4.1, p.129)",
            "X|\"Use a 5.00-point intraday stop loss initially\", measured from the market's opening price (the theoretical entry); \"If a 5.00-point profit accrues, then change the stop to be a 5.00-point trailing stop.\" (Table 4.1; p.128)",
            "X|\"At the end of the day, if not stopped out, exit the trade if T-bonds and S&P's are in 'agreement.' Hold the position if T-bonds are still trending opposite S&Ps.\" (Table 4.1; Table 4.2 p.130 worked example)"],
        notes: NOTE, claim: None },
    StrategyDef { id: PCR, name: "McMillan equity put-call ratio: buy when the 21-day average peaks, sell when it bottoms", group: "Profit with Options (Contrary Indicators)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["CBOE_EQ_PCR"], book: "mcmil",
        rules: &[
            "F|The 21-day moving average of the equity-only put-call ratio; 55-day for intermediate trends (pdf p.115, Figure 3.8).",
            "E|\"use any local maximum as a buy signal and a local minimum as a sell signal\" (pdf p.119).",
            "X|Held until the opposite signal (no other exit is printed)."],
        notes: PCR_NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if id == PCR { return Some((PCR, "McMillan equity put-call ratio", "turns of the 21-day average")); }
    (id == "mcmil_tbond_sp").then_some(("mcmil_tbond_sp", "McMillan T-Bonds opposite S&Ps", "six-day divergence with 5-point stops"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == PCR { return Some(vec![p("n", "Average days (21 usual, 55 printed for the longer view)", 21., 10., 100., 1.), p("wait", "Days not passed before the turn counts (10)", 10., 3., 20., 1.)]); }
    reviewed(id).then(|| vec![p("days", "Days back for the closing-price comparison (6)", 6., 1., 30., 1.), p("stop", "Initial stop from the opening price, index points (5.00)", 5., 0.25, 50., 0.25), p("trail", "Profit that starts the trailing stop and its distance, index points (5.00)", 5., 0.25, 50., 0.25)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    if id == PCR {
        let Some(ratio) = x.series("CBOE_EQ_PCR") else { return Some(vec![]) };
        let want = mcmop::turns_confirmed(&mcmop::average(ratio, g("n") as usize), g("wait") as usize);
        return Some(mcmop::walk(x, from, to, |t, _| (false, want[t])));
    }
    let (n, stop, trail) = (g("days").round().max(1.) as usize, g("stop"), g("trail"));
    let Some(zrows) = crate::futures::rows("&ZB") else { return Some(vec![]) }; // readiness::data2_issue refuses the card before this when &ZB is not loaded
    let zc = crate::second::align("&ZB", x.r, zrows).exact(crate::second::Field::C);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    // +1 = T-bonds up and S&P down, -1 = the reverse, 0 = in agreement or no signal
    let sig = |i: usize| -> i8 {
        if i < n { return 0; }
        let (b, s) = (zc[i] - zc[i - n], c[i] - c[i - n]);
        if b > 0. && s < 0. { 1 } else if b < 0. && s > 0. { -1 } else { 0 }
    };
    let (mut out, mut cur, mut pend) = (vec![], None::<(Trade, f64, f64)>, 0i8); // (trade, stop level, best price since entry)
    for i in from..=to {
        if pend != 0 {
            let d = pend as f64;
            cur = Some((mk(d, i, o[i], "open", i, o[i], "", false, i - 1), o[i] - d * stop, o[i]));
            pend = 0;
        }
        if let Some((mut t, st, best)) = cur.take() {
            let d = t.dir;
            let fresh = t.legs[0].i == i;
            let hit = if d > 0. { l[i] <= st } else { h[i] >= st };
            if hit {
                t.exit_i = i; t.signal_i = i;
                t.exit_px = if !fresh && ((d > 0. && o[i] <= st) || (d < 0. && o[i] >= st)) { o[i] } else { st };
                t.reason = "stop".into();
                out.push(t);
            } else {
                let best = if d > 0. { best.max(h[i]) } else { best.min(l[i]) };
                let st = if d * (best - t.legs[0].px) >= trail { st.max_by_dir(d, best - d * trail) } else { st };
                if i < to && sig(i) as f64 != d { t.exit_i = i; t.signal_i = i; t.exit_px = c[i]; t.reason = "close: in agreement".into(); out.push(t); }
                else { cur = Some((t, st, best)); }
            }
        }
        if cur.is_none() && i < to { pend = sig(i); }
    }
    if let Some((mut t, _, _)) = cur { t.exit_i = to; t.signal_i = to; t.exit_px = c[to]; t.reason = "open".into(); t.open = true; out.push(t); }
    Some(out)
}

trait MaxByDir { fn max_by_dir(self, d: f64, other: f64) -> f64; }
impl MaxByDir for f64 { fn max_by_dir(self, d: f64, other: f64) -> f64 { if d > 0. { self.max(other) } else { self.min(other) } } }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn bar(i: usize, o: f64, h: f64, l: f64, c: f64) -> Row { Row { ticker: "T".into(), date: format!("2000-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None } }
    fn go(sp: Vec<Row>, zb: Vec<Row>) -> Vec<Trade> {
        let zb: &'static [Row] = Box::leak(zb.into_boxed_slice());
        crate::futures::TEST_ROWS.with(|t| t.borrow_mut().insert("&ZB", zb));
        let x = Ctx::new(&sp, &sp, &[]);
        let mut p = Params::new(); p.insert("days".into(), 1.);
        run("mcmil_tbond_sp", &x, 0, sp.len() - 1, &p).unwrap()
    }
    #[test]
    fn a_ratio_peak_buys_ten_days_later_at_the_next_open_and_a_bottom_reverses() {
        let r: Vec<Row> = (0..80).map(|i| bar(i, 100., 101., 99., 100.)).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        // peak at bar 20, bottom at bar 40
        x.extra.insert("CBOE_EQ_PCR".into(), (0..80).map(|i| if i <= 20 { i as f64 } else if i <= 40 { (40 - i) as f64 } else { (i - 40) as f64 }).collect());
        let p: Params = [("n".to_string(), 1.)].into_iter().collect();
        let t = run(PCR, &x, 0, 79, &p).unwrap();
        assert!(t.len() == 2 && t[0].dir > 0. && t[0].legs[0].i == 31 && t[0].exit_i == 51 && t[1].dir < 0. && t[1].open, "{:?}", t.iter().map(|t| (t.dir, t.legs[0].i, t.exit_i)).collect::<Vec<_>>());
    }
    #[test]
    fn buys_the_open_after_the_divergence_raises_the_stop_with_the_high_and_fills_a_gap_at_the_open() {
        // bar 1: bonds up, S&P down -> buy bar 2 open 100 (stop 95); bar 2 reaches 106 (trail active, stop 101) and stays divergent
        let zb: Vec<Row> = [100., 101., 102., 103., 104.].iter().enumerate().map(|(i, &c)| bar(i, c, c, c, c)).collect();
        let sp = |o3: f64, l3: f64| vec![bar(0, 100., 101., 99., 100.), bar(1, 100., 100., 98., 99.), bar(2, 100., 106., 99., 98.5), bar(3, o3, o3 + 1., l3, 98.), bar(4, 98., 99., 97., 98.)];
        let t = go(sp(102., 100.5), zb.clone());
        assert!(t[0].dir > 0. && t[0].legs[0].i == 2 && (t[0].legs[0].px - 100.).abs() < 1e-9 && t[0].exit_i == 3 && (t[0].exit_px - 101.).abs() < 1e-9, "{:?}", (t[0].dir, t[0].legs[0].px, t[0].exit_px));
        let g = go(sp(100.2, 99.), zb); // opens below the 101 stop: filled at the open
        assert!((g[0].exit_px - 100.2).abs() < 1e-9 && g[0].exit_i == 3);
    }
    #[test]
    fn a_short_is_closed_at_the_close_when_the_opposite_divergence_appears_and_reversed_at_the_next_open() {
        let zb: Vec<Row> = [105., 104., 103., 104., 105., 106.].iter().enumerate().map(|(i, &c)| bar(i, c, c, c, c)).collect();
        let sp: Vec<Row> = [100., 101., 102., 101., 100., 99.].iter().enumerate().map(|(i, &c)| bar(i, c, c + 0.5, c - 0.5, c)).collect();
        let t = go(sp, zb);
        assert!(t[0].dir < 0. && t[0].legs[0].i == 2 && t[0].exit_i == 3 && (t[0].exit_px - 101.).abs() < 1e-9, "{:?}", (t[0].dir, t[0].exit_i, t[0].exit_px));
        assert!(t[1].dir > 0. && t[1].legs[0].i == 4);
    }
}
