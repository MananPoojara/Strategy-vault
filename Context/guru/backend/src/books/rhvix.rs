//! Russell Rhoads, "Trading VIX Derivatives" (Wiley, 2011), Ch. 9 "The VIX as a Stock Market Indicator", Table 9.4 (text part 16 of the extracted
//! book). Book id `rhvix`. Lane K4 (D080915). Independent check authors/code-1123/K4-d080915-ref.py. Only this rule is coded from the book; its other
//! rules need VIX futures by expiry, VIX option volume or the GLD ratio and are not part of this card.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::target_trades;

pub const BOOK: &str = "rhvix";
pub const REVIEWED: &[&str] = &["rhvix_drop1_vixup3"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Adapted: 4 unstated details, R4 #400] Rhoads (Ch. 9, Table 9.4) buys the S&P 500 after a day down 1 percent or more, holds to the next day's close, and adds a filter that the VIX is up at least 3 percent the same day (results in S&P points, 1990-2010, no costs: 921.48 points for the 1 percent drop alone, 120 more with the VIX filter). Unstated choices, numbered singly: (1) 'down 1 percent' is a close-to-close change of -1.0% or worse; (2) 'VIX up at least 3 percent' is the VIX close against the VIX close of the instrument's previous trading day, +3.0% or more; a day without a VIX bar gives no signal; (3) the book holds each signal to the next close: signals on consecutive days are one position that exits at the first close with no signal; (4) one unit, no sizing. Declared, not counted: the book's index is the S&P 500, so SPX (held from 1983) is the default; SPY is the ETF of it, labelled; NIFTY 50 with India VIX (from 2009) is a labelled adaptation. No costs, as in the book. p.vix_pct = 0 gives the unfiltered 'buy daily weakness' variant of the same table. The book's totals are S&P 500 points over October 1990-October 2010 (each signal day one unit, sold at the next close); the K4 reference counts them on SPX: 911.33 points on 655 days for the drop alone against 921.48 printed, 1,064.05 points on 531 days with the VIX filter against 1,060.48 printed. The table's two totals differ by 139 points; the prose says 'about 120'. The card's own run is a percent return, not points.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "rhvix_drop1_vixup3", name: "Rhoads: buy the index after a 1% drop when the VIX is up 3%, hold one day", group: "Rhoads · Trading VIX Derivatives · Ch. 9", session: 0, dir: "Long",
        status: Status::Live, needs_volume: false, needs_vix: true, needs_series: &[], book: BOOK,
        rules: &[
            "E|\"buying the S&P for a one-day hold when the market is down 1 percent was tested. Then doing so only when the VIX had a day where it was higher was added\" (Ch. 9, Table 9.4)",
            "E|\"a filter of the VIX being up at least 3 percent on the same days was tested\" (Ch. 9)",
            "X|\"holding until the next day's close\" (Ch. 9)",
            "F|Published, S&P 500 October 1990 - October 2010, no costs: 921.48 S&P points for buying every 1 percent drop, 1,060.48 with the VIX filter (the prose says about 120 more, the table 139). Counted in points on SPX by the K4 reference; the card itself returns percent",
        ], notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some(("rhvix", "Rhoads 1% drop + VIX up", "-1% day, VIX +3%")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![
        ParamDef { key: "drop_pct", label: "Index drop on the day, %", def: 1., min: 0.5, max: 3., step: 0.5 },
        ParamDef { key: "vix_pct", label: "VIX rise on the day, % (0 = no VIX filter)", def: 3., min: 0., max: 10., step: 1. },
    ])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from > to || to >= x.c.len() { return None; }
    let (d, v) = (p.get("drop_pct").copied().unwrap_or(1.0) / 100.0, p.get("vix_pct").copied().unwrap_or(3.0) / 100.0);
    let mut tgt = vec![0i8; to + 1];
    for i in 1..=to {
        let drop = x.c[i] / x.c[i - 1] - 1.0 <= -d;
        let vix = v <= 0.0 || (x.vix.close[i - 1] > 0.0 && x.vix.close[i] / x.vix.close[i - 1] - 1.0 >= v);
        tgt[i] = (drop && vix) as i8;
    }
    Some(target_trades(x, &tgt, from, to, false, "1% drop, VIX up"))
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && reviewed(def.id),
    label: "Rhoads tests the S&P 500 index with the CBOE VIX: the card runs on SPX (the book's index, default) and on SPY (the ETF of it, labelled), and on NIFTY 50 with India VIX as a declared adaptation (the India VIX admission of 24 Oct 2026); the book counts index points, the card returns percent",
    basis: "Russell Rhoads, Trading VIX Derivatives (Wiley, 2011), Ch. 9 Table 9.4",
};
