//! John J. Murphy - textbooks. Book ids `jjmtafm` (Technical Analysis of the Financial Markets, 1999; printed = pdf - 37),
//! `jjmita` (Intermarket Technical Analysis, 1991), `jjmvi` (The Visual Investor, 2009). Reading: claude-continuation-20261020/
//! authors/murphy/agents/. Catalogue only: the complete rules the books state are other traders' systems already run in the
//! vault (Donchian's 4-week rule = kftsm_donchian_4wk, the 4-9-18 method = kftsm_4_9_18, double crossovers = kftsm_hh_cross);
//! oscillator signals are described as common practice without exits.
use crate::connors::{sma, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};
use crate::books::pnf::{step, timing, Col};

/// R4 #1234 (lane K4). Demand Index (pdf p.518-520) is not here: the book prints no formula.
const LIVE: &[&str] = &["jjmtafm_fan", "jjmtafm_retrace", "jjmtafm_speedline", "jjmtafm_measured_move", "jjmtafm_bb_target", "jjmtafm_madiff_pullback",
    "jjmtafm_gap_dip", "jjmtafm_keltner_dip", "jjmtafm_crb_bond", "jjmtafm_open_arms", "jjmtafm_open_arms_nse", "pnf_column_ma",
    "jjmtafm_demand_index", "jjmtafm_feb_break", "jjmtafm_silver_jan",
    "jjmtafm_pivot_day"];
const NYSE: &[&str] = &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines", "NYSE_ADV_DEC.AdvVolume", "NYSE_ADV_DEC.DecVolume"];
const NSE: &[&str] = &["NSE_ADV_DEC.Advances", "NSE_ADV_DEC.Declines", "NSE_ADV_DEC.AdvVolume", "NSE_ADV_DEC.DecVolume"];

fn cards() -> Vec<StrategyDef> {
    let d = |id: &'static str, name: &'static str, group: &'static str, needs_series: &'static [&'static str], rules: &'static [&'static str], notes: &'static str|
        StrategyDef { id, name, group, session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series, book: "jjmtafm", rules, notes, claim: None };
    vec![
        d("jjmtafm_fan", "Fan principle: reversal when the third, flatter trendline breaks", "Ch 4 · The Fan Principle (pdf p.112-114)", &[], &[
            "E|'the breaking of the third line is the valid trend reversal signal' (pdf p.113): three rising lines from the low broken in turn = sell; three falling lines from the high = buy",
            "X|The opposite signal closes and reverses. No stop", "F|Signal on the close, filled at the next open"],
            "UNVERIFIED, no result printed. 4 unstated choices (R4 #1234): swings are pivots with 5 bars on each side, the lines start at the extreme since the last signal; no stop; exit on the opposite signal; next-open fill."),
        d("jjmtafm_retrace", "Buy a one-third to two-thirds retracement", "Ch 4 · Percentage retracements (pdf p.123-125, 450)", &[], &[
            "E|In an uptrend buy a pullback of 33-66 % of the prior swing (pdf p.123-125; 40-60 % on p.450 = option); mirror", "X|'If prices move beyond the two-thirds point' the trend is taken as reversed (pdf p.124): no entry on that swing after such a close", "F|Signal on the close, filled at the next open"],
            "UNVERIFIED, no result printed. 3 unstated choices (R4 #1234): swing = pivots with 5 bars on each side, with a higher high than the one before; entry = first close above the prior day's high inside the zone; exit also at the prior swing high."),
        d("jjmtafm_speedline", "Speed resistance lines (two thirds / one third)", "Ch 4 · Speedlines (pdf p.125-128)", &[], &[
            "E|Lines from the start of the trend to two thirds and one third of the height, redrawn at each new high (pdf p.125-126)", "X|Sell when the two-thirds line breaks (option: the one-third line); mirror"],
            "UNVERIFIED, no result printed. 4 unstated choices (R4 #1234): the trend starts at the lowest low of the 60 days before a 60-day closing high; entry on that new high; no stop; exit on the first line."),
        d("jjmtafm_measured_move", "Measured move (swing objective)", "Ch 6 · The Measured Move (pdf p.190-191)", &[], &[
            "E|After a move AB and a correction of one third to one half, enter the resumption (pdf p.190-191); mirror", "X|Target a second leg as long as AB from C"],
            "UNVERIFIED, no result printed. 3 unstated choices (R4 #1234): swings = pivots with 5 bars on each side; resumption = the first close above the high of the C bar; no stop, so besides the target the opposite setup closes the trade."),
        d("jjmtafm_bb_target", "Bollinger bands as targets", "Ch 9 · Using Bollinger Bands as Targets (pdf p.250)", &[], &[
            "E|'if prices bounce off the lower band and cross above the 20 day average, the upper band becomes the upper price target'; mirror", "X|The opposite band, or a cross back through the 20-day average"],
            "UNVERIFIED, no result printed. 2 unstated choices (R4 #1234): the bounce is a touch of the band within 5 days; no stop."),
        d("jjmtafm_madiff_pullback", "Moving-average difference: buy the dip to the zero line", "Ch 10 · Moving average oscillator (pdf p.277-279)", &[], &[
            "E|In an uptrend the shorter average (10) dips back to the longer (50) and turns up: 'an ideal buying area' (pdf p.278); mirror", "X|'If the shorter average crosses below the longer average ... a trend reversal is signaled'"],
            "UNVERIFIED, no result printed. 2 unstated choices (R4 #1234): 'near zero' = the difference is at most a quarter of its peak since the last cross; the turn = a first higher value."),
        d("jjmtafm_gap_dip", "Buy a dip to an upside gap", "Ch 16 · Using price gaps (pdf p.450)", &[], &[
            "E|'Buy a dip to the upper end of the gap or a dip into the gap itself'; mirror", "X|'A protective stop can be placed below the gap'"],
            "UNVERIFIED, no result printed. 3 unstated choices (R4 #1234): upmove = the gap day closes above its 50-day average; the order stays 10 days; a gap the other way closes the trade. The stop is one gap below the entry: about 68 % of fills on NIFTY 50 stocks stop on the entry day (the order is certain, the entry comes first)."),
        d("jjmtafm_keltner_dip", "Keltner channel: buy the pullback to the 20-day average", "Appendix A · Keltner channels (pdf p.524-526)", &[], &[
            "E|After a close above the upper band (20 EMA + 2 ATR(10)) the 20-day average 'should act as support': buy the pullback to it; mirror", "X|A close beyond the other band: 'the negative signal will stay in effect' until then"],
            "UNVERIFIED, no result printed. 2 unstated choices (R4 #1234): no stop; exit on the opposite band signal."),
        d("jjmtafm_crb_bond", "CRB / T-bond ratio", "Ch 17 · Relative strength (pdf p.473-475)", &["CRB_INDEX"], &[
            "E|'When the ratio line is rising ... futures traders would be buying commodity markets and selling bonds' (pdf p.475); run on T-bond futures: short while the ratio rises, long while it falls", "X|Reverse when the ratio crosses to the other side of its 50-day average (our choice)"],
            "UNVERIFIED, no result printed. 2 unstated choices (R4 #1234): rising = the ratio is above its 50-day average; only the bond side is traded. Ratio on the unadjusted bond price; the CRB index ends 2020-09."),
        d("jjmtafm_open_arms", "Open Arms index: cross of its 10-day average · NYSE", "Ch 18 · Open Arms (pdf p.500)", NYSE, &[
            "E|Each of the four parts averaged over 10 days; 'a crossing of its 10-day moving average often signals turning points'; the index runs against the market", "X|Closed and reversed on the opposite cross (our choice)"],
            "UNVERIFIED, no result printed. 1 unstated choice (R4 #1234): the trade is closed and reversed on the opposite cross."),
        d("jjmtafm_open_arms_nse", "Open Arms index: cross of its 10-day average · NSE", "Ch 18 · Open Arms (pdf p.500)", NSE, &[
            "E|The NYSE card on NSE advances, declines and up/down volume", "X|Closed and reversed on the opposite cross (our choice)"],
            "UNVERIFIED declared adaptation (NSE breadth). 1 unstated choice (R4 #1234): exit on the opposite cross."),
        StrategyDef { needs_volume: true, ..d("jjmtafm_demand_index", "Demand Index: cross of zero", "Appendix A · Demand Index (pdf p.517-519, 527)", &[], &[
            "F|'If prices rise: BP = V, SP = V/P. If prices decline: BP = V/P, SP = V' with P = the % change in price times K = 3C / VA, VA = the 10 day average of a two day price range (pdf p.527)",
            "F|'DI is BP/SP ... If BP > SP then DI = SP/BP' (pdf p.527)",
            "E|'When the buying pressure is greater than the selling pressure, the DI is above the zero line' (pdf p.518): buy the cross above zero, sell the cross below it",
            "X|The opposite cross closes and reverses. No stop", "F|Signal on the close, filled at the next open"],
            "UNVERIFIED, no result printed. 3 unstated choices (R4 #1235): the ratio is drawn around zero as +(1 - SP/BP) when buying pressure is larger and -(1 - BP/SP) when selling pressure is larger; exit on the opposite cross; next-open fill. A day without a price change counts as equal pressure. As printed, when P is below 1 (a move under a third of the average two-day range) the sign runs against the price move.") },
        d("jjmtafm_feb_break", "Seasonal grains: the February Break (short)", "Ch 14 · Seasonal cycles (pdf p.417)", &[], &[
            "E|'grain and soybean prices usually drop from late December or early January into February' (pdf p.417): short at the close of the first trading day of January",
            "X|Vault reading of 'into February': cover at the close of the first day on or after 28 February. No stop"],
            "UNVERIFIED, no result printed. 3 unstated choices (R4 #1235): entry day, exit day, and the grains (corn, wheat and soybean futures)."),
        d("jjmtafm_silver_jan", "Seasonal silver: January low into March (long)", "Ch 14 · Seasonal cycles (pdf p.418)", &[], &[
            "E|'Silver has a low in January with higher prices into March' (pdf p.418): buy at the close of the first trading day of January",
            "X|Vault reading of 'into March': sell at the close of the first trading day of March. No stop"],
            "UNVERIFIED, no result printed. 2 unstated choices (R4 #1235): entry day and exit day. Silver futures."),
        d("jjmtafm_pivot_day", "Intraday pivot points: stop at the previous day's high, late stop at today's high", "Ch 16 · The use of intraday pivot points (p.407-408)", &[], &[
            "F|'some traders try to anticipate where a market will close by the use of pivot points' (p.407). 'The idea is to use pivot points only as a timing device when the trader believes a market is topping or bottoming' (p.407)",
            "E|'if the market opens above the previous day's close, but is below the previous day's high, a buy stop is placed above the previous day's high' (p.408); 'No action is generally taken during the first 30 minutes of trading'; mirror for sales",
            "E|'At 35 minutes before the close, if no position has been taken, a buy stop is placed above the current day's high, with a protective stop under today's open' (p.408); mirror",
            "X|'If the buy stop is elected, a protective sell stop is placed below the current day's low' (p.408); mirror",
            "X|'As a final requirement on a buy signal, prices must close above both the previous day's closing price and today's opening price' (p.408): otherwise out at that close; mirror",
            "X|A confirmed position is held with its stop until the stop or an opposite signal (our choice)"],
            "UNVERIFIED, no result printed. 3 unstated choices: (1) after a confirming close the page names no exit: held until the stop or an opposite signal; (2) the orders are placed every day, although the page wants a market the trader believes is topping or bottoming; (3) the late order is placed only on days that met the opening condition. 'Above' / 'under' a level = one tick beyond. The midday time and the narrowing of pivots during the day (p.407-408) have no stated level and are not coded. A stop already passed when trading is first allowed fills at that minute's open; on the entry minute only its close is tested against the protective stop."),
        d("pnf_column_ma", "Point and figure column averages: 10 / 20 column crossover", "Ch 11 · P&F moving averages (pdf p.340)", &[], &[
            "E|'finding an average price for each column ... averaged over 10 and 20 columns. The moving averages are used in the same way as on bar charts'", "X|Stop and reverse on the opposite crossover"],
            "UNVERIFIED, no result printed. 2 unstated choices (R4 #1234): 2.7 % log boxes (one printed example) with a 3-box reversal; next-open fill."),
    ]
}

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, book, why, rules| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status: Status::NotTestable(why), needs_volume: false,
        needs_vix: false, needs_series: &[], book, rules, notes: "Read 2026-10-24 (authors/murphy/agents).", claim: None };
    let mut v = vec![
        d("jjmtafm_weekly_rule", "Donchian 4 week rule (continuous)", "Ch 9 · The Weekly Rule (p.215-217)", "jjmtafm",
          "Duplicate of kftsm_donchian_4wk (live) (Murphy p.215-217; Kaufman p.177); Murphy reports it, he did not devise it, so it has no separate card result",
          &["E|\"Cover short positions and buy long whenever the price exceeds the highs of the four preceding full calendar weeks\" (p.216)", "X|\"Liquidate long positions and sell short whenever the price falls below the lows of the four preceding full calendar weeks\" (p.216)"]),
        d("jjmtafm_4_9_18", "4-9-18-day moving average method", "Ch 9 (p.204-206)", "jjmtafm",
          "Duplicate of kftsm_4_9_18 (live) (Murphy p.204-206), so it has no separate card result", &["E|4-day crosses above the 9 and 18 = buy alert; the 9 then crossing above the 18 confirms (p.205)"]),
        d("jjmtafm_crossovers", "Double moving-average crossovers (5/20, 10/40, 4/9, 9/18)", "Ch 9 (p.203-204, 221)", "jjmtafm",
          "Duplicate of kftsm_hh_cross: the generic double crossover runs in the vault as kftsm_hh_cross with these periods (Murphy p.203-204, 221), so it has no separate card result", &["E|Buy when the shorter average crosses above the longer; sell when it crosses below (p.203)"]),
        d("jjmtafm_oscillators", "RSI 70/30 and stochastic crossings, MACD", "Ch 10 (p.239-256)", "jjmtafm",
          "rules not fully defined: described as what 'many traders' do ('a crossing back above the 30 line ... is taken by many traders as a confirmation', p.245), with no exit or position rule (Ch 10, p.239-256)",
          &["E|RSI crossing back above 30 = buy, back under 70 = sell (p.245)"]),
        d("jjmita_intermarket", "Intermarket ratio and stochastics signals (CRB, bonds, dollar, stocks)", "Intermarket Technical Analysis", "jjmita",
          "needs CRB, bond and dollar series and reads the relationships on charts", &["F|Buy signals in the CRB Index are bearish for bonds; read ratio charts"]),
        d("jjmvi_signals", "Indicator signals on ETF charts", "The Visual Investor", "jjmvi",
          "the same textbook signals as Technical Analysis of the Financial Markets, explained on charts (the one fully defined rule, the 13/34 EMA crossover of pp.99, 106-107, is the separate live card jjmvi_ema1334)", &["E|Moving-average, RSI, stochastic and MACD crossings"]),
    ];
    v.extend(cards());
    v
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if LIVE.contains(&id) { return Some(("jjm_ta", "Murphy, Technical Analysis of the Financial Markets", cards().into_iter().find(|c| c.id == id)?.name)); }
    (id.starts_with("jjmtafm_") || id.starts_with("jjmita_") || (id.starts_with("jjmvi_") && id != "jjmvi_ema1334")).then_some(("jjm_nt", "Murphy textbook rules (held)", "-"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if !LIVE.contains(&id) { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(match id {
        "jjmtafm_feb_break" => vec![p("in_day", "Enter: first close on or after this day of January", 1., 1., 31., 1.), p("out_day", "Cover: first close on or after this day of February", 28., 1., 28., 1.)],
        "jjmtafm_silver_jan" => vec![p("in_day", "Enter: first close on or after this day of January", 1., 1., 31., 1.), p("out_day", "Sell: first close on or after this day of March", 1., 1., 31., 1.)],
        "jjmtafm_retrace" => vec![p("lo", "Smallest retracement, percent (p.450: 40)", 33., 20., 50., 1.), p("hi", "Largest retracement, percent (p.450: 60)", 66., 50., 80., 1.)],
        "jjmtafm_speedline" => vec![p("line", "Exit line: 2 = two thirds, 1 = one third", 2., 1., 2., 1.)],
        "jjmtafm_madiff_pullback" => vec![p("fast", "Shorter average, days (50 = 10 weeks)", 10., 5., 50., 5.), p("slow", "Longer average, days (200 = 40 weeks)", 50., 20., 200., 10.)],
        "pnf_column_ma" => vec![p("box", "Box, percent (log chart)", 2.7, 0.5, 10., 0.1)],
        _ => vec![],
    })
}

/// p.407-408. Buy side shown; `d` = -1 mirrors it. One entry a day, one position at a time.
fn pivot_day(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    if x.minutes.is_none() { return vec![]; }
    let tick = x.market_tick();
    let done = |d: f64, e: usize, ep: f64, i: usize, xp: f64, why: &str, open: bool| { let mut t = crate::intraday::day_trade(d, e, ep, i, xp, why, "stop", open); t.signal_i = e; t };
    let (mut out, mut pos) = (vec![], None::<(f64, usize, f64, f64)>); // direction, entry bar, entry price, stop
    for i in from.max(1)..=to {
        let m = crate::intraday_w2b::full_day(x, i).unwrap_or_default();
        let Some(open) = m.first().map(|z| (z.m, z.o)) else {
            // no usable minutes: the resting protective stop is still tested on the daily bar
            if let Some((d, e, ep, stop)) = pos {
                if d * (stop - if d > 0. { x.l[i] } else { x.h[i] }) >= -1e-9 { out.push(done(d, e, ep, i, if d > 0. { x.o[i].min(stop) } else { x.o[i].max(stop) }, "stop", false)); pos = None; }
            }
            continue;
        };
        let t = &x.r[i].ticker;
        let start = crate::intraday::session_open(t, &x.r[i].date);
        let close = if !t.starts_with("NIFTY") && crate::nyse_early::early_close(&x.r[i].date) { 13 * 60 } else { crate::intraday_ep::session_close(t) };
        let (ph, pl, pc) = (x.h[i - 1], x.l[i - 1], x.c[i - 1]);
        let side = if open.1 > pc && open.1 < ph { 1. } else if open.1 < pc && open.1 > pl { -1. } else { 0. };
        let late_from = if crate::intraday::forced(i) { crate::intraday::late_bar(i).unwrap_or(0) } else { 0 };
        let (mut hi, mut lo) = (f64::MIN, f64::MAX); // of the minutes already over
        let (mut order, mut late, mut entered) = ((side != 0.).then(|| if side > 0. { ph + tick } else { pl - tick }), false, false);
        for z in &m {
            if !late && z.m + 35 >= close {
                late = true;
                if !entered && side != 0. && hi > f64::MIN { order = Some(if side > 0. { hi + tick } else { lo - tick }); }
            }
            if z.m >= late_from {
                // prices turned so that "up" is the direction of the order or of the position
                let up = |d: f64, v: f64| if d > 0. { v >= -1e-9 } else { -v >= -1e-9 };
                let armed = order.filter(|_| !entered && z.m >= start + 30);
                let hit = armed.filter(|&lv| up(side, if side > 0. { z.h } else { z.l } - lv));
                // already in that direction: today's signal is taken
                if hit.is_some() && pos.is_some_and(|p| p.0 == side) { entered = true; }
                if let Some((d, e, ep, stop)) = pos {
                    // an opposite order nearer than the stop takes the position out first
                    let level = match armed { Some(lv) if side == -d => if d > 0. { stop.max(lv) } else { stop.min(lv) }, _ => stop };
                    if up(d, level - if d > 0. { z.l } else { z.h }) {
                        let px = if d > 0. { z.o.min(level) } else { z.o.max(level) };
                        out.push(done(d, e, ep, i, px, if hit.is_some() && side == -d && level != stop { "opposite signal" } else { "stop" }, false));
                        pos = None;
                    }
                }
                if let (Some(lv), None, false) = (hit, pos, entered) {
                    let px = if side > 0. { z.o.max(lv) } else { z.o.min(lv) };
                    // late order: under today's open; first order: under the day's low so far
                    let under = if late { open.1 } else if side > 0. { lo.min(z.o) } else { hi.max(z.o) };
                    let stop = under - side * tick;
                    entered = true;
                    if up(side, stop - z.c) { out.push(done(side, i, px, i, stop, "stop on the entry minute", false)); }
                    else { pos = Some((side, i, px, stop)); }
                }
            }
            hi = hi.max(z.h); lo = lo.min(z.l);
        }
        // the closing requirement, on the entry day only
        if let Some((d, e, ep, _)) = pos.filter(|p| p.1 == i) {
            let c = x.c[i];
            if !(d * (c - pc) > 0. && d * (c - open.1) > 0.) { out.push(done(d, e, ep, i, c, "close did not confirm", false)); pos = None; }
        }
    }
    if let Some((d, e, ep, _)) = pos { out.push(done(d, e, ep, to, x.c[to], "open", true)); }
    out
}

/// One position at a time; `px` is the fill on bar `i`.
struct Book<'a, 'r> { x: &'a Ctx<'r>, from: usize, out: Vec<Trade>, pos: Option<(f64, usize, f64)> }
impl Book<'_, '_> {
    fn dir(&self) -> f64 { self.pos.map_or(0., |p| p.0) }
    fn open(&mut self, d: f64, i: usize, px: f64) { if i >= self.from && self.pos.is_none() { self.pos = Some((d, i, px)); } }
    fn close(&mut self, i: usize, px: f64, why: &str, next: bool) {
        if let Some((d, e, p)) = self.pos.take() {
            self.out.push(Trade { dir: d, legs: vec![Leg { i: e, px: p, w: 1. }], exit_i: i, exit_px: px, reason: why.into(), entry_kind: "open",
                signal_i: i - next as usize, open: false, exits: vec![] });
        }
    }
    fn finish(mut self, to: usize) -> Vec<Trade> {
        if self.pos.is_some() {
            self.close(to, self.x.c[to], "open", false);
            if let Some(t) = self.out.last_mut() { t.open = true; }
        }
        self.out
    }
}

/// Pivot confirmed on bar `i`: bar i-k is the lowest (d = +1) or highest (d = -1) of the k bars on each side.
fn pivot(x: &Ctx, i: usize, k: usize, d: f64) -> Option<(usize, f64)> {
    if i < 2 * k { return None; }
    let v = |j: usize| if d > 0. { x.l[j] } else { -x.h[j] };
    let m = i - k;
    ((m - k..m).all(|j| v(j) > v(m)) && (m + 1..=i).all(|j| v(j) >= v(m))).then(|| (m, d * v(m)))
}

fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2. / (n as f64 + 1.);
    let mut e = f64::NAN;
    v.iter().map(|&x| { e = if e.is_finite() { e + a * (x - e) } else { x }; e }).collect()
}

/// Desired direction per bar for the fan card (0 = no new signal).
fn fan(x: &Ctx, to: usize) -> Vec<i8> {
    let mut want = vec![0i8; x.r.len()];
    // per side (d = +1: rising lines under an uptrend, a break sells): origin, current line (second point, slope, broken), lines broken
    let mut side = [(0usize, None::<(usize, f64, bool)>, 0u8); 2];
    for i in 1..=to {
        for (s, d) in [(0usize, 1.0f64), (1, -1.0)] {
            // mirrored low: the price for d = +1, minus the high for d = -1
            let low = |j: usize| if d > 0. { x.l[j] } else { -x.h[j] };
            let (origin, mut line, mut broken) = side[s];
            if low(i) <= low(origin) { side[s] = (i, None, 0); continue; }
            if let Some((j, m, false)) = line {
                if d * x.c[i] < low(origin) + m * (i - origin) as f64 {
                    broken += 1;
                    line = Some((j, m, true));
                    if broken == 3 { want[i] = if d > 0. { -1 } else { 1 }; side[s] = (i, None, 0); continue; }
                }
            }
            if let Some((j, v)) = pivot(x, i, 5, d) {
                if j > origin {
                    let m = (d * v - low(origin)) / (j - origin) as f64;
                    // an unbroken line stays; the successor of a broken one is a later pivot with a flatter slope
                    if m > 0. && line.map_or(true, |(b, old, gone)| gone && j > b && m < old) { line = Some((j, m, false)); }
                }
            }
            side[s] = (origin, line, broken);
        }
    }
    want
}

fn column_ma(x: &Ctx, to: usize, box_pct: f64) -> Vec<i8> {
    let q = (1. + box_pct / 100.).ln();
    let (up, down) = (|p: f64| (p.ln() / q + 1e-9).floor() as i64, |p: f64| (p.ln() / q - 1e-9).ceil() as i64);
    let mean = |c: &Col| (c.lo..=c.hi).map(|k| (k as f64 * q).exp()).sum::<f64>() / (c.hi - c.lo + 1) as f64;
    let mut want = vec![0i8; x.r.len()];
    let mut cols: Vec<Col> = Vec::new();
    for i in 0..=to {
        if !(x.h[i] > 0. && x.l[i] > 0.) { continue; }
        if cols.is_empty() { let k = down(x.l[i]); cols.push(Col { up: true, lo: k, hi: k }); }
        step(&mut cols, up(x.h[i]), down(x.l[i]));
        if cols.len() < 20 { continue; }
        let avg = |n: usize| cols[cols.len() - n..].iter().map(&mean).sum::<f64>() / n as f64;
        let (a, b) = (avg(10), avg(20));
        want[i] = if a > b { 1 } else if a < b { -1 } else { 0 };
    }
    want
}

/// Sibbett's Demand Index as printed on pdf p.527, drawn around zero (the scaling is our choice).
/// Shared with Greening test 02 (dgmf.rs).
pub(super) fn demand_index(x: &Ctx) -> Vec<f64> {
    let n = x.c.len();
    let range2: Vec<f64> = (0..n).map(|i| { let j = i.saturating_sub(1); x.h[i].max(x.h[j]) - x.l[i].min(x.l[j]) }).collect();
    let va = sma(&range2, 10);
    (0..n).map(|i| {
        let Some(v) = x.r[i].volume.filter(|&v| v > 0.) else { return f64::NAN };
        if i == 0 || !va[i].is_finite() || !(va[i] > 0.) { return f64::NAN; }
        let chg = x.c[i] - x.c[i - 1];
        let p = (chg / x.c[i - 1]).abs() * 3. * x.c[i] / va[i];
        if chg == 0. || !(p > 0.) { return 0.; }
        let (bp, sp) = if chg > 0. { (v, v / p) } else { (v / p, v) };
        if bp > sp { 1. - sp / bp } else { -(1. - bp / sp) }
    }).collect()
}
fn zero_cross(di: &[f64]) -> Vec<i8> {
    let mut want = vec![0i8; di.len()];
    let mut side = 0i8;
    for (i, &v) in di.iter().enumerate() {
        let s = if v > 0. { 1 } else if v < 0. { -1 } else { 0 };
        if s != 0 { if side != 0 && s != side { want[i] = s; } side = s; }
    }
    want
}
/// One trade a year: in at the close of the first January day on or after `in_day`, out at the close of the first day on or after `out_month`/`out_day`.
fn seasonal(x: &Ctx, from: usize, to: usize, d: f64, in_day: f64, out_month: u32, out_day: f64) -> Vec<Trade> {
    let md = |i: usize| (x.r[i].date.get(5..7).and_then(|s| s.parse::<u32>().ok()).unwrap_or(0), x.r[i].date.get(8..10).and_then(|s| s.parse::<u32>().ok()).unwrap_or(0));
    let mut out = vec![];
    let mut pos: Option<(usize, f64)> = None;
    let close = |e: usize, px: f64, i: usize, why: &str, open: bool| Trade { dir: d, legs: vec![crate::connors::Leg { i: e, px, w: 1. }], exit_i: i, exit_px: x.c[i], reason: why.into(), entry_kind: "close", signal_i: i, open, exits: vec![] };
    for i in from.max(1)..=to {
        let ((m, day), (pm, pday)) = (md(i), md(i - 1));
        if let Some((e, px)) = pos {
            if m > out_month || (m == out_month && day as f64 >= out_day) { out.push(close(e, px, i, "season over", false)); pos = None; }
        } else if m == 1 && day as f64 >= in_day && (pm != 1 || (pday as f64) < in_day) {
            pos = Some((i, x.c[i]));
        }
    }
    if let Some((e, px)) = pos { out.push(close(e, px, to, "open", true)); }
    out
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !LIVE.contains(&id) || from >= to || to >= x.r.len() { return None; }
    if id == "jjmtafm_pivot_day" { return Some(pivot_day(x, from, to)); }
    // the ratio is against the bond market: no other contract
    if id == "jjmtafm_crb_bond" && crate::futures::ctx_market(x).map_or(true, |m| m.sym != "&ZB") { return Some(vec![]); }
    let g = |k: &str, v: f64| p.get(k).copied().unwrap_or(v);
    let next_open = |want: &[i8], why: &str| timing(x, from, to, want, true, why, true);
    let n = x.r.len();
    match id {
        "jjmtafm_fan" => return Some(next_open(&fan(x, to), "third fan line broken the other way")),
        "jjmtafm_demand_index" => return Some(next_open(&zero_cross(&demand_index(x)), "Demand Index crossed zero")),
        "jjmtafm_feb_break" => return Some(seasonal(x, from, to, -1.0, g("in_day", 1.), 2, g("out_day", 28.))),
        "jjmtafm_silver_jan" => return Some(seasonal(x, from, to, 1.0, g("in_day", 1.), 3, g("out_day", 1.))),
        "pnf_column_ma" => return Some(next_open(&column_ma(x, to, g("box", 2.7)), "column averages crossed")),
        "jjmtafm_open_arms" | "jjmtafm_open_arms_nse" => {
            let names = if id.ends_with("_nse") { NSE } else { NYSE };
            let s: Vec<&[f64]> = names.iter().filter_map(|k| x.series(k)).collect();
            if s.len() != 4 { return Some(vec![]); }
            let m: Vec<Vec<f64>> = s.iter().map(|v| sma(v, 10)).collect();
            let oa: Vec<f64> = (0..n).map(|i| (m[0][i] / m[1][i]) / (m[2][i] / m[3][i])).collect();
            let avg = sma(&oa, 10);
            let mut want = vec![0i8; n];
            for i in 1..n {
                if oa[i] < avg[i] && oa[i - 1] >= avg[i - 1] { want[i] = 1; }
                if oa[i] > avg[i] && oa[i - 1] <= avg[i - 1] { want[i] = -1; }
            }
            return Some(next_open(&want, "Open Arms crossed its average"));
        }
        "jjmtafm_crb_bond" => {
            let (Some(crb), Some(raw)) = (x.series("CRB_INDEX"), x.series("RAW.Close")) else { return Some(vec![]) };
            let ratio: Vec<f64> = (0..n).map(|i| crb[i] / raw[i]).collect();
            let avg = sma(&ratio, 50);
            let want: Vec<i8> = (0..n).map(|i| if ratio[i] > avg[i] { -1 } else if ratio[i] < avg[i] { 1 } else { 0 }).collect();
            return Some(next_open(&want, "ratio crossed its 50-day average"));
        }
        _ => {}
    }
    let mut b = Book { x, from, out: vec![], pos: None };
    let ma20 = sma(&x.c, 20);
    match id {
        "jjmtafm_retrace" | "jjmtafm_measured_move" => {
            let measured = id == "jjmtafm_measured_move";
            let (lo, hi) = if measured { (1. / 3., 0.5) } else { (g("lo", 33.) / 100., g("hi", 66.) / 100.) };
            // pivots per side: [lows, highs] as (bar, price)
            let mut pv: [Vec<(usize, f64)>; 2] = [vec![], vec![]];
            let (mut used, mut want, mut goal) = ([usize::MAX; 2], 0.0f64, (f64::NAN, f64::NAN));
            for i in 0..=to {
                if want != 0. {
                    if b.dir() == -want { b.close(i, x.o[i], "opposite setup", true); }
                    b.open(want, i, x.o[i]);
                    want = 0.;
                }
                // the entry day is tested too (R4 #1245 (7)): the entry at the open comes first
                if b.dir() != 0. {
                    let d = b.dir();
                    let (target, fail) = goal;
                    if d * (if d > 0. { x.h[i] } else { x.l[i] } - target) >= 0. {
                        b.close(i, if d * (x.o[i] - target) >= 0. { x.o[i] } else { target }, "target", false);
                    } else if !measured && b.pos.map_or(false, |p| p.1 < i) && d * (x.c[i] - fail) < 0. && i + 1 <= to {
                        b.close(i + 1, x.o[i + 1], "retraced past the zone", true);
                    }
                }
                for (s, d) in [(0usize, 1.0), (1, -1.0)] { if let Some(q) = pivot(x, i, 5, d) { pv[s].push(q); } }
                if i == 0 || i + 1 > to { continue; }
                for (s, d) in [(0usize, 1.0f64), (1, -1.0)] {
                    if b.dir() == d { continue; }
                    let (starts, ends) = (&pv[s], &pv[1 - s]);
                    // B = the latest far pivot, A = the last start pivot before it
                    let Some(&(bi, bv)) = ends.last() else { continue };
                    let Some(&(_, av)) = starts.iter().rev().find(|q| q.0 < bi) else { continue };
                    let leg = d * (bv - av);
                    if !(leg > 0.) || used[s] == bi { continue; }
                    let trigger = if measured {
                        let Some(&(ci, cv)) = starts.iter().rev().find(|q| q.0 > bi) else { continue };
                        let depth = d * (bv - cv) / leg;
                        (depth >= lo && depth <= hi && d * (x.c[i] - if d > 0. { x.h[ci] } else { x.l[ci] }) > 0.).then(|| (cv + d * leg, cv))
                    } else {
                        // uptrend: B is beyond the far pivot before it
                        let trend = ends.len() >= 2 && d * (bv - ends[ends.len() - 2].1) > 0.;
                        let depth = d * (bv - x.c[i]) / leg;
                        // p.124: a move beyond the two-thirds point is a reversal, so that swing is not bought later
                        let fail = bv - d * hi * leg;
                        let held = (bi + 1..=i).all(|k| d * (x.c[k] - fail) >= 0.);
                        (trend && held && depth >= lo && depth <= hi && d * (x.c[i] - if d > 0. { x.h[i - 1] } else { x.l[i - 1] }) > 0.).then(|| (bv, fail))
                    };
                    if let Some(t) = trigger { (want, goal, used[s]) = (d, t, bi); break; }
                }
            }
        }
        "jjmtafm_speedline" => {
            let share = if g("line", 2.) < 1.5 { 1. / 3. } else { 2. / 3. };
            let mut t = (0usize, 0.0f64, 0usize, 0.0f64); // start bar and price, latest extreme bar and price
            let (mut want, mut out_next) = (0.0f64, false);
            for i in 1..=to {
                if out_next { b.close(i, x.o[i], "speed line broken", true); out_next = false; }
                if want != 0. { b.close(i, x.o[i], "new trend the other way", true); b.open(want, i, x.o[i]); want = 0.; }
                let d = b.dir();
                if d != 0. {
                    let far = if d > 0. { x.h[i] } else { x.l[i] };
                    if d * (far - t.3) > 0. { (t.2, t.3) = (i, far); }
                    let line = t.1 + share * (t.3 - t.1) * (i - t.0) as f64 / (t.2.max(t.0 + 1) - t.0) as f64;
                    if i > t.2 && d * (x.c[i] - line) < 0. && i + 1 <= to { out_next = true; }
                }
                if i < 60 || i + 1 > to { continue; }
                for (d, up) in [(1.0f64, true), (-1.0, false)] {
                    let new = x.c[i - 60..i].iter().all(|&c| d * (x.c[i] - c) > 0.);
                    if new && (b.dir() != d || out_next) {
                        let at = (i - 60..i).min_by(|&a, &c| if up { x.l[a].total_cmp(&x.l[c]) } else { x.h[c].total_cmp(&x.h[a]) }).unwrap();
                        (want, t) = (d, (at, if up { x.l[at] } else { x.h[at] }, i, if up { x.h[i] } else { x.l[i] }));
                    }
                }
            }
        }
        "jjmtafm_bb_target" => {
            let band: Vec<f64> = (0..n).map(|i| if i < 19 { f64::NAN } else { 2. * (x.c[i - 19..=i].iter().map(|c| (c - ma20[i]).powi(2)).sum::<f64>() / 20.).sqrt() }).collect();
            let (mut want, mut out_next) = (0.0f64, false);
            for i in 25..=to {
                if out_next { b.close(i, x.o[i], "crossed the 20-day average", true); out_next = false; }
                if want != 0. { b.close(i, x.o[i], "opposite bounce", true); b.open(want, i, x.o[i]); want = 0.; }
                let d = b.dir();
                if d != 0. {
                    let target = ma20[i - 1] + d * band[i - 1];
                    if d * (if d > 0. { x.h[i] } else { x.l[i] } - target) >= 0. {
                        b.close(i, if d * (x.o[i] - target) >= 0. { x.o[i] } else { target }, "target: opposite band", false);
                    } else if d * (x.c[i] - ma20[i]) < 0. && i + 1 <= to { out_next = true; }
                }
                if i + 1 > to { continue; }
                for d in [1.0f64, -1.0] {
                    let cross = d * (x.c[i] - ma20[i]) > 0. && d * (x.c[i - 1] - ma20[i - 1]) <= 0.;
                    let bounce = (i - 4..=i).any(|j| d * (if d > 0. { x.l[j] } else { x.h[j] } - (ma20[j] - d * band[j])) <= 0.);
                    if cross && bounce && b.dir() != d { want = d; }
                }
            }
        }
        "jjmtafm_madiff_pullback" => {
            let (fast, slow) = (g("fast", 10.) as usize, g("slow", 50.) as usize);
            let (f, s) = (sma(&x.c, fast), sma(&x.c, slow));
            let (mut peak, mut near, mut want, mut out_next) = (0.0f64, false, 0.0f64, false);
            for i in slow..=to {
                if out_next { b.close(i, x.o[i], "averages crossed", true); out_next = false; }
                if want != 0. { b.open(want, i, x.o[i]); want = 0.; }
                let (v, prev) = (f[i] - s[i], f[i - 1] - s[i - 1]);
                if !prev.is_finite() { continue; }
                if v * prev <= 0. { (peak, near) = (0., false); }
                if b.dir() != 0. && b.dir() * v < 0. && i + 1 <= to { out_next = true; }
                let d = v.signum();
                peak = peak.max(v.abs());
                if v.abs() <= 0.25 * peak { near = true; }
                if near && d * (v - prev) > 0. && i + 1 <= to {
                    if b.dir() == 0. || out_next { want = d; }
                    (peak, near) = (v.abs(), false);
                }
            }
        }
        "jjmtafm_gap_dip" => {
            let ma50 = sma(&x.c, 50);
            let mut orders: [Option<(usize, f64, f64)>; 2] = [None, None]; // gap bar, limit (near end), stop (far end)
            let mut stop = f64::NAN;
            for i in 50..=to {
                if b.dir() != 0. {
                    let d = b.dir();
                    if d * (if d > 0. { x.l[i] } else { x.h[i] } - stop) <= 0. { b.close(i, if d * (x.o[i] - stop) <= 0. { x.o[i] } else { stop }, "stop beyond the gap", false); }
                }
                for (s, d) in [(0usize, 1.0f64), (1, -1.0)] {
                    let Some((g0, limit, far)) = orders[s] else { continue };
                    if i > g0 + 10 { orders[s] = None; continue; }
                    let extreme = if d > 0. { x.l[i] } else { x.h[i] };
                    if i > g0 && d * (extreme - limit) <= 0. {
                        orders[s] = None;
                        // opening beyond the far end: the gap is gone
                        if b.dir() == 0. && i >= from && d * (x.o[i] - far) > 0. {
                            b.open(d, i, if d * (x.o[i] - limit) <= 0. { x.o[i] } else { limit });
                            stop = far;
                            if d * (extreme - far) <= 0. { b.close(i, far, "stop beyond the gap", false); }
                        }
                    }
                }
                for (s, d) in [(0usize, 1.0f64), (1, -1.0)] {
                    let (near, far) = if d > 0. { (x.l[i], x.h[i - 1]) } else { (x.h[i], x.l[i - 1]) };
                    if d * (near - far) > 0. && d * (x.c[i] - ma50[i]) > 0. {
                        orders[s] = Some((i, near, far));
                        orders[1 - s] = None;
                        if b.dir() == -d && i + 1 <= to { b.close(i + 1, x.o[i + 1], "gap the other way", true); }
                    }
                }
            }
        }
        "jjmtafm_keltner_dip" => {
            let mid = ema(&x.c, 20);
            let tr: Vec<f64> = (0..n).map(|i| if i == 0 { x.h[0] - x.l[0] } else { x.h[i].max(x.c[i - 1]) - x.l[i].min(x.c[i - 1]) }).collect();
            let atr = sma(&tr, 10);
            let (mut armed, mut trend, mut out_next) = (false, 0.0f64, false);
            for i in 21..=to {
                if out_next { b.close(i, x.o[i], "close beyond the other band", true); out_next = false; }
                if armed && b.dir() == 0. {
                    let limit = mid[i - 1];
                    if trend * (if trend > 0. { x.l[i] } else { x.h[i] } - limit) <= 0. {
                        b.open(trend, i, if trend * (x.o[i] - limit) <= 0. { x.o[i] } else { limit });
                        armed = false;
                    }
                }
                let d = if x.c[i] > mid[i] + 2. * atr[i] { 1. } else if x.c[i] < mid[i] - 2. * atr[i] { -1. } else { continue };
                if b.dir() == -d && i + 1 <= to { out_next = true; }
                // one pullback per band signal: re-armed by a new close beyond the band while flat
                if d != trend || b.dir() == 0. { (trend, armed) = (d, true); }
            }
        }
        _ => {}
    }
    Some(b.finish(to))
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "jjmtafm" && LIVE.contains(&def.id) && !["jjmtafm_crb_bond", "jjmtafm_feb_break", "jjmtafm_silver_jan", "jjmtafm_pivot_day"].contains(&def.id),
    label: "Murphy states these tools for any market; indices, ETFs and stocks run them as printed. UNVERIFIED (no printed result).",
    basis: "Murphy, Technical Analysis of the Financial Markets (1999), pdf p.112-526",
};

pub const ADMISSION_PIVOT: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "jjmtafm" && def.id == "jjmtafm_pivot_day",
    label: "Murphy's intraday pivot-point rule, run on the 1-minute bars of SPY and on the NIFTY 50 near-month futures minutes (FUT1). UNVERIFIED (no printed result).",
    basis: "Murphy, Technical Analysis of the Financial Markets (1999), p.407-408; independent check authors/code-k5cr/pivot_ref.py",
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_live_card_is_catalogued_and_has_params() {
        let ids: Vec<&str> = cards().iter().map(|c| c.id).collect();
        assert_eq!(ids.len(), LIVE.len());
        assert!(LIVE.iter().all(|id| ids.contains(id) && params(id).is_some()));
    }
    #[test]
    fn every_price_card_trades_and_its_trades_are_in_order() {
        // two swings and a slow drift, so that trends, pullbacks and gaps all occur
        let r: Vec<crate::Row> = (0..1500usize).map(|i| {
            let c = |i: usize| { let t = i as f64; 100. + 0.02 * t + 25. * (t / 90.).sin() + 6. * (t / 11.).sin() + if i % 37 == 0 { 4. } else { 0. } };
            let (o, c) = (c(i.saturating_sub(1)), c(i));
            crate::Row { ticker: "T".into(), date: format!("{:04}-{:02}-{:02}", 2000 + i / 336, 1 + i / 28 % 12, 1 + i % 28), open: o, high: o.max(c) + 0.5, low: o.min(c) - 0.5, close: c, volume: Some(1000.) }
        }).collect();
        let x = Ctx::new(&r, &r, &[]);
        // a fast wiggle on a steady trend: the two averages narrow without crossing; bars open at the close, so they can gap
        let w: Vec<crate::Row> = r.iter().enumerate().map(|(i, row)| {
            let c = |i: usize| { let t = i as f64; 100. + 0.3 * t + 20. * (t / 150.).sin() + 6. * (t / 3.).sin() };
            let c = c(i);
            crate::Row { ticker: "T".into(), date: row.date.clone(), open: c, high: c + 0.5, low: c - 0.5, close: c, volume: Some(1000.) }
        }).collect();
        let wx = Ctx::new(&w, &w, &[]);
        // many three-box reversals: the column averages need 20 point-and-figure columns (80 here, 12 on the series above)
        let p: Vec<crate::Row> = r.iter().enumerate().map(|(i, row)| {
            let c = |i: usize| { let t = i as f64; 100. * (0.5 * (t / 200.).sin() + 0.15 * (t / 6.).sin()).exp() };
            let (o, c) = (c(i.saturating_sub(1)), c(i));
            crate::Row { ticker: "T".into(), date: row.date.clone(), open: o, high: o.max(c) + 0.5, low: o.min(c) - 0.5, close: c, volume: Some(1000.) }
        }).collect();
        let px = Ctx::new(&p, &p, &[]);
        for id in LIVE.iter().filter(|id| !id.contains("open_arms") && !id.contains("crb") && **id != "jjmtafm_pivot_day") {
            let x = if *id == "pnf_column_ma" { &px } else if ["jjmtafm_madiff_pullback", "jjmtafm_gap_dip"].contains(id) { &wx } else { &x };
            let t = run(id, x, 0, r.len() - 1, &Params::new()).unwrap();
            assert!(!t.is_empty(), "{id}");
            assert!(t.windows(2).all(|w| w[0].exit_i <= w[1].legs[0].i), "{id}");
            assert!(t.iter().all(|t| t.legs[0].i <= t.exit_i && t.exit_px.is_finite() && t.legs[0].px.is_finite()), "{id}");
        }
    }
    /// One SPY day after a day with high 101, low 99, close 100. Minutes from 09:30.
    fn pivot(bars: &[(u16, f64, f64, f64, f64)], close: f64) -> Vec<Trade> {
        let row = |d: &str, c: f64| crate::Row { ticker: "SPY".into(), date: d.into(), open: 100., high: 101., low: 99., close: c, volume: None };
        let rows: &'static [crate::Row] = Box::leak(vec![row("2020-01-07", 100.), row("2020-01-08", close)].into_boxed_slice());
        let mut x = Ctx::new(rows, rows, &[]);
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("jjmpiv{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        let head = "Date,Time,Open,High,Low,Close\n";
        let body: String = bars.iter().map(|b| format!("2020-01-08,{:02}:{:02},{},{},{},{}\n", b.0 / 60, b.0 % 60, b.1, b.2, b.3, b.4)).collect();
        std::fs::write(dir.join("T.m1idx.csv"), format!("Date,offset,bytes\n2020-01-08,{},{}\n", head.len(), body.len())).unwrap();
        std::fs::write(dir.join("T.m1.csv"), format!("{head}{body}")).unwrap();
        x.minutes = Some(Box::leak(Box::new(crate::intraday::Minutes::load(dir.to_str().unwrap(), "T").unwrap())));
        pivot_day(&x, 0, 1)
    }

    #[test]
    fn pivot_stop_waits_thirty_minutes_and_the_close_must_confirm() {
        // opens between the prior close and high; the early break is ignored, the 10:00 one fills at 101.01, stop under the low 99.8
        let day = [(570, 100.5, 101.5, 99.8, 100.6), (600, 100.8, 101.2, 100.7, 101.1), (700, 101.1, 102., 101., 101.9)];
        let t = pivot(&day, 101.9);
        assert_eq!((t.len(), t[0].dir, t[0].open), (1, 1., true));
        assert!((t[0].legs[0].px - 101.01).abs() < 1e-9);
        let t = pivot(&day, 100.4);
        assert_eq!((t[0].reason.as_str(), t[0].exit_px), ("close did not confirm", 100.4));
    }

    #[test]
    fn pivot_late_order_is_over_the_day_high_with_the_stop_under_the_open() {
        // never above 101 before 15:25; then over the day high 100.9, later down through the open
        let t = pivot(&[(570, 100.5, 100.9, 100.4, 100.6), (925, 100.8, 100.95, 100.7, 100.9), (930, 100.9, 100.9, 100.2, 100.3)], 100.3);
        assert_eq!(t.len(), 1);
        assert!((t[0].legs[0].px - 100.91).abs() < 1e-9 && (t[0].exit_px - 100.49).abs() < 1e-9 && t[0].reason == "stop");
    }

    #[test]
    fn demand_index_sign_and_one_february_break_a_year() {
        let row = |i: usize, c: f64, date: String| crate::Row { ticker: "&ZC".into(), date, open: c, high: c + 1., low: c - 1., close: c, volume: Some(500.) };
        let r: Vec<crate::Row> = (0..40).map(|i| row(i, if i < 20 { 100. + i as f64 * 2. } else { 140. - (i - 20) as f64 * 2. }, format!("2000-01-{:02}", i % 28 + 1))).collect();
        let di = demand_index(&Ctx::new(&r, &r, &[]));
        assert!(di[15] > 0. && di[30] < 0.);
        let r: Vec<crate::Row> = ["1999-12-31", "2000-01-03", "2000-01-04", "2000-02-29", "2000-03-01"].iter().enumerate().map(|(i, d)| row(i, 100. - i as f64, d.to_string())).collect();
        let t = seasonal(&Ctx::new(&r, &r, &[]), 0, 4, -1., 1., 2, 28.);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].exit_i), (1, 3));
    }
}
