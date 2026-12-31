//! Lane K81 (13 Nov 2026; authors/titles-1030/K81.tsv): Howard Abell, "The Sixth Market: The Electronic Investor Revolution".
//! Book id "ha6mk". Source copy: research share 'Trading Books/Howard Abell - The Sixth Market. The Electronic Investor
//! Revolution/files/' (HTML e-book, one file per printed page: page_163.html ...). Read: contents (page_v), ch.13 'Reliable
//! Chart Setups' (p.163-177) in full. Reader row: authors/o3/O3.tsv (RULES-COMPLETE).
//! Wedge buy / sell is coded (card ha6mk_wedge, HELD under #166: literal dollars on split-adjusted prices); Revival and Smart setups are catalogue only: the six TradeCast setups are mechanical, but every one exits at a fixed dollar amount on Nasdaq stocks (a
//! 1-point stop on the revival trades, a target of at least 3 points on all six). Decision #166: fixed-$ amounts on US stocks
//! stay withheld while the vault holds only split-adjusted stock prices; indices and ETFs are no home for a stock's $3 either.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "ha6mk";
const ID: &str = "ha6mk_wedge";
/// US-only (dollar amounts as printed): refused on Indian instruments by instrument_policy::connors_final_symbol_issue.
pub const US_ONLY: &[&str] = &[ID];
pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && def.id == ID,
    label: "The book trades US stocks and keeps its amounts in dollars (an eighth of a point, a 3-point target): the dollar amounts mean what the book meant only on US prices, so the card runs on US stocks as printed and on US indices and ETFs as a labelled application; Indian instruments get no result (user rule on dollar amounts).",
    basis: "Abell, Koppel, Johnson, The Sixth Market ch.13 pp.168-172 and ch.15 p.190; independent check authors/catalog-1214/k4/sixmk_ref.py.",
};

const NOTE: &str = "[4 card-specific unstated choices (R4 #339)] The book prints (pp.168-172, 190): Wedge Buy = the last trading day closes above its 20-day moving average; three days ago has a higher high and a lower low than the next two days, two days ago has a higher high and a lower low than the last day, so the last day has the lowest high and the highest low of the three; 'You set an entry point at 1/8 above the high of the last trading day', 'your initial protective stop 1/8 below the last day's low', 'your exit target at a point either 3 points above the entry point, or 50 percent of the average daily range above the entry point, whichever is greater'; Wedge Sell is the mirror (entry 1/8 below the last day's low, stop 1/8 above its high, 20-day average above the close); 'If after four or five days, at the most, your position has not reached its profit objective, close the position'. The book prints a worked example per setup and says the setups were back-tested ('more than 50 percent of the time', p.165), with no statistics. Unstated: (1) the average daily range is the 20-day average of high minus low up to the setup day; (2) the entry order works on the next trading day only, a gap through it fills at the open, and the stop is the book's first choice, 1/8 beyond the setup day's extreme; (3) a bar that touches both the stop and the target exits at the stop, a gap through either fills at the open, and the stop is tested on the entry bar after the fill; (4) the time exit is the close of the 5th trading day from the entry (the entry day counted), and the book's intraday gap rule (p.186-187) is not coded. The dollar amounts are 1999 US dollars and stay as printed, so the card gives no result on Indian instruments; the checks used SPY, QQQ and 8 stocks of the held Norgate S&P 500 basket (split-adjusted prices, so the dollar amounts are the book's only approximately: held, decision #166).";



const SRC: &str = "Abell, The Sixth Market, ch.13 'Reliable Chart Setups' (TradeCast setups, p.163-177).";

pub fn catalogue() -> Vec<StrategyDef> {
    let d = |id, name, dir, why, rules| StrategyDef { id, name, group: "Ch.13 · Reliable Chart Setups (TradeCast)", session: 0, dir, status: Status::NotTestable(why),
        needs_volume: false, needs_vix: false, needs_series: &[], book: "ha6mk", rules, notes: SRC, claim: None };
    vec![
        d("ha6mk_revival_buy", "Revival Buy: down day closing in its bottom 25%, then up day in its top 25% above the 20-day average", "Long",
          "Held: the initial protective stop is '1 point below your entry point' and the exit target '3 points about the entry point ... or at 50 percent of the average daily range ... whichever is greater' (p.165): fixed dollar amounts on Nasdaq stocks (decision #166: withheld on split-adjusted US stock prices). The average-daily-range length is not stated. 3 Dec 2026 re-check (Q569): R4 #380/#457 now allow one price-scaled reading of the fixed amounts on Indian stocks, but on Nifty 50 daily bars the entry day also reaches the scaled initial stop in 28-52% of trades (revival, wedge and smart-buy set-ups; example price level about 68), the order inside the day is unknown and the vault holds no stock minute data (R4 #240: more than 5%).",
          &["E|\"You set an entry point that is 1/8 of a point higher than the high on the last trading day\" (p.165)",
            "X|\"you set your initial protective stop (IPS) at 1 point below your entry point\" (p.165)"]),
        d("ha6mk_revival_sell", "Revival Sell: up day closing in its top 25%, then down day in its bottom 25% below the 20-day average", "Short",
          "Held: stop '1 point above the entry point' and target '3 points below the entry point, or 50 percent of the average daily range below the entry point, whichever is greater' (p.167): fixed dollar amounts on Nasdaq stocks (decision #166). 3 Dec 2026 re-check (Q569): R4 #380/#457 now allow one price-scaled reading of the fixed amounts on Indian stocks, but on Nifty 50 daily bars the entry day also reaches the scaled initial stop in 28-52% of trades (revival, wedge and smart-buy set-ups; example price level about 68), the order inside the day is unknown and the vault holds no stock minute data (R4 #240: more than 5%).",
          &["E|\"You set an entry point at 1/8 below the low of the last trading day\" (p.167)"]),
        StrategyDef { id: ID, name: "Wedge Buy / Wedge Sell: three-day consolidation breakout, 1/8 stop, 3-point or half-range target, 5-day time exit", group: "Ch.13 · Reliable Chart Setups (TradeCast)", session: 0, dir: "Long/Short", status: Status::NotTestable("Withheld (decision #166): the 1/8 offsets and the 3-point target are literal 1999 dollar amounts and the held stock prices are split-adjusted, so they are not the book's amounts (a 1960s price of $0.25 against a 3-point target); R4 #380/#457 allow only one documented price-relative scaling as a labelled, counted reading, and no book instrument price is stated to scale from (the worked examples sit in chart images, the text prices vary: XYZ 40, DELL 48 1/2, MSFT 120); a scaling anchor would be a fifth counted reading on top of the card's four (R4 #339/#380/#457), so the card stays held (Category 2 re-check, 17 Dec 2026). Code and reference (authors/catalog-1214/k4/sixmk_ref.py, 0 mismatches) are kept."),
            needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
            rules: &[
                "E|Wedge Buy: the last day closes above the 20-day average, three days ago has the higher high and lower low than the next two days, two days ago higher high and lower low than the last day (pdf pp.168-169); \"entry point at 1/8 above the high of the last trading day\" (p.170); Wedge Sell is the mirror (pp.170-172)",
                "X|\"initial protective stop (IPS) 1/8 below the last day's low\"; \"exit target ... either 3 points above the entry point, or 50 percent of the average daily range above the entry point, whichever is greater\" (p.170)",
                "X|\"If after four or five days, at the most, your position has not reached its profit objective, close the position\" (p.190)"],
            notes: NOTE, claim: None },
        d("ha6mk_smart_buy", "Smart Buy: three lower highs and lows on black bars, higher than average volume, buy 1/8 over the last high", "Long",
          "Held: the target is at least 3 points above the entry (p.175, a fixed dollar amount on a Nasdaq stock, decision #166), and the volume average ('higher than average volume', p.173) has no length. 3 Dec 2026 re-check (Q569): R4 #380/#457 now allow one price-scaled reading of the fixed amounts on Indian stocks, but on Nifty 50 daily bars the entry day also reaches the scaled initial stop in 28-52% of trades (revival, wedge and smart-buy set-ups; example price level about 68), the order inside the day is unknown and the vault holds no stock minute data (R4 #240: more than 5%).",
          &["E|\"For at least the previous three trading days, you see consecutive lower highs and lower lows ... the closing price each day is below or equal to the opening price\" (p.173)"]),
        d("ha6mk_smart_sell", "Smart Sell: the reverse of the Smart Buy", "Short",
          "Held: stated only as 'just the reverse of the smart buy' with 'prices ... rising steadily' (p.176), no entry, stop or volume detail; and the Smart Buy's 3-point target is a fixed dollar amount (decision #166). 3 Dec 2026 re-check (Q569): R4 #380/#457 now allow one price-scaled reading of the fixed amounts on Indian stocks, but on Nifty 50 daily bars the entry day also reaches the scaled initial stop in 28-52% of trades (revival, wedge and smart-buy set-ups; example price level about 68), the order inside the day is unknown and the vault holds no stock minute data (R4 #240: more than 5%).",
          &["E|\"The smart sell is just the reverse of the smart buy\" (p.176)"]),
    ]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    // decision #302 (2): each buy/sell pair is one method (revival, wedge, smart)
    if id == ID { return Some(("ha6mk_wedge", "Wedge buy / sell (TradeCast)", "Buy / Sell")); }
    catalogue().iter().find(|d| d.id == id)?;
    let (f, n) = match id.rsplit_once('_')?.0 {
        "ha6mk_revival" => ("ha6mk_revival", "Revival buy / sell (TradeCast)"),
        "ha6mk_wedge" => ("ha6mk_wedge", "Wedge buy / sell (TradeCast)"),
        "ha6mk_smart" => ("ha6mk_smart", "Smart buy / sell (TradeCast)"),
        _ => return None,
    };
    Some((f, n, if id.ends_with("_buy") { "Buy" } else { "Sell" }))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id == ID {
        let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
        return Some(vec![p("sma", "Moving average days (printed 20)", 20., 5., 100., 1.), p("tick", "Entry / stop offset, price units (printed 1/8)", 0.125, 0., 2., 0.125),
            p("pts", "Target, price units (printed 3 points)", 3., 0.5, 50., 0.5), p("adr", "Average daily range days (reading)", 20., 5., 100., 1.), p("days", "Time exit, days (printed four or five)", 5., 2., 10., 1.)]);
    }
    id.starts_with("ha6mk_").then(Vec::new)
}

fn run_wedge(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    if from >= to || to >= x.r.len() { return Some(Vec::new()); }
    let g = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let (ns, tick, pts, na, days) = (g("sma", 20.).round().max(2.) as usize, g("tick", 0.125), g("pts", 3.), g("adr", 20.).round().max(2.) as usize, g("days", 5.).round().max(1.) as usize);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let ok = |t: usize| [o[t], h[t], l[t], c[t]].iter().all(|v| v.is_finite());
    let mut out = Vec::new();
    // dir, entry bar, entry px, stop, target, signal bar
    let mut pos: Option<(f64, usize, f64, f64, f64, usize)> = None;
    let mut order: Option<(f64, usize, f64, f64, f64)> = None; // dir, signal bar, trigger, stop, target distance
    for t in from.max(ns).max(na).max(2)..=to {
        if !ok(t) { continue; }
        if let Some((d, sg, trig, st, dist)) = order.take() { if pos.is_none() {
            let hit = if d > 0. { h[t] >= trig } else { l[t] <= trig };
            if hit { let ep = if d > 0. { o[t].max(trig) } else { o[t].min(trig) }; pos = Some((d, t, ep, st, ep + d * dist, sg)); }
        } }
        if let Some((d, e, ep, st, tg, sg)) = pos {
            let gap_st = if d > 0. { o[t] <= st } else { o[t] >= st };
            let hit_st = if d > 0. { l[t] <= st } else { h[t] >= st };
            let gap_tg = if d > 0. { o[t] >= tg } else { o[t] <= tg };
            let hit_tg = if d > 0. { h[t] >= tg } else { l[t] <= tg };
            let exit = if t > e && gap_st { Some((o[t], "stop (gap at the open)")) } else if hit_st { Some((st, "initial protective stop")) }
                else if t > e && gap_tg { Some((o[t], "target (gap at the open)")) } else if hit_tg { Some((tg, "target")) }
                else if t + 1 >= e + days { Some((c[t], "time exit")) } else { None };
            if let Some((px, why)) = exit {
                out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: t, exit_px: px, reason: why.into(), entry_kind: "stop", signal_i: sg, open: false, exits: vec![] });
                pos = None;
            } else { pos = Some((d, e, ep, st, tg, sg)); }
        }
        if pos.is_none() && t < to {
            let sma = c[t + 1 - ns..=t].iter().sum::<f64>() / ns as f64;
            let adr = (t + 1 - na..=t).map(|i| h[i] - l[i]).sum::<f64>() / na as f64;
            let (a, b) = (t - 2, t - 1);
            let wedge = h[a] > h[b] && h[a] > h[t] && l[a] < l[b] && l[a] < l[t] && h[b] > h[t] && l[b] < l[t];
            if wedge && sma.is_finite() && adr.is_finite() {
                let dist = x.dollars(t, pts).max(0.5 * adr);
                if c[t] > sma { order = Some((1., t, h[t] + x.dollars(t, tick), l[t] - x.dollars(t, tick), dist)); }
                else if c[t] < sma { order = Some((-1., t, l[t] - x.dollars(t, tick), h[t] + x.dollars(t, tick), dist)); }
            }
        }
    }
    if let Some((d, e, ep, _, _, sg)) = pos { out.push(Trade { dir: d, legs: vec![Leg { i: e, px: ep, w: 1. }], exit_i: to, exit_px: c[to], reason: "open".into(), entry_kind: "stop", signal_i: sg, open: true, exits: vec![] }); }
    Some(out)
}
pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> { if id == ID { run_wedge(id, x, from, to, p) } else { None } }

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    fn run_bars(v: &[(f64, f64, f64, f64)]) -> Vec<Trade> {
        let r: Vec<crate::Row> = v.iter().enumerate().map(|(i, b)| crate::Row { ticker: "T".into(), date: format!("2020-{:02}-{:02}", 1 + i / 28, 1 + i % 28), open: b.0, high: b.1, low: b.2, close: b.3, volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        run_wedge(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap()
    }
    /// 25 flat bars at 100, then a wedge: A (high 104, low 96), B (high 103, low 97), C (high 102, low 98, close 101 > average 100).
    fn wedge() -> Vec<(f64, f64, f64, f64)> {
        let mut v: Vec<(f64, f64, f64, f64)> = (0..25).map(|_| (100., 100.5, 99.5, 100.)).collect();
        v.push((100., 104., 96., 100.)); v.push((100., 103., 97., 100.)); v.push((100., 102., 98., 101.));
        v
    }
    #[test]
    fn wedge_buy_enters_one_eighth_over_the_last_high_and_exits_at_the_three_point_target() {
        let mut v = wedge();
        v.push((101.5, 103., 101., 102.9)); // high 103 >= 102.125: entry 102.125; stop 97.875; target 105.125
        v.push((103., 106., 102.5, 105.5)); // high 106 >= 105.125: target
        let t = run_bars(&v);
        assert_eq!(t.len(), 1);
        assert!((t[0].legs[0].px - 102.125).abs() < 1e-9 && (t[0].exit_px - 105.125).abs() < 1e-9 && t[0].reason == "target", "{} {}", t[0].exit_px, t[0].reason);
    }
    #[test]
    fn wedge_sell_below_the_average_mirrors_and_a_gap_through_the_stop_fills_at_the_open() {
        let mut v: Vec<(f64, f64, f64, f64)> = (0..25).map(|_| (100., 100.5, 99.5, 100.)).collect();
        v.push((100., 104., 96., 100.)); v.push((100., 103., 97., 100.)); v.push((100., 102., 98., 99.)); // close 99 < average
        v.push((99., 99.5, 97.5, 98.)); // low 97.5 <= 97.875: short at 97.875 (open 99 above the trigger); stop 102.125
        v.push((103., 104., 102.5, 103.)); // gap above the stop: exit at the open 103
        let t = run_bars(&v);
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].dir, -1.);
        assert!((t[0].legs[0].px - 97.875).abs() < 1e-9 && (t[0].exit_px - 103.).abs() < 1e-9, "{} {}", t[0].legs[0].px, t[0].exit_px);
    }
    /// Dumps the card's trades on one ticker of us_data.csv (SIXMK_CSV, SIXMK_T, SIXMK_DUMP) for authors/catalog-1214/k4/sixmk_ref.py.
    #[test]
    fn dump_real() {
        let (Ok(csv), Ok(tk), Ok(out)) = (std::env::var("SIXMK_CSV"), std::env::var("SIXMK_T"), std::env::var("SIXMK_DUMP")) else { return };
        let mut r: Vec<crate::Row> = Vec::new();
        for l in std::fs::read_to_string(csv).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split(',').collect();
            if c[0] != tk { continue; }
            let d: Vec<&str> = c[1].split('-').collect();
            r.push(crate::Row { ticker: tk.clone(), date: format!("{}-{}-{}", d[2], d[1], d[0]), open: c[2].parse().unwrap(), high: c[3].parse().unwrap(), low: c[4].parse().unwrap(), close: c[5].parse().unwrap(), volume: c[6].parse().ok() });
        }
        r.sort_by(|a, b| a.date.cmp(&b.date));
        let x = Ctx::new(&r, &r, &[]);
        let t = run_wedge(ID, &x, 0, r.len() - 1, &BTreeMap::new()).unwrap();
        let mut s = String::new();
        for tr in &t { s += &format!("{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\n", tr.dir, r[tr.legs[0].i].date, r[tr.exit_i].date, tr.reason, tr.legs[0].px, tr.exit_px, tr.open); }
        std::fs::write(out, s).unwrap();
    }
}

