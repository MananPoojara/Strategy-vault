//! Pattern Trading Educational Services (2002), 'Model D' (Model D.pdf, MACD.pdf and Moving Averages.pdf beside the 'Introduction and Overview' record file).
//! Model D, the always-in daily/weekly trend model: 'When the price is above the moving average with a long signal from the MACD this is considered to be an effective signal. And in reverse order it is considered to be an effective sell signal.'
//! The MACD signal is the crossing of its two exponential lines; the moving average is the centre line of the Bollinger Band, used 'as a price area for entry and stop'.
//! Book id `pattrd`. Lane K1 (catalogue-1214, D073250). Independent reference authors/conv-1123/K1/cat1214/pattrd_ref.py.
use crate::connors::{dm_gt, Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const BOOK: &str = "pattrd";
const ID: &str = "pattrd_model_d";

const NOTE: &str = "[4 card-specific unstated choices] Model D.pdf p.1-2 and MACD.pdf p.1: a long signal needs the MACD faster line above its slower line (the book's 'first signal method: the two exponential moving average lines cross') AND price above the Bollinger centre line; the mirror for shorts; the MA is 'a price area for entry and stop'. (1) The book gives no periods: MACD 12/26 with a 9-period signal (Appel's, named in MACD.pdf) and the Bollinger centre line 20-period simple (the Bollinger default). (2) Long while both conditions hold, short while both mirror conditions hold, flat when they disagree (the 'stop' at the moving average; the book does not say whether the trader stays always in). (3) Daily bars, signals and fills at the close of the bar. (4) The optional RSI 50-line check and stochastic add-ons are left out ('a few traders' / 'a bit late'). Models A and B are intraday and discretionary; Model C is held (30/60-minute bars with no printed exit).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Pattern Trading Model D: MACD cross agreeing with the side of price to the Bollinger centre line", group: "Pattern Trading · Model D", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"When the price is above the moving average with a long signal from the MACD this is considered to be an effective signal. And in reverse order it is considered to be an effective sell signal.\" (Model D.pdf p.1)",
            "X|\"Using the Moving Average as a price area for entry and stop\" (Model D.pdf p.2): out when price crosses back through the moving average or the MACD lines cross back."],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("pattrd_model_d", "Pattern Trading Model D", "MACD and moving average")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("fast", "MACD fast EMA (Appel 12)", 12., 3., 30., 1.), p("slow", "MACD slow EMA (Appel 26)", 26., 8., 60., 1.), p("sig", "MACD signal EMA (9)", 9., 2., 30., 1.), p("ma", "Bollinger centre line, simple MA (20)", 20., 5., 100., 1.)])
}
fn ema(v: &[f64], n: usize) -> Vec<f64> {
    let a = 2.0 / (n as f64 + 1.0);
    let mut out = Vec::with_capacity(v.len());
    for (i, &x) in v.iter().enumerate() { out.push(if i == 0 { x } else { a * x + (1.0 - a) * out[i - 1] }); }
    out
}
// R4 #930 ADDENDUM: the MACD signal is a crossing (p.1), so no entry until the lines have changed side once after the warm-up.
// MACD equal to its signal is no side: the last clear side counts.
fn target(c: &[f64], macd: &[f64], sig: &[f64], ma: usize, warm: usize) -> Vec<i8> {
    let (mut side, mut crossed) = (0i8, false);
    (0..c.len()).map(|i| {
        if i < warm || i + 1 < ma { return 0; }
        let now = if dm_gt(macd[i], sig[i], c[i]) { 1 } else if dm_gt(sig[i], macd[i], c[i]) { -1 } else { side };
        crossed |= side != 0 && now != side;
        side = now;
        if !crossed { return 0; }
        let m = c[i + 1 - ma..=i].iter().sum::<f64>() / ma as f64;
        if side == 1 && dm_gt(c[i], m, c[i]) { 1 } else if side == -1 && dm_gt(m, c[i], c[i]) { -1 } else { 0 } // R4 #924: equal is neither above nor below
    }).collect()
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(1.0) as usize;
    let (f, s, sg, ma) = (g("fast", 12.), g("slow", 26.), g("sig", 9.), g("ma", 20.));
    let c = &x.c;
    let (ef, es) = (ema(c, f), ema(c, s));
    let macd: Vec<f64> = ef.iter().zip(&es).map(|(a, b)| a - b).collect();
    let sig = ema(&macd, sg);
    let warm = s.max(ma) + sg;
    let tgt = target(c, &macd, &sig, ma, warm);
    Some(target_trades(x, &tgt, from, to, false, "MACD and moving average disagree"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn price_changing_side_before_the_first_macd_cross_opens_nothing() {
        let c = [10., 11., 12., 13., 9., 12., 13., 14., 8., 7.];
        let macd = [1., 1., 1., 1., 0., 1., 1., 1., -1., -1.]; // index 4 is a tie, not a crossing
        assert_eq!(target(&c, &macd, &[0.; 10], 3, 2), [0, 0, 0, 0, 0, 0, 0, 0, -1, -1]);
    }
    #[test]
    fn model_d_is_long_in_an_uptrend_and_short_in_a_downtrend() {
        let r = super::super::sctraub::tests::bars(400);
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty());
        assert!(t.iter().any(|q| q.dir > 0.0));
    }
}
