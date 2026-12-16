//! Ajan K K, "Beginner's Guide To AmiBroker AFL Programming", section 9.4 "A Back testing example" (pdf p.160-169). Book id `ajafl`. Source: research share
//! copy (text via booktext.py, D000528). The worked back test: buy when the MACD line crosses above its signal line while ADX is above 30 (default
//! MACD(12,26,9) and ADX(14)), sell at the close of the day the signal line crosses back above the MACD line; buy at the next open, sell at the signal
//! close; maximum loss stop 6%, profit target 10%, 12-bar stop, Nifty 50 shares 1 Jan 2015 - 31 Dec 2018, 4 positions of 25% each.
use crate::books::lg3k::tr;
use crate::connors::{dmi, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ajafl";
pub const ID: &str = "ajafl_macd_adx";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "AFL back test example: MACD crosses its signal line while ADX is above 30, 6% stop, 10% target, 12-bar exit", group: "Section 9.4 · A back testing example", session: 0,
        dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, claim: None,
        rules: &[
            "E|\"a good buy will be when the Macd line crosses the Signal line and at the same time the Adx is above 30\": Buy = Cross( MACD( ), SIGNAL( ) ) AND ADX( ) > 30; buy price Open, buy delay 1 (pdf p.160-163)",
            "X|\"The long position thus acquired will be closed when the Signal line crosses the Macd line\": Sell = Cross( SIGNAL( ), MACD( ) ); sell price Close, sell delay 0 (pdf p.160-164)",
            "X|\"Set the Maximum loss stop at 6%. Set the Profit target at 10%. Disable the trailing stop. Set the N-bar stop at 12 bars\" (pdf p.164)"],
        notes: "Book: a software tutorial's worked back test on the Nifty 50 shares, 01/01/2015-12/31/2018, four positions at 25% each, results shown only as an image (Fig. 9.6), so nothing is compared. Defaults are the printed settings (MACD 12,26,9 and ADX 14 'with its default values'). Declared choices (4): (1) the 6% loss stop and the 10% target are tested on the bars after the entry bar by the bar's low and high touching the level, and the exit is made at that bar's close, the book's printed sell price (so a bar touching both needs no priority and a gap needs no fill rule); (2) the 12-bar stop closes the position at the close of the 12th bar after the entry bar; (3) the EMAs behind MACD start at the first close; (4) ADX is Wilder's 14-day ADX as the engine computes it. One position per stock follows from the printed ExRem; the four-position, 25% portfolio is not modelled (stated, not a pick)." }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("ajafl_macd_adx", "AFL back test example (Ajan K K)", "MACD cross with an ADX filter and percentage stops")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == ID).then(|| vec![p("adx", "ADX above", 30., 20., 40., 5.), p("stop", "Maximum loss stop, %", 6., 3., 10., 1.), p("target", "Profit target, %", 10., 5., 20., 5.), p("bars", "N-bar stop, bars", 12., 6., 24., 6.)])
}

fn ema(c: &[f64], n: usize) -> Vec<f64> {
    let a = 2. / (n as f64 + 1.);
    let mut out = vec![f64::NAN; c.len()];
    if c.is_empty() { return out; }
    out[0] = c[0];
    for i in 1..c.len() { out[i] = a * c[i] + (1. - a) * out[i - 1]; }
    out
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from > to || to >= x.c.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (adx_min, stop, target, nb) = (g("adx"), g("stop") / 100., g("target") / 100., g("bars").round() as usize);
    let c = &x.c;
    let (e12, e26) = (ema(c, 12), ema(c, 26));
    let macd: Vec<f64> = (0..c.len()).map(|i| e12[i] - e26[i]).collect();
    let sig = ema(&macd, 9);
    let adx = dmi(x.r, 14).1;
    let up = |i: usize| i >= 1 && macd[i] > sig[i] && macd[i - 1] <= sig[i - 1];
    let down = |i: usize| i >= 1 && sig[i] > macd[i] && sig[i - 1] >= macd[i - 1];
    let mut out = vec![];
    let mut pos: Option<(usize, f64)> = None;
    for i in from.max(1)..=to {
        if let Some((ei, e)) = pos {
            let (sl, tg) = (e * (1. - stop), e * (1. + target));
            let ex: Option<(f64, &str)> = if i > ei && x.l[i] <= sl { Some((c[i], "Maximum loss stop")) }
                else if i > ei && x.h[i] >= tg { Some((c[i], "Profit target")) }
                else if i >= ei + nb { Some((c[i], "N-bar stop")) }
                else if down(i) { Some((c[i], "Signal line crosses the MACD line")) } else { None };
            if let Some((px, why)) = ex { out.push(tr(1., ei, e, i, px, why, "open", false)); pos = None; }
            continue;
        }
        if i < to && up(i) && adx[i].is_finite() && adx[i] > adx_min { pos = Some((i + 1, x.o[i + 1])); }
    }
    if let Some((ei, e)) = pos { out.push(tr(1., ei, e, to, c[to], "open", "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_are_the_printed_settings() {
        assert_eq!(params(ID).unwrap().iter().map(|p| p.def).collect::<Vec<_>>(), vec![30., 6., 10., 12.]);
    }
}
