//! Walter Bressert, The Power of Oscillator/Cycle Combinations (1991, D050837): the oscillator setup + price trigger cards
//! (R4 #1313). Book id `brosc`; the 3-10 oscillator sell card stays in brosc.rs. Weekly signals become resting stop orders
//! that are worked day by day. brosc_bond_rsi3 is held (R4 #240); its engine run is commit c336c5e5d. Lane K5, 31 Dec 2026.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::lc3::bars;
use super::msws::{ema, sma};
use super::tselhs::Book;

const BOND: &str = "brosc_bond_rsi3";
const GOLD: &str = "brosc_gold_cycle";

const BOND_RULES: &[&str] = &[
    "F|Oscillator: the 3-day RSI smoothed with a 3-day average (p.139). Daily Treasury bonds; Buy Line 30, Sell Line 70 for a top (p.146), 75 for leaving a long (p.139)",
    "E|Long: the oscillator drops below 30 and turns up; buy above the high of the upturn day (p.142). Short: it rises above 70 and turns down; sell below the low of that day, not less than 5 days from the cycle low (p.146)",
    "X|Long: stop at the lowest low of the Trading Cycle; exit when the oscillator has been above 75, turns down, and price breaks that day's low (p.143). Short: the mirror",
];
const GOLD_RULES: &[&str] = &[
    "F|Weekly gold. MACD 26, 12, 9; the oscillator is MACD minus its signal line, and its Crossover is its 3-week average (p.118). Levels are US$ per ounce",
    "E|Buy above the high of the week the oscillator crosses above its Crossover, within 2 weeks (p.119, p.129), after one of three patterns: Oversold (low below -1), Kiss (from above zero down to between .50 and -.99), Hook (a low below -1, a rise that stays below zero, a dip under the Crossover) (pp.119-120)",
    "X|Stop at the lowest low of the pattern; sell below the low of the week the oscillator crosses back under its Crossover (the p.143 exit applied to gold)",
];
const GOLD_NOTE: &str = "Run on Norgate COMEX gold (&GC, back-adjusted), 1978-2020; the book studied weekly gold charts of 1981-89. The levels -1, .50 and -.99 are taken literally in US$, although gold has since traded at several times the 1989 price, so the same level is a smaller move later. Long only: the book finds no consistent pattern at tops (p.130). Unstated in the book, our choices (3): (1) stop and exit as p.143 prints them for bonds: stop under the pattern's lowest low, leave below the low of the week the oscillator crosses down; (2) a Hook's rise must stay below zero ('generally below 0'); (3) a waiting exit order is withdrawn if the oscillator crosses back up, and a waiting buy order if it crosses down. The book's 11 to 23 week timing band between cycle lows is not applied: it needs cycle lows picked by eye.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, dir, status, rules, notes| StrategyDef { id, name, group, session: 0, dir, status, needs_volume: false, needs_vix: false, needs_series: &[], book: "brosc", rules, notes, claim: None };
    vec![
        d(BOND, "Smoothed 3-day RSI Trading Cycle turns on Treasury bonds", "Ch.10 Relative Strength Index", "Long/Short",
            Status::NotTestable("held, R4 #240: entry and protective stop on one day in unknown order in 54 of 993 trades (5.4%) on &ZB daily bars"), BOND_RULES, ""),
        d(GOLD, "Weekly gold MACD-detrend Oversold, Kiss and Hook buys", "Ch.8 Primary Cycle in gold", "Long", Status::Live, GOLD_RULES, GOLD_NOTE),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let f = ("brosc_cycle", "Bressert oscillator cycle turns");
    match id { BOND => Some((f.0, f.1, "Smoothed 3-day RSI, T-bonds")), GOLD => Some((f.0, f.1, "MACD detrend, weekly gold")), _ => None }
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == GOLD).then(|| vec![ParamDef { key: "wait", label: "Weeks the buy order stays working (book: by the second)", def: 2., min: 1., max: 4., step: 1. }])
}

/// What is known at the close of a day.
#[derive(Clone, Copy)]
pub enum Ev {
    /// Long stop entry above `lvl` with protective stop `stop`, working up to and including day `until`.
    Buy { lvl: f64, stop: f64, until: usize },
    /// Leave a long below `lvl`.
    SellOut { lvl: f64 },
    /// The oscillator turned: withdraw the buy order (`down`) or the long's exit order.
    Turn { down: bool },
}

/// Works the orders on daily bars. `ev[i]` takes effect from day i+1.
pub fn work(x: &Ctx, from: usize, to: usize, ev: &[Vec<Ev>]) -> Vec<Trade> {
    let mut pos = Book::new();
    let mut buy: Option<(f64, f64, usize)> = None;
    let (mut out, mut stop): (Option<f64>, f64) = (None, f64::NAN);
    for i in 0..=to {
        if i >= from {
            if pos.side() > 0. {
                let lvl = out.map_or(stop, |v| v.max(stop));
                if x.l[i] < lvl { pos.exit(i, x.o[i].min(lvl), if lvl > stop { "turn-down trigger" } else { "stop" }); }
            } else if let Some((t, s, u)) = buy {
                if i <= u && x.h[i] > t && x.o[i] > s {
                    pos.enter(1., i, x.o[i].max(t), "stop"); stop = s; buy = None; out = None;
                    if x.l[i] < s { pos.exit(i, s, "stop"); }
                }
            }
        }
        for e in &ev[i] {
            match *e {
                Ev::Buy { lvl, stop, until } => buy = Some((lvl, stop, until)),
                Ev::SellOut { lvl } => if pos.side() > 0. { out = Some(lvl) },
                Ev::Turn { down } => if down { buy = None } else { out = None },
            }
        }
    }
    pos.done(to, x.c[to])
}

/// (first day, last day, open, high, low, close)
type Bar = (usize, usize, f64, f64, f64, f64);

/// Last day of the k-th bar after bar w (no limit when the data ends first).
fn until(wk: &[Bar], w: usize, k: usize) -> usize { wk.get(w + k).map_or(usize::MAX, |b| b.1) }

/// MACD(12, 26) minus its 9-bar signal line.
fn macd_spread(c: &[f64]) -> Vec<f64> {
    let (f, s) = (ema(c, 12), ema(c, 26));
    let m: Vec<f64> = f.iter().zip(&s).map(|(a, b)| a - b).collect();
    let g = ema(&m, 9);
    m.iter().zip(&g).map(|(a, b)| a - b).collect()
}

/// The weekly gold patterns on oscillator `d` with crossover `cx`: (up-cross week, lowest low of the pattern).
fn gold_setups(wk: &[Bar], d: &[f64], cx: &[f64]) -> Vec<(usize, f64)> {
    let mut out = vec![];
    // stretches under the crossover as (lowest oscillator, lowest price low); highest oscillator above it
    let (mut under, mut prev, mut over_max): (Option<(f64, f64)>, Option<(f64, f64)>, f64) = (None, None, f64::NEG_INFINITY);
    for w in 1..d.len() {
        if !(cx[w].is_finite() && cx[w - 1].is_finite()) { continue; }
        if d[w] < cx[w] && d[w - 1] >= cx[w - 1] { under = Some((d[w], wk[w].4)); }
        if let Some(u) = under.as_mut() { u.0 = u.0.min(d[w]); u.1 = u.1.min(wk[w].4); }
        if d[w] > cx[w] && d[w - 1] <= cx[w - 1] {
            if let Some((lo, price)) = under {
                let oversold = lo < -1.;
                let kiss = over_max > 0. && (-0.99..=0.5).contains(&lo);
                let hook = prev.filter(|p| over_max < 0. && p.0 < -1.);
                if oversold || kiss { out.push((w, price)); } else if let Some(p) = hook { out.push((w, price.min(p.1))); }
                prev = under;
            }
            under = None;
            over_max = d[w];
        }
        if d[w] > cx[w] { over_max = over_max.max(d[w]); }
    }
    out
}

fn gold_events(x: &Ctx, to: usize, wait: usize) -> Vec<Vec<Ev>> {
    let wk = bars(x, to, true);
    let d = macd_spread(&wk.iter().map(|b| b.5).collect::<Vec<_>>());
    let cx = sma(&d, 3);
    let mut ev = vec![vec![]; to + 1];
    for w in 1..wk.len() {
        // below this week's low a long is left, and a waiting buy order is withdrawn
        if d[w] < cx[w] && d[w - 1] >= cx[w - 1] { ev[wk[w].1].extend([Ev::Turn { down: true }, Ev::SellOut { lvl: wk[w].4 }]); }
        if d[w] > cx[w] && d[w - 1] <= cx[w - 1] { ev[wk[w].1].push(Ev::Turn { down: false }); }
    }
    for (w, low) in gold_setups(&wk, &d, &cx) {
        ev[wk[w].1].push(Ev::Buy { lvl: wk[w].3, stop: low, until: until(&wk, w, wait) });
    }
    ev
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != GOLD || from >= to || to >= x.r.len() { return None; }
    let wait = p.get("wait").copied().unwrap_or(2.).max(1.) as usize;
    Some(work(x, from, to, &gold_events(x, to, wait)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn orders_fill_leave_on_the_turn_and_lapse() {
        let rows: Vec<Row> = [(100., 101., 99., 100.), (100., 103., 100., 102.), (102., 104., 101., 101.), (101., 101., 97., 98.)]
            .iter().enumerate().map(|(i, b)| Row { date: format!("2000-01-{:02}", i + 1), ticker: "T".into(), open: b.0, high: b.1, low: b.2, close: b.3, volume: None }).collect();
        let x = Ctx::new(&rows, &rows, &[]);
        let mut ev = vec![vec![]; 4];
        ev[0].push(Ev::Buy { lvl: 101., stop: 95., until: 2 });
        ev[2].push(Ev::SellOut { lvl: 99. });
        let t = work(&x, 0, 3, &ev);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (1, 101., 3, 99.));
        ev[0] = vec![Ev::Buy { lvl: 103.5, stop: 95., until: 1 }];
        assert!(work(&x, 0, 3, &ev).is_empty());
    }
    #[test]
    fn oversold_and_hook_setups() {
        let wk: Vec<Bar> = (0..9).map(|i| (i, i, 10., 12., 10. - i as f64 * 0.1, 11.)).collect();
        // down-cross week 2 (low -3), up-cross week 3 (oversold); stays below zero; down week 5, up week 6 (hook)
        let d = [0., 0., -3., -0.4, -0.3, -0.8, -0.2, -0.1, -0.1];
        let got: Vec<usize> = gold_setups(&wk, &d, &[-0.6; 9]).iter().map(|s| s.0).collect();
        assert_eq!(got, vec![3, 6]);
    }
}
