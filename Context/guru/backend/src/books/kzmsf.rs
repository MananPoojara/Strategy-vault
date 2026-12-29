//! K.A.L.O.S.Z. Archive of MetaStock Formulas (Polish web archive 'Archiwum formul - MetaStock', saved 2001; research share
//! USB HDD 1/MetaStock/@Systems & Indicators/K.A.L.O.S.Z Archive of Metastock Formulas/K.A.L.O.S.Z Archive of Metastock
//! Formulas.pdf). Book id `kzmsf`. Live: Marek Lewandowski's 'MACDhistogram Trading System' and Chris Lindstedt's
//! 'No Name 1' (written for Svein Andersen, MetaStock list, 14 Jul 1998). Lane K6 (titles loop, 31 Oct 2026);
//! independent check authors/titles-1030/K6w/k6_ref.py (header).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::mkits::{ema, macd, stoch};
use super::dgmf::{ema as ema_na, linreg};
use super::rrsim::{highest, lowest, o, run_ts, A, P};
use super::rbtie::{mk, target_trades};
use super::svtvc::sma_exact as sma;

/// Admitted ids (authors/titles-1030/K6w/k6_ref.py (header)).
pub const REVIEWED: &[&str] = &["kzmsf_macd_hist", "kzmsf_no_name_1", "kzmsf_smi", "kzmsf_stochrsi_macd", "kzmsf_goedde", "kzmsf_obtr", "kzmsf_obtr_lines"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE_M: &str = "[Declared readings] MetaStock MACD() = exponential averages of the close at 15% and 7.5% (12/26 bars); the histogram = MACD() - Mov(MACD(),9,E), the averages seeded with the simple average of their first values. Stoch(5,3) = MetaStock's 5-day %K slowed over 3 days. The printed system options (Entry and Exit price = Open, Delay 0, Positions Both) mean: the conditions use yesterday's values (Ref(...,-1)) and fill at today's open. There are no close rules, so each opposite entry reverses the position; when neither condition holds the position is kept. Not coded: the 'KAMELEON' variant that switches on the system's own equity curve. Daily bars; indices, ETFs and US/India stocks are a declared application; no results printed.";
const NOTE_N: &str = "[Declared readings] Code read as printed: Mov(C-1,5,S) is the 5-day simple average of the close minus 1 price unit (Lindstedt: 'I have guessed what you mean by 1 day horizontal shift'); option: yesterday's 5-day average. Stoch(5,3) = MetaStock's 5-day %K slowed over 3 days (Andersen's 'double smoothing' is not coded; Lindstedt did not know it). The printed close rule ValueWhen(1,HIGH1,L) would always return today's low and never exit, so it is read as the request states it: exit when the close is below the low of the bar with the highest high since the latest entry signal (the code's HighestSince; a later bar with an equal high counts); option: since the actual entry, as Andersen worded it. Long only; signals and fills at the close (MetaStock defaults); a new entry signal while long only resets the reference bar. Lindstedt tested it on Swedish stocks and prints no figures; indices, ETFs and US/India stocks are a declared application. [Unstated choices, honest count 6 (R4 #400/#408)] (1) Mov(C-1,5,S) reading (stated above); (2) exit rule ValueWhen reading (stated above); (3) HighestSince equal-high tie (stated above); (4) long only (stated above); (5) fills at close (stated above); (6) new signal while long resets reference (stated above).";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, dir, rules, notes| StrategyDef { id, name, group: "K.A.L.O.S.Z. MetaStock formula archive", session: 0, dir, status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: "kzmsf", rules, notes, claim: None };
    let mut v = vec![
        d("kzmsf_macd_hist", "MACDhistogram system (Lewandowski): MACD histogram sign with a Stoch(5,3) filter, reverse at the open", "Long/Short", &[
            "F|\"MACDhistogram: MACD()-Mov(MACD(),9,E)\"",
            "E|\"Enter Long: Ref(MACDhistogram,-1)>0 AND Ref(Stoch(5,3),-1)<80\"",
            "E|\"Enter Short: Ref(MACDhistogram,-1)<0 AND Ref(Stoch(5,3),-1)>20\"",
            "X|System options \"Entry and Exit price: Open; Delay 0; Positions: Both\": no close rules, the opposite entry reverses"], NOTE_M),
        d("kzmsf_no_name_1", "No Name 1 (Lindstedt for Andersen): close above yesterday's high, out below the low of the highest bar", "Long", &[
            "E|\"Enter Long: C> Ref(H,-1) AND C> Mov(C-1,5,S) AND Stoch(5,3)>Ref(Stoch(5,3),-1)\"",
            "X|\"Close Long: HIGH1:=HighestSince(1,C>Ref(H,-1) AND C> Mov(C-1,5,S) AND Stoch(5,3)>Ref(Stoch(5,3),-1),H); C<ValueWhen(1,HIGH1,L)\"",
            "X|Andersen's rule: \"To days close is lower than the low of the highest bar since enter long\""], NOTE_N),
    ];
    v.extend([
        d("kzmsf_smi", "Blau Stochastic Momentum Index SMI(13,25,2) against its signal line", "Long/Short",
            &["E|buy when the SMI rises above its signal line, sell when it falls below (pdf p.321)", "E|option: buy when it falls below -40 and rises back above, sell the mirror at +40 (pdf p.321)", "X|The opposite signal closes and reverses (not printed; declared)"],
            "Formula as printed (pdf p.304, 306). Unstated (3): signal EMA 8 (printed only as 3 to 12 bars); the signal-line rule rather than the +-40 one; the opposite signal is the exit. Next-open fills."),
        d("kzmsf_stochrsi_macd", "StochRSI(8) taken only with the sign of MACD(13,34)", "Long/Short",
            &["F|\"Mov((RSI(8)-LLV(RSI(8),8))/(HHV(RSI(8),8)-(LLV(RSI(8),8))),5,w)*100\"", "F|MACD 13-34-89 above zero confirms longs, below zero shorts (pdf p.323)", "E|Buy when the line crosses up through 20, sell when it crosses down through 80, only with the MACD line on the same side of zero (levels not printed; declared)", "X|The opposite signal closes and reverses (not printed; declared)"],
            "Unstated (3): buy when the line crosses up through 20, sell when it crosses down through 80; the MACD line is EMA13 - EMA34 (89 is only its plotted signal); the opposite confirmed signal is the exit. Next-open fills."),
        d("kzmsf_goedde", "Goedde regression oscillator screen: strong slope, price below the line", "Long",
            &["E|\"ColB > 50 and ColA >-15 and ColA < -5\": Slope/Close = 10000*LinRegSlope(C,63)/C, oscillator = 100*(C/LinearReg(C,63)-1) (pdf p.343-344)", "X|The screen prints no exit: sell when the oscillator rises above +14, the printed upper line (declared)"],
            "A screen, no exit. Unstated (2): sell when the oscillator rises above +14 (the printed upper line); next-open fills."),
        d("kzmsf_obtr", "Bierovic On Balance True Range: EMA9 cross after an oscillator divergence", "Long/Short",
            &["F|add the true range on up closes, subtract it on down closes; 9-day exponential average (pdf p.376)", "E|after a bullish price/oscillator divergence buy when OBTR crosses above its average; bearish mirror (pdf p.376-377)", "X|The opposite signal closes and reverses (not printed; declared)"],
            "Unstated (3): swing = lowest/highest of the 2 bars either side (known 2 bars later); oscillator = RSI(14), one of the three named; the opposite signal is the exit. Next-open fills."),
        d("kzmsf_obtr_lines", "On Balance True Range short line over the intermediate and long lines, with MACD and stochastic", "Long/Short",
            &["F|short = EMA10 of the running sum (equal closes count as down, as printed), intermediate = EMA10 of it, long = EMA10 again (pdf p.379-380)", "E|buy when the short line crosses above both while MACD and stochastic give buy signals (pdf p.379)", "X|The opposite signal closes and reverses (not printed; declared)"],
            "A list member's reconstruction of another user's indicator. Unstated (4): MACD 12/26/9 and stochastic 5,3; their buy signal = line above its average; shorts mirror the buy; the opposite signal is the exit. Next-open fills."),
    ]);
    v
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match id {
        "kzmsf_macd_hist" => Some(("kzmsf_macd_hist", "Lewandowski MACDhistogram", "MACD 12/26/9, Stoch(5,3) 80/20")),
        "kzmsf_no_name_1" => Some(("kzmsf_no_name_1", "Lindstedt No Name 1", "long only, close rules")),
        "kzmsf_smi" => Some(("kzmsf_smi", "Blau SMI", "13,25,2 and its signal line")),
        "kzmsf_stochrsi_macd" => Some(("kzmsf_stochrsi_macd", "StochRSI with MACD sign", "StochRSI 8, MACD 13/34")),
        "kzmsf_goedde" => Some(("kzmsf_goedde", "Goedde regression screen", "63 bars")),
        "kzmsf_obtr" => Some(("kzmsf_obtr", "On Balance True Range", "divergence and EMA9 cross")),
        "kzmsf_obtr_lines" => Some(("kzmsf_obtr", "On Balance True Range", "three lines with MACD and stochastic")),
        _ => None,
    }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    match id {
        "kzmsf_macd_hist" => Some(vec![p("hi", "Stoch(5,3) long filter: below (code 80)", 80., 50., 100., 1.), p("lo", "Stoch(5,3) short filter: above (code 20)", 20., 0., 50., 1.)]),
        "kzmsf_no_name_1" => Some(vec![p("shift", "Average test: 0 = Mov(C-1,5,S) as coded, 1 = yesterday's 5-day average", 0., 0., 1., 1.),
            p("since_entry", "Highest bar since: 0 = the latest entry signal (code), 1 = the actual entry (request)", 0., 0., 1., 1.)]),
        "kzmsf_smi" => Some(vec![p("signal", "Signal EMA (printed: 3 to 12)", 8., 3., 12., 1.), p("rule", "1 = signal-line cross, 2 = back across +-40", 1., 1., 2., 1.)]),
        "kzmsf_stochrsi_macd" => Some(vec![p("level", "Buy cross level; sell = 100 - it", 20., 5., 50., 5.)]),
        "kzmsf_goedde" => Some(vec![p("exit", "Sell above this oscillator value", 14., -5., 30., 1.)]),
        "kzmsf_obtr" => Some(vec![p("strength", "Bars each side of a swing", 2., 1., 10., 1.), p("rsi", "RSI length", 14., 2., 30., 1.)]),
        "kzmsf_obtr_lines" => Some(Vec::new()),
        _ => None,
    }
}

/// Running sum of the true range, signed by the close; `equal` is the sign of an unchanged close.
fn obtr(x: &Ctx, equal: f64) -> Vec<f64> {
    let mut sum = 0.;
    (0..x.c.len()).map(|i| {
        if i > 0 {
            let (c, p) = (x.c[i], x.c[i - 1]);
            sum += if c > p { 1. } else if c < p { -1. } else { equal } * (x.h[i].max(p) - x.l[i].min(p));
        }
        sum
    }).collect()
}

/// +1 buy, -1 sell, 0 nothing on each bar.
fn signals(id: &str, x: &Ctx, g: &dyn Fn(&str) -> f64) -> Vec<i8> {
    let (c, n) = (&x.c, x.c.len());
    let up = |a: &[f64], b: &[f64], i: usize| i > 0 && a[i - 1] <= b[i - 1] && a[i] > b[i];
    let k = |v: f64| vec![v; n];
    let pick = |f: &dyn Fn(usize) -> (bool, bool)| (0..n).map(|i| { let (b, s) = f(i); b as i8 - s as i8 }).collect::<Vec<i8>>();
    match id {
        "kzmsf_smi" => {
            let hl: Vec<(f64, f64)> = (0..n).map(|i| (highest(&x.h, 13, i), lowest(&x.l, 13, i))).collect();
            let num: Vec<f64> = (0..n).map(|i| c[i] - 0.5 * (hl[i].0 + hl[i].1)).collect();
            let den: Vec<f64> = hl.iter().map(|(h, l)| h - l).collect();
            let (a, b) = (ema_na(&ema_na(&num, 25), 2), ema_na(&ema_na(&den, 25), 2));
            let s: Vec<f64> = (0..n).map(|i| 100. * a[i] / (0.5 * b[i])).collect();
            if g("rule") >= 1.5 { let (lo, hi) = (k(-40.), k(40.)); pick(&|i| (up(&s, &lo, i), up(&hi, &s, i))) }
            else { let sig = ema_na(&s, g("signal") as usize); pick(&|i| (up(&s, &sig, i), up(&sig, &s, i))) }
        }
        "kzmsf_stochrsi_macd" => {
            let r = crate::connors::rsi(c, 8);
            let raw: Vec<f64> = (0..n).map(|i| {
                if i < 7 || r[i - 7..=i].iter().any(|v| !v.is_finite()) { return f64::NAN; }
                let (hi, lo) = (highest(&r, 8, i), lowest(&r, 8, i));
                if hi > lo { (r[i] - lo) / (hi - lo) } else { f64::NAN }
            }).collect();
            let line: Vec<f64> = (0..n).map(|i| if i < 4 { f64::NAN } else { (0..5).map(|j| (5 - j) as f64 * raw[i - j]).sum::<f64>() * 100. / 15. }).collect();
            let (f, s) = (ema_na(c, 13), ema_na(c, 34));
            let (lo, hi) = (k(g("level")), k(100. - g("level")));
            pick(&|i| (up(&line, &lo, i) && f[i] > s[i], up(&hi, &line, i) && f[i] < s[i]))
        }
        "kzmsf_goedde" => {
            let (val, slope) = { let l = linreg(c, 63); (l.0, l.1) };
            let osc: Vec<f64> = (0..n).map(|i| 100. * (c[i] / val[i] - 1.)).collect();
            let top = k(g("exit"));
            pick(&|i| (10000. * slope[i] / c[i] > 50. && osc[i] > -15. && osc[i] < -5., up(&osc, &top, i)))
        }
        "kzmsf_obtr" => {
            let line = obtr(x, 0.);
            let avg = ema(&line, 9);
            let (w, r) = (g("strength").max(1.) as usize, crate::connors::rsi(c, g("rsi") as usize));
            let (mut low, mut high, mut side) = (None::<(f64, f64)>, None::<(f64, f64)>, 0i8);
            (0..n).map(|i| {
                if i >= 2 * w {
                    let m = i - w;
                    if x.l[m] <= lowest(&x.l, 2 * w + 1, i) && r[m].is_finite() {
                        if low.is_some_and(|(p, q)| x.l[m] < p && r[m] > q) { side = 1; }
                        low = Some((x.l[m], r[m]));
                    }
                    if x.h[m] >= highest(&x.h, 2 * w + 1, i) && r[m].is_finite() {
                        if high.is_some_and(|(p, q)| x.h[m] > p && r[m] < q) { side = -1; }
                        high = Some((x.h[m], r[m]));
                    }
                }
                if side == 1 && up(&line, &avg, i) { 1 } else if side == -1 && up(&avg, &line, i) { -1 } else { 0 }
            }).collect()
        }
        _ => {
            let short = ema(&obtr(x, -1.), 10);
            let mid = ema(&short, 10);
            let long = ema(&mid, 10);
            let m = { let (f, s) = (ema_na(c, 12), ema_na(c, 26)); (0..n).map(|i| f[i] - s[i]).collect::<Vec<_>>() };
            let ms = ema_na(&m, 9);
            let st = stoch(x, 5, 3);
            let over = |i: usize| short[i] > mid[i] && short[i] > long[i];
            let under = |i: usize| short[i] < mid[i] && short[i] < long[i];
            pick(&|i| {
                if i < 35 { return (false, false); }
                let d = (st[i - 2] + st[i - 1] + st[i]) / 3.;
                (over(i) && !over(i - 1) && m[i] > ms[i] && st[i] > d, under(i) && !under(i - 1) && m[i] < ms[i] && st[i] < d)
            })
        }
    }
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(f64::NAN, |d| d.def));
    if id != "kzmsf_macd_hist" && id != "kzmsf_no_name_1" {
        let want = signals(id, x, &g);
        let long_only = id == "kzmsf_goedde";
        return Some(run_ts(x, from, to, |i, st, _now, next| {
            if want[i] == 1 && st.pos != 1 { next.push(o(A::Buy, P::Mkt, "Buy")); }
            else if want[i] == -1 && long_only { if st.pos == 1 { next.push(o(A::Xl, P::Mkt, "Exit")); } }
            else if want[i] == -1 && st.pos != -1 { next.push(o(A::Sell, P::Mkt, "Sell")); }
        }));
    }
    let (c, n) = (&x.c, x.c.len());
    let st = stoch(x, 5, 3);
    if id == "kzmsf_macd_hist" {
        let m = macd(c);
        let s = ema(&m, 9);
        let mut tgt = vec![0i8; n];
        for k in 0..n {
            let hst = m[k] - s[k];
            let prev = if k > 0 { tgt[k - 1] } else { 0 };
            tgt[k] = if hst > 0. && st[k] < g("hi") { 1 } else if hst < 0. && st[k] > g("lo") { -1 } else { prev };
        }
        return Some(target_trades(x, &tgt, from, to, true, "reverse"));
    }
    let (shift, since_entry) = (g("shift").round() >= 1., g("since_entry").round() >= 1.);
    let a5 = sma(c, 5);
    let sig = |i: usize| i > 0 && c[i] > x.h[i - 1] && (if shift { c[i] > a5[i - 1] } else { c[i] > a5[i] - 1. }) && st[i] > st[i - 1];
    let (mut out, mut cur, mut rb) = (vec![], None::<(usize, f64)>, 0usize);
    for i in from..=to {
        let e = sig(i);
        match cur {
            Some((ei, ep)) => {
                if e && !since_entry { rb = i; } else if x.h[i] >= x.h[rb] { rb = i; }
                if c[i] < x.l[rb] { out.push(mk(1., ei, ep, "close", i, c[i], "close below the low of the highest bar", false, i)); cur = None; }
            }
            None => if e { cur = Some((i, c[i])); rb = i; },
        }
    }
    if let Some((ei, ep)) = cur { out.push(mk(1., ei, ep, "close", to, c[to], "open", true, to)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn archive_rules_of_r4_1236_run() {
        let ids: Vec<&str> = REVIEWED[2..].iter().copied().filter(|id| *id != "kzmsf_goedde").collect();
        super::super::nijat::tests::sane(run, &ids);
        // the screen wants a slope above 0.5 % a day with the close 5-15 % under its line: a steep rise with deep swings
        let c = |i: usize| 100. * (0.008 * i as f64 + 0.18 * (i as f64 / 7.).sin()).exp();
        let r = (0..1000usize).map(|i| {
            let (o, c) = (c(i.saturating_sub(1)), c(i));
            Row { ticker: "T".into(), date: format!("{:04}-{:02}-{:02}", 2000 + i / 336, 1 + i / 28 % 12, 1 + i % 28), open: o, high: o.max(c) * 1.01, low: o.min(c) * 0.99, close: c, volume: None }
        }).collect();
        super::super::nijat::tests::sane_on(r, run, &["kzmsf_goedde"]);
    }
    #[test]
    fn no_name_1_exits_below_the_low_of_the_highest_bar() {
        // (high, low, close): rising run, entry signal, a new high bar, then a close below that bar's low
        let mut b = vec![(10., 9., 9.5); 8];
        b.extend([(10., 9., 9.2), (11., 9.5, 10.8), (13., 11., 12.5), (12.8, 11.5, 12.), (12., 10., 10.5)]);
        let r: Vec<Row> = b.iter().enumerate().map(|(i, &(h, l, c))| Row { ticker: "T".into(), date: format!("2001-01-{:02}", i + 1), open: c, high: h, low: l, close: c, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("kzmsf_no_name_1", &x, 0, r.len() - 1, &Params::new()).unwrap();
        // bar 9: 10.8 > 10, > SMA5 9.7 - 1, Stoch 62.5 > 40 -> buy 10.8; bar 10 signals again and is the highest bar (low 11);
        // bar 12 closes 10.5 < 11 -> out
        assert_eq!(t.iter().map(|z| (z.legs[0].i, z.legs[0].px, z.exit_i, z.exit_px)).collect::<Vec<_>>(), vec![(9, 10.8, 12, 10.5)]);
        let m = run("kzmsf_macd_hist", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(m.is_empty(), "MACD needs 26 + 9 bars");
        assert!(run("kzmsf_x", &x, 0, 5, &Params::new()).is_none());
    }
}

// Instrument admission: K.A.L.O.S.Z. MetaStock archive (Lewandowski, Lindstedt) 2026-10-31 (titles lane K6).
// Admission only for the module REVIEWED lists (authors/titles-1030/K6w/k6_ref.py (header)).
// Runs on actual indices, ETFs and stocks, US and India (index_etf_or_stock, nifty50 basket, declared application).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "kzmsf" && crate::books::kzmsf::reviewed(def.id),
    label: "MetaStock formulas posted for any security (Lindstedt tested on Swedish stocks, no figures); indices, ETFs and US/India stocks are a declared application.",
    basis: "K.A.L.O.S.Z. Archive of MetaStock Formulas: 'MACDhistogram Trading System by Marek Lewandowski'; 'No Name 1' (Chris Lindstedt for Svein Andersen, 1998)",
};
