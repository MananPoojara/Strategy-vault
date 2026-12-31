//! Crabel's open-to-close tables for the other printed markets (READ2 rows 5893-5895, 5898-5904): the printed buy / sell
//! per market and pattern; the S&P cards in tcdt.rs are unchanged. Read from the page images (pdf pp.55, 74-109).
use super::*;
include!("oc_tables.rs");
include!("oc_orb.rs");

const IDS: [(&str, &str); 8] = [
    ("tcdt_oc_pattern_mkt", "Open-to-close patterns · other markets"),
    ("tcdt_oc_rangeexp_mkt", "Range expansion & open-to-close · other markets"),
    ("tcdt_oc_nr_re_mkt", "NR / RE two-day patterns · bonds, beans, cattle"),
    ("tcdt_oc_zb24", "Bond pattern 24 refinement (--++ then higher open)"),
    ("tcdt_oc_spring", "Spring · bonds, pivot bottom 3 to 6 days back"),
    ("tcdt_oc_orb2_mkt", "Two-day pattern + ORB · S&P, beans, cattle"),
    ("tcdt_oc_orb3_mkt", "Three-day pattern + ORB · other markets"),
    ("tcdt_oc_ce_mkt", "Pattern + range class + ORB · bonds, gold, yen"),
];
pub(super) fn ids() -> impl Iterator<Item = (&'static str, &'static str)> { IDS.into_iter() }

fn table(id: &str) -> &'static [(&'static str, &'static str, &'static str)] {
    match id { "tcdt_oc_pattern_mkt" => OC, "tcdt_oc_rangeexp_mkt" => OCRE, "tcdt_oc_nr_re_mkt" => NRRE, _ => &[] }
}

const ENTRY: &str = "E|Enter on today's open (no order level); buy / sell as printed for the market and row (side = 0); side = ±1 overrides.";
const EXIT: &str = "X|Exit on today's close. No stops (printed p.36).";
const ORB: &str = "E|ORB: buy or sell at today's open plus or minus the printed level when the day's range reaches it, filled at the level; buy / sell as printed (side = 0), side = ±1 overrides.";

fn orb_notes(id: &str, head: &str) -> &'static str {
    let mut n = format!("Book figures are per market, one contract, no costs; no stops. Printed {head} Rows are B/S trades/%winners, in row order.");
    for t in if id == "tcdt_oc_orb2_mkt" { ORB2 } else if id == "tcdt_oc_orb3_mkt" { ORB3 } else { &[] } { n += &format!(" {}: {}.", t.0, t.2); }
    if id == "tcdt_oc_ce_mkt" {
        for t in CE { for (k, r) in t.2.iter().enumerate() { n += &format!(" {} class {k}: {r}.", t.0); } }
    }
    Box::leak(n.into_boxed_str())
}
const PAT: &str = "F|Pattern of closes 2-5 days back (+ up close, − down close against the day before) and today's open against yesterday's close (last sign); equal prices match neither. row = the book's pattern number.";

pub(super) fn catalogue() -> Vec<StrategyDef> {
    let notes = |id: &str| -> &'static str {
        let mut n = String::from("Book figures are per market, one contract, no costs. Rows are B/S trades/%winners, in row order; the pattern of a row is the one printed on that page, and the order differs between pages. Markets whose Norgate open equals the previous close (bonds 1999-12 to 2000-10, beans 1999-11 to 2007-12) match no pattern on those days. D-Mark is printed but not held, pork bellies have no prices. The yen open-to-close page prints about half the trades its patterns give; the cause is unknown.");
        for t in table(id) { n += &format!(" {} ({}): {}.", t.0, t.1, t.2); }
        Box::leak(n.into_boxed_str())
    };
    let d = |k: usize, rules: &'static [&'static str], notes: &'static str| StrategyDef {
        id: IDS[k].0, name: IDS[k].1, group: "Crabel open-to-close tables · other futures markets", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes,
        claim: Some(Claim { trades: "per market and row, see notes", win: "per market and row", avg: "per market", hold: "exit same-day close", period: "years differ by market (bonds 1978-87, beans and cattle 1970-88); our run: Norgate continuous contract of the printed market" }),
    };
    vec![
        d(0, &[PAT, ENTRY, EXIT], notes(IDS[0].0)),
        d(1, &["F|As the open-to-close table, but yesterday's daily range was wider than the day before's (printed p.67).", PAT, ENTRY, EXIT], notes(IDS[1].0)),
        d(2, &["F|Two-day patterns ++, −+, +−, −− (yesterday's close, today's open); yesterday's range class: NR3 (bonds) or NR4 (beans, cattle), NR, control, RE, RE3 or RE4. NR / RE = narrower / wider than the day before; NR3 / RE3 = than each of the two days before; NR4 / RE4 = each of the three before. row 1-20: per pattern the five classes in that order.", ENTRY, EXIT], notes(IDS[2].0)),
        d(3, &["F|Bonds: closes −, −, +, + ending yesterday (table pattern 24), then today's open higher than yesterday's close (printed p.55). ws = 1: yesterday was also a wide spread day, range larger than each of the six days before (glossary WS7).",
            "E|Sell on today's open.", "X|Exit on today's close. stop_tics > 0: protective buy stop that many tics of 1/32 above the open (printed variant 7)."],
            "Printed p.55 (bonds, 1978-87): without the wide spread filter 66% winners, $22,244 (the same trades as open-to-close row 36); with it 85% winners, $13,837, on about a third of the trades; with a 7 tic stop above the open 52% winners, $10,500. The book does not say whether the stop variant keeps the wide spread filter; here it does while ws = 1."),
        d(4, &["F|Pivot bottom: a day with a lower low than the day before and the day after, Day k counting the Spring day as Day 1.",
            "E|Buy on the close of the Spring: low below the pivot's low, close above the two previous closes, above the pivot's low, above the open and the mid-range, and a range wider than the day before's.",
            "X|Exit on the close three days later. No stop; stop = 1: sell stop 1 tic of 1/32 below the mid-range of the Spring day (printed variant)."],
            "Printed pp.277-278 (bonds, 1978-87), patterns 6-9 = pivot on Day 3, 4, 5, 6: 9, 7, 12, 23 trades, 44%, 71%, 42%, 48% winners; together 25 winners, 26 losers, gross profit $29,756, loss $24,149. pivot = 0 takes all four, one trade per matching pattern as the printed total does. With the stop, pattern 9 keeps 35% winners, +$2,747."),
        d(5, &["F|Yesterday's close against the day before and today's open against yesterday's close: ++, −+, +−, −−.", ORB, EXIT], orb_notes(IDS[5].0, "pp.110-111 (S&P 1982-88, beans and cattle 1970-88; the bond rows of the same table are card tcdt_tb_orb2). Levels 0.80 S&P points, 5 cents, 0.25. row = 2 x pattern (++, −+, +−, −−) + (1: open +, 2: open −).")),
        d(6, &["F|Closes three and two days back against the day before them, and today's open against yesterday's close: −−− to +++.", ORB, EXIT], orb_notes(IDS[6].0, "pp.114-117 (S&P 1982-88; the bond rows are card tcdt_oc_ce_mkt, class 0). Levels 0.80 S&P points, 0.25 cattle, 5 cents beans, 4 eurodollar ticks. row = 2 x pattern (−−−, −−+, −+−, −++, +−−, +−+, ++−, +++) + (1: open +, 2: open −). The side of eurodollar row 2 cannot be read in the print, so it takes no trade with side = 0.")),
        d(7, &["F|Yesterday's daily range class: 0 control, 1 NR, 2 NR4, 3 NR7, 4 WS, 5 WS4, 6 WS7 (narrower / wider than the previous 1, 3, 6 days, each).", "F|Bonds and gold: three-day pattern (−−− to +++); yen: two-day pattern (−−, −+, +−, ++).", ORB, EXIT], orb_notes(IDS[7].0, "pp.202, 205-206 (yen 1975-88), pp.212-215 (bonds 1978-87), pp.222-225 (gold 1975-89); D-Mark is printed but not held. Levels 8 bond tics of 1/32, $2.00 gold, 0.0020 yen. row = 2 x pattern + (1: open +, 2: open −). Gold control row 2 prints open + 20 where the table's layout requires open − 20; read as open −.")),
    ]
}

pub(super) fn params(id: &str) -> Option<Vec<ParamDef>> {
    ids().find(|i| i.0 == id)?;
    let p = |key, label, def, min, max| ParamDef { key, label, def, min, max, step: 1. };
    if id == "tcdt_oc_zb24" {
        return Some(vec![p("ws", "Yesterday a wide spread day (WS7)", 1., 0., 1.), p("stop_tics", "Stop above the open, tics of 1/32 (0 = none; printed variant 7)", 0., 0., 64.)]);
    }
    if id == "tcdt_oc_spring" {
        return Some(vec![p("pivot", "Pivot bottom on Day k (0 = patterns 6-9 together, Days 3-6)", 0., 0., 6.), p("stop", "Stop 1 tic below the Spring day's mid-range", 0., 0., 1.), p("hold", "Exit: close N days after the Spring", 3., 1., 10.)]);
    }
    if id.contains("_orb") || id == "tcdt_oc_ce_mkt" {
        let rows = if id == "tcdt_oc_orb2_mkt" { 8. } else { 16. };
        let mut v = vec![p("row", "Book row (2 x pattern + 1 open +, 2 open −; yen rows 1-8)", 1., 1., rows), p("side", "Side: 0 = as printed, 1 buy, −1 sell", 0., -1., 1.)];
        if id == "tcdt_oc_ce_mkt" { v.insert(0, p("class", "Range class of yesterday: 0 control, 1 NR, 2 NR4, 3 NR7, 4 WS, 5 WS4, 6 WS7", 1., 0., 6.)); }
        return Some(v);
    }
    let rows = if id == "tcdt_oc_nr_re_mkt" { 20. } else { 60. };
    Some(vec![p("row", "Book row (pattern number)", 1., 1., rows), p("side", "Side: 0 = as printed, 1 buy, −1 sell", 0., -1., 1.)])
}

/// The row's pattern as its own page prints it (row from 0). The beans and cattle open-to-close pages (pp.83, 86) keep the S&P order;
/// every other page lists rows 29-44 and 45-60 the other way round, and the yen, gold, copper and corn open-to-close pages swap rows 1 and 4.
fn pattern_at(id: &str, sym: &str, row: usize) -> &'static str {
    let oc = id == "tcdt_oc_pattern_mkt";
    let k = match row {
        0 | 3 if oc && matches!(sym, "&6J" | "&GC" | "&HG" | "&ZC") => 3 - row,
        _ if oc && matches!(sym, "&ZS" | "&LE") => row,
        28..=43 => 87 - row,
        44..=59 => row - 16,
        _ => row,
    };
    TABLE_A[k].0
}

pub(super) fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let defs = params(id)?;
    if to >= x.r.len() || from > to { return Some(vec![]); }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| defs.iter().find(|d| d.key == k).map_or(0.0, |d| d.def));
    let sym = crate::futures::ctx_market(x).map(|m| m.sym);
    if id.contains("_orb") || id == "tcdt_oc_ce_mkt" {
        return Some(orb_run(id, x, from, to, sym, &g));
    }
    let bonds_only = id == "tcdt_oc_zb24" || id == "tcdt_oc_spring";
    let market = table(id).iter().find(|t| sym == Some(t.0));
    if (bonds_only && sym != Some("&ZB")) || (!bonds_only && market.is_none()) {
        crate::fut1::refuse("not_testable: the book prints this table for its own futures markets only".into());
        return Some(vec![]);
    }
    let tol = float_tol(x);
    let close = |i: usize, dir: f64, why: &str| {
        let mut t = trade(x, dir, i, x.o[i], 0, to, "open", why);
        t.signal_i = t.exit_i;
        t
    };
    let mut out = Vec::new();
    if id == "tcdt_oc_spring" {
        let (pivot, stop, hold) = (g("pivot").round() as usize, g("stop") > 0.5, g("hold").max(1.0) as usize);
        for i in from.max(2)..=to {
            let strong = x.c[i] > x.c[i - 1] && x.c[i] > x.c[i - 2] && x.c[i] > x.o[i]
                && crate::connors::dm_gt(x.c[i], (x.h[i] + x.l[i]) / 2.0, x.c[i]) && wider_by(x, i, 1, tol);
            if !strong { continue; }
            for k in 3..=6usize {
                if (pivot >= 3 && k != pivot) || i < k { continue; }
                let pv = i + 1 - k;
                if !(x.l[pv] < x.l[pv - 1] && x.l[pv] < x.l[pv + 1] && x.l[i] < x.l[pv] && x.c[i] > x.l[pv]) { continue; }
                let mut t = trade(x, B, i, x.c[i], hold, to, "close", "spring");
                t.signal_i = t.exit_i;
                let level = (x.h[i] + x.l[i]) / 2.0 - 1.0 / 32.0;
                if let Some(j) = (i + 1..=t.exit_i).find(|&j| stop && x.l[j] <= level + tol) {
                    (t.exit_i, t.signal_i, t.exit_px, t.open, t.reason) = (j, j, x.o[j].min(level), false, "stop below the Spring mid-range".into());
                }
                out.push(t);
            }
        }
        return Some(out);
    }
    let Some(market) = market else {
        let (ws, stop) = (g("ws") > 0.5, g("stop_tics") / 32.0);
        for i in from.max(7)..=to {
            if !pattern_ok(x, i, "--+++") || (ws && !wider_by(x, i - 1, 6, tol)) { continue; }
            let mut t = close(i, S, "pattern 24, higher open");
            if stop > 0.0 && x.h[i] >= x.o[i] + stop - tol {
                t.exit_px = x.o[i] + stop;
                t.reason = "stop above the open".into();
            }
            out.push(t);
        }
        return Some(out);
    };
    let row = (g("row").round().max(1.0) as usize) - 1;
    let Some(printed) = market.2.split(' ').nth(row).map(|c| if c.starts_with('B') { B } else { -B }) else { return Some(out) };
    let over = g("side");
    let dir = if over > 0.5 { B } else if over < -0.5 { -B } else { printed };
    // nr_re: five classes per two-day pattern; NR3 / RE3 for bonds, NR4 / RE4 for beans and cattle
    let (pat, class) = if id == "tcdt_oc_nr_re_mkt" { (["++", "-+", "+-", "--"][row / 5], row % 5) } else { (pattern_at(id, market.0, row), 2) };
    let n = if market.0 == "&ZB" { 2 } else { 3 };
    for i in from.max(1)..=to {
        if !pattern_ok(x, i, pat) { continue; }
        if id == "tcdt_oc_rangeexp_mkt" && !(i >= 2 && wider_by(x, i - 1, 1, tol)) { continue; }
        let j = i - 1;
        let ok = match class { 0 => narrower_by(x, j, n, tol), 1 => narrower_by(x, j, 1, tol), 2 => true, 3 => wider_by(x, j, 1, tol), _ => wider_by(x, j, n, tol) };
        if ok { out.push(close(i, dir, pat)); }
    }
    Some(out)
}

fn orb_run(id: &str, x: &Ctx, from: usize, to: usize, sym: Option<&str>, g: &dyn Fn(&str) -> f64) -> Vec<Trade> {
    let class = if id == "tcdt_oc_ce_mkt" { (g("class").round().max(0.0) as usize).min(6) } else { 0 };
    let table = match id {
        "tcdt_oc_ce_mkt" => CE.iter().find(|t| sym == Some(t.0)).map(|t| (t.1, t.2[class])),
        _ => (if id == "tcdt_oc_orb2_mkt" { ORB2 } else { ORB3 }).iter().find(|t| sym == Some(t.0)).map(|t| (t.1, t.2)),
    };
    let Some((level, text)) = table else {
        crate::fut1::refuse("not_testable: the book prints this table for its own futures markets only".into());
        return vec![];
    };
    let row = (g("row").round().max(1.0) as usize) - 1;
    let Some(cell) = text.split(' ').nth(row) else { return vec![] };
    let over = g("side");
    let dir = if over > 0.5 { B } else if over < -0.5 { -B } else if cell.starts_with('B') { B } else if cell.starts_with('S') { -B } else { return vec![] };
    let pats: &[&str] = match (id, sym) {
        ("tcdt_oc_orb2_mkt", _) => &["++", "-+", "+-", "--"],
        (_, Some("&6J")) => &["--", "-+", "+-", "++"],
        _ => &["---", "--+", "-+-", "-++", "+--", "+-+", "++-", "+++"],
    };
    let (pat, lvl) = (pats[row / 2], if row % 2 == 0 { level } else { -level });
    let tol = float_tol(x);
    let mut out = Vec::new();
    for i in from.max(1)..=to {
        let j = i - 1;
        let ok = match class { 0 => true, 1 => narrower_by(x, j, 1, tol), 2 => narrower_by(x, j, 3, tol), 3 => narrower_by(x, j, 6, tol), 4 => wider_by(x, j, 1, tol), 5 => wider_by(x, j, 3, tol), _ => wider_by(x, j, 6, tol) };
        if !(ok && pattern_ok(x, i, pat)) { continue; }
        if let Some(px) = orb_fill(x, i, lvl, 0.0, 1.0, 10) {
            let mut t = trade(x, dir, i, px, 0, to, if (lvl > 0.0) == (dir > 0.0) { "stop" } else { "limit" }, "pattern ORB");
            t.signal_i = t.exit_i;
            out.push(t);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn bars(t: &str, v: &[(f64, f64, f64, f64)]) -> Vec<Row> {
        v.iter().enumerate().map(|(i, &(o, h, l, c))| Row { ticker: t.into(), date: format!("1980-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None }).collect()
    }
    #[test]
    fn every_market_has_all_rows() {
        let cat = crate::books::tcdt::catalogue();
        for (id, _) in ids() { assert_eq!(cat.iter().filter(|d| d.id == id).count(), 1, "{id}"); }
        for (t, rows, markets) in [(OC, 60, 14), (OCRE, 60, 8), (NRRE, 20, 3)] {
            assert_eq!(t.len(), markets);
            for m in t {
                assert_eq!(m.2.split(' ').count(), rows, "{}", m.0);
                for c in m.2.split(' ') { let (n, w) = c[1..].split_once('/').unwrap(); assert!((c.starts_with('B') || c.starts_with('S')) && n.parse::<u32>().is_ok() && w.parse::<u32>().is_ok_and(|w| w <= 100), "{c}"); }
            }
        }
    }
    #[test]
    fn bonds_row_1_sells_a_higher_close_then_higher_open_and_other_tickers_are_refused() {
        let v = [(90., 91., 89., 90.), (90., 92., 89., 91.), (92., 93., 90., 92.5)];
        let r = bars("T-Bonds (Norgate &ZB)", &v);
        let out = run("tcdt_oc_pattern_mkt", &Ctx::new(&r, &r, &[]), 0, 2, &Params::new()).unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!((out[0].dir, out[0].legs[0].px, out[0].exit_px, out[0].exit_i, out[0].signal_i), (-1.0, 92., 92.5, 2, 2));
        let r = bars("SPY", &v);
        assert!(run("tcdt_oc_pattern_mkt", &Ctx::new(&r, &r, &[]), 0, 2, &Params::new()).unwrap().is_empty());
        assert!(crate::fut1::take_refusal().is_some_and(|m| m.starts_with("not_testable")));
    }
    #[test]
    fn row_order_follows_each_printed_page() {
        let at = |id, sym, row: usize| pattern_at(id, sym, row - 1);
        let (oc, re) = ("tcdt_oc_pattern_mkt", "tcdt_oc_rangeexp_mkt");
        assert_eq!([at(oc, "&ZB", 1), at(oc, "&ZB", 29), at(oc, "&ZB", 36), at(oc, "&ZB", 45), at(oc, "&ZB", 60)], ["++", "-----", "--+++", "+++++", "+----"]);
        assert_eq!([at(oc, "&ZS", 29), at(oc, "&LE", 45), at(oc, "&ZS", 60), at(re, "&ZS", 29)], ["+++++", "-++++", "-----", "-----"]);
        assert_eq!([at(oc, "&6J", 1), at(oc, "&GC", 4), at(re, "&GC", 1)], ["--", "++", "++"]);
    }
    #[test]
    fn spring_buys_the_reversal_below_a_pivot_and_stops_under_the_mid_range() {
        // pivot bottom on Day 3 (index 1), Spring on index 3, stop level = mid 100 - 1/32 hit on index 4
        let v = [(101., 102., 100., 101.), (100., 101., 98., 99.), (99., 100., 99., 99.5), (99., 102., 97.875, 101.), (101., 101., 99., 99.5), (99., 99., 99., 99.)];
        let r = bars("T-Bonds (Norgate &ZB)", &v);
        let c = Ctx::new(&r, &r, &[]);
        let out = run("tcdt_oc_spring", &c, 0, 5, &Params::new()).unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!((out[0].dir, out[0].legs[0].px, out[0].open, out[0].signal_i), (1.0, 101., true, 5));
        let out = run("tcdt_oc_spring", &c, 0, 5, &Params::from([("stop".into(), 1.)])).unwrap();
        assert_eq!((out[0].exit_i, out[0].signal_i, out[0].exit_px), (4, 4, (102. + 97.875) / 2. - 1. / 32.));
    }
    #[test]
    fn orb_rows_fill_at_the_printed_level_and_unreadable_rows_stay_flat() {
        let v = [(90., 91., 89., 90.), (90., 92., 89., 91.), (92., 93., 91., 92.5), (93., 94., 92.5, 93.5)];
        let r = bars("Soybeans (Norgate &ZS)", &v);
        let c = Ctx::new(&r, &r, &[]);
        // 2-day ++ (row 2 = open -5): the range never falls 5 cents below the open
        assert!(run("tcdt_oc_orb2_mkt", &c, 0, 3, &Params::from([("row".into(), 2.)])).unwrap().is_empty());
        let r = bars("Japanese Yen (Norgate &6J)", &[(0.5, 0.501, 0.499, 0.5), (0.5, 0.503, 0.499, 0.502), (0.502, 0.505, 0.501, 0.504), (0.505, 0.508, 0.504, 0.507)]);
        // yen class 0 row 7 = ++ open +0.0020, buy
        let out = run("tcdt_oc_ce_mkt", &Ctx::new(&r, &r, &[]), 0, 3, &Params::from([("class".into(), 0.), ("row".into(), 7.)])).unwrap();
        assert_eq!((out.len(), out[0].dir, out[0].signal_i), (1, 1.0, 3));
        assert!((out[0].legs[0].px - 0.507).abs() < 1e-9);
        let r = bars("Eurodollar (Norgate &GE)", &v);
        assert!(run("tcdt_oc_orb3_mkt", &Ctx::new(&r, &r, &[]), 0, 3, &Params::from([("row".into(), 2.)])).unwrap().is_empty());
    }
    #[test]
    fn bond_pattern_24_stops_seven_tics_above_the_open() {
        let mut v = vec![(100., 100.5, 99.5, 100.); 3];
        v.extend([(100., 100., 99., 99.), (99., 99., 98., 98.), (98., 99., 98., 99.), (99., 100., 99., 100.), (101., 101.5, 100.5, 100.9)]);
        let r = bars("T-Bonds (Norgate &ZB)", &v);
        let p = Params::from([("ws".into(), 0.), ("stop_tics".into(), 7.)]);
        let out = run("tcdt_oc_zb24", &Ctx::new(&r, &r, &[]), 0, 7, &p).unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!((out[0].dir, out[0].exit_px, out[0].signal_i), (-1.0, 101. + 7. / 32., 7));
    }
}
