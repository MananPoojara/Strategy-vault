//! Mark B. Fisher, "The Logical Trader: Applying a Method to the Madness" (2002; research share
//! /mnt/office-share/_Doubt/ALL OTHER STAFFs FOLDER/Aashaka Shah/Mark Fisher - The Logical Trader. Applying a Method to the Madness/).
//! Book id `logtr`. Lane K6 (catalogue 15 Dec 2026, D012955, second read that reopened the book). The ACD method (Ch.1 pp.13-21):
//! an opening range, an A point a fixed number of points beyond it that must be held for half the opening-range time, the B stop
//! at the other end of the range, a C point (the reversal) beyond the opposite end, and a D stop 1 tick beyond the range.
//! Run on the real SPX 1-minute bars (SPX only, S&P points; Table A.5 p.222: S&P opening range 15 minutes, A value 2, C value 1.5).
//! Independent reference authors/catalog-1214/K6/acd_ref.py.
use crate::books::n1intra::{minute, Ord};
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "logtr";
const A: &str = "logtr_acd_a";
const C: &str = "logtr_acd_c";
pub const SPX: &[&str] = &[A, C];

const NOTE: &str = "The book prints (pp.14-21, Table A.5 p.222): the opening range is the first N minutes (S&P futures: 15), an A up is the range high plus the A value and an A down the range low minus it, valid only if 'trading is sustained at these levels for a period of time equivalent to half the duration of the opening range'; only one A a day; once an A is made 'your stop for getting out of an unprofitable trade is B', the other end of the opening range; once an A has been made the next entry is the C point, on the opposite side ('Point C is always in the opposite direction of Point A'), calculated like A from the end of the opening range (the worked S&P example, p.32: opening range 1346.00-1351.50, A value 2.00 gives A up 1353.50, C value 1.50 gives C down 1344.50), with its stop D 1 tick beyond the other end of the range. The book leaves the exit of a winning trade to the trader ('exited the trade profitably', p.14), so the card holds to the end of the day. Not applied: p.19 also says 'As a maximum, if the market has not acted the way you expected within a time frame equivalent to the opening range, then get out' (no page read says how large the expected move is). Declared choices (4): (1) instrument: the S&P futures day session is run on SPX cash minutes (09:30-15:59), S&P points, SPX only; the A value 2.00, C value 1.50 and the 15-minute opening range are Table A.5's for 12/12/01, the tick is 0.10; (2) 'sustained for half the opening-range time' (7.5 minutes) is read as 8 consecutive 1-minute closes at or beyond the level (the count restarts after a close back inside); (3) a trade is entered at the close of the minute that completes the sustained period, the B or D stop fills at its level (at the open when a minute opens through it) and an open trade exits at the last minute's close; (4) the first level to be sustained is the day's only A, and the C card trades the reversal after that A whether or not the A trade was stopped, from the minute after the A is made.";

pub fn catalogue() -> Vec<StrategyDef> {
    let rules_a: &'static [&'static str] = &[
        "F|Opening range = the first 15 minutes (S&P futures, Table A.5 p.222); A up = range high + 2.00, A down = range low - 2.00 (A value 2, p.222 and the example p.32)",
        "E|A valid only if \"trading is sustained at these levels for a period of time equivalent to half the duration of the opening range\" (p.14); one A a day: \"once an A up is established, there can be no A down\"",
        "X|Stop B: \"Once you have established an A—up or down—your stop ... is B\", the other end of the opening range (p.15); the book leaves the profit exit to the trader, so the card holds to the end of the day. Not applied: p.19 also says \"As a maximum, if the market has not acted the way you expected within a time frame equivalent to the opening range, then get out\" (no page read says how large the expected move is)."];
    let rules_c: &'static [&'static str] = &[
        "F|C is on the opposite side of A: \"Point C is always in the opposite direction of Point A\" (p.21); C down = range low - 1.50 after an A up, C up = range high + 1.50 after an A down (C value 1.50, p.222 and the example p.32)",
        "E|C valid only if sustained for half the opening-range time (p.21); entered at the close of the minute that completes it",
        "X|Stop D: 1 tick above the top of the opening range for a C down, 1 tick below the bottom for a C up (p.19); the book leaves the profit exit to the trader, so the card holds to the end of the day. Not applied: p.19 also says \"As a maximum, if the market has not acted the way you expected within a time frame equivalent to the opening range, then get out\" (no page read says how large the expected move is)."];
    vec![
        StrategyDef { id: A, name: "ACD: trade the A point out of the opening range (S&P)", group: "The Logical Trader", session: 0, dir: "Long/Short",
            status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: rules_a, notes: NOTE, claim: None },
        StrategyDef { id: C, name: "ACD: trade the C point (the reversal after an A) (S&P)", group: "The Logical Trader", session: 0, dir: "Long/Short",
            status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: rules_c, notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    SPX.contains(&id).then_some(("logtr_acd", "ACD opening-range A and C points", "opening range, A, B, C, D"))
}
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if !SPX.contains(&id) { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("a", "A value in S&P points (printed 2)", 2., 0.5, 10., 0.5), p("c", "C value in S&P points (printed 1.5)", 1.5, 0.5, 10., 0.5),
        p("orm", "Opening range in minutes (printed 15 for the S&P)", 15., 5., 60., 5.), p("tick", "Tick for the D stop in points (0.10)", 0.1, 0.05, 1., 0.05)])
}

#[derive(Clone)]
struct S { x: Option<(f64, &'static str)> }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !SPX.contains(&id) || to >= x.c.len() || from > to { return None; }
    let c_card = id == C;
    let g = |k: &str| super::jb624::getp(id, p, k);
    let (av, cv, orm, tick) = (g("a"), g("c"), g("orm") as u16, g("tick"));
    let sus = (orm as f64 / 2.0).ceil() as usize;
    let mut out = vec![];
    for i in from..=to {
        let Some(m) = crate::intraday_w2b::day(x, i) else { continue };
        let or: Vec<_> = m.iter().filter(|q| q.m >= 570 && q.m < 570 + orm).collect();
        if or.len() != orm as usize { continue; }
        let (oh, ol) = (or.iter().map(|q| q.h).fold(f64::MIN, f64::max), or.iter().map(|q| q.l).fold(f64::MAX, f64::min));
        // the day's A: the first level held for `sus` consecutive minute closes
        let (mut ru, mut rd, mut a) = (0usize, 0usize, None);
        for (k, q) in m.iter().enumerate().filter(|(_, q)| q.m >= 570 + orm) {
            ru = if q.c >= oh + av { ru + 1 } else { 0 };
            rd = if q.c <= ol - av { rd + 1 } else { 0 };
            if ru >= sus { a = Some((1.0, k)); break; }
            if rd >= sus { a = Some((-1.0, k)); break; }
        }
        let Some((da, ka)) = a else { continue };
        let (d, k, stop) = if !c_card { (da, ka, if da > 0.0 { ol } else { oh }) } else {
            let lvl = if da > 0.0 { ol - cv } else { oh + cv };
            let (mut r, mut hit) = (0usize, None);
            for (k, q) in m.iter().enumerate().skip(ka + 1) {
                r = if (da > 0.0 && q.c <= lvl) || (da < 0.0 && q.c >= lvl) { r + 1 } else { 0 };
                if r >= sus { hit = Some(k); break; }
            }
            let Some(kc) = hit else { continue };
            (-da, kc, if da > 0.0 { oh + tick } else { ol - tick })
        };
        let entry = m[k].c;
        let orders = |s: &S| -> Vec<Ord> { if s.x.is_some() { vec![] } else { vec![Ord { up: d < 0.0, lv: stop, tag: 1 }] } };
        let fill = |s: &mut S, _t: u8, px: f64| s.x = Some((px, if c_card { "stop D" } else { "stop B" }));
        let mut st = S { x: None };
        for q in m.iter().skip(k + 1) {
            minute(q, &mut st, &orders, &fill, d < 0.0);
            if st.x.is_some() { break; }
        }
        let (xp, why) = st.x.unwrap_or((m[m.len() - 1].c, "end of day"));
        out.push(Trade { dir: d, legs: vec![Leg { i, px: entry, w: 1.0 }], exit_i: i, exit_px: xp, reason: why.into(), entry_kind: "close", signal_i: i, open: false, exits: vec![] });
    }
    Some(out)
}
