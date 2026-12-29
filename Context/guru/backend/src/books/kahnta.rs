//! Michael N. Kahn, "Technical Analysis Plain and Simple" (3rd ed., Pearson 2010; catalogue rows D080858 and D044341, two copies of the 3rd edition), ch.8 pp.60-61, Figure 8.4 CBT soybeans:
//! the 50-day simple averages of the highs and of the lows, "breakouts higher are indicated by prices crossing above the high average; crosses below the bottom low average indicate new market declines".
//! Same rule as the Luca high-low band (lcgcm_hlband) with the printed 50 days, so the run is delegated to it; this card exists so that Kahn's default (50 days, soybeans) is what the user sees.
//! Book id `kahnta`. Lane K6 (19 Dec 2026). Independent check authors/conv-1214/K6/lcgcm_ref.py (hlb "&ZS" 50) compared by authors/conv-1214/K6/kahn_cmp.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "kahnta";
const ID: &str = "kahn_hlband";

const NOTE: &str = "[Stated rule, chart only, no printed result + 3 card-specific unstated choices (R4 #339); UNVERIFIED] Printed (3rd ed. pp.60-61, Figure 8.4): moving-average envelope of the 50-day simple averages of the highs and of the lows; breakouts higher are prices crossing above the high average, crosses below the low average are new declines. Choices: (1) 'prices crossing' is the close, strictly beyond the average of the last 50 highs or lows including that bar; (2) the cross below the low average closes the long and reverses to short (always in after the first signal, holding between the averages); (3) the averages are taken on the back-adjusted bars. Filled at the signal bar's close (engine default, not counted, R4 #404). Run on the Norgate soybean continuous contract (&ZS, the book's CBT soybeans), declared futures route (R4 #293, #414). The book prints a chart and no statistics.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Kahn moving-average envelope: close above the 50-day average of the highs buys, below the 50-day average of the lows sells", group: "Technical Analysis Plain and Simple \u{b7} Chapter 8", dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0, notes: NOTE, claim: None, rules: &[
            "E|\"Breakouts higher are indicated by prices crossing above the high average.\" (50-day simple average of the highs, p.60, Figure 8.4)",
            "X|\"Conversely, crosses below the bottom low average indicate new market declines.\" (50-day simple average of the lows)",
        ] }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some((BOOK, "Kahn moving-average envelope", "50-day highs and lows")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "n", label: "Days of the two averages (printed: 50)", def: 50., min: 2., max: 100., step: 1. },
        ParamDef { key: "mode", label: "1 = against the break: sell above the band, buy below it (Rotella pdf 248)", def: 0., min: 0., max: 1., step: 1. }])
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    let mut q = p.clone();
    q.entry("n".into()).or_insert(50.);
    let fade = q.remove("mode").map_or(false, |v| v >= 0.5);
    let mut t = super::lcgcm::run("lcgcm_hlband", x, from, to, &q)?;
    if fade { t.iter_mut().for_each(|t| t.dir = -t.dir); }
    Some(t)
}
