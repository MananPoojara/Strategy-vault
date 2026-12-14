//! James "RevShark" DePorre, "Invest Like a Shark" (Wiley, 2006). Book id `ilass`. Source: research share (D044628, text via booktext.py).
//! Ch.10 "Portfolio Management: The Key to Success" (book p.128-132): "each time the Nasdaq closes above the 50-day moving average on a closing
//! basis we will buy, and each time the Nasdaq breaks below the 50-day moving average on a closing basis we will sell" (p.129).
//! Not coded: the printed 264.72% vs 129.41% result (1996-2005, Fig. 10.5-10.6) belongs to the variant that also sells 50% of the position when
//! the index is more than 10% above the average, with no re-entry rule for the half sold.
use crate::books::lg3k::tr;
use crate::connors::{sma, Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ilass";
const ID: &str = "ilass_nasdaq_sma50";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Index timing: long above the 50-day average, out below it", group: "Ch.10 portfolio management", session: 0, dir: "Long",
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, claim: None,
        rules: &[
            "E|\"each time the Nasdaq closes above the 50-day moving average on a closing basis we will buy\" (p.129)",
            "X|\"each time the Nasdaq breaks below the 50-day moving average on a closing basis we will sell\" (p.129)",
            "F|50-day simple moving average of the close (p.128)"],
        notes: "Book: Fig. 10.4 shows the buys and sells on the Nasdaq in 1999-2000; Fig. 10.5-10.6 print 264.72% vs 129.41% buy-and-hold over ten years, but for the variant that also sells half the position when the index is more than 10% above its average (no re-entry rule is given), which is not coded, so nothing is compared. Declared choices (3): (1) the buy and the sell are at the close of the bar that closes above / below the simple 50-day average of the close (including that bar); (2) a close exactly on the average changes nothing; (3) the book's Nasdaq is the Nasdaq Composite; indices only, so the Nasdaq-100 and the other held indices stand in (#340). Long or flat, no short" }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some(("ilass_sma", "Index moving-average timing (Invest Like a Shark)", "Close versus the 50-day average"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    (id == ID).then(|| vec![ParamDef { key: "n", label: "Moving average length", def: 50., min: 5., max: 200., step: 1. }])
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from > to || to >= x.c.len() { return None; }
    let n = p.get("n").copied().filter(|v| v.is_finite()).unwrap_or(50.).round().max(2.) as usize;
    let m = sma(&x.c, n);
    let mut out = vec![];
    let mut cur: Option<(usize, f64)> = None;
    for i in from..=to {
        if !m[i].is_finite() { continue; }
        if cur.is_none() && x.c[i] > m[i] { cur = Some((i, x.c[i])); }
        else if let Some((ei, epx)) = cur { if x.c[i] < m[i] { out.push(tr(1., ei, epx, i, x.c[i], "Close below the 50-day average", "close", false)); cur = None; } }
    }
    if let Some((ei, epx)) = cur { out.push(tr(1., ei, epx, to, x.c[to], "open", "close", true)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn buys_above_and_sells_below_the_average() {
        let c = [10., 10., 10., 11., 12., 9., 9.];
        let r: Vec<Row> = c.iter().enumerate().map(|(i, &v)| Row { ticker: "T".into(), date: format!("{:04}-01-01", 2000 + i), open: v, high: v, low: v, close: v, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let mut pr = Params::new(); pr.insert("n".into(), 3.);
        let t = run(ID, &x, 0, 6, &pr).unwrap();
        // SMA3: bar2 10.0 (close 10 = no signal), bar3 10.33 close 11 > : buy 11; bar4 11 close 12 hold; bar5 10.67 close 9 < : sell 9
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (3, 11., 5, 9.));
    }
}
