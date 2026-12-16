//! Paul Leo and Peter Temple, "The Ultimate Technical Trading Software: In Search of the Holy Grail" (Wiley Asia 2003), Appendix 1, Ian Copsey's moving-average
//! crossover system on USD/JPY, optimised 10 / 16 / 25 (pdf p.110 = book p.213, Table A2 pdf p.111); research share; catalogue book D054605, audit report
//! authors/catalog-1214/audit-reads/reports/D054605.md. Book id `utts`. Lane K2 (catalogue 1214, 16 Dec 2026). Independent check authors/catalog-1214/K2w/utts_ref.py.
//! Daily FX rule run on the Norgate currency futures (back-adjusted), registered in futures.rs (the yen future is the inverse quote of USD/JPY).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const REVIEWED: &[&str] = &["utts_ma_cross"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "On the Japanese Yen future (&6J, dollars per yen) a LONG is a SHORT USD/JPY and a short is a long USD/JPY: the book trades the USD/JPY quote, which is the inverse. [Declared readings; 4 card-specific unstated choices, numbered one per item] (1) Both averages are simple averages of the close (the book gives no type). (2) An opposite crossover is the opposite signal: it closes the open trade at that close and opens the other side; the trailing stop alone can also close a trade, after which the card is flat until the next crossover. (3) The 25-bar channel is the lowest low (long) or highest high (short) of the 25 bars before the current one, so the exit level is known the bar before; it is looked for from the bar after the entry, filled at the level, or at the open if the bar opens through it. (4) A crossover (the fast average above the slow now and at or below it the bar before) is filled at that bar's close. The book prints the optimised result on USD/JPY, 1 Jan 1992 - 31 Dec 2001: net +120.99 points, 179 trades, 46.93 percent winners, profit factor 1.98 (Table A2). The yen future quotes dollars per yen, the inverse of USD/JPY, and the Norgate series is back-adjusted, so the point figure cannot be compared: only the trade count, win rate and profit factor are set beside the book's in the gate row (R4 #368).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "utts_ma_cross", name: "Copsey moving-average crossover (10 / 16) with a 25-bar lowest-low / highest-high trailing-stop exit", group: "Ultimate Technical Trading Software (App. 1, Copsey)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "utts", rules: &[
            "E|\"A buy signal is generated when the fast-moving average crosses above a slow-moving average and vice versa.\" (pdf p.110)",
            "X|\"Exit can either be on the moving averages crossing again, or we'll run a simple trailing stop where we exit a long position at the lowest low for the past 'x' periods, or exit a short position at the highest high for the past 'x' periods.\" (pdf p.110)",
            "F|\"Short average length 10 / Long average length 16 / Trailing stop look-back 25\"; USD/JPY daily 1992-2001, Table A2: net 120.99 points, 179 trades, 46.93% winners, profit factor 1.98 (pdf p.110-111)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "utts_ma_cross").then_some(("utts_ma_cross", "Copsey MA crossover with trailing stop", "SMA 10/16, 25-bar stop"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("fast", "Short average length (10)", 10., 2., 50., 1.), p("slow", "Long average length (16)", 16., 3., 100., 1.), p("trail", "Trailing stop look-back (25)", 25., 3., 100., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (f, s, tr) = (g("fast").round().max(2.) as usize, g("slow").round().max(3.) as usize, g("trail").round().max(2.) as usize);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let sma = |t: usize, n: usize| c[t + 1 - n..=t].iter().sum::<f64>() / n as f64;
    let first = s.max(tr).max(f) + 1;
    let (mut out, mut pos) = (vec![], None::<(f64, usize, f64, usize)>);
    for t in from.max(first)..=to {
        let up = sma(t, f) > sma(t, s) && sma(t - 1, f) <= sma(t - 1, s);
        let dn = sma(t, f) < sma(t, s) && sma(t - 1, f) >= sma(t - 1, s);
        if let Some((d, e, ep, sg)) = pos {
            if t > e {
                let lvl = if d > 0. { l[t - tr..t].iter().cloned().fold(f64::MAX, f64::min) } else { h[t - tr..t].iter().cloned().fold(f64::MIN, f64::max) };
                if d * (if d > 0. { l[t] } else { h[t] } - lvl) < 0. {
                    let px = if d * (o[t] - lvl) < 0. { o[t] } else { lvl };
                    out.push(mk(d, e, ep, "close", t, px, "trailing stop", false, sg));
                    pos = None;
                }
            }
        }
        if let Some((d, e, ep, sg)) = pos {
            if (d > 0. && dn) || (d < 0. && up) { out.push(mk(d, e, ep, "close", t, c[t], "opposite crossover", false, sg)); pos = None; }
        }
        if pos.is_none() && (up || dn) {
            pos = Some((if up { 1. } else { -1. }, t, c[t], t));
        }
    }
    if let Some((d, e, ep, sg)) = pos { out.push(mk(d, e, ep, "close", to, c[to], "open", true, sg)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn crosses_enter_at_the_close_and_the_channel_stop_exits() {
        let r: Vec<Row> = (0..1500).map(|i| { let f = i as f64; let c = 100. + 12. * (f / 40.).sin() + 3. * (f / 7.).cos() + 0.01 * f;
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c + 0.3, high: c + 1.5, low: c - 1.5, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("utts_ma_cross", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 10 && t.iter().any(|z| z.dir > 0.) && t.iter().any(|z| z.dir < 0.));
        assert!(t.iter().any(|z| z.reason == "trailing stop"));
        for w in t.windows(2) { assert!(w[1].legs[0].i >= w[0].exit_i); }
        assert!(run("utts_x", &x, 0, 5, &Params::new()).is_none());
    }
}
