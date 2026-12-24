//! Neal T. Weintraub, "Trading Chicago Style" (1999; catalogue D054738), Ch.9 interview with C.V., "The Test-48 System" (printed pp.99-103; pdf pp.56-58):
//! "I tested a 48-day breakout system with a 12-day trailing stop ... The Test-48 system code consists of an entry stop and an exit stop. Col1=Min[Low,12,1]; Col2=Max[High,12,1]; Col3=Max[High,48,1]; Col4=Min[Low,48,1].
//! Trade entry: Buystop=Col3; Sellstop=Col4. Trade exit: Sellstop=Col1; Buystop=Col2." Lane K2 (catalogue 1214, 20 Dec 2026). Independent check authors/catalog-1214/K2w/tchic_ref.py.
use super::upg18::parabolic_sar;
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "tchic";
const ID: &str = "tchic_test48";
const DIP: &str = "tchic_4pct";
const DIP_NOTE: &str = "[Advised on the page, UNVERIFIED; 3 labelled choices, R4 #740 item 4] Ch.19 'Pit Stops', printed p.221 (pdf p.117), written for S&P futures ('you may want to try this' on Dow futures); here on the chosen series, long only as printed. The only figure is hearsay ('I was told this approach had 78% accuracy', no dates or trade list), so nothing is compared. Choices: (1) daily bars; (2) PARABOLIC(.00175) is the standard parabolic with step 0.00175 and maximum 0.20, and the close crosses below it on the bar it turns from long to short; (3) the profit exit is a high since entry 4% above the entry price (the text says 'it rises 4%'). Entry at the signal close, exits at the next open. On the SPX, NDX and DJI files the early 'open' often repeats the previous close, so the card starts where real opens do (DJI 2016, SPX 2014, NDX 2001).";
const NOTE: &str = "[Declared adaptation (R4 #340): the book tested ten markets (ED, TY, US, DM, JY, CD, CL, NG, C, CT) as one portfolio on Pinnacle linked contracts 1/91-6/96 with equal-risk sizing and $60 per contract for commissions and slippage; the vault runs one contract per market on Norgate back-adjusted futures for eight of them (Eurodollar, 10-year note, T-bond, yen, Canadian dollar, natural gas, corn, cotton); the Deutschemark is not held, and crude oil is not run because its negative price of April 2020 makes the engine refuse the run (an invalid trade price). The printed figures (115 winners and 159 losers 1/91-6/96, 42% winners, compound annual returns by risk per trade) are portfolio results with equal-risk sizing and are not compared.] The printed rule: buy on a stop at the highest high of the previous 48 days, sell short on a stop at the lowest low of the previous 48 days; a long exits on a stop at the lowest low of the previous 12 days, a short on a stop at the highest high of the previous 12 days. [Eight readings, numbered singly, R4 #339. Choices the book leaves open: (1) a stop fills at its price, or at the open when the day gaps through it; (2) the exit stop is first live on the bar after the entry, so a stop touched in the entry bar is ignored; (3) a new entry is looked for from the bar after an exit; (4) a bar touching both entry stops takes the one nearer to the open. Not choices but stated here: (5) no stop-and-reverse, which follows from the printed exit and re-entry rules; (6) one contract per signal, no pyramiding; (7) no costs; (8) a trade still open at the end of the data is closed at the last close.] (Own measurement, K2w/tchic_share.py, 8 markets, 48/12: 1,980 entries; both entry stops touched in the entry bar 1 (0.05%); the 12-day exit stop also touched in the entry bar and ignored 17 (0.86%). At 20/7: 4,055 entries, 10 (0.25%) and 52 (1.28%).)";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Weintraub / C.V. Test-48: 48-day breakout, 12-day trailing stop (futures)", group: "Weintraub · Trading Chicago Style",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"Trade entry: Buystop=Col3; Sellstop=Col4\" with Col3=Max[High,48,1], Col4=Min[Low,48,1] (printed p.99)",
            "X|\"Trade exit: Sellstop=Col1; Buystop=Col2\" with Col1=Min[Low,12,1], Col2=Max[High,12,1] (printed p.99)"],
        notes: NOTE, claim: None },
    StrategyDef { id: DIP, name: "Chicago 4% system: buy the first up close after a 4% fall, exit at 4% either way or on the parabolic", group: "Weintraub · Trading Chicago Style",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"C[1] <.96 * HIGHEST(H,15)[1] and c > c[1] then: BUY this bar on the Close\" (p.221)",
            "X|\"C < .96 * (EntryPrice) OR C CROSSES BELOW PARABOLIC(.00175) OR maxPositionProfit > .04 * EntryPrice then: EXITLONG next bar at the market\" (p.221)"],
        notes: DIP_NOTE, claim: None }]
}

fn dip(x: &Ctx, from: usize, to: usize) -> Vec<Trade> {
    let (o, h, c) = (&x.o, &x.h, &x.c);
    let pos = parabolic_sar(&x.h[..=to], &x.l[..=to], 0.00175, 0.20).1;
    let trade = |e: usize, j: usize, px: f64, open: bool, reason: &str|
        Trade { dir: 1.0, legs: vec![Leg { i: e, px: c[e], w: 1.0 }], exit_i: j, exit_px: px, reason: reason.into(), entry_kind: "close", signal_i: e, open, exits: vec![] };
    let mut out = vec![];
    let mut held: Option<usize> = None;
    let mut i = from.max(15);
    while i <= to {
        match held {
            None => {
                let top = h[i - 15..i].iter().cloned().fold(f64::MIN, f64::max);
                if c[i - 1] < 0.96 * top && c[i] > c[i - 1] { held = Some(i); }
            }
            Some(e) => {
                let why = if c[i] < 0.96 * c[e] { Some("4% loss") }
                    else if pos[i] < 0 && pos[i - 1] > 0 { Some("parabolic") }
                    else if h[e + 1..=i].iter().any(|&v| v > 1.04 * c[e]) { Some("4% gain") }
                    else { None };
                if let Some(why) = why {
                    if i < to { out.push(trade(e, i + 1, o[i + 1], false, why)); held = None; }
                }
            }
        }
        i += 1;
    }
    if let Some(e) = held { out.push(trade(e, to, c[to], true, "open")); }
    out
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { match id {
    ID => Some((ID, "Test-48 breakout", "48-day stop entry, 12-day stop exit")),
    DIP => Some((DIP, "Chicago 4% system", "buy the dip, 4% target and stop, parabolic")),
    _ => None,
} }

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == DIP { return Some(vec![]); }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    (id == ID).then(|| vec![p("n_entry", "Days of the entry breakout (48)", 48., 5., 120., 1.), p("n_exit", "Days of the trailing exit (12)", 12., 2., 60., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if ![ID, DIP].contains(&id) || from >= to || to >= x.r.len() { return None; }
    if id == DIP { return Some(dip(x, from, to)); }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def).round() as usize;
    let (ne, nx) = (g("n_entry"), g("n_exit"));
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let hi = |i: usize, n: usize| h[i - n..i].iter().cloned().fold(f64::MIN, f64::max);
    let lo = |i: usize, n: usize| l[i - n..i].iter().cloned().fold(f64::MAX, f64::min);
    let mut out = vec![];
    let mut pos: Option<(f64, usize, f64)> = None; // (dir, entry bar, entry price)
    let mut i = from.max(ne.max(nx));
    while i <= to {
        match pos {
            None => {
                let (up, dn) = (hi(i, ne), lo(i, ne));
                let (bu, sd) = (h[i] >= up, l[i] <= dn);
                let long_first = bu && (!sd || (up - o[i]).abs() <= (o[i] - dn).abs());
                if long_first { pos = Some((1.0, i, o[i].max(up))); } else if sd { pos = Some((-1.0, i, o[i].min(dn))); }
            }
            Some((d, e, px)) if i > e => {
                let stop = if d > 0.0 { lo(i, nx) } else { hi(i, nx) };
                let hit = if d > 0.0 { l[i] <= stop } else { h[i] >= stop };
                if hit {
                    let f = if d > 0.0 { o[i].min(stop) } else { o[i].max(stop) };
                    out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: i, exit_px: f, reason: "12-day stop".into(), entry_kind: "stop", signal_i: e, open: false, exits: vec![] });
                    pos = None;
                }
            }
            _ => {}
        }
        i += 1;
    }
    if let Some((d, e, px)) = pos { out.push(Trade { dir: d, legs: vec![Leg { i: e, px, w: 1.0 }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "stop", signal_i: e, open: true, exits: vec![] }); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn rows(v: &[(f64, f64, f64, f64)]) -> Vec<Row> { v.iter().enumerate().map(|(k, &(o, h, l, c))| Row { ticker: "T".into(), date: format!("2000-01-{:02}", k + 1), open: o, high: h, low: l, close: c, volume: None }).collect() }
    #[test]
    fn buys_the_first_up_close_after_a_4_percent_fall_and_exits_on_a_4_percent_rise() {
        let mut v = vec![(100., 101., 99., 100.); 16];
        v.push((95., 96., 94., 95.));   // bar 16: close 5% under the 15-day high
        v.push((95., 97., 95., 96.));   // bar 17: up close -> buy at 96
        v.push((97., 101., 97., 100.)); // bar 18: high above 99.84 -> exit at the next open
        v.push((100., 101., 99., 100.));
        let r = rows(&v);
        let t = run(DIP, &Ctx::new(&r, &r, &[]), 0, 19, &Params::new()).unwrap();
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px), (17, 96., 19, 100.));
    }
    #[test]
    fn breakout_with_gap_fill_and_trailing_exit() {
        // 5-day entry, 2-day exit (params): flat 100-101 bars, then a gap up through the 5-day high, then a fall through the 2-day low
        let mut v = vec![(100., 101., 99., 100.); 5];
        v.push((103., 104., 102., 103.)); // bar 5: opens above the 5-day high 101 -> long filled at the open 103
        v.push((104., 106., 103., 105.)); // bar 6: 2-day low = min(102,103)... exit stop 102, not hit
        v.push((101., 102., 100., 101.)); // bar 7: 2-day low of bars 5,6 = 102; opens at 101 below it -> exit at the open 101
        let r = rows(&v);
        let x = Ctx::new(&r, &r, &[]);
        let mut pr = Params::new(); pr.insert("n_entry".into(), 5.0); pr.insert("n_exit".into(), 2.0);
        let t = run(ID, &x, 0, 7, &pr).unwrap();
        assert_eq!(t.len(), 1, "{:?}", t.iter().map(|z| (z.legs[0].i, z.exit_i)).collect::<Vec<_>>());
        assert_eq!((t[0].legs[0].i, t[0].legs[0].px, t[0].exit_i, t[0].exit_px, t[0].dir), (5, 103., 7, 101., 1.0));
        assert!(run("tchic_x", &x, 0, 5, &Params::new()).is_none());
    }
}
