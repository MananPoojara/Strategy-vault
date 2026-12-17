//! David Bromley, "Seeds of Success: A Commodity Trading Experience" (MODUS Trading 2006; research share USB HDD 2/tRADING KNO-2/David Bromley - MODUS Ten Golden Rules Deluxe/Seeds Of Success.pdf, D057587):
//! the Double Moving Average Crossover system (DMAC) the Studies use: long while the 60-day average is above the 120-day average and short while below (a reversal system), plus a protective stop of 2.00 ATRs.
//! Book id `bmsos`. Lane K5 (16 Dec 2026). One card, on the Norgate continuous corn contract (futures.rs CARDS_K5BM), the market of the printed list of 34 trades (Study 1 p.12-13).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "bmsos";
pub const ID: &str = "bmsos_dmac";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[Printed system; unverified] DMAC = long while the Short MA (60 days) is above the Long MA (120 days), short while below; a crossover closes the open trade and opens the opposite one ('the rules for exiting a trade are the mirror image of those for trade entry'; Study 3 p.29). The Protective Stop is 2.00 ATRs (Study 4 p.37 on; 'the protective stop is a point where trades that are not going according to plan are terminated'); after a stop the system re-enters in the same direction while the averages still point that way ('the DMAC re-enters the following day'; p.34, p.42). Printed run: Corn, 34 trades, Long MA 120, Short MA 60, stop 2.00 ATRs (p.12). 4 unstated choices (R4 #339), each a labelled reading: (1) both are simple averages of the close; (2) an ATR is the 14-day simple average of the true range, and the stop sits that many ATRs from the entry price (the glossary sends True Range to the Trading Blox help); (3) a crossover seen at the close is filled at the next open, and a stop is filled at the stop price or at a worse open (gap); (4) after a stop the re-entry is at the next open while the crossover direction still holds. Not applied: the later studies' other settings (the author varies them to show sensitivity; the vault does not optimise), the studies' dollar sizing. The printed prices are the author's data and are not reproduced (the printed Corn list has prices that do not match Norgate corn); our run is on the Norgate back-adjusted continuous corn series. Also stated (review REV-1216e): the 2.00 ATR protective stop is intrabar and can fire on the entry bar itself (the entry is at the open, the stop level is measured from that price); the printed list of 34 corn trades (Study 1) covers a window about five times shorter than the Norgate history and prices that do not match the book, so the 34 trades are not compared with ours (230 trades on Norgate corn); no match is claimed.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "DMAC: long above / short below the 120-day average by a 60-day average, 2 ATR protective stop (corn)", group: "Bromley Seeds of Success · DMAC", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|\"the trading system used is a well known simple crossover system which uses two moving averages 'long' and 'short'. It is called the Double Moving Average Crossover System - usually abbreviated to 'DMAC'\"; \"Long Moving Average – 120 days; Short Moving Average – 60 days; Protective Stop – 2.00 ATRs\" (Study 1 p.12)",
            "E|\"As the DMAC is essentially a 'reversal system' ... When the moving averages cross over, an existing trade is exited and a trade in the opposite direction is entered simultaneously\" (Study 3 p.29): long while the 60-day average is above the 120-day average, short while below",
            "X|the mirror-image crossover exit above, and the Protective Stop \"a point where trades that are not going according to plan are terminated\" at 2.00 ATRs (Study 4 p.37); \"the DMAC re-enters the following day\" (p.34)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Bromley Seeds of Success · DMAC", "moving-average crossover")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![
        ParamDef { key: "long", label: "Long moving average, days (printed run 120)", def: 120., min: 20., max: 250., step: 1. },
        ParamDef { key: "short", label: "Short moving average, days (printed run 60)", def: 60., min: 5., max: 200., step: 1. },
        ParamDef { key: "stop_atr", label: "Protective stop in ATRs from the entry price (printed run 2.00)", def: 2., min: 0.5, max: 99., step: 0.5 },
        ParamDef { key: "atr_len", label: "ATR length, days (unstated; 14 read)", def: 14., min: 5., max: 50., step: 1. },
    ])
}

fn sma(v: &[f64], n: usize) -> Vec<f64> {
    let mut o = vec![f64::NAN; v.len()]; let mut s = 0.;
    for i in 0..v.len() { s += v[i]; if i >= n { s -= v[i - n]; } if i + 1 >= n { o[i] = s / n as f64; } }
    o
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (nl, ns, k, na) = (g("long", 120.).round().max(2.) as usize, g("short", 60.).round().max(1.) as usize, g("stop_atr", 2.), g("atr_len", 14.).round().max(1.) as usize);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let n = c.len();
    let tr: Vec<f64> = (0..n).map(|i| if i == 0 { h[0] - l[0] } else { (h[i] - l[i]).max((h[i] - c[i - 1]).abs()).max((l[i] - c[i - 1]).abs()) }).collect();
    let (ml, ms, atr) = (sma(c, nl), sma(c, ns), sma(&tr, na));
    // direction of the averages at each close: 1 short above long, -1 below, 0 undefined or equal
    let t = |i: usize| -> i8 { if !(ml[i].is_finite() && ms[i].is_finite()) { 0 } else if ms[i] > ml[i] { 1 } else if ms[i] < ml[i] { -1 } else { 0 } };
    let mut out = vec![];
    let mut pos: Option<(f64, usize, f64, f64)> = None; // dir, entry bar, entry px, stop
    let mut pend: i8 = 0; // entry at this bar's open
    let mut exit_open = false; // close at this bar's open (crossover seen at the previous close)
    let mut stopped: i8 = 0; // direction of the last stop, kept while the averages still point that way
    for i in from..=to {
        if exit_open { if let Some((d, e, ep, _)) = pos.take() { out.push(mk(d, e, ep, "open", i, o[i], "crossover", false, i - 1)); } exit_open = false; }
        if pend != 0 && pos.is_none() {
            let d = pend as f64; let a = atr[i - 1];
            if a.is_finite() { pos = Some((d, i, o[i], o[i] - d * k * a)); }
            pend = 0; stopped = 0;
        }
        if let Some((d, e, ep, st)) = pos {
            if (d > 0. && l[i] <= st) || (d < 0. && h[i] >= st) {
                let px = if d > 0. { o[i].min(st) } else { o[i].max(st) };
                out.push(mk(d, e, ep, "open", i, px, "protective stop", false, i)); pos = None; stopped = d as i8;
            }
        }
        if i < to && i >= 1 {
            let (now, prev) = (t(i), t(i - 1));
            match pos {
                Some((d, ..)) if now != 0 && now as f64 == -d => { exit_open = true; pend = now; }
                None if pend == 0 && now != 0 && ((prev != 0 && prev != now) || stopped == now) => { pend = now; }
                _ => {}
            }
            if now != 0 && stopped != 0 && stopped != now { stopped = 0; }
        }
    }
    if let Some((d, e, ep, _)) = pos { out.push(mk(d, e, ep, "open", to, c[to], "open", true, to)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn crossover_reverses_and_the_stop_closes() {
        let c: Vec<f64> = (0..900).map(|i| 100. + 25. * (i as f64 / 40.).sin() + 4. * (i as f64 / 3.1).cos()).collect();
        let rows: Vec<Row> = c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("{}", i), open: v, high: v + 1.5, low: v - 1.5, close: v, volume: None }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 3);
        assert!(t.iter().any(|z| z.reason == "crossover"));
        let mut q = Params::new(); q.insert("stop_atr".into(), 0.5);
        assert!(run(ID, &x, 0, rows.len() - 1, &q).unwrap().iter().any(|z| z.reason == "protective stop"));
        let mut p = Params::new(); p.insert("stop_atr".into(), 99.);
        assert!(run(ID, &x, 0, rows.len() - 1, &p).unwrap().iter().all(|z| z.reason != "protective stop"));
        assert!(run("bmsos_x", &x, 0, 5, &Params::new()).is_none());
    }
}
