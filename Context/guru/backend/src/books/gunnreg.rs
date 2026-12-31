//! Murray Gunn, 'Trading Regime Analysis: The Probability of Volatility' (2009), ch.15 'Donchian Channels', pp.226-228: the 'Turtle Type System'.
//! Open long on the highest close of the last 20 periods, open short on the lowest close of the last 20; close long on the lowest close of the last 10, close short on the highest close of the last 10.
//! Book id `gunnreg`. Lane K1 (catalogue-1214, D042163). Independent reference authors/conv-1123/K1/cat1214/gunnreg_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "gunnreg";
const ID: &str = "gunnreg_turtle";
/// R4 #1271 rows 5749, 5755, 5761, 5775: state rules on completed daily, weekly or monthly closes.
const STATE_IDS: &[&str] = &["gunnreg_ma_5_40", "gunnreg_roc_band", "gunnreg_mate", "gunnreg_ma_slope"];
const APPLIED: &str = "Run on actual indices as a declared adaptation (R4 #340); short positions are allowed as printed. A period counts once it is complete (its last session's close). ";

fn state_def(id: &'static str, name: &'static str, rules: &'static [&'static str], notes: String) -> StrategyDef {
    StrategyDef { id, name, group: "Gunn · Trading Regime Analysis", session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules, notes: Box::leak(format!("{APPLIED}{notes}").into_boxed_str()), claim: None }
}

const NOTE: &str = "[3 card-specific unstated choices] The book prints (p.227): 'Open long if the current closing price is the highest closing price for the last 20 periods. Open short if the current closing price is the lowest closing price for the past 20 periods. Close long if the current closing price is the lowest closing price for the last 10 periods. Close short if the current closing price is the highest closing price for the last 10 periods', called a basic discontinuous trend-following system (p.228); it prints no trade list or result (Figure 15.1 is a USDCHF weekly chart with regime shading only). Unstated: (1) the 20- and 10-period windows include the current bar, so the current close must equal the highest (lowest) close of the window; (2) the signal is read on the close and the trade is filled at that same close ('the current closing price'); (3) a bar that closes a position and also opens the opposite one does both (close first, then open). Applied on daily bars of actual indices (the example is a weekly currency chart; the book says the logic is for any market): declared adaptation (R4 #340). Short positions are allowed as printed.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Gunn 'Turtle Type System': 20-period closing-high / low entry, 10-period closing exit", group: "Gunn · Trading Regime Analysis", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"Open long if the current closing price is the highest closing price for the last 20 periods.\" (p.227)",
            "E|\"Open short if the current closing price is the lowest closing price for the past 20 periods.\"",
            "X|\"Close long if the current closing price is the lowest closing price for the last 10 periods.\"",
            "X|\"Close short if the current closing price is the highest closing price for the last 10 periods.\""],
        notes: NOTE, claim: None },
        state_def("gunnreg_ma_5_40", "Gunn 5 / 40 moving average: the Supply/Demand Index (weekly)",
            &["E|\"When the 5 is above the 40, the trend pressure is considered to be up ... when the 5 is below the 40 the trend pressure is considered to be down\" (pp.98-99; PDF p.113-115); \"the system is long when the shorter average is above the longer average and vice versa\" (PDF p.412)",
              "X|Continuous system: the opposite cross reverses the position"],
            "[2 card-specific unstated choices] (1) Simple moving averages. (2) Traded at the close of the period that shows the cross. The book uses the same pair on monthly, weekly and daily bars (option). Its reading of the three together is not coded: \"I do not use the interaction between the time fractals of the Supply/Demand Index as a mechanical trading system\" (PDF p.417).".into()),
        state_def("gunnreg_roc_band", "Gunn rate-of-change cut-offs (10-month ROC beyond 10%)",
            &["E|\"if the ROC is above +10% or below -10%\" the market is trending (PDF p.224): long above, short below",
              "X|Flat while the ROC is inside the cut-offs (\"if the indicator is staying inside the cut-offs then a range-trading regime is in operation\")"],
            "[2 card-specific unstated choices] (1) A trending reading is traded in its direction and left when the ROC is back inside (the book calls it a regime indicator). (2) Traded at the period's close. The monthly S&P 500 example is the default; weekly bars with a smaller cut-off are the book's Australian dollar index case (options).".into()),
        state_def("gunnreg_mate", "Gunn MATE: weekly 5/40 average distance beyond 1%",
            &["E|\"the trend should always be assumed to be in force as long as the difference between the moving averages is above the +1% threshold or below the -1% threshold\" (PDF p.290-295)",
              "X|Flat while the difference is between the thresholds (range-trading regime)"],
            "[2 card-specific unstated choices] (1) Simple moving averages, difference as a percentage of the 40-week average. (2) Traded at the week's close. The one-third position steps at 1%, 2% and 3% that the book mentions as what some systems do are not coded.".into()),
        StrategyDef { id: "gunnreg_pf_count", name: "Gunn point-and-figure range breakout with horizontal count target", group: "Gunn · Trading Regime Analysis", session: 0, dir: "Long/Short",
            status: Status::NotTestable("more than 4 unstated choices (R4 #297/#339): what makes a range, box construction from closes or highs and lows, the entry on the breakout, a stop, what to do at the count; the book calls the count a first price objective and is cautious about using it"),
            needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
            rules: &["E|\"the horizontal counting method is applied by the analyst counting the number of columns that occurred in the range and then applying that number to the breakout level\" (PDF p.221; 10 x 3 copper chart p.216)",
                "X|Projected objective = breakout level plus or minus columns x box size; no stop or exit rule is printed"], notes: "", claim: None },
        StrategyDef { id: "gunnreg_sector_ratio", name: "Gunn sector / S&P 500 monthly ratio envelope", group: "Gunn · Trading Regime Analysis", session: 0, dir: "Long/Short",
            status: Status::NeedsData("the S&P 500 industry group indices of the examples (department stores, pharmaceuticals); sector ETFs are different groups"),
            needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
            rules: &["E|Overweight or underweight when the monthly sector / S&P 500 ratio leaves a 12-month average envelope of 5% (3% for pharmaceuticals), only while the daily 5/40 average of the ratio agrees (PDF p.365-371)",
                "X|Neutral while the ratio is inside the bands"], notes: "", claim: None },
        state_def("gunnreg_ma_slope", "Gunn 21-period moving-average slope",
            &["E|\"if we define the trend as the slope of the moving average\", 21-period average of the close (PDF p.410-411): long while it rises",
              "X|Short while it falls (the opposite slope reverses)"],
            "[3 card-specific unstated choices] (1) Slope = this period's average against the previous one; an unchanged average keeps the last state. (2) Traded at the period's close. (3) Daily bars by default; weekly and monthly are the book's other two fractals (options).".into())]
}

/// Position (-1, 0, 1) after each completed bar of `c`.
fn states(id: &str, c: &[f64], a: usize, b: usize, band: f64) -> Vec<i8> {
    let sma = crate::connors::sma;
    let (fast, slow) = (sma(c, a), sma(c, b.max(1)));
    let mut st: Vec<i8> = (0..c.len()).map(|k| {
        let beyond = |v: f64| if v > band { 1 } else if v < -band { -1 } else { 0 };
        match id {
            "gunnreg_roc_band" => if k < a { 0 } else { beyond((c[k] / c[k - a] - 1.0) * 100.0) },
            "gunnreg_ma_slope" => if k == 0 || !fast[k - 1].is_finite() { 0 } else { let d = fast[k] - fast[k - 1]; if d > 1e-9 { 1 } else if d < -1e-9 { -1 } else { 0 } }, // float noise is not a move
            _ if !slow[k].is_finite() => 0,
            _ => beyond((fast[k] / slow[k] - 1.0) * 100.0),
        }
    }).collect();
    if id == "gunnreg_ma_slope" { for k in 1..st.len() { if st[k] == 0 { st[k] = st[k - 1]; } } } // unchanged average keeps the last state
    st
}

/// Daily target series: each day holds the state of the last completed period (0 daily, 1 weekly, 2 monthly bars).
fn state_targets(id: &str, x: &Ctx, bar: usize, a: usize, b: usize, band: f64) -> Vec<i8> {
    let n = x.r.len();
    let ends: Vec<usize> = match bar {
        1 => { let mut l = crate::books::btp::weekly(x.r).1; l.pop(); l } // the last week or month may still be running
        2 => (0..n.saturating_sub(1)).filter(|&i| x.r[i].date[..7] != x.r[i + 1].date[..7]).collect(),
        _ => (0..n).collect(),
    };
    let c: Vec<f64> = ends.iter().map(|&i| x.c[i]).collect();
    let st = states(id, &c, a, b, band);
    let (mut tgt, mut k, mut now) = (vec![0i8; n], 0, 0);
    for i in 0..n {
        if k < ends.len() && ends[k] == i { now = st[k]; k += 1; }
        tgt[i] = now;
    }
    tgt
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { if STATE_IDS.contains(&id) || matches!(id, "gunnreg_pf_count" | "gunnreg_sector_ratio") { return Some(("gunnreg_trend", "Gunn trend regime rules", "moving averages and rate of change")); }
    (id == ID).then_some(("gunnreg_turtle", "Gunn Turtle type system", "closing channel breakout")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    let bar = |d| p("bar", "Bars: 0 = daily, 1 = weekly, 2 = monthly", d, 0., 2., 1.);
    match id {
        "gunnreg_ma_5_40" => return Some(vec![bar(1.), p("fast", "Short average (periods)", 5., 2., 50., 1.), p("slow", "Long average (periods)", 40., 10., 200., 1.)]),
        "gunnreg_roc_band" => return Some(vec![bar(2.), p("n", "Rate-of-change length (periods)", 10., 2., 60., 1.), p("cut", "Cut-off, %", 10., 1., 30., 1.)]),
        "gunnreg_mate" => return Some(vec![p("cut", "Threshold, % of the 40-week average", 1., 0.5, 10., 0.5)]),
        "gunnreg_ma_slope" => return Some(vec![bar(0.), p("n", "Moving average (periods)", 21., 5., 100., 1.)]),
        _ => {}
    }
    if id != ID { return None; }
    Some(vec![p("entry", "Entry window, periods (printed 20)", 20., 5., 100., 1.), p("exit", "Exit window, periods (printed 10)", 10., 2., 60., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if from >= to || to >= x.r.len() { return None; }
    if STATE_IDS.contains(&id) {
        let schema = params(id)?;
        let v = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).map_or(0.0, |d| d.def));
        let u = |k: &str| v(k).round().max(0.0) as usize;
        let (bar, a, b, band, why) = match id {
            "gunnreg_ma_5_40" => (u("bar"), u("fast").max(1), u("slow"), 0.0, "Opposite average cross"),
            "gunnreg_roc_band" => (u("bar"), u("n").max(1), 1, v("cut"), "Rate of change left this side of the cut-off"),
            "gunnreg_mate" => (1, 5, 40, v("cut"), "Average distance left this side of the threshold"),
            _ => (u("bar"), u("n").max(1), 1, 0.0, "Moving-average slope turned"),
        };
        return Some(super::rbtie::target_trades(x, &state_targets(id, x, bar, a, b, band), from, to, false, why));
    }
    if id != ID { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(1.0) as usize;
    let (ne, nx) = (g("entry", 20.), g("exit", 10.));
    let c = &x.c;
    let top = |t: usize, n: usize| c[t + 1 - n..=t].iter().cloned().fold(f64::MIN, f64::max);
    let bot = |t: usize, n: usize| c[t + 1 - n..=t].iter().cloned().fold(f64::MAX, f64::min);
    let mut out = Vec::new();
    let mut cur: Option<(f64, usize)> = None;
    let close = |cur: &mut Option<(f64, usize)>, out: &mut Vec<Trade>, t: usize| {
        let (d, e) = cur.take().unwrap();
        out.push(Trade { dir: d, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: t, exit_px: c[t], reason: if d > 0.0 { format!("close is the lowest of {nx} closes") } else { format!("close is the highest of {nx} closes") }, entry_kind: "close", signal_i: e, open: false, exits: vec![] });
    };
    for t in from.max(ne.max(nx) - 1)..=to {
        if let Some((d, _)) = cur {
            if (d > 0.0 && c[t] <= bot(t, nx)) || (d < 0.0 && c[t] >= top(t, nx)) { close(&mut cur, &mut out, t); }
        }
        if cur.is_none() {
            if c[t] >= top(t, ne) { cur = Some((1.0, t)); } else if c[t] <= bot(t, ne) { cur = Some((-1.0, t)); }
        }
    }
    if let Some((d, e)) = cur { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "close", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gunnreg_state_rules_flip_on_the_completed_period_and_sign_the_exit_bar() {
        assert_eq!(states("gunnreg_roc_band", &[100., 105., 120., 121., 90.], 2, 1, 10.), [0, 0, 1, 1, -1]);
        assert_eq!(states("gunnreg_ma_slope", &[1., 2., 3., 2., 1.], 2, 1, 0.), [0, 0, 1, 1, -1]);
        let r = super::super::sctraub::tests::bars(900);
        let x = Ctx::new(&r, &r, &[]);
        for id in STATE_IDS {
            let t = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap();
            assert!(!t.is_empty(), "{id}");
            assert!(t.iter().all(|q| q.signal_i == q.exit_i), "{id}");
        }
    }
    #[test]
    fn gunnreg_enters_on_a_closing_high_and_exits_on_a_closing_low() {
        let r = super::super::sctraub::tests::bars(400);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty());
        for q in &t { assert!(q.legs[0].i < q.exit_i || q.open); }
    }
}
