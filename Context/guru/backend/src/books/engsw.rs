//! William F. Eng, "The Technical Analysis of Stocks, Options and Futures: Advanced Trading Systems and Techniques" (book id `engsw`, catalogue row D050787), Chapter 12 "Swing Charting" (printed
//! p.313-321): a Gann swing chart whose trend line follows bottoms in a downtrend and tops in an uptrend; a reversal is confirmed "only after there have been two subsequent days of higher highs with
//! no lower lows" (bottom) or lower lows with no higher highs (top); the stop-buy point is the previous top reversal level and the stop-sell point the previous bottom reversal level.
//! Lane K6 (17 Dec 2026), the two-day-reversal variant (the one-bar Sabatini variant is astk3_swing). Reference authors/conv-1214/K6/engsw_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "engsw";
const ID: &str = "engsw_swing_chart";

const NOTE: &str = "[Stated rule, audit rows by K1 (rules_not_coded) / K4 (read_no_rules); 4 counted unstated choices (R4 #339/#400); the author gives the chart rules but prints no results, and says to use it to manage and exit trades, not as a primary entry (a labelled application)] Printed (p.313-321): the swing line follows bottoms in a downtrend and swings to the tops with the first upside reversal, 'determined only after there have been two subsequent days of higher highs with no lower lows' (a top reversal: lower lows with no higher highs); the stop-sell point is the previous bottom reversal level, the stop-buy point the previous top reversal level; 'wait till the swing line has broken the previous buy-order point to enter long', 'get out of the market if the stop-sell point is penetrated', the converse for short. Counted: (1) a penetrated stop-sell point reverses to short and a penetrated stop-buy point reverses to long (the glossary says 'selling if long or going short if not already short'); (2) the stop level is exactly the previous reversal bar's high or low, no 'slightly below' offset; (3) orders are stop orders for the day, filled at the level or at the open on a gap, the nearer of the two to the open if one bar touches both; (4) the swing chart starts in a downtrend at the first bar and the first levels exist after the first two confirmed reversals. Labelled, not counted: the two days are the two bars after the extreme bar, each with a higher high and no lower low than the day before (lower low and no higher high for a top); a lower low in a downtrend moves the bottom; one unit, no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Swing chart (two-day reversal): buy above the last top reversal level, sell below the last bottom reversal level", group: "Eng · Advanced Trading Systems and Techniques", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, notes: NOTE, claim: None, rules: &[
            "E|\"Reversal ... is determined only after there have been two subsequent days of higher highs with no lower lows\"; \"Wait till the swing line has broken previous buy-order point to enter long position\" (Ch.12).",
            "X|\"Get out of market if stop-sell point is penetrated\"; stop-sell point = the previous bottom reversal's price level; converse for shorts (Ch.12).",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("engsw", "Swing charting", "two-day reversal swing chart")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    Some(vec![ParamDef { key: "rev", label: "Penetrating the opposite stop reverses the position (1) or only exits (0)", def: 1., min: 0., max: 1., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let rev = p.get("rev").copied().unwrap_or(1.) >= 0.5;
    let n = to + 1; let (o, h, l, c) = (&x.o[..n], &x.h[..n], &x.l[..n], &x.c[..n]);
    let (mut up, mut ext) = (false, from); // trend and extreme bar of the running leg
    let (mut buy_lvl, mut sell_lvl) = (f64::NAN, f64::NAN);
    let mut pos = 0i32; let mut ent = (0usize, 0.0f64);
    let mut out: Vec<Trade> = Vec::new();
    let close = |out: &mut Vec<Trade>, pos: i32, ent: (usize, f64), i: usize, px: f64, why: &str| {
        out.push(Trade { dir: pos as f64, legs: vec![Leg { i: ent.0, px: ent.1, w: 1. }], exit_i: i, exit_px: px, reason: why.into(), entry_kind: "stop", signal_i: i, open: false, exits: vec![] });
    };
    for t in from + 1..n {
        // orders from the levels known after the previous bar
        let bh = buy_lvl.is_finite() && h[t] >= buy_lvl; let sh = sell_lvl.is_finite() && l[t] <= sell_lvl;
        let go_buy = bh && (!sh || (o[t].max(buy_lvl) - o[t]).abs() <= (o[t] - o[t].min(sell_lvl)).abs());
        let go_sell = sh && !go_buy;
        if go_buy && pos <= 0 {
            let px = o[t].max(buy_lvl);
            if pos < 0 { close(&mut out, pos, ent, t, px, "stop-buy"); }
            pos = 1; ent = (t, px);
        } else if go_sell && pos >= 0 {
            let px = o[t].min(sell_lvl);
            if pos > 0 { close(&mut out, pos, ent, t, px, "stop-sell"); }
            if rev { pos = -1; ent = (t, px); } else { pos = 0; }
        }
        // swing chart update with bar t
        if !up {
            if l[t] < l[ext] { ext = t; }
            else if t >= ext + 2 && h[t - 1] > h[t - 2] && h[t] > h[t - 1] && l[t - 1] >= l[t - 2] && l[t] >= l[t - 1] {
                sell_lvl = l[ext]; up = true;
                ext = (ext + 1..=t).max_by(|&a, &b| h[a].partial_cmp(&h[b]).unwrap().then(b.cmp(&a))).unwrap();
            }
        } else if h[t] > h[ext] { ext = t; }
        else if t >= ext + 2 && l[t - 1] < l[t - 2] && l[t] < l[t - 1] && h[t - 1] <= h[t - 2] && h[t] <= h[t - 1] {
            buy_lvl = h[ext]; up = false;
            ext = (ext + 1..=t).min_by(|&a, &b| l[a].partial_cmp(&l[b]).unwrap().then(a.cmp(&b))).unwrap();
        }
    }
    if pos != 0 { out.push(Trade { dir: pos as f64, legs: vec![Leg { i: ent.0, px: ent.1, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "stop", signal_i: to, open: true, exits: vec![] }); }
    Some(out)
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && def.id == ID,
    label: "Eng's swing chart (Advanced Trading Systems and Techniques, Ch.12) is a general chart technique for stocks, options and futures; it runs on daily index, ETF and stock bars as a declared application, as a position-management rule used here as an entry and exit system",
    basis: "Eng, Advanced Trading Systems and Techniques, Ch.12 printed p.313-321; UNVERIFIED (only worked examples printed, p.324-331; not comparable)",
};
