//! Kevin J. Davey, "Entry and Exit Confessions of a Champion Trader" (2015?), Entry #1, the printed TradeStation code. Book id `dvent`.
//! Source: research share "toaz.info-daveyentry-and-exit-confessions..." (text via booktext.py, D000891); Entry #1 is the always-in close-versus-close
//! reversal "I have used this entry in the metals sector": with openloss = 1000 per contract, if the close is below the previous close and the position is
//! flat or its open loss exceeds openloss, sell short next bar at market; if the close is above the previous close under the same condition, buy next bar.
//! Run on the Norgate gold and silver continuous contracts (futures::CARDS).
use crate::books::lg3k::tr;
use crate::connors::{claim as c, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "dvent";
pub const ID: &str = "dvent_entry1";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Entry #1: reverse on a close against the last close once the open loss passes the allowance", group: "Entries", session: 0, dir: "Long/Short",
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, claim: c("", "", "", "", "futures, metals"),
        rules: &[
            "E|\"Var: openloss(1000); if close<close[1] and (openpositionprofit<-openloss or marketposition=0) then sellshort next bar at market\" (Entry #1 code)",
            "E|\"if close>close[1] and (openpositionprofit<-openloss or marketposition=0) then buy next bar at market\" (Entry #1 code)",
            "X|The position is closed only by the opposite entry (stop and reverse); no other exit is printed for this entry"],
        notes: "Book: the printed TradeStation code (the concept text says to reverse as soon as a bar closes with a loss; the code, followed here, allows US$1,000 per contract) and the sentence \"I have used this entry in the metals sector\"; no results for this entry alone are printed, so nothing is compared. Declared choices (4): (1) openloss is US$1,000 per contract, taken at the contract's US$ per point on the signal date (futures::usd_points) and compared with the open profit at the signal close against the entry fill; (2) the metals sector is the Norgate gold (&GC) and silver (&SI) continuous contracts, back-adjusted daily bars; (3) next bar at market is the next open; (4) no costs and one contract. A same-direction signal while a loss exceeds the allowance changes nothing." }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("dvent_entry1", "Entry #1 (Davey)", "Close-versus-close reversal with an open-loss gate")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "openloss", label: "Allowable open loss before reversing, US$ per contract", def: 1000., min: 500., max: 3000., step: 500. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from > to || to >= x.c.len() { return None; }
    let loss = p.get("openloss").copied().filter(|v| v.is_finite() && *v > 0.).unwrap_or(1000.);
    let mut out = vec![];
    let mut pos: Option<(f64, usize, f64)> = None; // dir, entry bar, entry px
    for i in from.max(1)..to {
        let want = if x.c[i] < x.c[i - 1] { -1. } else if x.c[i] > x.c[i - 1] { 1. } else { continue };
        let gate = match pos {
            None => true,
            Some((d, _, e)) => crate::futures::usd_points(x, i, loss).is_some_and(|pts| d * (x.c[i] - e) < -pts),
        };
        if !gate { continue; }
        if let Some((d, ei, e)) = pos {
            if d == want { continue; }
            out.push(tr(d, ei, e, i + 1, x.o[i + 1], "Reversed", "open", false));
        }
        pos = Some((want, i + 1, x.o[i + 1]));
    }
    if let Some((d, ei, e)) = pos { out.push(tr(d, ei, e, to, x.c[to], "open", "open", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn bar(d: &str, o: f64, c: f64) -> Row { Row { ticker: "Gold (Norgate &GC)".into(), date: d.into(), open: o, high: o.max(c), low: o.min(c), close: c, volume: None } }
    /// Flat: first down close sells short at the next open; a later up close does not reverse while the loss is below US$1,000 (10 points of gold at US$100);
    /// once the open loss passes it, the next up close reverses at the following open.
    #[test]
    fn reverses_only_when_flat_or_loss_exceeds_the_allowance() {
        let r = vec![bar("2000-01-03", 100., 100.), bar("2000-01-04", 100., 99.), bar("2000-01-05", 99., 100.), bar("2000-01-06", 100., 112.), bar("2000-01-07", 112., 113.), bar("2000-01-10", 113., 113.)];
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 2);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (-1., 2, 99., 4, 112.));
        assert_eq!((t[1].dir, t[1].legs[0].i, t[1].legs[0].px, t[1].open), (1., 4, 112., true));
    }
}
