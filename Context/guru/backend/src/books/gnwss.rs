//! W. D. Gann, "Wall Street Stock Selector" (1930), Rule of Three (pdf pp.41-42, stops pp.14-15): three consecutive closes
//! the same way reverse the trend, with a stop 3 points beyond the extreme. Book id `gnwss`. Lane K3 (catalogue row D033616,
//! lead 19 Dec 2026, audit-found rule). No other Gann card codes it (gnyw is the 9-point swing chart, gnhpc the 7-day swing,
//! gnmod the HiLo activator, gnmcc the trend line on grains).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const REVIEWED: &[&str] = &["gnwss_rule_of_three"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const HELD: &str = "HELD: counted unstated choices are six, more than the four R4 #339 allows: the fill, the extreme the stop sits beyond, the gap fill at the open, shorts mirroring the long rule, an unchanged close ending the run, and a run acting only once with no re-entry after a stop; the book's 'strong trend' pre-condition, its uncoded 'balance on the credit side' trigger and Gann's own November 26 to December 2 run that he does not act on are further unstated parts. Held, so the engine does not run it and no engine-vs-reference diff exists; no figures published (#484).";
const NOTE: &str = "[HELD, more than 4 unstated choices (R4 #339/#400), lead decision REV-1219v] [Declared readings] A close counts as a gain when it is above the previous day's close and a loss when it is below; an unchanged close ends the run ('the price at which it closes shows whether it has made a gain or loss over the previous day'). Three consecutive gains reverse a down trend (go long, closing any short); three consecutive losses reverse an up trend (go short, closing any long); the run is acted on when it first reaches three, so a longer run gives no second signal. The book's 'strong up trend' and 'strong down trend' conditions are the signal itself. Fill at the open of the day after the third close (the book's ledger shows the closes; it does not say when the order is placed; option: the third close). Stop 3 points beyond the extreme of the four days that made the run (the lowest low for a long, the highest high for a short; the book: 'stop loss order 3 points under' the low); the stop is a price level in the instrument's own points, read literally as the book gives it, a gap through it fills at the open, and after a stop the card waits for a new run of three. Counted unstated choices (R4 #339), six, over the limit of four: (1) the fill, (2) the extreme the stop sits beyond, (3) the stop paid at the open on a gap, (4) shorts mirror the long rule, (5) an unchanged close ends the run, (6) a run acts once and the card waits for a new run after a stop; further unstated parts: the 'strong trend' pre-condition, the book's uncoded 'balance on the credit side' trigger, and Gann's own November 26 to December 2 1929 run, which he does not act on. Not coded: Rule 4 (move the stop to cost after 3 points of profit) and pyramiding on 3, 5 and 10 point reactions, which the lead's assignment leaves out; the weekly and monthly use of the rule (the card runs on daily bars). Gann's example is U. S. Steel, May to December 1929; the vault's US data starts in 1970 (Dow) and 1993 (ETFs), so his printed dates cannot be compared.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "gnwss_rule_of_three", name: "Gann Rule of Three: three closes the same way reverse the trend, stop 3 points beyond the extreme", group: "Wall Street Stock Selector (Gann, 1930)",
        session: 0, dir: "Long/Short", status: Status::NotTestable(HELD), needs_volume: false, needs_vix: false, needs_series: &[], book: "gnwss", rules: &[
            "E|\"A stock which shows strong up trend will never close 3 consecutive days with losses. When it does close 3 consecutive days with losses, then it indicates that the trend has reversed\"; \"The same rule applies when a stock is declining. It will never close more than 2 days with gains ... When it does close for 3 consecutive days with a gain ... then it indicates that the trend has reversed\" (Rule of Three, pdf pp.41-42)",
            "X|the opposite run of three closes reverses the position; \"stop loss order 3 points under\" the low (pdf p.42), \"not more than 3 points above or below the extreme\" (pdf p.29), Rule 2 stop 3 points (pdf p.14)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "gnwss_rule_of_three").then_some(("gnwss_rule_of_three", "Gann Rule of Three", "3 closes, 3 point stop"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("run", "Consecutive closes the same way (3)", 3., 2., 8., 1.),
        p("stop", "Stop beyond the run's extreme, in points (3; 0 = no stop)", 3., 0., 50., 0.5),
        p("open", "Fills: 1 = next day's open (default), 0 = the third close", 1., 0., 1., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let mut out = run_trades(id, x, from, to, p)?;
    crate::books::relabel::apply(&mut out, p, params(id), &[("stop 3 points beyond", "stop {stop} points beyond")]);
    Some(out)
}

fn run_trades(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (n, stop, nxt) = (g("run").round() as usize, g("stop"), g("open") > 0.5);
    let kind = if nxt { "open" } else { "close" };
    let (mut out, mut cur) = (vec![], None::<(f64, usize, f64, f64, usize)>); // dir, entry bar, entry price, stop level (NaN = none), signal bar
    let (mut up, mut dn) = (0usize, 0usize);
    for i in 1..=to {
        let (u, d) = (x.c[i] > x.c[i - 1], x.c[i] < x.c[i - 1]);
        up = if u { up + 1 } else { 0 };
        dn = if d { dn + 1 } else { 0 };
        if i < from { continue; }
        // a stop is tested on every bar after the entry bar's fill (the entry at the open comes first within its own bar)
        if let Some((dir, e, ep, st, sg)) = cur {
            let start = if nxt { e } else { e + 1 };
            if st.is_finite() && i >= start {
                let hit = if dir > 0. { x.l[i] <= st } else { x.h[i] >= st };
                if hit {
                    let px = if dir > 0. { x.o[i].min(st) } else { x.o[i].max(st) };
                    out.push(mk(dir, e, ep, kind, i, px, "stop 3 points beyond the run's extreme", false, sg));
                    cur = None;
                }
            }
        }
        let want = if up == n { 1. } else if dn == n { -1. } else { continue };
        if i >= to || n > i { continue; }
        if let Some((dir, e, ep, _, sg)) = cur {
            if dir == want { continue; }
            let (xi, xp) = if nxt { (i + 1, x.o[i + 1]) } else { (i, x.c[i]) };
            out.push(mk(dir, e, ep, kind, xi, xp, "opposite run of three closes", false, sg));
            cur = None;
        }
        let (ei, ep) = if nxt { (i + 1, x.o[i + 1]) } else { (i, x.c[i]) };
        let ext = if want > 0. { (i - n..=i).map(|k| x.l[k]).fold(f64::INFINITY, f64::min) } else { (i - n..=i).map(|k| x.h[k]).fold(f64::NEG_INFINITY, f64::max) };
        let st = if stop > 0. { ext - want * stop } else { f64::NAN };
        if st.is_finite() && ((want > 0. && ep <= st) || (want < 0. && ep >= st)) { continue; } // the open is already through the stop: no entry
        cur = Some((want, ei, ep, st, i));
    }
    if let Some((dir, e, ep, _, sg)) = cur { out.push(mk(dir, e, ep, kind, to, x.c[to], "open", true, sg)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(c: &[f64]) -> Vec<Row> {
        c.iter().enumerate().map(|(k, &c)| Row { ticker: "T".into(), date: format!("2000-01-{:02}", k + 1), open: c - 0.5, high: c + 1., low: c - 1., close: c, volume: None }).collect()
    }
    #[test]
    fn three_gains_buy_three_losses_reverse_and_the_stop_sits_three_points_beyond() {
        // closes: 10 11 12 13 (3 gains: long at the next open) then 12 11 10 (3 losses: reverse to short)
        let r = rows(&[10., 10., 11., 12., 13., 12., 11., 10., 10.]);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("gnwss_rule_of_three", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 2);
        assert!(t[0].dir > 0. && t[0].legs[0].i == 5 && t[0].legs[0].px == x.o[5] && t[0].exit_i == 8 && t[0].exit_px == x.o[8]);
        assert!(t[1].dir < 0. && t[1].legs[0].i == 8 && t[1].open);
        // the stop: lowest low of the run's four bars (bar 1 low 9) minus 3 = 6; a later bar trading to 5 stops the long at 6
        let mut r2 = rows(&[10., 10., 11., 12., 13., 13.5, 13.6]);
        r2[6].low = 5.;
        let x2 = Ctx::new(&r2, &r2, &[]);
        let s = run("gnwss_rule_of_three", &x2, 0, r2.len() - 1, &Params::new()).unwrap();
        assert!(s[0].dir > 0. && s[0].exit_i == 6 && s[0].exit_px == 6. && !s[0].open);
        // an unchanged close ends the run
        let flat = rows(&[10., 11., 12., 12., 13., 14.]);
        let xf = Ctx::new(&flat, &flat, &[]);
        assert!(run("gnwss_rule_of_three", &xf, 0, 5, &Params::new()).unwrap().is_empty());
        assert!(run("gnwss_x", &x, 0, 5, &Params::new()).is_none());
    }
}

// Instrument admission: W. D. Gann, Wall Street Stock Selector (1930), Rule of Three (lane K3, 19 Dec 2026).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "gnwss" && reviewed(def.id),
    label: "Gann shows the rule on active, high-priced US stocks (U. S. Steel, 1929) and says it applies to weekly and monthly bars too. The 3-point stop is read literally in the instrument's own points; runs on indices, ETFs and other stocks, US and India, are a declared application (a 3-point stop is far tighter on a 20,000-point index than on a 1929 stock).",
    basis: "W. D. Gann, Wall Street Stock Selector (1930), Rule of Three pdf pp.41-42, stops pdf pp.14-15 and 29 (catalogue row D033616, audit report D033616.md)",
};
