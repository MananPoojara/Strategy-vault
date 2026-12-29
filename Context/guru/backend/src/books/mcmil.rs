//! Lawrence G. McMillan, "Profit with Options" (Wiley 2002), Ch.4 System Trading, "Treasury Notes Opposite S&Ps" (pdf pp.140-143, Table 4.1 rules, Table 4.2 example);
//! catalogue book D055167, audit report authors/catalog-1214/audit-reads/reports/D055167.md. Book id `mcmil`. Lane K2 (catalogue 1214, 21 Dec 2026).
//! Independent reference authors/catalog-1214/K2w/mcmil_ref.py (no mismatch; it takes the same readings, so it checks the coding only); #175 share K2w/mcmil_bothlevels_share.txt; HELD. Daily rule on the Norgate E-mini S&P 500 continuous contract (&ES) and the big S&P (&SP) with the Norgate T-bond contract (&ZB)
//! joined by exact date as the second series (same join as rgc_im_sp_tbond); registered in futures.rs.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::{mcmop, rbtie::mk};

pub const REVIEWED: &[&str] = &["mcmil_tbond_sp", PCR];
pub const SKEW: &str = "mcmil_skew";
pub const STRANGLE: &str = "mcmil_strangle";
pub const PCR: &str = "mcmil_pcr";

const PCR_NOTE: &str = "[3 unstated choices, UNVERIFIED] The book says to read any local maximum of the moving average as a buy signal and any local minimum as a sell signal (pdf p.119), with the 21-day average of the equity-only ratio (55-day for the longer view, p.115; Figure 3.8). Choices: (1) a turn counts once the average has not been passed for 10 days (p.129 speaks of waiting 'a full 10 days'), higher or lower than the 10 days before as well; (2) the order fills at the next open; (3) the position is held until the opposite signal, which reverses it. The book's computer forecast of an impending turn (pp.129-130) is not covered. Data: CBOE equity-only put/call ratio, 17 Oct 2003 to 4 Oct 2019 only. The book trades the index or its options; here the index itself, long or short. No performance figures are printed for the ratio.";
const STRANGLE_NOTE: &str = "[4 unstated choices, UNVERIFIED] (1) Strikes: of those that qualify, the nearest to the price on each side (the most premium). (2) Month: the first expiry at least 14 days out (the book says short term). (3) Chance of a touch: driftless lognormal reflection formula in place of the book's Monte Carlo calculator, with the highest of the 10, 20, 50 and 100-day historical volatilities. (4) Exit without a touch: at expiry (intrinsic value); covering at a quarter point is printed as a may and is not used. A touch is the day's high or low reaching a sold strike; both options are then bought back at that day's closing ask. Implied volatility: 16:00 mid of the nearest-the-money call of the first expiry at least 14 days out, Black-Scholes with the 90-day T-bill rate, against the previous 600 days; the fill is taken on the same 16:00 quote as the signal. SPY and IWM options stand in for index options. Change of unit: the printed floor of 1 1/2 is 0.15 here. With 1.50 there are only 5 SPY and 4 IWM trades from 2008 to December 2025, against 34 and 29 with 0.15. A high-volatility day without a qualifying held strike on both sides is no trade (SPY 140 days, IWM 139). Sold at the bid, bought at the ask; one position at a time. Each return is profit as a percent of the underlying's price at entry per one call and one put; margin is not modelled, and the loss of a naked sale is not limited.";

const SKEW_NOTE: &str = "[4 unstated choices, UNVERIFIED] (1) Strikes: the one nearest the price and the one nearest 95% of it (pdf p.219 shows at the money and 5% in the money). (2) Month: the first expiry at least 30 days out. (3) Implied volatility and skew: from the 16:00 mid with Black-Scholes and the 90-day T-bill rate, and the fill is taken on the same 16:00 quote as the signal; the level is that of the nearest-the-money call of the first expiry at least 14 days out; low is at or under the 10th and high at or over the 90th percentile of the previous 600 days (pdf 230-231, 246, 256); skew means the lower strike's implied volatility is above the higher one's. (4) Exit: at expiry; the follow-up action the book says the put ratio spread often needs (pdf 218) is not applied. The ratio is the exact delta ratio, fractions allowed. Sold at the bid, bought at the ask; the call backspread only for a credit, the put ratio spread at a credit or a debit; one position at a time. SPY, QQQ and IWM options stand in for index options. A low or high day without the strikes, a two-sided quote, the skew or (backspread) a credit is no trade. In the data to December 2025: call backspreads SPY 47, QQQ 35, IWM 49; put ratio spreads SPY 28, QQQ 26, IWM 24, every one of them at a debit. Worst single put ratio spread: SPY -5.56% (entered 2018-11-16), QQQ -2.67% (2018-02-05), IWM -9.44% (2020-02-24). Days without an implied volatility: SPY 5, QQQ 1; IWM 6 without the skew. The three-strike put ratio spread (pdf 222-224) is not coded: Table 6.4 is one example and prints no rule for choosing its strikes. Each return is profit as a percent of the underlying's price at entry per one-lot of the single leg.";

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
        notes: PCR_NOTE, claim: None },
    StrategyDef { id: SKEW, name: "McMillan reverse skew: call backspread when implied volatility is low, put ratio spread when it is high", group: "Profit with Options (Volatility Skew)",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["DTB3"], book: "mcmil",
        rules: &[
            "F|Index options with a reverse skew: the lower strike has the higher implied volatility (pdf 218-219).",
            "E|\"If implied volatility is low, the call backspread is the preferred strategy, but if implied volatility is near the high end of its range, then the put ratio spread would be the better choice\" (pdf 217-219); delta-neutral ratio. The backspread is put on for a credit (pdf 219-220); the ratio spread may be a credit or a debit (pdf 207-208, 211, 222).",
            "X|Held to expiry (our choice). The book says the put ratio spread \"often needs follow-up action\" (pdf 218); none is applied."],
        notes: SKEW_NOTE, claim: None },
    StrategyDef { id: STRANGLE, name: "McMillan naked strangle sale: implied volatility in the highest 10%, sold strikes with at most 25% chance of ever being touched", group: "Selling Volatility",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["DTB3"], book: "mcmil",
        rules: &[
            "F|Index options only, expensive: implied volatility in the 90th percentile or higher (pdf 256).",
            "E|Sell a call above and a put below the price, each with a 25% chance or less of the index ever trading at its strike before expiry, measured with a high volatility estimate (pdf 256); no option under 1 1/2 (pdf 258).",
            "X|Buy back when the underlying reaches a sold strike (pdf 241, 258); otherwise held to expiry (our choice).",
            "A|Scaled to the ETF: the price floor is 0.15, a fund at about a tenth of the index; the printed 1.50 is an option."],
        notes: STRANGLE_NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if id == STRANGLE { return Some((STRANGLE, "McMillan naked strangle sale", "25% touch limit, high implied volatility")); }
    if id == SKEW { return Some((SKEW, "McMillan volatility skew", "call backspread / put ratio spread")); }
    if id == PCR { return Some((PCR, "McMillan equity put-call ratio", "turns of the 21-day average")); }
    (id == "mcmil_tbond_sp").then_some(("mcmil_tbond_sp", "McMillan T-Bonds opposite S&Ps", "six-day divergence with 5-point stops"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == STRANGLE { return Some(vec![p("floor", "Lowest bid of a sold option (0.15; printed 1.50)", 0.15, 0.05, 1.5, 0.05), p("touch", "Highest chance of ever touching a sold strike, percent (25)", 25., 5., 40., 1.), p("high", "High implied volatility: percentile at or over (90)", 90., 60., 99., 1.)]); }
    if id == SKEW { return Some(vec![p("low", "Low implied volatility: percentile at or under (10)", 10., 1., 40., 1.), p("high", "High implied volatility: percentile at or over (90)", 90., 60., 99., 1.), p("itm", "Second strike, percent below the price (5)", 5., 1., 12., 1.)]); }
    if id == PCR { return Some(vec![p("n", "Average days (21 usual, 55 printed for the longer view)", 21., 10., 100., 1.), p("wait", "Days not passed before the turn counts (10)", 10., 3., 20., 1.)]); }
    reviewed(id).then(|| vec![p("days", "Days back for the closing-price comparison (6)", 6., 1., 30., 1.), p("stop", "Initial stop from the opening price, index points (5.00)", 5., 0.25, 50., 0.25), p("trail", "Profit that starts the trailing stop and its distance, index points (5.00)", 5., 0.25, 50., 0.25)])
}

/// Reverse-skew spreads on real option quotes (R4 #1202 row 4438).
pub fn option_positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    use super::javivol::{bs, implied, quoted, rate_before};
    use crate::options::{self as opt, Contract, Q};
    if id != SKEW && id != STRANGLE { return None; }
    let Some(chain) = x.options else { return Some(Err(crate::books::oiss::NO_CHAIN.into())) };
    let Some(tb) = x.extra.get("DTB3") else { return Some(Err("the 90-day T-bill series (DTB3) is not available".into())) };
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(0., |d| d.def));
    let (low, high, itm) = (g("low"), g("high"), g("itm") / 100.);
    let mid = |q: &Q| 0.5 * (q.bid + q.ask);
    let mut w = opt::Window::new(chain, x, 8);
    let (mut levels, mut out, mut free) = (Vec::<f64>::new(), Vec::new(), 0usize);
    // the percentile history starts with the option data, not with the report window
    for i in 0..to {
        let Some(rate) = rate_before(tb, i) else { continue };
        let (today, s0) = (opt::day_no(opt::ymd(&x.r[i].date)), x.c[i]);
        let day = w.at(i);
        let first = |min: i64| opt::expiries(day).into_iter().filter(|&e| crate::books::leglien::friday(e) - today >= min).min();
        let t_of = |e: u32| (crate::books::leglien::friday(e) - today) as f64 / 365.0;
        let calls = |e: u32| day.iter().filter(move |q| q.expiry == e && !q.put && quoted(q) && q.bid > 0.0);
        let level = first(14).and_then(|e| {
            let a = calls(e).min_by(|a, b| (a.strike - s0).abs().total_cmp(&(b.strike - s0).abs()))?;
            implied(false, mid(a), s0, a.strike, t_of(e), rate)
        });
        let Some(level) = level else { continue };
        let n = levels.len();
        let (mut is_low, mut is_high) = (false, false);
        if n >= 600 {
            let mut last = levels[n - 600..].to_vec();
            last.sort_by(f64::total_cmp);
            let at = |pct: f64| last[((pct / 100.0 * 600.0).round() as usize).clamp(1, 600) - 1];
            (is_low, is_high) = (id == SKEW && level <= at(low), level >= at(high));
        }
        levels.push(level);
        if !(is_low || is_high) || i < from || i < free { continue; }
        if id == STRANGLE {
            if i < 101 { continue; }
            let hv = |n: usize| {
                let lr: Vec<f64> = (i + 1 - n..=i).map(|k| (x.c[k] / x.c[k - 1]).ln()).collect();
                let m = lr.iter().sum::<f64>() / n as f64;
                (lr.iter().map(|y| (y - m) * (y - m)).sum::<f64>() / (n - 1) as f64 * 252.0).sqrt()
            };
            let h = [10, 20, 50, 100].into_iter().map(hv).fold(0.0, f64::max);
            let Some(e) = first(14) else { continue };
            let (t, floor, touch) = (t_of(e), g("floor"), g("touch") / 100.);
            let fits = |q: &&Q| q.expiry == e && quoted(q) && q.bid >= floor - 1e-9 && (if q.put { q.strike < s0 } else { q.strike > s0 })
                && 2.0 * crate::books::zvts::ncdf(-(q.strike / s0).ln().abs() / (h * t.sqrt())) <= touch;
            let call = day.iter().filter(|q| !q.put).filter(fits).min_by(|a, b| a.strike.total_cmp(&b.strike)).copied();
            let put = day.iter().filter(|q| q.put).filter(fits).max_by(|a, b| a.strike.total_cmp(&b.strike)).copied();
            let (Some(qc), Some(qp)) = (call, put) else { continue };
            let (cc, cp) = (Contract { expiry: e, put: false, strike: qc.strike }, Contract { expiry: e, put: true, strike: qp.strike });
            let (end, credit) = (opt::last_day(x, e), qc.bid + qp.bid);
            let (mut mc, mut mp) = (mid(&qc), mid(&qp));
            let (mut pnl, mut j, mut open, mut touched, mut back) = (vec![credit - mc - mp], i, true, false, 0.0);
            for k in i + 1..=to {
                j = k;
                if end == Some(k) {
                    (mc, mp, open) = (opt::intrinsic(cc, x.c[k]), opt::intrinsic(cp, x.c[k]), false);
                    back = mc + mp;
                    pnl.push(credit - back);
                    break;
                }
                let (now_c, now_p) = (w.quote(k, cc).filter(quoted), w.quote(k, cp).filter(quoted));
                touched |= x.h[k] >= qc.strike || x.l[k] <= qp.strike;
                if let (true, Some(a), Some(b)) = (touched, now_c, now_p) {
                    (back, open) = (a.ask + b.ask, false);
                    pnl.push(credit - back);
                    break;
                }
                if let Some(q) = now_c { mc = mid(&q); }
                if let Some(q) = now_p { mp = mid(&q); }
                pnl.push(credit - mc - mp);
            }
            if open { back = mc + mp; }
            out.push(opt::Pos { dir: 1.0, s0, entry_i: i, exit_i: j, pnl, open, traded: [credit, back],
                reason: format!("short strangle · sold call {} at {:.2} and put {} at {:.2}, exp {e}{}, level IV {:.1}% on {}, historical volatility {:.1}%",
                    qc.strike, qc.bid, qp.strike, qp.bid, if touched { ", strike touched" } else { "" }, level * 100.0, x.r[i].date, h * 100.0) });
            if open { break; }
            free = j;
            continue;
        }
        let put = is_high;
        let pick = first(30).and_then(|e| {
            let ks = opt::strikes(day, e, put);
            let (k1, k2) = (opt::nearest(&ks, (1.0 - itm) * s0)?, opt::nearest(&ks, s0)?);
            if k1 >= k2 { return None; }
            let q1 = *opt::find(day, Contract { expiry: e, put, strike: k1 })?;
            let q2 = *opt::find(day, Contract { expiry: e, put, strike: k2 })?;
            if !(quoted(&q1) && quoted(&q2) && q1.bid > 0.0 && q2.bid > 0.0) { return None; }
            let t = t_of(e);
            let (v1, v2) = (implied(put, mid(&q1), s0, k1, t, rate)?, implied(put, mid(&q2), s0, k2, t, rate)?);
            let (d1, d2) = (bs(put, s0, k1, t, rate, v1).1.abs(), bs(put, s0, k2, t, rate, v2).1.abs());
            // contracts of the lower strike sold and of the higher strike bought, the smaller side always 1
            let (short, long) = if put { (d2 / d1, 1.0) } else { (1.0, d1 / d2) };
            let credit = short * q1.bid - long * q2.ask;
            (v1 > v2 && short.is_finite() && long.is_finite() && short >= 1.0 - 1e-9 && long >= 1.0 - 1e-9 && (put || credit > 0.0)).then_some((e, q1, q2, short, long, v1, v2, credit))
        });
        let Some((e, q1, q2, short, long, v1, v2, credit)) = pick else { continue };
        let (c1, c2) = (Contract { expiry: e, put, strike: q1.strike }, Contract { expiry: e, put, strike: q2.strike });
        let (end, mut pnl, mut j, mut open) = (opt::last_day(x, e), vec![0.0], i, true);
        let (mut m1, mut m2) = (mid(&q1), mid(&q2));
        pnl[0] = credit - short * m1 + long * m2;
        for k in i + 1..=to {
            j = k;
            if end == Some(k) {
                (m1, m2, open) = (opt::intrinsic(c1, x.c[k]), opt::intrinsic(c2, x.c[k]), false);
                pnl.push(credit - short * m1 + long * m2);
                break;
            }
            if let Some(q) = w.quote(k, c1).filter(quoted) { m1 = mid(&q); }
            if let Some(q) = w.quote(k, c2).filter(quoted) { m2 = mid(&q); }
            pnl.push(credit - short * m1 + long * m2);
        }
        let name = if put { "put ratio spread" } else { "call backspread" };
        let (paid, net) = if credit > 0.0 { ("credit", credit) } else { ("debit", -credit) };
        out.push(opt::Pos { dir: 1.0, s0, entry_i: i, exit_i: j, pnl, open,
            traded: [short * q1.bid + long * q2.ask, short * m1 + long * m2],
            reason: format!("{name} · sold {short:.2} x {} at {:.2} (IV {:.1}%), bought {long:.2} x {} at {:.2} (IV {:.1}%), exp {e}, {paid} {net:.2}, level IV {:.1}% on {}",
                q1.strike, q1.bid, v1 * 100.0, q2.strike, q2.ask, v2 * 100.0, level * 100.0, x.r[i].date) });
        if open { break; }
        free = j;
    }
    Some(Ok(out))
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id == SKEW || id == STRANGLE { return option_positions(id, x, from, to, p).map(|r| crate::options::account(r.unwrap_or_default(), from, to, 0.0).trades); }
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
