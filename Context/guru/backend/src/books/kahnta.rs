//! Michael N. Kahn, "Technical Analysis Plain and Simple" (3rd ed., Pearson 2010; catalogue rows D080858 and D044341, two copies of the 3rd edition), ch.8 pp.60-61, Figure 8.4 CBT soybeans:
//! the 50-day simple averages of the highs and of the lows, "breakouts higher are indicated by prices crossing above the high average; crosses below the bottom low average indicate new market declines".
//! Same rule as the Luca high-low band (lcgcm_hlband) with the printed 50 days, so the run is delegated to it; this card exists so that Kahn's default (50 days, soybeans) is what the user sees.
//! Book id `kahnta`. Lane K6 (19 Dec 2026). Independent check authors/conv-1214/K6/lcgcm_ref.py (hlb "&ZS" 50) compared by authors/conv-1214/K6/kahn_cmp.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "kahnta";
const ID: &str = "kahn_hlband";
const MOM: &str = "kahn_momentum_trend";

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && def.id == MOM,
    label: "Kahn draws the signal on a NYMEX crude oil chart; runs on indices, ETFs and stocks, US and India, are a declared application.",
    basis: "Michael N. Kahn, Technical Analysis Plain and Simple, Figure 18.1, PDF pp.174-175 (R4 #1332); independent check authors/conv-1123/k2kh/ref.py.",
};

const NOTE: &str = "[Stated rule, chart only, no printed result + 3 card-specific unstated choices (R4 #339); UNVERIFIED] Printed (3rd ed. pp.60-61, Figure 8.4): moving-average envelope of the 50-day simple averages of the highs and of the lows; breakouts higher are prices crossing above the high average, crosses below the low average are new declines. Choices: (1) 'prices crossing' is the close, strictly beyond the average of the last 50 highs or lows including that bar; (2) the cross below the low average closes the long and reverses to short (always in after the first signal, holding between the averages); (3) the averages are taken on the back-adjusted bars. Filled at the signal bar's close (engine default, not counted, R4 #404). Run on the Norgate soybean continuous contract (&ZS, the book's CBT soybeans), declared futures route (R4 #293, #414). The book prints a chart and no statistics.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Kahn moving-average envelope: close above the 50-day average of the highs buys, below the 50-day average of the lows sells", group: "Technical Analysis Plain and Simple \u{b7} Chapter 8", dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "E|\"Breakouts higher are indicated by prices crossing above the high average.\" (50-day simple average of the highs, p.60, Figure 8.4)",
            "X|\"Conversely, crosses below the bottom low average indicate new market declines.\" (50-day simple average of the lows)",
        ] },
    StrategyDef { id: MOM, name: "Kahn momentum with trend: 10-day momentum crosses zero in the direction of the 39-day average", group: "Technical Analysis Plain and Simple \u{b7} Chapter 18", dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, claim: None,
        notes: "[Chart explanation, no test printed; UNVERIFIED; 2 unstated choices: trend = close against the average, exit on the opposite cross or a trend turn] The book adds 'confirm all signals with trend breaks'; that is read by eye and is left out. It prints 'could be a buy signal'. The sell side is the mirror. p.slope = 1 reads the trend as the average rising or falling; p.side = 1 long only. The p.175 example ignores a downward cross while the trend is up; the R4 exit (opposite cross) closes a long there all the same.",
        rules: &[
            "E|10-day momentum crosses zero upward while the trend (39-day moving average) is up: \"could be a buy signal\" (p.174, Figure 18.1 p.175); crosses against the trend are ignored. The sell side mirrors it. Read at the close, filled at the next open.",
            "F|Unstated, chosen here (R4 #1332): the trend is up when the close is above the 39-day average, down when below.",
            "X|Unstated, chosen here (R4 #1332): out on the opposite zero cross or when the trend turns.",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id {
        ID => Some((BOOK, "Kahn moving-average envelope", "50-day highs and lows")),
        MOM => Some((MOM, "Kahn momentum with trend", "10-day momentum, 39-day trend")),
        _ => None,
    } }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == MOM {
        let p = |key, label, def, min, max| ParamDef { key, label, def, min, max, step: 1. };
        return Some(vec![p("mom", "Momentum days (printed: 10)", 10., 2., 60.), p("trend", "Trend average days (printed: 39)", 39., 2., 200.),
            p("slope", "1 = trend is the average rising or falling", 0., 0., 1.), p("side", "1 = long only", 0., 0., 1.)]);
    }
    (id == ID).then(|| vec![ParamDef { key: "n", label: "Days of the two averages (printed: 50)", def: 50., min: 2., max: 100., step: 1. },
        ParamDef { key: "mode", label: "1 = against the break: sell above the band, buy below it (Rotella pdf 248)", def: 0., min: 0., max: 1., step: 1. }])
}
/// Position wanted at each close: +1 long, -1 short, 0 flat.
fn targets(c: &[f64], mom: usize, len: usize, slope: bool, long_only: bool) -> Vec<i8> {
    let mut out = vec![0i8; c.len()];
    let avg = |i: usize| c[i + 1 - len..=i].iter().sum::<f64>() / len as f64;
    let mut pos = 0i8;
    for i in (mom + 1).max(len)..c.len() {
        let (now, before) = (c[i] - c[i - mom], c[i - 1] - c[i - 1 - mom]);
        // The average rises exactly when today's close exceeds the one that drops out; comparing two sums lets rounding decide a flat one.
        let trend = if slope { c[i] - c[i - len] } else { c[i] - avg(i) };
        let up = now > 0. && before <= 0.;
        let down = now < 0. && before >= 0.;
        if (pos == 1 && (down || trend <= 0.)) || (pos == -1 && (up || trend >= 0.)) { pos = 0; }
        if up && trend > 0. { pos = 1; }
        if down && trend < 0. && !long_only { pos = -1; }
        out[i] = pos;
    }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id == MOM {
        if from >= to || to >= x.r.len() { return None; }
        let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(0.) as usize;
        let t = targets(&x.c[..=to], g("mom", 10.).max(1), g("trend", 39.).max(2), g("slope", 0.) == 1, g("side", 0.) == 1);
        return Some(super::rbtie::target_trades(x, &t, from, to, true, "book signal"));
    }
    if id != ID { return None; }
    let mut q = p.clone();
    q.entry("n".into()).or_insert(50.);
    let fade = q.remove("mode").map_or(false, |v| v >= 0.5);
    let mut t = super::lcgcm::run("lcgcm_hlband", x, from, to, &q)?;
    if fade { t.iter_mut().for_each(|t| t.dir = -t.dir); }
    Some(t)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_cross_counts_only_with_the_trend() {
        // mom 2, average 3: up to 13, dip (momentum negative, close under the average), recovery crosses zero above the average
        let c = [10., 11., 12., 13., 9., 8., 14., 15.];
        assert_eq!(targets(&c, 2, 3, false, false), vec![0, 0, 0, 0, -1, -1, 1, 1]);
        assert_eq!(targets(&c, 2, 3, false, true), vec![0, 0, 0, 0, 0, 0, 1, 1]);
    }
}
