//! J.L. Lord, "Option Greeks for Profit" (research share, D001173), ch. on the VIX, "VIX FIX" (VF) pdf pp.192-198 (printed page = pdf - 1).
//! VF = VIX close / the 200-day average of the VIX closes (p.192: 14.01 / 17.59 = 0.797). "Extreme" High = 1.70, Low = 0.80 (p.196-197); book table p.197: after 1.70 the market was 5% higher 10 trading days later, 7% higher 20 days later; after 0.80, 5% lower (10) and 9% lower (20).
//! Book id `lovfx`. Lane K5 (20 Dec 2026, lead assignment 15:28, audit report D001173). One card, `hold` = 10 (default) or 20 trading days.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const BOOK: &str = "lovfx";
pub const ID: &str = "lovfx_vf";
pub const SWAP: &str = "lovfx_strangle_swap";
pub fn reviewed(id: &str) -> bool { id == ID || id == SWAP }

const NOTE: &str = "[Held (R4 #835). The book introduces its 10 / 20 day table as statistics shown to illustrate the tool, says later pages will give the numbers to trade from (pdf p.195) and none does, so the exit would be taken from a statistic (R4 #614). Five unstated choices change trades, more than the 4 allowed: (1) a signal is the first close in the zone, not every close; (2) one position at a time; (3) what a signal on the exit bar does; (4) which of the two printed periods, 10 or 20 days, is the default; (5) whether the reading is compared raw or rounded to two decimals as the book writes it (0.797 = .80). No result of this card is published.] Lord defines VF = VIX close / 200-day average of the VIX closes, today's close included (pdf p.192), calls VF >= 1.70 the high extreme (long side) and VF <= 0.80 the low extreme (get short), and prints what the market did afterwards (pdf p.197): 5% / 7% higher 10 / 20 trading days after 1.70, 5% / 9% lower after 0.80. These are the author's averages without dates. Book market: the Dow; its option structures are not modelled.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Lord VIX FIX: long the Dow when VIX / its 200-day average >= 1.70, short when <= 0.80, hold 10 (or 20) trading days", group: "Lord · Option Greeks for Profit (VIX FIX)", session: 0, dir: "Long/Short",
        status: Status::NotTestable("Held (R4 #835). The book introduces its 10 / 20 day table as statistics shown to illustrate the tool, says later pages will give the numbers to trade from (pdf p.195) and none does, so the exit would be taken from a statistic (R4 #614). Five unstated choices change trades, more than the 4 allowed: (1) a signal is the first close in the zone, not every close; (2) one position at a time; (3) what a signal on the exit bar does; (4) which of the two printed periods, 10 or 20 days, is the default; (5) whether the reading is compared raw or rounded to two decimals as the book writes it (0.797 = .80). No result of this card is published."), needs_volume: false, needs_vix: true, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"VIX / VIX 200dma = VIX FIX\" (p.197: 14.01 / 17.59 = 0.797 = .80)",
            "E|\"High Extreme = 1.70\": go long the market (pdf p.196-197; the table on p.197 follows the market 10 and 20 trading days after 1.70)",
            "E|\"Low Extreme = .80\": get short (p.195 \"Get short NOW!\"; p.197 table 10 and 20 trading days after 0.80)",
            "X|\"Once a buy or sell signal is initiated by the VF, the move usually takes 10-20 trading days to work through\" (p.198): exit after 10 (default) or 20 trading days",
        ], notes: NOTE, claim: None },
    StrategyDef { id: SWAP, name: "Lord strangle swap: sell the front-month strangle, buy the back-month strangle one strike further out", group: "Lord · Option Greeks for Profit (strangle swap)", session: 0, dir: "Neutral",
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["DTB3"], book: BOOK,
        rules: &[
            "F|front month with at least one week left and a strangle credit of at least $0.50; under 1 1/2 weeks and short of $0.50, the next month with up to 5 1/2 weeks (pdf p.99-100)",
            "F|\"At the very least, you would like to see that the volatility purchased be at parity (the same) with the volatility sold\" (p.102)",
            "E|sell the front-month strangle (or the straddle), buy the back-month strangle one strike further out (p.103); buy side first (p.104)",
            "X|up 80% of the front credit or down half of that (2:1, p.106); a sold option at 0.10 or less is bought back (p.106); close all if the price runs 1.50 past a bought strike while in profit (p.108); else close at the front expiry",
        ], notes: SWAP_NOTE, claim: None }]
}
const SWAP_NOTE: &str = "[3 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] Lord, Option Greeks for Profit (pdf pp.99-108). Real closing bid and ask, never the middle price: options are sold at the bid and bought at the ask, and the open position is valued at what closing it would cost, so the spread on four legs shows as a loss on day one. The printed cash figures (0.50 credit, 0.10 buy-back, 1.50 past the strikes) are used as printed, in price units. Choices where the book leaves it open: (1) enter at the first close with no position open (printed window: 1 to 5 1/2 weeks before the front expiry); (2) strangle by default, straddle as an option (p.101 calls it subjective); (3) SPY, QQQ and IWM stand in for a volatile stock picked by hand. Readings: volatility = average implied volatility of the two legs at the price paid or received (90-day T-bill rate, no dividends), and a day where it cannot be computed has no trade; the back month is the next monthly expiry; everything left is closed at the front expiry, sold options at their value at the close. Not modelled: news and earnings checks, turning the leftover long options into another position (p.107).";

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { ID => Some((ID, "Lord VIX FIX", "VF 1.70 / 0.80, 10 / 20 days")), SWAP => Some((SWAP, "Lord strangle swap", "Lord")), _ => None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == SWAP { return Some(vec![ParamDef { key: "straddle", label: "Sell the straddle instead of the strangle (0 no, 1 yes)", def: 0., min: 0., max: 1., step: 1. }]); }
    (id == ID).then(|| vec![ParamDef { key: "hold", label: "Hold (trading days)", def: 10., min: 5., max: 40., step: 5. }])
}

/// VF per bar: VIX close / mean of the last 200 VIX closes on this instrument's own bars (NaN until 200 exist, and on bars with no VIX bar).
fn vf(x: &Ctx, to: usize) -> Vec<f64> {
    let (mut out, mut win) = (vec![f64::NAN; to + 1], std::collections::VecDeque::<f64>::new());
    let mut sum = 0.;
    for i in 0..=to {
        if !x.vix.has_bar(i) { continue; }
        let v = x.vix.close[i];
        win.push_back(v); sum += v;
        if win.len() > 200 { sum -= win.pop_front().unwrap(); }
        if win.len() == 200 { out[i] = v / (sum / 200.); }
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.c.len() { return None; }
    if let Some(r) = option_positions(id, x, from, to, p) { return Some(crate::options::account(r.unwrap_or_default(), from, to, 0.0).trades); }
    let hold = p.get("hold").copied().unwrap_or(10.0).round().max(1.0) as usize;
    let f = vf(x, to);
    let zone = |v: f64| if v >= 1.70 { 1i8 } else if v <= 0.80 { -1 } else { 0 };
    let (mut tgt, mut left, mut dir, mut prev) = (vec![0i8; to + 1], 0usize, 0i8, 0i8);
    for i in 0..=to {
        if left > 0 { tgt[i] = dir; left -= 1; }
        if f[i].is_nan() { continue; }
        let z = zone(f[i]);
        // first close in the zone, flat (the position is flat from the bar after `hold` bars of holding)
        if z != 0 && z != prev && tgt[i] == 0 && i > 0 && tgt[i - 1] == 0 { dir = z; left = hold; tgt[i] = dir; left -= 1; }
        prev = z;
    }
    Some(target_trades(x, &tgt, from, to, true, "VF hold elapsed"))
}

/// Profit goal and loss limit of the four-leg position, in points, from the front credit (p.106).
fn swap_exit(pnl: f64, credit: f64) -> Option<&'static str> {
    if pnl >= 0.8 * credit - 1e-9 { Some("profit goal, 80% of the front credit") } else if pnl <= -0.4 * credit + 1e-9 { Some("loss limit, half the profit goal") } else { None }
}

pub fn option_positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    use super::javivol::{implied, quoted, rate_before};
    use super::leglien::friday;
    use crate::options::{self as opt, Contract, Q};
    if id != SWAP { return None; }
    let Some(chain) = x.options else { return Some(Err(crate::books::oiss::NO_CHAIN.into())) };
    let Some(tb) = x.extra.get("DTB3") else { return Some(Err("the 90-day T-bill series (DTB3) is not available".into())) };
    let straddle = p.get("straddle").copied().unwrap_or(0.) >= 0.5;
    let mut w = opt::Window::new(chain, x, 8);
    let mut out = Vec::new();
    let mut i = from;
    while i <= to {
        let (today, s0) = (opt::day_no(opt::ymd(&x.r[i].date)), x.c[i]);
        let rate = rate_before(tb, i);
        let day = w.at(i);
        let months = opt::expiries(day);
        let good = |e: u32, put: bool, k: f64| opt::find(day, Contract { expiry: e, put, strike: k }).copied().filter(|q| quoted(q) && q.bid > 0.0);
        // the sold pair of one month: strikes around the close (straddle: the nearest one), and its days left
        let front = |e: u32| {
            let (cs, ps) = (opt::strikes(day, e, false), opt::strikes(day, e, true));
            let (kc, kp) = if straddle { let k = opt::nearest(&cs, s0)?; (k, k) } else {
                let kp = ps.iter().copied().filter(|&k| k <= s0).max_by(f64::total_cmp)?;
                (cs.iter().copied().filter(|&k| k >= s0 && k > kp).min_by(f64::total_cmp)?, kp)
            };
            Some((e, friday(e) - today, good(e, false, kc)?, good(e, true, kp)?))
        };
        let pick = || {
            let mut at = months.iter().position(|&e| friday(e) - today >= 7)?;
            let mut a = front(months[at])?;
            if a.2.bid + a.3.bid < 0.5 - 1e-9 {
                if a.1 > 10 { return None; }
                at += 1;
                a = front(*months.get(at)?)?;
            }
            let (e, days, fc, fp) = a;
            if days > 38 || fc.bid + fp.bid < 0.5 - 1e-9 { return None; }
            // the next monthly expiry, not a later one left over from a gap in the listing
            let back = *months.get(at + 1)?;
            if friday(back) - friday(e) > 38 { return None; }
            let kc = opt::strikes(day, back, false).into_iter().filter(|&k| k > fc.strike).min_by(f64::total_cmp)?;
            let kp = opt::strikes(day, back, true).into_iter().filter(|&k| k < fp.strike).max_by(f64::total_cmp)?;
            let (bc, bp) = (good(back, false, kc)?, good(back, true, kp)?);
            let rate = rate?;
            let iv = |q: &Q, px: f64| implied(q.put, px, s0, q.strike, (friday(q.expiry) - today) as f64 / 365.0, rate);
            let sold = 0.5 * (iv(&fc, fc.bid)? + iv(&fp, fp.bid)?);
            let bought = 0.5 * (iv(&bc, bc.ask)? + iv(&bp, bp.ask)?);
            (bought <= sold).then_some(([fc, fp, bc, bp], sold, bought))
        };
        let Some((q, sold, bought)) = pick() else { i += 1; continue };
        let e = q[0].expiry;
        let leg = |n: usize| Contract { expiry: q[n].expiry, put: q[n].put, strike: q[n].strike };
        let credit = q[0].bid + q[1].bid;
        let entry = credit - q[2].ask - q[3].ask;
        // what closing each leg takes: the ask for the two sold, the bid for the two bought
        let mut px = [q[0].ask, q[1].ask, q[2].bid, q[3].bid];
        let value = |px: &[f64; 4]| entry - px[0] - px[1] + px[2] + px[3];
        let mut done = [false; 2];
        let (end, mut pnl, mut j, mut open, mut why) = (opt::last_day(x, e), vec![value(&px)], i, true, "");
        for k in i + 1..=to {
            j = k;
            let mut fresh = true;
            for n in 0..4 {
                if n < 2 && done[n] { continue; }
                match w.quote(k, leg(n)).filter(quoted) { Some(a) => px[n] = if n < 2 { a.ask } else { a.bid }, None => fresh = false }
            }
            if end == Some(k) {
                for n in 0..2 { if !done[n] { px[n] = opt::intrinsic(leg(n), x.c[k]); } }
                (open, why) = (false, "front expiry");
                pnl.push(value(&px));
                break;
            }
            let now = value(&px);
            pnl.push(now);
            if !fresh { continue; }
            let ran = now > 0.0 && (x.c[k] >= q[2].strike + 1.5 || x.c[k] <= q[3].strike - 1.5);
            if let Some(r) = swap_exit(now, credit).or(ran.then_some("price ran past a bought strike")) {
                (open, why) = (false, r);
                break;
            }
            for n in 0..2 { if !done[n] && px[n] <= 0.10 + 1e-9 { done[n] = true; } }
        }
        let bought_back = if done[0] || done[1] { ", a sold option bought back at 0.10 or less" } else { "" };
        out.push(opt::Pos { dir: 1.0, s0, entry_i: i, exit_i: j, pnl, open, traded: [q[0].bid + q[1].bid + q[2].ask + q[3].ask, px.iter().sum()],
            reason: format!("sold {} call at {:.2} and {} put at {:.2} exp {e}; bought {} call at {:.2} and {} put at {:.2} exp {} (IV sold {:.1}%, bought {:.1}%) on {}{}{}{}",
                q[0].strike, q[0].bid, q[1].strike, q[1].bid, q[2].strike, q[2].ask, q[3].strike, q[3].ask, q[2].expiry, sold * 100.0, bought * 100.0, x.r[i].date,
                bought_back, if why.is_empty() { "" } else { " · closed: " }, why) });
        if open { break; }
        i = j + 1;
    }
    Some(Ok(out))
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && def.id == ID,
    label: "Lord's VIX FIX trades the Dow in his example (options structures not modelled); it runs on DJI and DIA with the VIX (the book's market), and on SPX, SPY (VIX) and NIFTY 50, NIFTY BANK (India VIX) as declared adaptations (R4 #376/#476).",
    basis: "J.L. Lord, Option Greeks for Profit, VIX chapter pp.192-198 (VIX FIX = VIX / its 200-day average; extremes 1.70 and 0.80)",
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn row(d: usize, c: f64) -> Row { Row { ticker: "T".into(), date: format!("{:04}-{:02}-{:02}", 2000 + d / 360, d % 360 / 30 + 1, d % 30 + 1), open: c, high: c, low: c, close: c, volume: None } }
    #[test]
    fn swap_leaves_at_80_percent_of_the_credit_or_minus_40() {
        assert!(swap_exit(1.59, 2.0).is_none() && swap_exit(-0.79, 2.0).is_none());
        assert!(swap_exit(1.60, 2.0).unwrap().starts_with("profit"));
        assert!(swap_exit(-0.80, 2.0).unwrap().starts_with("loss"));
    }
    #[test]
    fn long_after_a_vf_spike_short_after_a_vf_collapse_held_hold_days_one_at_a_time() {
        let n = 700;
        let px: Vec<Row> = (0..n).map(|i| row(i, 100. + i as f64)).collect();
        // VIX 20 flat, x2 on day 300 (VF = 2/(1+1/200) ~ 1.99 >= 1.70), then 20 again; 0.5x on day 500 (VF < 0.80)
        let vix: Vec<Row> = (0..n).map(|i| row(i, if i == 300 || i == 301 { 40. } else if i == 500 { 8. } else { 20. })).collect();
        let x = Ctx::new(&px, &px, &vix);
        let t = run(ID, &x, 0, n - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 2, "{:?}", t.iter().map(|z| (z.dir, z.legs[0].i, z.exit_i)).collect::<Vec<_>>());
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].exit_i), (1.0, 301, 311), "signal close 300, next open, 10 bars");
        assert_eq!((t[1].dir, t[1].legs[0].i, t[1].exit_i), (-1.0, 501, 511));
        let mut p = Params::new(); p.insert("hold".into(), 20.);
        let t20 = run(ID, &x, 0, n - 1, &p).unwrap();
        assert_eq!(t20[0].exit_i, 321);
        assert!(run("lovfx_x", &x, 0, 5, &Params::new()).is_none());
    }
}
