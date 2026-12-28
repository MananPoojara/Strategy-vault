//! Fontanills, "Getting Started in Commodities" (Wiley), ch.12 seasonal patterns, Live Cattle (pdf pp.436-439; book id `fgcom`, D001220, lane K4 20 Dec 2026):
//! long each year from July 31 to the end of November, short each year from March 31 to the end of June, no stop; the book prints "November 31" and "June 31" (read as Nov 30 / Jun 30).
//! Run on the Norgate Live Cattle continuous contract (&LE, back-adjusted). Independent check authors/catalog-1214/k4/fgcom_ref.py.
//! Soybeans (pdf pp.432-435, R4 #1011, lane K2 28 Dec 2026): long February through April, short July through September, on &ZS. Check authors/conv-1123/K2-fgcom/zs_ref.py.
use super::jb624::{finish, mark_open, new_trade};
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "fgcom";
/// (id, name, direction, entry month/day, exit month/day, rule text); exit day 31 = last session of that month (no exit month here has a 31st)
const CARDS: &[(&str, &str, f64, (u32, u32), (u32, u32), &str)] = &[
    ("fgcom_le_long_0731_1130", "Live cattle seasonal · long Jul 31 to Nov 30", 1.0, (7, 31), (11, 30),
     "F|\"long live cattle each year from July 31 to the end of November\" (pdf pp.436-439; the book prints \"November 31\", read as Nov 30)"),
    ("fgcom_le_short_0331_0630", "Live cattle seasonal · short Mar 31 to Jun 30", -1.0, (3, 31), (6, 30),
     "F|\"short from March 31 to June 30\" (pdf pp.436-439; the book prints \"June 31\", read as Jun 30)"),
    ("fgcom_zs_long_feb_apr", "Soybean seasonal · long February through April", 1.0, (2, 1), (4, 31),
     "F|\"the most reliable rally of the year typically occurs during the months of February, March, and April\" (pdf p.433; a book claim)"),
    ("fgcom_zs_short_jul_sep", "Soybean seasonal · short July through September", -1.0, (7, 1), (9, 31),
     "F|\"consistent net declines in price during the months of July and September\" (pdf p.433; a book claim); Figs. 12.8-12.9 and p.435 show \"July through September\""),
];
const NOTE_ZS: &str = "[Unstated choices (R4 #339, #1011): (1) in on the first and out on the last trading day of the period; (2) fills at the close; (3) for the short, the text's \"July and September\" is read as the figures' \"July through September\", one trade. Declared adaptation (R4 #340/#277 (5)): no contract month or roll is named, so the Norgate back-adjusted soybean series &ZS_CCB is used.] The author's limits (p.435): no guarantee the pattern works in a given year; best used with other analysis. \"Most reliable rally\" and \"consistent net declines\" are the book's claims; it prints no counts. No stop is printed. UNVERIFIED.";
const NOTE: &str = "[4 counted unstated choices (R4 #339): (1) the book names no contract month or roll, so the Norgate back-adjusted continuous &LE_CCB is used (true P&L, no roll jumps; declared adaptation, R4 #277 (5)/#340); (2) fills are at the close of the entry and exit dates; (3) a date with no session moves to the next trading day; (4) the printed \"November 31\" / \"June 31\" is read as Nov 30 / Jun 30. No costs is a standing assumption. The short window is Mar 31 to Jun 30 (the caption), the text says Apr-Jun.] The book prints year counts (decline in 19 of 23 years, advance in 18 of 22 years since 1983) and equity curves of one contract. The same calendar rule on the unadjusted &LE (roll jumps included, as in the book chart) reproduces them: long 18 of 22, short 19 of 23 from Apr 1 (20 of 23 from Mar 31); on the back-adjusted series the card trades 15 of 22 and 14 of 23, the gap being roll jumps (authors/catalog-1214/k4/fgcom_ref.py). No stop is printed. UNVERIFIED.";

pub fn catalogue() -> Vec<StrategyDef> {
    CARDS.iter().map(|k| { let zs = soy(k.0); StrategyDef { id: k.0, name: k.1, group: if zs { "Getting Started in Commodities · Soybean seasonal" } else { "Getting Started in Commodities · Live cattle seasonal" }, session: 0, dir: if k.2 > 0.0 { "Long" } else { "Short" },
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: Box::leak(vec![k.5,
            if zs { "E|Enter on the close of the first trading day of the period" } else { "E|Enter on the close of the entry date; a date with no session moves to the next trading day" },
            if zs { "X|Exit on the close of the last trading day of the period; no stop" } else { "X|Exit on the close of the exit date (a date with no session: the next trading day); no stop" }].into_boxed_slice()),
        notes: if zs { NOTE_ZS } else { NOTE }, claim: None } }).collect()
}
fn soy(id: &str) -> bool { id.starts_with("fgcom_zs_") }
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    CARDS.iter().find(|k| k.0 == id).map(|_| if soy(id) { ("fgcom_zs", "Soybean seasonal (Getting Started in Commodities)", "Soybeans") } else { ("fgcom_le", "Live cattle seasonal (Getting Started in Commodities)", "Live cattle") })
}
pub fn params(_id: &str) -> Option<Vec<ParamDef>> { None }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    let k = CARDS.iter().find(|k| k.0 == id)?;
    if from > to || to >= x.c.len() { return None; }
    let (dir, entry, exit) = (k.2, k.3, k.4);
    let key = |i: usize| -> (u32, u32) { let d = &x.r[i].date; (d[5..7].parse().unwrap_or(0), d[8..10].parse().unwrap_or(0)) };
    let year = |i: usize| -> u32 { x.r[i].date[0..4].parse().unwrap_or(0) };
    let (mut out, mut cur): (Vec<Trade>, Option<(Trade, usize)>) = (vec![], None);
    for i in from.max(1)..=to {
        if let Some(e) = cur.as_ref().map(|c| c.1) {
            // the last session of a month is known from the exchange calendar, so reading the next row's date is not look-ahead
            let due = if exit.1 == 31 { i + 1 < x.r.len() && (year(i + 1), key(i + 1)) > (year(e), exit) } else { (year(i), key(i)) >= (year(e), exit) };
            if due { let (t, _) = cur.take().unwrap(); out.push(finish(t, i, x.c[i], i, "Exit date (close)")); }
            continue;
        }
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
    fn dates_shift_to_next_session_and_repeat_each_year() {
        let r = vec![bar("2000-07-28", 50.), bar("2000-08-01", 51.), bar("2000-11-30", 55.), bar("2001-07-31", 54.), bar("2001-12-01", 52.), bar("2001-12-03", 52.)];
        let x = Ctx::new(&r, &r, &[]);
        let t = run("fgcom_le_long_0731_1130", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!(t.len(), 2);
        assert_eq!((t[0].legs[0].i, t[0].exit_i, t[0].exit_px), (1, 2, 55.));
        assert_eq!((t[1].legs[0].i, t[1].exit_i, t[1].exit_px), (3, 4, 52.));
    }
    #[test]
    fn soybean_first_and_last_session_of_the_period() {
        let r = vec![bar("2000-01-31", 50.), bar("2000-02-02", 51.), bar("2000-04-27", 54.), bar("2000-04-28", 55.), bar("2000-05-01", 56.)];
        let x = Ctx::new(&r, &r, &[]);
        let t = run("fgcom_zs_long_feb_apr", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert_eq!((t.len(), t[0].legs[0].i, t[0].exit_i, t[0].exit_px), (1, 1, 3, 55.));
    }
    #[test]
    fn matches_independent_reference_on_held_series() {
        let held = |sym: &str| -> Option<Vec<Row>> {
        let txt = std::fs::read_to_string(format!("/srv/apps/strategy-vault/Book-to-rust/Data/engine-data/futures/norgate-20200908/{sym}_CCB.csv")).ok()?;
        Some(txt.lines().skip(1).filter_map(|l| { let v: Vec<&str> = l.split(',').map(|s| s.trim_matches('"')).collect();
            let c: f64 = v.get(6)?.parse().ok()?; Some(Row { ticker: "Live Cattle (Norgate &LE)".into(), date: v[0].into(), open: c, high: c, low: c, close: c, volume: None }) }).collect()) };
        for (id, sym, n, w) in [("fgcom_le_long_0731_1130", "&LE", 41, 25), ("fgcom_le_short_0331_0630", "&LE", 42, 24), ("fgcom_zs_long_feb_apr", "&ZS", 43, 25), ("fgcom_zs_short_jul_sep", "&ZS", 42, 25)] {
            let Some(r) = held(sym) else { return };
            let x = Ctx::new(&r, &r, &[]);
            let t: Vec<_> = run(id, &x, 0, r.len() - 1, &Params::new()).unwrap().into_iter().filter(|t| !t.open).collect(); // the 2020 trade is still open at the data end
            assert_eq!((t.len(), t.iter().filter(|t| t.dir * (t.exit_px - t.legs[0].px) > 0.0).count()), (n, w), "{id}"); // fgcom_ref.py (&LE) and zs_ref.py (&ZS)
        }
    }
}
