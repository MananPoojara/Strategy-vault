//! The Market Technicians Association, 'CMT Level I: An Introduction to Technical Analysis' (2016), Ch.22 'Point-and-Figure' (Kaufman, 'Trading Techniques', PDF pp.524-536):
//! three-box-reversal point-and-figure chart on daily highs and lows; "Buy when the filled column of Xs, the current upswing, rises above the previous column of Xs by one box. Sell when
//! the filled column of Os, the current downswing, falls below the low of the previous column of Os by one box ... you are always in the market" (p.535-536). Book id `cmtl1`.
//! Lane K3 (catalogue-1214, D041907, TA category 17 Dec 2026). Independent reference authors/conv-1123/K3/cmtl1/cmtl1_ref.py.
use crate::connors::{claim, Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "cmtl1";
const ID: &str = "cmtl1_pnf_3box";
const AD: &str = "cmtl1_ad_3day";
const SERIES: &[&str] = &["NYSE_ADV_DEC.Advances", "NYSE_ADV_DEC.Declines"];
const AD_NOTE: &str = "[UNVERIFIED; 4 counted unstated choices, R4 #770] Optimised by the authors (CMT Level I 2020 reading, printed p.329 = PDF p.341, Figure 14.7): 429.0% against 279.7% buy-and-hold, 8.51% a year, fall over 37%, over '20 years'. Lengths and lines (3 days, 0.92, 1.35) are in the figure legend. Choices, none printed in the text: (1) simple 3-day average (the caption says only 'moving average'); (2) NYSE advances and declines (held from 1965-03-01); (3) the trigger is the cross BACK over the line: buy when the ratio comes back up through 0.92, short when it comes back down through 1.35 (the figure's arrows show it); (4) stop and reverse, no other exit (the arrows on the price alternate). Days missing in the breadth file are never filled: the default run is the longest stretch without a missing day. Fill at the next open; DJI, SPX and NDX start where real opens do.";

const NOTE: &str = "[4 card-specific unstated choices, R4 #339] Printed (PDF pp.525-536): the first box is the close; a column of Xs is extended when the day's high fills a new box and only otherwise is the low tested for a reversal (and the mirror in a column of Os: 'if the trend is up the new high price is tested first; if the trend is down the low price is given preference', p.526); a new column needs the price to fill 3 boxes from the most extreme box of the last column (the extreme box stays blank, so the 4th box counted from it, p.526); the box size is 'initialized to a percentage of the price at the beginning of the test ... centered around 1 percent, so that gold at $1000 would have a box size of $10' (p.534, Table 22.2 tests 0.10 percent to 2.0 percent); buy when the column of Xs rises one box above the previous column of Xs, sell when the column of Os falls one box below the previous column of Os, always in the market (p.535-536). Unstated: (1) the start: the first mark is an X and no position is held until the first signal; (2) the fill: a signal formed on a day is filled at the next day's open (the book charts daily bars and gives no order); (3) one chart move a day: the day that starts a new column does not also extend it; (4) the ladder is anchored at the first close of the run. R4 #496(a): the 1 percent box is taken from the current price as each box forms, so the chart is a geometric ladder (box k holds the prices from c0 x (1.01)^k up to c0 x (1.01)^(k+1), c0 = the first close of the run); the anchor of the ladder at c0 is a counted reading (4); near-twin of kftsm_pf (same author and rule, other edition), not independent evidence; Table 22.2b prints trade counts for the book's futures (2000-2010) that depend on the book's own data and are not reproduced. The book's alternative entries (pullbacks, second reversal, two-box confirmation), 45 degree trendlines, Davis formations and variable box sizes are not part of the basic rule and are not coded. No costs. An O box is filled only when the day's low has reached its price (pp.526-527: the reversal must fill the 3 boxes, 15 points with 5-point boxes; R4 #1051).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Point-and-figure 3-box reversal, always in (CMT Level I, Kaufman)", group: "CMT · Level I Point-and-figure", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"The traditional point-and-figure method calls for the use of a 3-box reversal, that is, the price must reverse direction by an amount that fills 3 boxes from the most extreme box of the last column before a new column can begin.\" (p.526)",
            "F|\"if the trend is up (represented by a column of Xs), the new high price is tested first; if the trend is down, the low price is given preference\" (p.526)",
            "F|Box size \"initialized to a percentage of the price at the beginning of the test ... centered around 1%\" (p.534)",
            "E|\"Buy when the filled column of Xs, the current upswing, rises above the previous column of Xs by one box.\" (p.536)",
            "E|\"Sell when the filled column of Os, the current downswing, falls below the low of the previous column of Os by one box.\" (p.536)",
            "X|\"Using the basic rules, you are always in the market, reversing from long to short and from short to long\" (p.536)"],
        notes: NOTE, claim: claim("not printed for this rule", "n/a", "Table 22.2: net profits per box size (futures 2000-2010, images)", "days to months", "futures, 2000-2010") },
    StrategyDef { id: AD, name: "3-day NYSE average advances / average declines: buy back above 0.92, short back below 1.35", group: "CMT · Level I Breadth", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: SERIES, book: BOOK,
        rules: &[
            "F|\"We constructed an average of all the advances and an average of all the declines and then divided the advance average by the decline average.\" (printed p.329, PDF p.341)",
            "E|\"Two signal lines were established for buys and short sales.\" (printed p.329, PDF p.341); Figure 14.7: 3 days, buy trigger 0.92, short sale trigger 1.35 (crossing back over the line is our reading of its arrows)",
            "X|Our reading, no exit is printed: stop and reverse at the other line"],
        notes: AD_NOTE, claim: claim("not printed", "n/a", "429.0% total, 8.51% a year, fall over 37% (20 years)", "days", "S&P 500") }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id {
    ID => Some(("cmtl1_pnf_3box", "Point-and-figure 3-box reversal", "box size percent of the current price")),
    AD => Some((AD, "Advance / decline average ratio", "3 days, lines 0.92 and 1.35")),
    _ => None,
} }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    if id == AD { return Some(vec![p("days", "Days averaged (printed 3)", 3., 1., 20., 1.), p("buy", "Buy line (printed 0.92)", 0.92, 0.5, 1.5, 0.01), p("short", "Short sale line (printed 1.35)", 1.35, 1., 3., 0.01)]); }
    if id != ID { return None; }
    Some(vec![p("pct", "Box size, percent of the current price (printed: around 1)", 1., 0.1, 5., 0.05), p("rev", "Reversal boxes (printed 3)", 3., 1., 6., 1.)])
}

/// R4 #496(a): the geometric box ladder, box k holds the prices from c0 x (1 + pct/100)^k up to c0 x (1 + pct/100)^(k+1)
fn box_index(v: f64, c0: f64, pct: f64) -> i64 { ((v / c0).ln() / (1.0 + pct / 100.0).ln()).floor() as i64 }
/// Box of a low: an O box counts only when the low has reached its price (p.526-527: the reversal must fill the 3 boxes, 15 points at a 5-point box).
fn box_index_low(v: f64, c0: f64, pct: f64) -> i64 { ((v / c0).ln() / (1.0 + pct / 100.0).ln() - 1e-9).ceil() as i64 }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if ![ID, AD].contains(&id) || from >= to || to >= x.r.len() { return None; }
    if id == AD { return ad(x, from, to, p); }
    let pct = p.get("pct").copied().unwrap_or(1.0).max(0.01);
    let rev = p.get("rev").copied().unwrap_or(3.0).round().max(1.0) as i64;
    // R4 #496(a): the box is a percentage of the CURRENT price as each box forms, i.e. a geometric ladder anchored at the first close of the run (box k holds the prices from c0 (1+p)^k up to c0 (1+p)^(k+1))
    let c0 = x.c[from];
    let bi = |v: f64| box_index(v, c0, pct);
    // column state: dir 1 = column of Xs (top = highest X box, bot = lowest), -1 = column of Os
    let (mut dir, mut top, mut bot) = (1i8, bi(x.c[from]), bi(x.c[from]));
    let (mut last_x_top, mut last_o_bot): (Option<i64>, Option<i64>) = (None, None);
    let mut pos = 0i8;
    let mut want: Vec<(usize, i8)> = Vec::new(); // (signal bar, direction)
    for i in from + 1..=to {
        let (hb, lb) = (bi(x.h[i]), box_index_low(x.l[i], c0, pct));
        let mut sig = 0i8;
        if dir == 1 {
            if hb > top { top = hb; if last_x_top.is_some_and(|t| top > t) { sig = 1; } }
            else if lb <= top - rev {
                last_x_top = Some(top); dir = -1; bot = lb; top -= 1;
                if last_o_bot.is_some_and(|b| bot < b) { sig = -1; }
            }
        } else if lb < bot {
            bot = lb; if last_o_bot.is_some_and(|b| bot < b) { sig = -1; }
        } else if hb >= bot + rev {
            last_o_bot = Some(bot); dir = 1; top = hb; bot += 1;
            if last_x_top.is_some_and(|t| top > t) { sig = 1; }
        }
        if sig != 0 && sig != pos { pos = sig; want.push((i, sig)); }
    }
    let mut out = Vec::new();
    let mut cur: Option<(usize, i8, usize)> = None; // fill bar, dir, signal bar
    for &(s, d) in &want {
        let f = s + 1;
        if f > to { break; }
        if let Some((e, cd, sg)) = cur.take() {
            out.push(Trade { dir: cd as f64, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: f, exit_px: x.o[f], reason: if cd > 0 { "sell signal: column of Os below the previous O column".into() } else { "buy signal: column of Xs above the previous X column".into() }, entry_kind: "open", signal_i: sg, open: false, exits: vec![] });
        }
        cur = Some((f, d, s));
    }
    if let Some((e, cd, sg)) = cur { out.push(Trade { dir: cd as f64, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: to, exit_px: x.c[to], reason: "open".into(), entry_kind: "open", signal_i: sg, open: true, exits: vec![] }); }
    Some(out)
}

fn ad(x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let (past, cols) = super::history(x, &[SERIES[0], SERIES[1]])?; // R4 #933
    let (a, d) = (&cols[0][..], &cols[1][..]);
    let g = |k: &str, def: f64| p.get(k).copied().unwrap_or(def);
    let (n, buy, short) = (g("days", 3.).round().max(1.) as usize, g("buy", 0.92), g("short", 1.35));
    // the run ends with the breadth file
    let end = (0..=to).rev().find(|&i| a[past + i].is_finite() && d[past + i].is_finite())?;
    let ratio = |i: usize| a[i + 1 - n..=i].iter().sum::<f64>() / d[i + 1 - n..=i].iter().sum::<f64>();
    let trade = |(e, dir): (usize, f64), signal_i: usize, j: usize, px: f64, open: bool, reason: &str|
        Trade { dir, legs: vec![Leg { i: e, px: x.o[e], w: 1.0 }], exit_i: j, exit_px: px, reason: reason.into(), entry_kind: "open", signal_i, open, exits: vec![] };
    let mut out = Vec::new();
    let mut held: Option<(usize, f64)> = None; // fill bar, direction
    let signal = |k: usize| { let (prev, now) = (ratio(k - 1), ratio(k)); if prev <= buy && now > buy { Some(1.0) } else if prev >= short && now < short { Some(-1.0) } else { None } };
    let start = n.saturating_sub(past).max(from.saturating_sub(1));
    let standing = (n..past + start).filter_map(signal).last(); // R4 #926 / #930: the line crossed last before the walk is not entered again
    for i in start..end {
        let Some(dir) = signal(past + i) else { continue };
        if held.map_or(standing, |h| Some(h.1)) == Some(dir) { continue; }
        if let Some(h) = held { out.push(trade(h, i, i + 1, x.o[i + 1], false, "opposite line")); }
        held = Some((i + 1, dir));
    }
    if let Some(h) = held { out.push(trade(h, end, end, x.c[end], end == to, if end == to { "open" } else { "the breadth file ends" })); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn the_box_ladder_is_geometric_in_the_current_price() {
        // R4 #496(a): box k holds c0 x 1.01^k up to c0 x 1.01^(k+1); c0 = 100: 100.99 is box 0, 101.01 box 1, 110.45 box 9, 110.47 box 10, 90.5 box -11 (0.905 = 1.01^-10.03)
        let bi = |v: f64| box_index(v, 100.0, 1.0);
        assert_eq!((bi(100.0), bi(100.99), bi(101.01), bi(110.47), bi(110.45), bi(90.5)), (0, 0, 1, 10, 9, -11));
        // lows: 100.99 has not come down to box 0's price (100), 90.5 not to box -11's
        assert_eq!((box_index_low(100.0, 100.0, 1.0), box_index_low(100.99, 100.0, 1.0), box_index_low(90.5, 100.0, 1.0)), (0, 1, -10));
    }
    #[test]
    fn ad_ratio_buys_back_above_the_low_line_and_shorts_back_below_the_high_line() {
        let r: Vec<Row> = (0..12).map(|i| Row { ticker: "T".into(), date: format!("2000-01-{:02}", i + 1), open: 100. + i as f64, high: 120., low: 90., close: 101., volume: None }).collect();
        let mut x = Ctx::new(&r, &r, &[]);
        // one-day ratio (days=1): under 0.92, back above on bar 3, above 1.35 on bar 6, back below on bar 8
        x.extra.insert(SERIES[0].into(), vec![1., 0.5, 0.5, 1., 1., 1., 2., 2., 1., 1., 1., 1.]);
        x.extra.insert(SERIES[1].into(), vec![1.; 12]);
        let mut p = Params::new(); p.insert("days".into(), 1.0);
        let t = run(AD, &x, 0, 11, &p).unwrap();
        assert_eq!(t.iter().map(|z| (z.dir, z.signal_i, z.legs[0].i)).collect::<Vec<_>>(), vec![(1., 8, 4), (-1., 11, 9)]);
    }
    #[test]
    fn rising_then_falling_series_reverses_once_and_always_in() {
        let mut r = vec![]; let mut v = 100.0f64;
        for i in 0..1200 { v += match (i / 100) % 4 { 0 => 0.6, 1 => -0.5, 2 => 0.9, _ => -1.0 }; r.push(Row { ticker: "T".into(), date: format!("{:04}-{:02}-{:02}", 2000 + i / 336, 1 + (i / 28) % 12, 1 + i % 28), open: v - 0.1, high: v + 0.4, low: v - 0.4, close: v, volume: None }); }
        let x = Ctx::new(&r, &r, &[]);
        let t = run(ID, &x, 0, 1199, &Params::new()).unwrap();
        assert!(t.len() >= 2 && t.windows(2).all(|w| w[0].dir != w[1].dir && w[1].legs[0].i == w[0].exit_i));
        assert!(run("x", &x, 0, 1199, &Params::new()).is_none());
    }
}
