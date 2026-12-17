//! Teresa Lo and Victoria Pearson, "trendVUE Technical Trader's Handbook" (trendVUE.com 2001), "The Holy Grail" retracement setup
//! (doc p.71, restated p.77; the handbook credits Street Smarts, 1995, and states it without the Street Smarts re-entry and trailing
//! rules); research share USB HDD 2/tRADING KNO-2/TeresaLo - Trendvue Technical Traders Handbook/handbook_final.doc; catalogue book
//! D070770, audit report authors/catalog-1214/audit-reads/reports/D070770.md. Book id `tvhg`. Lane K2 (catalogue 1214, 16 Dec 2026).
//! Independent check authors/catalog-1214/K2w/tvhg_ref.py. Not the same card as `ss_holy_grail` (that one adds a re-entry and a 2-bar trail).
use crate::connors::{dmi, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const REVIEWED: &[&str] = &["tvhg_grail"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) The swing high from which the retracement began = the highest high of the 20 bars ending on the touch bar (the earliest bar if tied); the pullback low = the lowest low from that bar through the touch bar; a setup whose swing high is not above the buy stop is skipped (no target to test). (2) Touch = the bar's low at or under the 20-bar exponential average (seeded with the first close) while the previous close was above it; ADX 'rising' = the 14-bar Wilder ADX above its previous value; sells are the mirror image with the same ADX test. (3) The buy stop is live on the next bar only; a bar that opens through it fills at the open; a bar reaching both the protective stop and the target is taken as the stop first, and a gap through either level fills at the open. One position at a time, no re-entry rule (the handbook prints none). (4) 'Above the high of the previous bar' = one tick, 0.01 percent of the price (an index or ETF tick; the book's tick is the market's, p.66). The book's 5-minute S&P example is not run (no cash-index minutes held); the daily bar is used, which the handbook allows ('whatever time frame you are trading').";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "tvhg_grail", name: "trendVUE Holy Grail: ADX(14) above 30 and rising, pullback to the 20 EMA, buy stop above the touch bar's high, stop at the pullback low, target the swing high", group: "trendVUE Technical Trader's Handbook (Holy Grail)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "tvhg", rules: &[
            "F|\"The 14-period ADX must be higher than 30 and rising; Watch for a pullback to the 20-period EMA\" (doc p.71); \"Sell signals are the reverse of buy signals, except the ADX requirement does not change\"",
            "E|\"If the price retraces back to the 20-period EMA and touches it, enter a buy stop above the high of the previous bar\" (p.71)",
            "X|\"If the buy stop is filled, the initial protective stop loss is placed at the low of the pullback; The target is a test of the swing high from whence the retracement began.\" (p.71)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "tvhg_grail").then_some(("tvhg_grail", "trendVUE Holy Grail", "ADX 14 > 30, 20 EMA touch"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("adx_len", "ADX period (14)", 14., 7., 28., 1.), p("adx_min", "ADX above (30)", 30., 20., 40., 5.), p("ema_len", "EMA period (20)", 20., 10., 50., 1.),
        p("swing_n", "Swing high = highest high of the N bars to the touch (20, not printed)", 20., 5., 60., 1.), p("tick_pct", "One tick as a percent of price (0.01, not printed)", 0.01, 0., 0.5, 0.01)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (al, amin, el, sn, tk) = (g("adx_len").round() as usize, g("adx_min"), g("ema_len").round().max(2.) as usize, g("swing_n").round().max(2.) as usize, g("tick_pct") / 100.);
    let adx = dmi(x.r, al).1;
    let a = 2. / (el as f64 + 1.);
    let mut ema = vec![0.; x.c.len()];
    for i in 0..x.c.len() { ema[i] = if i == 0 { x.c[0] } else { ema[i - 1] + a * (x.c[i] - ema[i - 1]) }; }
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let first = sn.max(el).max(2 * al + 2);
    let mut out = vec![];
    // pending: dir, order level, stop, target, signal bar
    let mut pend: Option<(f64, f64, f64, f64, usize)> = None;
    let mut pos: Option<(f64, usize, f64, f64, f64, usize)> = None; // dir, entry bar, entry px, stop, target, signal bar
    for i in from.max(first)..=to {
        if pos.is_none() {
            if let Some((d, lvl, st, tg, sg)) = pend.take() {
                let fav = if d > 0. { h[i] } else { l[i] };
                if d * (fav - lvl) >= 0. {
                    let ep = if d * (o[i] - lvl) >= 0. { o[i] } else { lvl };
                    pos = Some((d, i, ep, st, tg, sg));
                }
            }
        }
        if let Some((d, e, ep, st, tg, sg)) = pos {
            let adv = if d > 0. { l[i] } else { h[i] };
            let fav = if d > 0. { h[i] } else { l[i] };
            let hit_s = d * (adv - st) <= 0.;
            let hit_t = d * (fav - tg) >= 0.;
            if hit_s || hit_t {
                let (px, why) = if hit_s { (if d * (o[i] - st) <= 0. { o[i] } else { st }, "protective stop") } else { (if d * (o[i] - tg) >= 0. { o[i] } else { tg }, "swing target") };
                out.push(mk(d, e, ep, "stop", i, px, why, false, sg));
                pos = None;
            }
        }
        if pos.is_none() && i < to && i >= 1 && adx[i].is_finite() && adx[i - 1].is_finite() && adx[i] > amin && adx[i] > adx[i - 1] {
            let w0 = i - sn;
            if c[i - 1] > ema[i - 1] && l[i] <= ema[i] {
                let mut k = w0; for j in w0..=i { if h[j] > h[k] { k = j; } }
                let sh = h[k];
                let pl = l[k..=i].iter().cloned().fold(f64::MAX, f64::min);
                let lvl = h[i] * (1. + tk);
                if sh > lvl { pend = Some((1., lvl, pl, sh, i)); }
            } else if c[i - 1] < ema[i - 1] && h[i] >= ema[i] {
                let mut k = w0; for j in w0..=i { if l[j] < l[k] { k = j; } }
                let sl = l[k];
                let ph = h[k..=i].iter().cloned().fold(f64::MIN, f64::max);
                let lvl = l[i] * (1. - tk);
                if sl < lvl { pend = Some((-1., lvl, ph, sl, i)); }
            }
        }
    }
    if let Some((d, e, ep, _, _, sg)) = pos { out.push(mk(d, e, ep, "stop", to, c[to], "open", true, sg)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn trades_pullbacks_in_trends_and_exits_at_stop_or_target() {
        let r: Vec<Row> = (0..1500).map(|i| { let f = i as f64; let c = 100. + 0.15 * f + 12. * (f / 40.).sin() + 3. * (f / 5.).cos();
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c + 0.2, high: c + 1.6, low: c - 1.6, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("tvhg_grail", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty());
        for z in &t { assert!(z.exit_i >= z.legs[0].i); }
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
        assert!(run("tvhg_x", &x, 0, 5, &Params::new()).is_none());
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "tvhg" && reviewed(def.id),
    label: "The Holy Grail is taught on stocks, ETFs and index futures on any time frame; the daily rule runs on stocks, indices and ETFs, US and India.",
    basis: "Lo and Pearson, trendVUE Technical Trader's Handbook, doc pp.71 and 77; independent check authors/catalog-1214/K2w/tvhg_ref.py",
};
