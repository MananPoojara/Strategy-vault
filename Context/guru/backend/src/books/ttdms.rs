//! Lane K4 (17 Dec 2026, D050992; lead order 08:29, category 2): TraderTalk Technical Tutorial (tradertalk.com, 2001 print of the web tutorial), 'Directional Movement System' (pdf pp.97-100) and
//! 'Using The Directional Movement System' (pdf pp.160-162): the DI+/DI- crossover taken only when the ADX is rising, with the crossover bar's extreme as the protective stop and the turn down of an ADX
//! that is above both DI lines as the exit. Book id `ttdms`. Daily bars. Independent reference authors/catalog-1214/k4/ttdms_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::day_trade;

pub const BOOK: &str = "ttdms";
pub const ID: &str = "ttdms_dmi_adx";
pub const POLICY_KIND: (&str, &[&str]) = ("index_etf_or_stock", &["index", "etf", "individual_stock"]);
pub const POLICY_BASIS: &str = "TraderTalk Technical Tutorial, Using The Directional Movement System (pp.160-162): the DI crossover with a rising ADX on daily charts of any market; run on indices, index ETFs and stocks as a declared application (R4 #340), UNVERIFIED";

const NOTE: &str = "[4 card-specific unstated choices (R4 #339) + declared adaptation (R4 #340)] The tutorial prints (pp.98-99, 160-162): DI+ and DI- are the averages of the up and down directional movement related to the average true range over n days, 'Wilder used 14 days and most people stick with that' (the author favours 10); DX = |DI+ - DI-| / (DI+ + DI-) x 100 and the ADX is DX averaged over the same n days; a simple DI+/DI- crossover is the entry, but 'the ADX should be pointed up at all times when entry is being considered': 'I have found it appropriate if, in the range 16-20(25), you have three consecutive up moves in the ADX prior to a DI entry crossover' and 'three consecutive up readings of the ADX above 15'; the stop is the extreme of the crossover bar (the low for a long, the high for a short), or, the author's preference, 'the extreme high (or low) of the preceding price bar'; the exit is the turn down of the ADX while it is above both DI lines ('a good place to take profits and STAND ASIDE'). Counted choices: (1) n = 14 (the printed traditional length; the author's own 10 is the parameter n); (2) the stop is the crossover bar's extreme, not the preceding bar's; (3) 'three consecutive up readings above 15' is read as three consecutive rises of the ADX ending on the crossover bar, with the ADX above 15 on all four readings; (4) the ADX is the mean of the last n DX values (the print says the DX 'averaged ... related to the previous day's average', which could also be read as Wilder's recursive smoothing). Not counted (R4 #404/#479): DI = sum of the directional movement / sum of the true range over n days (the print averages DI+, DI- and TR); the entry is at the close of the crossover bar and the exit at the close of the bar the ADX turns down; a stop passed by a gap fills at the open; a trade open at the end of the data is closed at the last close and flagged open; one position at a time and no reversal on a stop (the author says only that a reverse 'should be strongly considered'); after an ADX exit the card stands aside until the next crossover. Index, index ETF and stock daily bars, price only, no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "TraderTalk DI crossover with a rising ADX: stop at the crossover bar's extreme, exit when the ADX turns down above both DI lines", group: "TraderTalk · Directional Movement System",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|the ADX has risen three days running, above 15, up to the crossover (pp.160-162)",
            "E|enter on the DI+/DI- crossover (long on DI+ over DI-, short the reverse) (pp.99, 160)",
            "X|stop at the extreme of the crossover bar; exit when the ADX turns down while above both DI lines (pp.160-161)"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((ID, "TraderTalk DMI with a rising ADX", "TraderTalk")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "n", label: "DI / ADX length (printed 14; the author favours 10)", def: 14., min: 5., max: 30., step: 1. }, ParamDef { key: "adx_min", label: "ADX floor on the rising readings (printed 15)", def: 15., min: 10., max: 30., step: 1. }, crate::connors::fill_param()])
}

/// (DI+, DI-, ADX) per bar; NaN until defined.
fn dmi(x: &Ctx, n: usize) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let m = x.c.len();
    let (mut dp, mut dm, mut tr) = (vec![0.0; m], vec![0.0; m], vec![0.0; m]);
    for i in 1..m {
        let (up, dn) = (x.h[i] - x.h[i - 1], x.l[i - 1] - x.l[i]);
        if crate::connors::dm_gt(up, dn, x.h[i]) && up > 0.0 { dp[i] = up; } else if crate::connors::dm_gt(dn, up, x.h[i]) && dn > 0.0 { dm[i] = dn; }
        tr[i] = (x.h[i] - x.l[i]).max((x.h[i] - x.c[i - 1]).abs()).max((x.l[i] - x.c[i - 1]).abs());
    }
    let (mut pi, mut mi, mut adx) = (vec![f64::NAN; m], vec![f64::NAN; m], vec![f64::NAN; m]);
    let mut dx = vec![f64::NAN; m];
    for i in n..m {
        let (mut a, mut b, mut c) = (0.0, 0.0, 0.0);
        for j in i + 1 - n..=i { a += dp[j]; b += dm[j]; c += tr[j]; }
        if c > 0.0 { pi[i] = a / c * 100.0; mi[i] = b / c * 100.0; let s = pi[i] + mi[i]; dx[i] = if s > 0.0 { (pi[i] - mi[i]).abs() / s * 100.0 } else { 0.0 }; }
    }
    for i in 2 * n..m {
        if dx[i + 1 - n..=i].iter().all(|v| v.is_finite()) { let mut s = 0.0; for j in i + 1 - n..=i { s += dx[j]; } adx[i] = s / n as f64; }
    }
    (pi, mi, adx)
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || to >= x.c.len() || from > to { return None; }
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (n, floor) = (g("n").round() as usize, g("adx_min"));
    let (pi, mi, adx) = dmi(x, n);
    let mut out = vec![];
    let mut pos: Option<(f64, usize, f64, f64)> = None; // dir, entry bar, price, stop
    let close_fill = crate::connors::at_close(p);
    let kind = if close_fill { "close" } else { "open" };
    let fill = |k: usize| if close_fill { Some((k, x.c[k])) } else { crate::connors::next_real(x, k, to).map(|j| (j, x.o[j])) };
    for k in from.max(2 * n + 4)..=to {
        if let Some((d, ei, ep, stop)) = pos {
            if k > ei || (!close_fill && k == ei) {
                let hit = if d > 0.0 { x.l[k] <= stop } else { x.h[k] >= stop };
                if hit {
                    let px = if d > 0.0 { if x.o[k] <= stop { x.o[k] } else { stop } } else if x.o[k] >= stop { x.o[k] } else { stop };
                    out.push(day_trade(d, ei, ep, k, px, "stop", kind, false)); pos = None; continue;
                }
                if adx[k] < adx[k - 1] && adx[k] > pi[k] && adx[k] > mi[k] {
                    if let Some((j, px)) = fill(k) { out.push(day_trade(d, ei, ep, j, px, "ADX turned down above both DI lines", kind, false)); pos = None; } continue;
                }
            }
            continue;
        }
        let rising = adx[k] > adx[k - 1] && adx[k - 1] > adx[k - 2] && adx[k - 2] > adx[k - 3] && adx[k - 3] > floor;
        if !rising { continue; }
        if pi[k] > mi[k] && pi[k - 1] <= mi[k - 1] { pos = fill(k).map(|(j, px)| (1.0, j, px, x.l[k])); }
        else if mi[k] > pi[k] && mi[k - 1] <= pi[k - 1] { pos = fill(k).map(|(j, px)| (-1.0, j, px, x.h[k])); }
    }
    if let Some((d, ei, ep, _)) = pos { out.push(day_trade(d, ei, ep, to, x.c[to], "open at the end of the data", kind, true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(b: &[(f64, f64, f64, f64)]) -> Vec<Row> {
        b.iter().enumerate().map(|(i, &(o, h, l, c))| Row { ticker: "T".into(), date: format!("20{:02}-{:02}-{:02}", 10 + i / 360, (i / 28) % 12 + 1, i % 28 + 1), open: o, high: h, low: l, close: c, volume: None }).collect()
    }
    #[test]
    fn a_flat_market_has_no_signal_and_the_dmi_is_defined() {
        let b: Vec<(f64, f64, f64, f64)> = (0..120).map(|i| { let p = 100.0 + (i % 2) as f64; (p, p + 1.0, p - 1.0, p) }).collect();
        let r = rows(&b);
        let x = Ctx::new(&r, &r, &[]);
        let (pi, mi, adx) = dmi(&x, 14);
        assert!(pi[40].is_finite() && mi[40].is_finite() && adx[60].is_finite());
        assert!(run(ID, &x, 0, 119, &Params::new()).unwrap().is_empty());
    }
    /// K4_CSV=<csv> K4_T=<ticker> K4_DUMP=<out>: trades on one ticker, for authors/catalog-1214/k4/ttdms_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("K4_CSV"), std::env::var("K4_T"), std::env::var("K4_DUMP")) else { return };
        let mut r: Vec<Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: None });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let mut s = String::new();
        for (tag, kv) in [("", ""), ("|n=10", "n=10"), ("|adx_min=20", "adx_min=20")] {
            let mut p = Params::new();
            if let Some((k, v)) = kv.split_once('=') { p.insert(k.into(), v.parse().unwrap()); }
            for tr in run(ID, &x, 0, r.len() - 1, &p).unwrap() { s += &format!("{ID}{tag}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.legs[0].px, tr.exit_px, tr.open); }
        }
        std::fs::write(out, s).unwrap();
    }
}
