//! George A. Fontanills, "Getting Started in Commodities" (Wiley 2007), ch.12 'A Seasonal Play in Live Cattle' (printed pp.412-416 = pdf pp.436-439, D001220).
//! Book id `fgcom`. The text prints two calendar rules with year counts and equity curves (Figs 12.12-12.13): long live cattle each year from July 31
//! (the text says 'November 31', not a date: read as Nov 30), short from March 31 to 'June 31' (read as Jun 30). Entry and exit are calendar dates; no stop is printed.
//! Independent check: authors/catalog-1214/K1w/fgcom_ref.py (run by fx_cmp.py on the Norgate &LE file, calendar logic written separately).
use super::jb624::{finish, mark_open, new_trade};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "fgcom";
/// (id, name, direction, entry (month, day), exit (month, day), rule text)
type Lc = (&'static str, &'static str, f64, (u32, u32), (u32, u32), &'static str);
pub const LC: &[Lc] = &[
    ("fgcom_lc_long", "Live cattle seasonal: long from July 31 to November 30", 1.0, (7, 31), (11, 30),
     "E|\"holding a long position each year between July 31 and November 31, since 1983\" (printed p.413, pdf p.437; text: 'an advance in live cattle prices in 18 of the past 22 years since 1983')"),
    ("fgcom_lc_short", "Live cattle seasonal: short from March 31 to June 30", -1.0, (3, 31), (6, 30),
     "E|\"holding a short position each year between March 31 and June 31, since 1983\" (printed p.413, pdf p.437; text: 'a decline in live cattle prices in 19 of the past 23 years' April through June)"),
];
const NOTE: &str = "[4 card-specific unstated choices (R4 #339)] The book prints only the two calendar windows and the year counts, with equity curves of one contract since 1983 and no stop. (1) The dates 'November 31' and 'June 31' do not exist: read as the last day of the month (Nov 30, Jun 30). (2) Fill: the close of the entry date and the close of the exit date (the book does not say; a date with no session moves to the next trading day). (3) Contract: the Norgate back-adjusted continuous live cattle series (R4 #293), not a named delivery month. (4) Commissions and slippage are not charged (not printed). One contract, one trade a year, held through the window; the first year starts at the first window inside the run.";
const SHIFT: &str = "E|Enter on the close of the entry date; a date with no session moves to the next trading day";

pub fn catalogue() -> Vec<StrategyDef> {
    LC.iter().map(|k| StrategyDef { id: k.0, name: k.1, group: "Ch.12 · Seasonal commodity patterns (live cattle)", session: 0, dir: if k.2 > 0.0 { "Long" } else { "Short" },
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: Box::leak(vec![k.5, SHIFT, "X|Exit on the close of the exit date (a date with no session: the next trading day)"].into_boxed_slice()),
        notes: NOTE, claim: None }).collect()
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    LC.iter().find(|k| k.0 == id).map(|_| ("fgcom_lc", "Live cattle calendar rules (Getting Started in Commodities)", "Live cattle seasonal windows"))
}
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    let k = LC.iter().find(|k| k.0 == id)?;
    if from > to || to >= x.c.len() { return None; }
    let (dir, entry, exit) = (k.2, k.3, k.4);
    let key = |i: usize| -> (u32, u32) { let d = &x.r[i].date; (d[5..7].parse().unwrap_or(0), d[8..10].parse().unwrap_or(0)) };
    let year = |i: usize| -> u32 { x.r[i].date[0..4].parse().unwrap_or(0) };
    let (mut out, mut cur): (Vec<Trade>, Option<(Trade, usize)>) = (vec![], None);
    for i in from.max(1)..=to {
        if let Some(e) = cur.as_ref().map(|c| c.1) {
            if (year(i), key(i)) >= (year(e), exit) { let (t, _) = cur.take().unwrap(); out.push(finish(t, i, x.c[i], i, "Exit date (close)")); }
            continue;
        }
        // first session on or after the entry date, inside the window (the window never wraps the year)
        let first = key(i) >= entry && key(i) < exit && (year(i - 1) != year(i) || key(i - 1) < entry);
        if i < to && first { cur = Some((new_trade(dir, i, x.c[i], "close", i), i)); }
    }
    mark_open(&mut out, cur.map(|c| c.0), x, to);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn bar(d: &str, c: f64) -> Row { Row { ticker: "Live Cattle (Norgate &LE)".into(), date: d.into(), open: c, high: c, low: c, close: c, volume: None } }
    #[test]
    fn long_window_enters_next_session_and_exits_on_exit_date() {
        let r = vec![bar("2000-07-28", 50.), bar("2000-08-01", 51.), bar("2000-11-29", 55.), bar("2000-12-01", 56.), bar("2001-07-31", 50.), bar("2001-11-30", 52.), bar("2001-12-03", 53.)];
        let x = Ctx::new(&r, &r, &[]);
        let t = run("fgcom_lc_long", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 2);
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].exit_px), (1, 3, 56.)); // Jul 31 has no bar: entry Aug 1; Nov 30 has none: exit Dec 1
        assert_eq!((t[1].legs[0].i, t[1].exit_i, t[1].exit_px), (4, 5, 52.));
    }
}
