//! Charles B. Schaap, ADXcellence: Power Trend Strategies (2006). Catalogue only: no rule in this source is both exact and complete. Source: library/csadx/README.md.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, group, dir, status, rules, notes| StrategyDef { id, name, group, session: 0, dir, status, rules, notes,
        needs_volume: false, needs_vix: false, needs_series: &[], book: "csadx", claim: None };
    vec![
        d("csadx_adxodus", "ADXodus", "Section Three/Four", "Long/Short", Status::NotTestable("consolidation \"with a price pattern\", trendline breaks, \"at or near 25\" and price pivots are chart judgement; no exit beyond a stop under the pivot (p.172)"),
          &[],
          ""),
        d("csadx_adxtra", "ADXtra", "Section Three/Four", "Long/Short", Status::NotTestable("trendline breakout and DMI \"cross and hold\" judgement; no exit beyond a stop (p.180)"),
          &[],
          ""),
        d("csadx_adxpress", "ADXpress", "Section Three/Four", "Long/Short", Status::NotTestable("held, not run: the six-line set-up is printed (pdf p.205-208) but coding it needs more than 4 invented details (R4 #339), counted in the note; no exit rule (the book only says to trail the stop)"),
          &[
            "E|Long set-up, all six lines (printed p.188): price makes a 20-day high; the +DMI makes a crossover high; the +DMI makes a pivot low above 25; ADX is above 15 and rising; price makes a two to five bar pause near the 5 or 10 SMA; enter long on a pivot-low reversal (up) in price",
            "E|Short set-up mirrored: 20-day low, -DMI crossover high, -DMI pivot low above 25, ADX above 15 and rising, two to five bar pause near the 5 or 10 SMA, enter short on a pivot-high reversal (down)",
            "X|Stop below the pivot low (the examples), trailed; no target or exit value is printed (ch.13 mentions a first target at the previous swing high)",
          ],
          "[6 unstated choices counted (R4 #339), so the card is held and nothing is run] (1) how near the 5 or 10 SMA counts and which of the two; (2) what a two to five bar pause is (range, inside bars, close to close); (3) the bar window that links the six lines; (4) how a DMI crossover high and a DMI pivot low are detected (the book explains them by chart in ch.3); (5) which pivots the trailing stop uses; (6) how long the pivot-reversal order stays live. Added by lane K3 (17 Dec 2026, D039337); a later reviewer who accepts a narrower reading can code it. ADXtender, ADXodus, ADXtra, ADXplosive and ADXquisite stay as the earlier held cards (trendlines, weekly plus daily charts or ABC counts drawn by eye)."),
        d("csadx_adxtender", "ADXtender", "Section Three/Four", "Long/Short", Status::NotTestable("rules not fully defined: the entry needs a judgement (\"retraces near the 20 EMA\") and the exit is only a stop and a discretionary target the trader may add (ADXcellence p.198)"),
          &[],
          ""),
        d("csadx_adxplosive", "ADXplosive", "Section Three/Four", "Long/Short", Status::NotTestable("dual-timeframe trendline/triangle patterns; \"trail your stop\" unspecified (p.239)"),
          &[],
          ""),
        d("csadx_adxquisite", "ADXquisite", "Section Three/Four", "Long/Short", Status::NotTestable("Elliott ABC pullback identification is discretionary (p.250)"),
          &[],
          ""),
    ]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { catalogue().into_iter().find(|d| d.id == id).map(|d| (d.id, d.name, "")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }
