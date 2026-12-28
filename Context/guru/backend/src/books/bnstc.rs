//! Joseph F. Benning, 'Trading Strategies for Capital Markets' (McGraw-Hill 2007), ch.20 'Pairs Trading', the Dow / S&P 500 cointegration model (pdf pp.392-399, 402).
//! Book id `bnstc`. Lane K4 (catalogue-1214, D001001; lead audit 16 Dec 2026 found the rule). Runs on the two-leg spread account (crate::spread) in the SPX context,
//! the Dow Jones Industrial close being the second leg (futures::INDEX_SERIES, name DJ_INDUSTRIAL). Independent reference authors/catalog-1214/k4/bnstc_ref.py.
//! R4 #1060 (lane K3): two cards on the Fed funds target (series FEDTARGET): the 2-year note stance (pp.109-111, 203-204, 464) and the 2-year / 10-year
//! curve trade (pp.238-245). Reference authors/conv-1123/K3/r1060/fed_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::spread;

pub const BOOK: &str = "bnstc";
const ID: &str = "bnstc_dow_spx_pair";
pub const DJ: &str = "DJ_INDUSTRIAL";
pub const STANCE: &str = "bnstc_fed_stance_2y";
pub const CURVE: &str = "bnstc_fed_curve";
const FED: &str = "FEDTARGET";
pub const ROLL: &str = "bnstc_rolldown_2y";
const ROLL_NOTE: &str = "[4 choices: (1) slope = 3-year minus 1-year constant-maturity yield, read one bar late (no 2-year yield series is held); (2) rate filter 'short rates not expected to rise' = the last target change was not a hike; (3) instrument = the 2-year note future, whose price already holds coupon minus financing; (4) decided at each month's last close, held one month.] The book's numbers are a hypothetical 29-day example (pp.207-208).";

/// Long (1) from a month's last close when the curve slopes up and the last target move was not a hike; decided monthly.
fn roll_down(month: &[&str], short: &[f64], long: &[f64], t: &[f64]) -> Vec<f64> {
    let m = moves(t);
    let mut held = 0.;
    (0..t.len()).map(|k| {
        if k > 0 && k + 1 < t.len() && month[k + 1] != month[k] {
            let hiking = m.iter().rev().find(|c| c.0 <= k).is_some_and(|c| c.1 > 0.);
            held = if long[k - 1] - short[k - 1] > 0. && !hiking { 1. } else { 0. };
        }
        held
    }).collect()
}
pub const FFR: &str = "bnstc_fedfunds_bias";
pub const HEDGE_VIX: &str = "bnstc_vix_hedge";
pub const BASIS_YM: &str = "bnstc_ym_dia_basis";
pub fn is_spread(id: &str) -> bool { id == ID || id == CURVE || id == HEDGE_VIX || id == BASIS_YM }

const FFR_NOTE: &str = "[4 choices: (1) contract month = the Norgate continuous series, the nearest contract (the research the book cites is about back months, which are not held as a series); (2) entry = next open after the target change; (3) exit = when the period ends; (4) period = the book's own two-moves rule of p.109.] The book only cites research here (p.178); it prints no test.";
const VIX_NOTE: &str = "[Choices: (1) size = VIX-future money equal to a set share of the index-future money (default 10%), set on the first day of each calendar year; (2) roll = the Norgate continuous series.] The book recommends a long volatility position as a hedge and prints no test (p.453).";
const YM_NOTE: &str = "[4 choices: (1) entry band (default 20 Dow points); (2) exit band (default 0); (3) rate = 3-month Treasury bill, read one bar late; (4) dividend yield (default 2%).] The fair-value premium uses 100 x DIA as the cash index and the third Friday of the next quarter month as expiry. The two closes are not taken at the same minute (futures settle later), so a signal at one close is traded at the next joint close. The book shows a chart, not a test (pp.400-402).";

const STANCE_NOTE: &str = "[Book readings: the target file, not the prime rate, gives the moves; meetings without a change are not held, so 'the last two decisions' are the last two changes; before February 1994 the target was not announced. Choices: (1) a move read at a close is filled at the next open; (2) the instrument is the 2-year note future (the book reads constant-maturity yields). Option mode 1 (pp.203-204, 210, 464): hold from the first move to the end of the cycle; its long side alone is the carry trade entered at the first cut (a futures price already carries the financing cost, which is often negative at the start, p.205).] The book presents this as tilting the odds, not as a tested trading system (p.109-111).";
const CURVE_NOTE: &str = "[Printed (pp.238-245): after the first policy reversal to easing buy 2-year and sell 10-year notes at the close one and a half days after the announcement, about $24.375M of 10-years per $100M of 2-years; p.249-250 implies the mirror flattener on the first reversal to tightening. Choices: (1) exit: hold until the next reversal; (2) rebalancing: none by default; option: reset the 10-year leg each time the target has moved 1 point, with the printed scenario ratios (23.9 after -100bp, 24.8 after +100bp) scaled linearly; (3) policy turn = first target change opposite to the one before. 2-year and 10-year note futures stand for the cash notes and their repo financing. From 16 Dec 2008 the series dates a change the day after its announcement, so entry is at that close.] One worked example in the book (2001), no track record.";
const HEDGE: f64 = 0.24375;

/// (bar, +1 hike / -1 cut) for every bar on which the target differs from the last one seen.
fn moves(t: &[f64]) -> Vec<(usize, f64)> {
    let (mut prev, mut out) = (f64::NAN, Vec::new());
    for (i, &v) in t.iter().enumerate() {
        if !v.is_finite() { continue; }
        if prev.is_finite() && v != prev { out.push((i, (v - prev).signum())); }
        prev = v;
    }
    out
}

/// Position wanted at each bar's close: +1 long the note (yields expected down), -1 short, 0 flat.
fn stance(t: &[f64], first_move: bool) -> Vec<f64> {
    let m = moves(t);
    let mut out = vec![0.; t.len()];
    for (n, &(i, s)) in m.iter().enumerate() {
        out[i..].fill(if first_move || (n > 0 && m[n - 1].1 == s) { -s } else { 0. });
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if (id != STANCE && id != ROLL && id != FFR) || from > to || to >= x.r.len() { return None; }
    let Some(fed) = x.series(FED) else { return Some(vec![]) };
    let want = if id != ROLL { stance(fed, p.get("mode").is_some_and(|v| *v >= 0.5)) } else {
        let month: Vec<&str> = x.r.iter().map(|r| &r.date[..7]).collect();
        let (Some(short), Some(long)) = (x.series("DGS1"), x.series("DGS3")) else { return Some(vec![]) };
        roll_down(&month, short, long, fed)
    };
    let changed = if id != ROLL { "Fed stance changed" } else { "monthly check: curve or rate filter no longer met" };
    let fill = |i: usize| if crate::connors::at_close(p) { Some((i, x.c[i])) } else { crate::connors::next_real(x, i, to).map(|j| (j, x.o[j])) };
    let kind = if crate::connors::at_close(p) { "close" } else { "open" };
    let mut out = Vec::new();
    let mut pos: Option<(f64, usize, f64, usize)> = None; // dir, entry bar, price, signal bar
    let trade = |(dir, ei, px, _): (f64, usize, f64, usize), xi: usize, xp: f64, sig: usize, open: bool| Trade {
        dir, legs: vec![crate::connors::Leg { i: ei, px, w: 1. }], exit_i: xi, exit_px: xp, reason: if open { "open" } else { changed }.into(), entry_kind: kind, signal_i: sig, open, exits: vec![] };
    for i in from..=to {
        if want[i] == pos.map_or(0., |q| q.0) { continue; }
        let Some((j, px)) = fill(i) else { break };
        if let Some(q) = pos.take() { out.push(trade(q, j, px, i, false)); }
        if want[i] != 0. { pos = Some((want[i], j, px, i)); }
    }
    if let Some(q) = pos { if to > q.1 { out.push(trade(q, to, x.c[to], to, true)); } }
    Some(out)
}

const A: f64 = -4.573449;
const B: f64 = 1.257573;
const NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The book prints (pdf pp.392-399, 402): 'ln (S&P) = -4.573449 + 1.257573 * (ln Dow Jones) + e' (daily closes, 2 Jan 2002 - 14 Jul 2006); 'sell the S&P short and buy the Dow when the S&P sells at a significant premium to its predicted value. Conversely, when the S&P sells at a significant discount ... buy the S&P and sell the Dow Jones Industrials short'; 'the areas below the 10th and above the 90th percentiles can be thought of as those opportunity or arbitrage zones'; trade initiation 'when the spread first hits the 95th percentile ... the Dow position is weighted by the cointegration parameter of 1.2576'; 'a few weeks after that, the spread has reverted to its mean of 0, so the trade is ahead by 4.15 percent' (Table 20.1; entries at the 5th and 95th percentiles, p.399). The book assumes either index can be traded at its value with no costs (p.393). Unstated: (1) the percentile is of the residuals seen so far (an expanding window, at least 252 residuals, no look-ahead, R4 #373); parameter insample = 1 takes it over the whole run window as the book's Figure 20.2 does (look-ahead, a labelled reproduction option); a percentile is the nearest-rank value; (2) the fitted coefficients are those printed, fixed (the book says the model must be re-estimated frequently, p.402; after 2006 the residual drifts and entries cluster on one side); (3) the legs are weighted $1 of the S&P to $1.257573 of the Dow, rebalanced daily, filled at the signal day's close, no costs; (4) the exit is the first close at or through the mean 0 on the entry side. Adaptation: the S&P 500 and the Dow cash indices stand for the book's tradable instruments (R4 #340).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Dow / S&P 500 cointegration pair: trade the log residual from the 95th / 5th percentile back to its mean", group: "Benning · Pairs Trading ch.20", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[DJ], book: BOOK,
        rules: &[
            "F|ln(S&P) = -4.573449 + 1.257573 x ln(Dow Jones) + e on daily closes; the residual e is the spread (pdf p.392)",
            "E|\"sell the S&P short and buy the Dow when the S&P sells at a significant premium\" (the residual at the 95th percentile); the reverse at the 5th, the Dow leg weighted 1.2576 (pdf pp.393-396, 399)",
            "X|\"waiting for the spread to revert to the mean\": exit at the residual's mean of 0 (pdf p.396, 402)"],
        notes: NOTE, claim: None },
    StrategyDef { id: STANCE, name: "Fed policy stance, 2-year note future: short after two hikes, long after two cuts", group: "Benning · Fed policy and the curve", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[FED], book: BOOK,
        rules: &[
            "F|\"Tight periods are ones in which the last two interest rate decisions moved the funds rate higher; periods of ease are ones in which two successive rate decisions moved the funds rate lower. Intervening periods are categorized as neutral.\" (p.109)",
            "E|Short the 2-year note while policy is tight, long while it is easy, flat while neutral (pp.109-111)",
            "X|The position is held while the stance lasts"],
        notes: STANCE_NOTE, claim: None },
    StrategyDef { id: ROLL, name: "Ride down the curve: hold the 2-year note future for a month while the curve slopes up", group: "Benning · Fed policy and the curve", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["DGS1", "DGS3", FED], book: BOOK,
        rules: &[
            "F|\"a positively shaped yield curve ... holds out the possibility of capital gains even without a change in the general level of market interest rates\" (p.207)",
            "E|Buy the 2-year note when the curve slopes up and short rates are not expected to rise (pp.207-208)",
            "X|Held for about a month (the book's 29-day example, pp.207-208)"],
        notes: ROLL_NOTE, claim: None },
    StrategyDef { id: FFR, name: "Fed funds futures: long while the Fed is easing, short while it is tightening", group: "Benning · Fed policy and the curve", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[FED], book: BOOK,
        rules: &[
            "F|Back-month fed funds futures \"systematically overestimate the likely future funds rate during periods of policy ease, and they underestimate the likely future rate during periods of rising rates\" (p.178, cited research)",
            "E|Long the future while policy is easy, short while it is tight (the direction that follows from p.178; periods as on p.109)",
            "X|Closed when the period ends (our choice)"],
        notes: FFR_NOTE, claim: None },
    StrategyDef { id: HEDGE_VIX, name: "Long VIX future held beside the E-mini S&P 500 as a hedge", group: "Benning · Hedging and pairs", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"A long position in volatility can sometimes help offset damage to stock positions held on the long side of the market\" (p.453)",
            "E|Hold the index long and a long VIX future beside it",
            "X|Held throughout; the hedge size is reset each year (our choice)"],
        notes: VIX_NOTE, claim: None },
    StrategyDef { id: BASIS_YM, name: "Mini-Dow future against the DIA ETF: trade the spread after the fair-value premium", group: "Benning · Hedging and pairs", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &["DTB3"], book: BOOK,
        rules: &[
            "F|\"Spread = Futures ± Fair Value Premium (Discount) - ETF\"; \"That spread should oscillate around zero\" (p.401)",
            "E|Sell the future and buy DIA when the spread is above the band, the reverse when below (pp.401-402)",
            "X|Closed when the spread returns to the exit band (pp.401-402)"],
        notes: YM_NOTE, claim: None },
    StrategyDef { id: CURVE, name: "Follow the Fed: 2-year against 10-year note futures from the first policy reversal", group: "Benning · Fed policy and the curve", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[FED], book: BOOK,
        rules: &[
            "F|\"the decision rule is: Follow the Fed\" (p.240)",
            "E|On the first cut after hikes buy $100M of 2-year and sell about $24.375M of 10-year notes at the close a day and a half after the announcement (p.240-241); the reverse on the first hike after cuts (p.249-250, implied)",
            "X|The book gives no exit: held until the next reversal (our choice)"],
        notes: CURVE_NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id { ID => Some(("bnstc_dow_spx_pair", "Dow / S&P pair", "cointegration residual")), STANCE => Some(("bnstc_fed", "Fed policy", "2-year stance")), CURVE => Some(("bnstc_fed", "Fed policy", "2s10s on the first reversal")), ROLL => Some(("bnstc_carry", "Carry", "2-year roll-down")), FFR => Some(("bnstc_fed", "Fed policy", "fed funds futures")), HEDGE_VIX => Some(("bnstc_vix", "Volatility hedge", "long VIX future")), BASIS_YM => Some(("bnstc_basis", "Index basis", "mini-Dow / DIA")), _ => None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == STANCE { return Some(vec![p("mode", "0 = last two moves; 1 = from the first move to the end of the cycle (pp.203-204, 464)", 0., 0., 1., 1.), crate::connors::fill_param()]); }
    if id == ROLL || id == FFR { return Some(vec![crate::connors::fill_param()]); }
    if id == HEDGE_VIX { return Some(vec![p("size", "VIX-future money as percent of index-future money (our choice)", 10., 1., 50., 1.)]); }
    if id == BASIS_YM { return Some(vec![p("enter", "Enter when the spread is beyond this many Dow points", 20., 5., 100., 5.), p("exit", "Close when the spread is back inside this many points", 0., 0., 50., 5.), p("yield", "Dividend yield, percent", 2., 0., 5., 0.25)]); }
    if id == CURVE { return Some(vec![p("rehedge", "1 = reset the 10-year leg after each 1-point target move (p.245)", 0., 0., 1., 1.)]); }
    if id != ID { return None; }
    Some(vec![p("hi", "Upper percentile (printed 95; 90 is the aggressive reading)", 95., 80., 99., 1.), p("insample", "1 = percentiles over the whole run window (the book's in-sample Figure 20.2, look-ahead)", 0., 0., 1., 1.), p("min_hist", "Residuals needed before trading (expanding window)", 252., 30., 1000., 1.)])
}

pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    if id == CURVE { return Some(curve(x, from, to, p)); }
    if id == HEDGE_VIX { return Some(vix_hedge(x, from, to, p)); }
    if id == BASIS_YM { return Some(ym_basis(x, from, to, p)); }
    (id == ID).then(|| pair(x, from, to, p))
}

fn market(sym: &str) -> Result<&'static crate::futures::Market, String> { crate::futures::MARKETS.iter().find(|m| m.sym == sym).ok_or_else(|| format!("needs_data: the {sym} contract is not defined")) }
fn point_value(m: &crate::futures::Market, date: &str) -> Result<f64, String> { crate::futures::usd_per_point(m, date).ok_or_else(|| format!("needs_data: no contract multiplier on {date}")) }

/// One E-mini S&P and a long VIX future worth `size` percent of it, both re-sized at the first joint bar of each year.
fn vix_hedge(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    crate::futures::ctx_market(x).filter(|m| m.sym == "&ES").ok_or("not_testable: this rule runs only in the Norgate &ES context, with &VX as the second leg")?;
    let (ma, mb) = (market("&ES")?, market("&VX")?);
    let miss = "needs_data: the &VX leg (back-adjusted and unadjusted close) is not loaded";
    let (c1, raw1) = (&x.c[..], x.series("RAW.Close").ok_or(miss)?);
    let (c2, raw2) = (x.series("&VX.Close").ok_or(miss)?, x.series("&VX.RAW.Close").ok_or(miss)?);
    let size = p.get("size").copied().unwrap_or(10.) / 100.;
    let j: Vec<usize> = crate::spread::joint(&[c1, raw1, c2, raw2]).into_iter().filter(|&i| i >= from && i <= to).collect();
    let mut out = Vec::new();
    let mut s = 0;
    for k in 1..j.len() {
        let last = k + 1 == j.len();
        // the new year's size is set at the first joint close of the year
        if !(last || x.r[j[k]].date[..4] != x.r[j[k - 1]].date[..4]) { continue; }
        let e = j[s];
        let (ua, ub) = (point_value(ma, &x.r[e].date)?, point_value(mb, &x.r[e].date)?);
        let q = size * raw1[e] * ua / (raw2[e] * ub);
        let legs = [crate::spread::Leg { qty: 1., px: c1, base: raw1, mult: ua }, crate::spread::Leg { qty: q, px: c2, base: raw2, mult: ub }];
        let why = if last { "still held at the last bar" } else { "hedge re-sized for the new year" };
        out.push(crate::spread::position(&legs, 1., e, j[k], format!("long 1 E-mini S&P and {q:.3} VIX futures; {why}"), last).ok_or_else(|| format!("calculation_unavailable: no price on {}", x.r[e].date))?);
        s = k;
    }
    Ok(out)
}

/// Calendar days from `date` to the third Friday of this or the next March, June, September or December.
fn days_to_expiry(date: &str) -> i64 {
    let today = crate::release::days(date);
    let (mut y, mut m): (i64, i64) = (date[..4].parse().unwrap_or(1970), date[5..7].parse().unwrap_or(1));
    loop {
        if m % 3 == 0 {
            let d15 = crate::release::days(&format!("{y:04}-{m:02}-15"));
            let friday = d15 + (5 - (d15 + 4) % 7).rem_euclid(7);
            if friday >= today { return friday - today; }
        }
        m += 1;
        if m > 12 { m = 1; y += 1; }
    }
}

/// Spread = future - fair-value premium - 100 x DIA, in Dow points; signal at one joint close, traded at the next.
fn ym_basis(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    crate::futures::ctx_market(x).filter(|m| m.sym == "&YM").ok_or("not_testable: this rule runs only in the Norgate &YM context, with DIA as the second leg")?;
    let ym = market("&YM")?;
    let (c, raw) = (&x.c[..], x.series("RAW.Close").ok_or("needs_data: the unadjusted &YM close is not loaded")?);
    let dia = x.series("DIA.Close").ok_or("needs_data: the DIA close is not loaded")?;
    let rate = x.series("DTB3").ok_or("needs_data: DTB3 is not loaded")?;
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let (enter, exit, q) = (g("enter", 20.), g("exit", 0.), g("yield", 2.));
    let j: Vec<usize> = crate::spread::joint(&[c, raw, dia]).into_iter().filter(|&i| i >= from.max(1) && i <= to).collect();
    let spread = |i: usize| { let cash = 100. * dia[i]; raw[i] - cash * (1. + (rate[i - 1] - q) / 100. * days_to_expiry(&x.r[i].date) as f64 / 360.) };
    let make = |ke: usize, kx: usize, dir: f64, open: bool| {
        let e = j[ke];
        let legs = [crate::spread::Leg { qty: 1., px: c, base: raw, mult: point_value(ym, &x.r[e].date)? }, crate::spread::Leg { qty: -500., px: dia, base: dia, mult: 1. }];
        let side = if dir > 0. { "buy the mini-Dow, sell 500 DIA" } else { "sell the mini-Dow, buy 500 DIA" };
        let why = if open { "still open at the last bar" } else { "exit: the spread is back" };
        crate::spread::position(&legs, dir, e, j[kx], format!("{side}; {why}"), open).ok_or_else(|| format!("calculation_unavailable: no price on {}", x.r[e].date))
    };
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64)> = None;
    for k in 0..j.len().saturating_sub(1) {
        let s = spread(j[k]);
        if !s.is_finite() { continue; }
        match pos {
            Some((ke, dir)) if (dir < 0. && s <= exit) || (dir > 0. && s >= -exit) => { if k + 1 > ke { out.push(make(ke, k + 1, dir, false)?); pos = None; } }
            None if s >= enter => pos = Some((k + 1, -1.)),
            None if s <= -enter => pos = Some((k + 1, 1.)),
            _ => {}
        }
    }
    if let Some((ke, dir)) = pos { out.push(make(ke, j.len() - 1, dir, true)?); }
    Ok(out)
}

/// 500 two-year contracts ($100M) against 243.75 ten-year contracts ($24.375M), turned at each policy reversal.
fn curve(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    let ma = crate::futures::ctx_market(x).filter(|m| m.sym == "&ZT").ok_or("not_testable: this rule runs only in the Norgate &ZT context, with &ZN as the second leg")?;
    let mb = crate::futures::MARKETS.iter().find(|m| m.sym == "&ZN").ok_or("needs_data: the &ZN contract is not defined")?;
    let miss = "needs_data: the &ZN leg (back-adjusted and unadjusted close) is not loaded";
    let (c1, raw1) = (&x.c[..], x.series("RAW.Close").ok_or(miss)?);
    let (c2, raw2) = (x.series("&ZN.Close").ok_or(miss)?, x.series("&ZN.RAW.Close").ok_or(miss)?);
    let t = x.series(FED).ok_or("needs_data: FEDTARGET is not loaded")?;
    let rehedge = p.get("rehedge").is_some_and(|v| *v >= 0.5);
    let joint = crate::spread::joint(&[c1, raw1, c2, raw2]);
    // entry bar and side (+1 = long 2-year, short 10-year): the close one joint bar after the announcement
    let m = moves(t);
    let entries: Vec<(usize, f64)> = m.windows(2).filter(|w| w[0].1 != w[1].1).filter_map(|w| {
        let (i, s) = w[1];
        let n = joint.partition_point(|&j| j < i) + usize::from(x.r[i].date.as_str() < "2008-12-16");
        joint.get(n).map(|&k| (k, -s))
    }).filter(|e| e.0 <= to).collect();
    let mut out = Vec::new();
    for (n, &(k, side)) in entries.iter().enumerate() {
        let next = entries.get(n + 1);
        let end = next.map_or_else(|| joint.iter().rev().copied().find(|&j| j <= to).unwrap_or(k), |e| e.0);
        // a position already on at the start of the window is entered at its first joint bar
        let Some(mut e) = joint.iter().copied().find(|&j| j >= k.max(from)) else { break };
        if e >= end { continue; }
        let (t0, mut at) = (t[e], t[e]);
        let mut cuts: Vec<usize> = Vec::new();
        if rehedge { for &j in joint.iter().filter(|&&j| j > e && j < end) { if (t[j] - at).abs() >= 1. - 1e-9 { cuts.push(j); at = t[j]; } } }
        cuts.push(end);
        for (c, &xi) in cuts.iter().enumerate() {
            let d = t[e] - t0;
            let ratio = HEDGE + d * if d < 0. { 0.00475 } else { 0.00425 };
            let (Some(ua), Some(ub)) = (crate::futures::usd_per_point(ma, &x.r[e].date), crate::futures::usd_per_point(mb, &x.r[e].date)) else {
                return Err(format!("needs_data: no contract multiplier on {}", x.r[e].date)) };
            let legs = [crate::spread::Leg { qty: 500., px: c1, base: raw1, mult: ua }, crate::spread::Leg { qty: -ratio * 1000., px: c2, base: raw2, mult: ub }];
            let open = next.is_none() && c + 1 == cuts.len();
            let why = if open { "still open at the last bar" } else if c + 1 == cuts.len() { "exit: policy reversed" } else { "10-year leg re-hedged" };
            let reason = format!("{} (10-year ratio {:.5}); {why}", if side > 0. { "long the curve: buy 2-year, sell 10-year" } else { "short the curve: sell 2-year, buy 10-year" }, ratio);
            out.push(crate::spread::position(&legs, side, e, xi, reason, open).ok_or_else(|| format!("calculation_unavailable: no price on {}", x.r[e].date))?);
            e = xi;
        }
    }
    Ok(out)
}

fn pct(sorted: &[f64], q: f64) -> f64 {
    let n = sorted.len();
    let r = ((q / 100.) * n as f64).ceil().max(1.) as usize;
    sorted[r.min(n) - 1]
}
fn pair(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    if x.r.first().map(|r| r.ticker.as_str()) != Some("SPX") { return Err("not_testable: the Dow / S&P pair runs only in the SPX context, with the Dow Jones Industrial close as the second leg".into()); }
    let dj = x.series(DJ).ok_or("needs_data: the Dow Jones Industrial close (Norgate $DJI) is not loaded in this engine")?;
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let (hi, insample, min_hist) = (g("hi", 95.), g("insample", 0.) >= 0.5, g("min_hist", 252.).round().max(30.) as usize);
    let lo = 100. - hi;
    let j: Vec<usize> = spread::joint(&[&x.c, dj]).into_iter().filter(|&i| i <= to).collect();
    let e: Vec<f64> = j.iter().map(|&i| x.c[i].ln() - (A + B * dj[i].ln())).collect();
    let whole: Vec<f64> = if insample { let mut v: Vec<f64> = j.iter().zip(&e).filter(|(i, _)| **i >= from).map(|(_, v)| *v).collect(); v.sort_by(|a, b| a.total_cmp(b)); v } else { Vec::new() };
    let mut seen: Vec<f64> = Vec::new();
    let mut out = Vec::new();
    let mut pos: Option<(usize, f64, f64)> = None; // bar index into j, dir (+1 long S&P), residual at entry
    let make = |ke: usize, kx: usize, dir: f64, open: bool, why: &str| {
        let side = if dir > 0. { "long the S&P, short the Dow" } else { "short the S&P, long the Dow" };
        let reason = format!("{side} (Dow weighted {B}) at the {} close, residual {:+.4}; {why}", x.r[j[ke]].date, e[ke]);
        spread::rebalanced(&[(&x.c, 1.), (dj, -B)], dir, j[ke], j[kx], reason, open).ok_or_else(|| format!("calculation_unavailable: no price on {}", x.r[j[ke]].date))
    };
    for k in 0..j.len() {
        let i = j[k];
        if i >= from {
            if let Some((ke, dir, _)) = pos {
                if (dir < 0. && e[k] <= 0.) || (dir > 0. && e[k] >= 0.) {
                    out.push(make(ke, k, dir, false, &format!("exit: the residual reached its mean at the {} close", x.r[i].date))?);
                    pos = None;
                    if !insample { let at = seen.partition_point(|v| *v < e[k]); seen.insert(at, e[k]); }
                    continue;
                }
            } else {
                let (u, l) = if insample { if whole.len() < 2 { (f64::NAN, f64::NAN) } else { (pct(&whole, hi), pct(&whole, lo)) } } else if seen.len() >= min_hist { (pct(&seen, hi), pct(&seen, lo)) } else { (f64::NAN, f64::NAN) };
                if e[k] >= u { pos = Some((k, -1., e[k])); } else if e[k] <= l { pos = Some((k, 1., e[k])); }
            }
        }
        if !insample { let at = seen.partition_point(|v| *v < e[k]); seen.insert(at, e[k]); }
    }
    if let Some((ke, dir, _)) = pos { out.push(make(ke, j.len() - 1, dir, true, "still open at the last bar (marked at its close)")?); }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    #[test]
    fn nearest_rank_percentile() { let v: Vec<f64> = (1..=100).map(|i| i as f64).collect(); assert_eq!(pct(&v, 95.), 95.); assert_eq!(pct(&v, 5.), 5.); assert_eq!(pct(&[1., 2., 3.], 95.), 3.); }
    #[test]
    fn stance_needs_two_moves_the_same_way() {
        let t = [6.5, 6.0, 6.0, 5.5, 5.75, 6.0];
        assert_eq!(stance(&t, false), [0., 0., 0., 1., 0., -1.]);
        assert_eq!(stance(&t, true), [0., 1., 1., 1., -1., -1.]);
    }
    #[test]
    fn roll_down_is_decided_at_month_end_on_yesterdays_yields() {
        let month = ["01", "01", "02", "02", "03"];
        let (short, long, t) = ([1.; 5], [2., 2., 0.5, 0.5, 0.5], [3.; 5]);
        assert_eq!(roll_down(&month, &short, &long, &t), [0., 1., 1., 0., 0.]);
    }
    #[test]
    fn expiry_is_the_third_friday_of_the_quarter_month() {
        assert_eq!(days_to_expiry("2006-03-16"), 1); // 17 March 2006
        assert_eq!(days_to_expiry("2006-03-17"), 0);
        assert_eq!(days_to_expiry("2005-11-15"), 31); // 16 December 2005
    }
    #[test]
    fn refused_outside_the_spx_context() {
        let r = vec![crate::Row { ticker: "SPY".into(), date: "2020-01-02".into(), open: 1., high: 1., low: 1., close: 1., volume: None }; 3];
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert(DJ.into(), vec![1.; 3]);
        assert!(positions(ID, &x, 0, 2, &BTreeMap::new()).unwrap().err().unwrap().starts_with("not_testable"));
    }
    /// Dumps the card's positions on the Norgate $SPX / $DJI files (BNSTC_DIR = norgate-us-indices dir, BNSTC_DUMP, optional BNSTC_INSAMPLE=1, BNSTC_FROM / BNSTC_TO dates) for authors/catalog-1214/k4/bnstc_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(dir), Ok(out)) = (std::env::var("BNSTC_DIR"), std::env::var("BNSTC_DUMP")) else { return };
        let rd = |f: &str| -> BTreeMap<String, f64> {
            std::fs::read_to_string(format!("{dir}/{f}")).unwrap().lines().skip(1).filter_map(|l| {
                let c = crate::parse_csv_fields(l);
                let d = c.first()?; let d = (d.len() == 8).then(|| format!("{}-{}-{}", &d[..4], &d[4..6], &d[6..]))?;
                Some((d, crate::parse_csv_number(c.get(6)?).ok()?))
            }).collect()
        };
        let (spx, djm) = (rd("$SPX.csv"), rd("$DJI.csv"));
        let start = std::env::var("BNSTC_FROM").unwrap_or("0000".into());
        let r: Vec<crate::Row> = spx.iter().filter(|(d, _)| d.as_str() >= start.as_str() && d.as_str() <= std::env::var("BNSTC_TO").unwrap_or("9999".into()).as_str()).map(|(d, c)| crate::Row { ticker: "SPX".into(), date: d.clone(), open: *c, high: *c, low: *c, close: *c, volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        x.extra.insert(DJ.into(), r.iter().map(|w| djm.get(&w.date).copied().unwrap_or(f64::NAN)).collect());
        let mut p = BTreeMap::new();
        if std::env::var("BNSTC_INSAMPLE").is_ok() { p.insert("insample".to_string(), 1.); }
        let pos = positions(ID, &x, 0, r.len() - 1, &p).unwrap().unwrap();
        let mut s = String::new();
        for q in &pos { s += &format!("{}\t{}\t{}\t{}\t{:.8}\n", q.dir, r[q.entry_i].date, r[q.exit_i].date, q.open, q.pnl.last().copied().unwrap_or(0.) / q.s0); }
        std::fs::write(out, s).unwrap();
    }
}
