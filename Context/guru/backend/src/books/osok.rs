//! "One Shot, One Kill Trading" (Ch.12 combining the 15-period moving average and Fibonacci expansions, pdf pp.294-301; book pp.279-286) (catalogue row D055448). Book id `osok`.
//! Held: the one mechanical section (a failed rally to the 15-period moving average, the break of the previous low and a 1 x 1 Fibonacci target) leaves 7 details unstated, and the rest of the book scores formations by eye so nothing is Live and `run` returns None. Lane K3 (17 Dec 2026).
use crate::connors::{claim, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "osok";
const WHY: &str = "held: 7 counted unstated choices (R4 #339/#468a, listed in the note); the book prints one worked Nasdaq 100 example (Oct-Nov 2000) with no trade list and no pivot rule";
const NOTE: &str = "[Held, 7 counted unstated choices (#339), card not runnable] Printed (pdf 294-301, audit D055448.md): in a declining market let a rally reach the declining 15-period moving average and fail (high 3725, average 3676-3677 in the example); short when price breaks the previous day low (sell stop 20 cents under it, pdf 219) with the stop above the previous day high (3725 rally high or 2913 previous high); until a second pivot forms exit on a close above the previous day high; with the first run A (rally high 3725) to B (swing low 3291, 434 points) and a lower high C (3492) the target is C minus (A minus B) = 3058 and the short is covered there; the book allows adding to the position while the average is not broken. The numbers were reproduced by hand on the vault NASDAQ 100 daily bars (K5, 17 Dec). Published: one worked example, no trade list. Unstated: (1) the downtrend qualifier; (2) the test for rallied to the 15 average and failed; (3) the swing-pivot algorithm for A, B and C; (4) which stop (rally high or previous-day high) and its length; (5) how long the break-of-previous-low entry stays valid and the gap fill; (6) the exit when no pivot C forms and the close-above-previous-high rule; (7) the target fill. The Netto Number score and the Fibonacci confluence are discretionary and not coded. K5 recorded this as rules_not_coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "osok_ma15_fib_short", name: "15-period average failed rally short with a 1 x 1 Fibonacci expansion target", group: "Index swing trading", session: 0,
        dir: "Short", status: Status::NeedsData(WHY), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|Declining market, a rally reaches the declining 15-period moving average and fails (pdf 295)",
            "E|Short when price breaks the previous day low; stop above the previous day high (pdf 300)",
            "X|Target C minus (A minus B), the 1 x 1 expansion; until a second pivot forms exit on a close above the previous day high (pdf 300-301)",
        ],
        notes: NOTE, claim: claim("one worked example", "n/a", "target 3058 from C 3492, A 3725, B 3291", "days to weeks", "NASDAQ 100, 2000") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == "osok_ma15_fib_short").then_some(("osok", "15 MA and Fibonacci expansion", "1 x 1 expansion target")) }
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

#[cfg(test)]
mod tests {
    #[test]
    fn catalogue_is_needsdata_and_owned() {
        for s in &super::catalogue() {
            assert!(s.id.starts_with("osok_") && s.book == super::BOOK);
            assert!(matches!(s.status, crate::connors::Status::NeedsData(_)));
            assert!(super::family_of(s.id).is_some());
        }
    }
}
