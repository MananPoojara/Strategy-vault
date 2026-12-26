//! Gaston Sanchez / Francis A. Rivera (Omega Research), "TRIX System S&C" in the Traders' Tips of Stocks & Commodities V15:8 (Aug 1997, pp.379-381; research share Trading Knowledge I/
//! Stocks & Commodities DVD 11.26/VOLUMES/V15/C08/TRADERS.pdf), the EasyLanguage system built on the NewTRIX function. Book id `trixsc`.
//! TRIX = 100 x the one-bar change of the triple-smoothed log price (length 3); long on the close when TRIX crosses above zero or above its 8-bar linear regression value, short on the close
//! when it crosses below either (stop-and-reverse: "a zero cross or a linear regression average cross will trigger a long/short entry", p.379; R4 #957 (2)). Lane K1 (3 Dec 2026, Q554 tier B, row A2234). Independent reference authors/conv-1123/K2-r957/trixsc_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "trixsc";
const ID: &str = "trixsc_long";

const NOTE: &str = "[Declared readings; 3 card-specific unstated choices] The Traders' Tips page (V15:8) prints the TradeStation system 'TRIX System S&C' (inputs Price Close, TrixLen 3, TSLen 8, ZeroCrss Y, AvgCrss Y) on the function NewTRIX: LogP = Log(Price); sm1, sm2, sm3 = three successive exponential smoothings with alpha = 2 / (Length + 1), all started at the first LogP; NewTRIX = (sm3 - sm3[1]) x 100. AvgTRX = LinearRegValue(TRXval, TSLen, 0). Orders: 'IF TRXval Crosses Above Zero Then Buy This Bar on Close; IF TRXval Crosses Below Zero Then Sell This Bar on Close; IF TRXval Crosses Above AvgTRX Then Buy; IF TRXval Crosses Below AvgTRX Then Sell' (the article: \"a zero cross or a linear regression average cross will trigger a long/short entry\"; in the EasyLanguage of 1997 Buy reverses a short into a long and Sell reverses a long into a short, so after the first signal the system is always in the market). Choices: (1) when a bar gives both a buy and a sell signal, the one later in the printed code order (zero buy, zero sell, average buy, average sell) is the one in force; (2) the first signal needs TSLen TRIX values and the previous bar's average (bar TSLen + 1), and TRIX on the first bar is zero (no earlier smoothed value); (3) LinearRegValue is the end-point of the least-squares line over the last TSLen values. Run on actual stocks (US S&P 500 and NSE Nifty 50 baskets).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "TRIX system (Omega Research, S&C V15:8): long when TRIX(3) crosses above zero or its 8-bar regression average, short when it crosses below, on the close (stop-and-reverse)", group: "Omega Research · TRIX system (S&C V15:8 Traders' Tips)", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|TRIX = 100 x (sm3 - sm3[1]), sm1 / sm2 / sm3 = three exponential smoothings (alpha = 2 / (TrixLen + 1)) of Log(Close); AvgTRX = LinearRegValue(TRIX, TSLen, 0); TrixLen 3, TSLen 8",
            "E|\"IF TRXval Crosses Above Zero Then Buy This Bar on Close\"; \"IF TRXval Crosses Above AvgTRX Then Buy This Bar on Close\"",
            "X|Stop and reverse: \"IF TRXval Crosses Below Zero Then Sell This Bar on Close\"; \"IF TRXval Crosses Below AvgTRX Then Sell This Bar on Close\" closes the long and opens a short; the next Buy closes the short and opens a long (\"a long/short entry\", p.379)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("trixsc_long", "TRIX zero / average cross", "TRIX against zero and its regression average")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("trixlen", "TrixLen: smoothing length of the TRIX (printed 3)", 3., 2., 30., 1.), p("tslen", "TSLen: bars of the linear regression average of the TRIX (printed 8)", 8., 3., 30., 1.)])
}

fn trade(c: &[f64], e: usize, long: bool, x: usize, why: &str, open: bool) -> Trade {
    Trade { dir: if long { 1.0 } else { -1.0 }, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: x, exit_px: c[x], reason: why.into(), entry_kind: "close", signal_i: x, open, exits: vec![] }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (tl, ts) = (g("trixlen", 3.).round() as usize, g("tslen", 8.).round() as usize);
    let c = &x.c;
    let n = c.len();
    let al = 2.0 / (tl as f64 + 1.0);
    let (mut s1, mut s2, mut s3) = (c[0].ln(), c[0].ln(), c[0].ln());
    let mut trx = vec![0.0; n];
    for t in 1..n {
        let lp = c[t].ln();
        s1 += al * (lp - s1); s2 += al * (s1 - s2);
        let prev = s3; s3 += al * (s2 - s3);
        trx[t] = (s3 - prev) * 100.0;
    }
    let mut avg = vec![f64::NAN; n];
    let sx = (0..ts).map(|i| i as f64).sum::<f64>() / ts as f64;
    let sxx: f64 = (0..ts).map(|i| (i as f64 - sx) * (i as f64 - sx)).sum();
    for t in ts - 1..n {
        let w = &trx[t + 1 - ts..=t];
        let my = w.iter().sum::<f64>() / ts as f64;
        let b = w.iter().enumerate().map(|(i, v)| (i as f64 - sx) * (v - my)).sum::<f64>() / sxx;
        avg[t] = my + b * ((ts - 1) as f64 - sx);
    }
    let mut out = Vec::new();
    let mut cur: Option<(usize, bool)> = None; // entry bar, long
    for t in from.max(ts) ..=to {
        let (bz, sz) = (trx[t] > 0.0 && trx[t - 1] <= 0.0, trx[t] < 0.0 && trx[t - 1] >= 0.0);
        let (ba, sa) = (trx[t] > avg[t] && trx[t - 1] <= avg[t - 1], trx[t] < avg[t] && trx[t - 1] >= avg[t - 1]);
        let want = if sa { Some(false) } else if ba { Some(true) } else if sz { Some(false) } else if bz { Some(true) } else { None };
        if let Some(long) = want {
            if let Some((e, was)) = cur {
                if was == long { continue; }
                out.push(trade(c, e, was, t, if long { "TRIX crosses above" } else { "TRIX crosses below" }, false));
            }
            cur = Some((t, long));
        }
    }
    if let Some((e, long)) = cur { out.push(trade(c, e, long, to, "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trixsc_runs() {
        let r = super::super::sctraub::tests::bars(1500);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5);
        for w in t.windows(2) { assert!(w[1].legs[0].i == w[0].exit_i && w[1].dir == -w[0].dir); }
    }
}
