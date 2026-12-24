//! Gregory L. Morris, "The Complete Guide to Market Breadth Indicators" (McGraw-Hill 2006; catalogue row D001194), Ch.10 "McClellan Summation Index Buy Signal" by James R. Miekka (pdf p.267, printed p.254):
//! "The McClellan Summation Index Buy Signal occurs when the normalized NYSE McClellan Summation Index (MCOSI) rises above +1500. The signal remains in effect until the normalized Summation Index drops below +1500.
//! ... (A - D)norm = (A - D) * (2000 / current total issues traded)"; MCO = 10 percent trend minus 5 percent trend (19- and 39-day EMAs) of that, MCOSI = 1000 + MCO + S/Q - F/P (Miekka method, pdf pp.262-266).
//! Book id `mrgbi`. Lane K2, 19 Dec 2026 (audit-found rule D001194.md). Independent reference authors/conv-1123/K2/mrgbi/mrgbi_cmp.py. The p.281 Nasdaq zero rule is already the K1 card gmsi_us.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "mrgbi";
const ID: &str = "mrgbi_miekka1500";
const SERIES: &[&str] = &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines", "NYSE_ADV_DEC.Unchanged"];
const ID_OMEN: &str = "mrgbi_hindenburg_omen";
const OMEN_SERIES: &[&str] = &["NYSE_ADVANCES", "NYSE_DECLINES", "NYSE_NEW_HIGHS", "NYSE_NEW_LOWS", "NYSE_COMP"];
const NOTE_OMEN: &str = "[Declared adaptation (R4 #340) + 3 counted unstated choices (R4 #339/#400)] Printed: the signal, its 30-day life, short while the McClellan Oscillator is negative, flat while positive; old 2.4% of issues form not used. Choices: (1) the signal day itself is the first of the 30 days; (2) an oscillator of exactly zero changes nothing (a short stays short, flat stays flat); (3) a new signal on day 31, the day after the 30 have run, is ignored like one inside them (taking it changes 12 trades). The site's conventions, not counted: McClellan Oscillator = 10% trend minus 5% trend of advances minus declines, seeded with the first value; breadth is published after the close, so fills are at the NEXT bar's close (R4 #374). Norgate NYSE breadth and NYSE Composite; run on actual US indices instead of \"the market\"; no costs. A run starts on 1991-05-28: the S&P 500 file has a holiday row (1991-05-27) with no NYSE breadth, and the site does not run across such a gap, so the signal of 1987-09-23 that the book names lies before the run. The book's row dated 10/10/96 equals our signal of 1995-10-10 (same counts; the year is a misprint). UNVERIFIED.";

const NOTE: &str = "[Declared adaptation (R4 #340) + 2 counted unstated choices (R4 #339/#400)] Printed: the normalized NYSE McClellan Summation Index above +1500 is the buy and stays in effect until it drops below +1500; (A-D) is multiplied by 2000 over the day's total issues traded (advances, declines and unchanged); MCO = 10 percent trend (19-day EMA) minus 5 percent trend (39-day EMA) of that, MCOSI by the Miekka formula 1000 + MCO + S/Q - F/P with Q = 0.05 and P = 0.1, starting at 1000 with both trends at zero. The book gives no trade, only the signal. Counted: (1) the signal is traded in the index the rule is run on (SPX, DJI), long / flat; (2) the breadth is published after the close, so a signal read at a close is filled at the next close (as K1's gmsi, R4 #374). Engine conventions, not counted (R4 #493): the trends start at zero on the first bar of the index series (not in 1965), a buy is a rise through +1500 from at or below it (a run that starts above waits for the next rise), a bar without breadth changes nothing, equal to +1500 is not below. The seed starts at bar 0 of the series the card runs on (SPX 1983, DJI 1970; NYSE breadth exists from 1965), not in 1965, so the absolute level depends on it (shown in the gate row). Same-family cards, not repeated here: gmsi_us (K1, Morris Nasdaq-style zero-cross rule on the summation index) and mpmm_summation35 (the 35 summation rule). At level 1200 on SPX the engine enters one bar later than the independent reference (25 Nov 2002 against 22 Nov 2002, index 1201.57 on 21 Nov); float drift is about 1e-12 and the cause was not found, so only the book's +1500 and the levels in mrgbi_diff.txt are checked.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Miekka McClellan Summation Index Buy Signal: normalized NYSE MCOSI above +1500, out below", group: "Morris · Market Breadth Indicators (Ch.10)", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: SERIES, book: BOOK,
        rules: &[
            "F|\"(A - D) norm = (A - D) * (2000 / current total issues traded)\"; the 5 percent and 10 percent components of the McClellan Oscillator are calculated from the normalized values; MCOSI = C + Osc + S/Q - F/P, starting at +1000 when both trends are zero (Ch.10, pdf pp.262-267)",
            "E|\"The McClellan Summation Index Buy Signal occurs when the normalized NYSE McClellan Summation Index (MCOSI) rises above +1500\" (p.254)",
            "X|\"The signal remains in effect until the normalized Summation Index drops below +1500\" (p.254)",
        ],
        notes: NOTE, claim: None },
    StrategyDef { id: ID_OMEN, name: "Hindenburg Omen (Miekka): short while the McClellan Oscillator is negative, 30 days after a new-high/new-low split", group: "Morris · Market Breadth Indicators (Ch.9)", session: 0,
        dir: "Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: OMEN_SERIES, book: BOOK,
        rules: &[
            "F|\"NYSE new highs and new lows each exceed 2.8 percent of advances plus declines on the same day\" and \"the NYSE index must be above the value it had 50 trading days (10 weeks) ago\"; valid 30 trading days, further signals inside them ignored (p.219)",
            "E|\"Go short the market whenever the McClellan Oscillator is negative during the 30 trading days after a valid signal has been given\" (p.219)",
            "X|\"... the signal is activated whenever the McClellan Oscillator (MCO) is negative, but deactivated whenever the MCO is positive\"; the signal ends after 30 trading days (p.219)",
        ],
        notes: NOTE_OMEN, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id { ID => Some(("mrgbi", "Miekka summation index buy signal", "normalized NYSE MCOSI above +1500")), ID_OMEN => Some(("mrgbi_omen", "Hindenburg Omen", "NYSE new high / new low split, short on negative MCO")), _ => None } }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == ID_OMEN { return Some(vec![]); }
    if id != ID { return None; }
    Some(vec![ParamDef { key: "level", label: "Normalized summation index level (+1500)", def: 1500., min: 0., max: 3000., step: 100. }])
}
pub fn index_only() -> &'static str { "Miekka NYSE breadth signals (summation index buy, Hindenburg Omen): run on the actual US indices (SPX, DJI) as a declared adaptation (R4 #340); UNVERIFIED" }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if (id != ID && id != ID_OMEN) || from >= to || to >= x.r.len() { return None; }
    if id == ID_OMEN { return Some(omen(x, from, to)); }
    let lvl = p.get("level").copied().unwrap_or(1500.);
    let (Some(a), Some(d), Some(u)) = (x.series(SERIES[0]), x.series(SERIES[1]), x.series(SERIES[2])) else { return Some(vec![]) };
    let (pf, qs) = (0.1, 0.05);
    let (mut f, mut s) = (0.0, 0.0);
    let mut prev = f64::NAN;
    let mut cur: Option<(usize, f64)> = None;
    let mut pend: Option<bool> = None;
    let c = &x.c;
    let mut out = vec![];
    for i in 0..=to {
        if i >= from {
            match (pend.take(), cur) {
                (Some(true), None) => cur = Some((i, c[i])),
                (Some(false), Some((e, ep))) => {
                    out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: i, exit_px: c[i], reason: "summation index dropped below the level".into(), entry_kind: "close", signal_i: i, open: false, exits: vec![] });
                    cur = None;
                }
                _ => {}
            }
        }
        let tot = a[i] + d[i] + u[i];
        if !(tot.is_finite() && tot > 0.0) { continue; }
        let delta = (a[i] - d[i]) * 2000.0 / tot;
        f += pf * (delta - f); s += qs * (delta - s);
        let si = 1000.0 + (f - s) + s / qs - f / pf;
        let was = prev; prev = si;
        if i < from { continue; }
        if cur.is_none() && was.is_finite() && was <= lvl && si > lvl { pend = Some(true); }
        else if cur.is_some() && si < lvl { pend = Some(false); }
    }
    if let Some((e, ep)) = cur {
        out.push(Trade { dir: 1., legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: to, open: true, exits: vec![] });
    }
    Some(out)
}

fn omen(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let s: Vec<_> = OMEN_SERIES.iter().filter_map(|n| x.series(n)).collect();
    if s.len() != OMEN_SERIES.len() { return vec![]; }
    let short = |e: usize, ep: f64, i: usize, open: bool| Trade { dir: -1., legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: i, exit_px: x.c[i],
        reason: if open { "open" } else { "oscillator positive or 30 days over" }.into(), entry_kind: "close", signal_i: i, open, exits: vec![] };
    let (mut nya, mut ema): (Vec<f64>, Option<(f64, f64)>) = (vec![], None);
    let (mut until, mut cur, mut pend, mut out) = (None::<usize>, None::<(usize, f64)>, None::<bool>, vec![]);
    for i in 0..=to {
        if i >= from {
            match (pend.take(), cur) {
                (Some(true), None) => cur = Some((i, x.c[i])),
                (Some(false), Some((e, ep))) => { out.push(short(e, ep, i, false)); cur = None; }
                _ => {}
            }
        }
        let (a, d, h, l, p) = (s[0][i], s[1][i], s[2][i], s[3][i], s[4][i]);
        if !([a, d, h, l, p].iter().all(|v| v.is_finite()) && a + d > 0.0) { continue; }
        let net = a - d;
        let (f, sl) = ema.map_or((net, net), |(f, sl)| (f + 0.1 * (net - f), sl + 0.05 * (net - sl)));
        ema = Some((f, sl));
        nya.push(p);
        let k = nya.len() - 1; // breadth-day count
        if k >= 50 && until.map_or(true, |u| k > u) && h.min(l) / (a + d) > 0.028 && p > nya[k - 50] { until = Some(k + 30); }
        if i < from { continue; }
        let inside = until.map_or(false, |u| k < u);
        if !inside || f > sl { pend = Some(false); } else if f < sl { pend = Some(true); }
    }
    if let Some((e, ep)) = cur { out.push(short(e, ep, to, true)); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_other_ids() { assert!(catalogue()[0].id == ID); assert!(params("x").is_none()); }
    #[test]
    fn omen_shorts_inside_the_window_only() {
        let r: Vec<crate::Row> = (0..120).map(|i| crate::Row { ticker: "SPX".into(), date: format!("2010-{:03}", i), open: 100., high: 100., low: 100., close: 100., volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        let at = |f: &dyn Fn(usize) -> f64| (0..120).map(f).collect::<Vec<f64>>();
        x.extra.insert("NYSE_ADVANCES".into(), at(&|i| if i < 40 { 900. } else { 100. })); // oscillator negative from day 40
        x.extra.insert("NYSE_DECLINES".into(), at(&|_| 500.));
        x.extra.insert("NYSE_NEW_HIGHS".into(), at(&|i| if i == 60 || i == 70 { 100. } else { 1. }));
        x.extra.insert("NYSE_NEW_LOWS".into(), at(&|_| 100.));
        x.extra.insert("NYSE_COMP".into(), at(&|i| 100. + i as f64));
        let t = run(ID_OMEN, &x, 0, 119, &Params::default()).unwrap();
        assert_eq!(t.len(), 1); // day 70 is inside the first window, ignored
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].dir), (61, 91, -1.));
    }
}
