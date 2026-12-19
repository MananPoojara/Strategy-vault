//! Pesavento & Jouflas, "Trade What You See" (Wiley 2007), Opening Price Retracement setup (pdf pp.124-127, Figures 8.8-8.11),
//! Gartley 222 (pp.84-85) and AB=CD (pp.72-73). Book id `twyopr`. Lane K3 (catalogue row D012271, lead 19 Dec 2026, audit-found rules).
//! Both cards are HELD (R4 #339/#400): the setups are objective in outline but each leaves more than four choices unstated, so the engine
//! runs neither and no figure is published. Not the same as `opprice` (Opening Price Principle, .618 of the first swing, stop beyond the open,
//! half off at 1R): this book puts the stop beyond the day's extreme and exits at a swing retracement and a butterfly extension.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const REVIEWED: &[&str] = &["twyopr_open_retrace", "twyopr_gartley_abcd"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const HELD_OPEN: &str = "HELD: seven counted unstated choices, more than the four R4 #339 allows, and the book prints no result: (1) the window in which the entry limit may fill (the book says price 'above or below the opening price ... 30 to 60 minutes after the open'); (2) .618 or .786 ('.618 or .786' is given as alternatives); (3) the bar length (5, 15, 30 or 60 minutes are all allowed, 5 minutes in the examples); (4) how far 'just below the low of the day' is; (5) exit #1, 'the first .618 retracement from the high of the first swing to the low of the first retracement' (its geometry reads two ways; the CTX example prints 48.65 without the swing prices); (6) exit #2, the 1.27 extension of a Butterfly sell pattern, which needs a pattern the book draws by eye; (7) the exit when neither is reached (day trade, no time given). The book also requires 'a setup absent of warning signs' (its Chapter 11) and 'an acceptable stop', both judgement. Three worked stock examples (CTX long, GS short, AA failed short; 200 shares) on 5-minute charts; no performance table. The book says the setup is used 'for stocks only and ... not ... in other markets', so an SPY or NIFTY futures run would be a #340 adaptation as well.";
const HELD_PAT: &str = "HELD: the Gartley 222 (D at .786 of XA, stop beyond X, exits at .382 and .618 of AD) and AB=CD (limit at D, stop 5 points in the printed S&P example, exits at .618 and .786 of AD) levels are printed, but the X-A-B-C swing points are chosen on the chart and the book gives no minimum swing size, the pivot rule, or the tolerance on the ratios; any automatic swing rule would be ours (the same reason as lppps_patterns, whose Gartley 222 / AB=CD rule this is: two patterns, one card, the same rule as that held card). Not run, no figure published.";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, held, rules| StrategyDef { id, name, group: "Trade What You See (Pesavento & Jouflas) \u{b7} retracement entries", session: 0, dir: "Long/Short",
        status: Status::NotTestable(held), needs_volume: false, needs_vix: false, needs_series: &[], book: "twyopr", rules, notes: held, claim: None };
    vec![
        d("twyopr_open_retrace", "Opening Price Retracement: buy (sell) the .618 / .786 retracement of the move off the open, stop beyond the day's extreme", HELD_OPEN, &[
            "F|\"A price above or below the opening price of a specific stock 30 to 60 minutes after the open\" and \"a retracement of .618 or .786 above or below the opening price\" (pdf pp.124-125)",
            "E|\"look for a .618 or .786 retracement level from the low price off the open to the current high of the day for an entry point\" (short: the mirror from the high to the current low); CTX long entry $48.25 at the .618",
            "X|stop \"just below the low of the day\" (short: above the high); exit #1 at the first .618 retracement of the first swing with the stop moved to breakeven; exit #2 at the 1.27 extension of a Butterfly pattern (pdf p.126)"]),
        d("twyopr_gartley_abcd", "Gartley 222 and AB=CD completion entries with retracement exits", HELD_PAT, &[
            "E|Gartley: limit entry at the .786 retracement of XA (point D), stop beyond X or a dollar stop (pp.84-85); AB=CD: limit at D (pp.72-73)",
            "X|Gartley exits at the .382 and .618 retracements of AD; AB=CD exits at .618 and .786 of AD; stop 5 points in the printed S&P example"]),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    reviewed(id).then_some(("twyopr", "Trade What You See retracement entries (held)", "Trade What You See"))
}
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

// Instrument admission: held cards run on nothing; the label records the book's own scope (lane K3, 19 Dec 2026).
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == "twyopr" && reviewed(def.id),
    label: "The book uses the opening-price setup for stocks only; both cards are held, so no instrument is run.",
    basis: "Pesavento & Jouflas, Trade What You See (2007), pdf pp.72-73, 84-85, 124-127 (catalogue row D012271, audit report D012271.md)",
};
