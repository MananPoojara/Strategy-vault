//! Daniel T. Ferrera, "The Keys to Successful Speculation" (Sacred Science Library; research share copy with the .htm sibling, text via OCR, catalogue row D042370).
//! Book id `dkfer`. "Understanding the probability of a price move" (pp.24-26): after 3 consecutive down closes, if today trades lower than yesterday, buy when the market comes back up
//! to yesterday's low, stop 1 tick below today's low, target = today's low + the average (high - low) of the past 3 days; mirror for 3 up closes. Lane K3 (14 Dec 2026).
//! The book's Opportunist system (p.95, NYSE advances minus declines) needs a series the vault does not hold and is not coded. Independent reference authors/conv-1123/K3/dkfer_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::intraday::{day_trade, session_open, Bar1};

pub const BOOK: &str = "dkfer";
const ID: &str = "dkfer_three_close";

const NOTE: &str = "[4 counted unstated choices (R4 #339/#400)] (1) 'Today trades lower than yesterday' is read as a minute trading below yesterday's low (above yesterday's high for the short); the buy then fires in the first LATER minute whose high reaches yesterday's low, as a buy-stop: fill at max(open, yesterday's low) (the book gives no bar order within a day, so the minute series fixes it). (2) 'Today's low' is the lowest minute low before the fill minute; the tick is 0.05 index points (the NSE index tick). (3) 'The past 3 days' average trading range' is the mean of (high - low) for the three days ending yesterday. (4) After the fill the stop and target work from the next minute (from the fill minute itself when the entry filled at that minute's open, a gap), stop before target inside one minute (open through a level fills at the open), and a trade that reaches neither is closed at the day's last minute close. The book prints a maximum duration of 3 bars (3 days) for the trade (p.26); the card shortens it to the entry day as a declared adaptation (R4 #340/#364: the minute engine runs it as a day trade), and the book's 'maximum risk stop for account protection' is not defined and is not applied. One trade a day. Run on index minute series only.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Three same-direction closes: counter-trend entry back at yesterday's extreme, 1-tick stop beyond today's extreme, 3-day average range target", group: "Ferrera · Keys to Successful Speculation",
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, session: 0,
        rules: &[
            "F|\"We have had 3-consecutive down closes in a row, (2) today trades lower than yesterday\" (pp.24-26); mirror: 3 consecutive up closes, today trades higher than yesterday's high.",
            "E|\"(3) we buy long if the market comes back up to yesterday's low\"; short: \"we sell short if the market comes back down to yesterday's high\" (p.25).",
            "X|\"(4) we place our stop 1-tick below today's low\"; \"the profit objective can be based on the average trading range (High - Low) for the past 3-days ... add this average trading range to today's low\"; short: stop just above today's high, target = high minus the average range (p.26); \"The maximum allowed duration of the trade is 3 bars (3 days)\" (p.26; shortened to the entry day here, declared).",
        ],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { (id == ID).then_some(("dkfer", "Ferrera three-close reversal", "3 closes, back to yesterday's extreme, tick stop, 3-day range target")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("tick", "Stop tick in index points (printed 1 tick)", 0.05, 0.01, 1., 0.01), p("n", "Same-direction closes (printed 3)", 3., 2., 5., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID || from >= to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (tick, n) = (g("tick", 0.05), g("n", 3.) as usize);
    let Some(mm) = x.minutes else { return Some(vec![]) };
    let mut out = Vec::new();
    for i in from.max(n + 3)..=to {
        let up = (1..=n).all(|k| x.c[i - k] > x.c[i - k - 1]);
        let dn = (1..=n).all(|k| x.c[i - k] < x.c[i - k - 1]);
        if !(up || dn) { continue; }
        let dir = if dn { 1. } else { -1. };
        let (date, ticker) = (&x.r[i].date, &x.r[i].ticker);
        let Some(min) = mm.day(date) else { continue };
        let open = session_open(ticker, date);
        let mins: Vec<Bar1> = min.into_iter().filter(|b| b.m >= open).collect();
        if mins.is_empty() { continue; }
        let lvl = if dir > 0. { x.l[i - 1] } else { x.h[i - 1] };
        let avg = (1..=3).map(|k| x.h[i - k] - x.l[i - k]).sum::<f64>() / 3.;
        let Some(j) = mins.iter().position(|b| if dir > 0. { b.l < lvl } else { b.h > lvl }) else { continue };
        let Some(f) = (j + 1..mins.len()).find(|&k| if dir > 0. { mins[k].h >= lvl } else { mins[k].l <= lvl }) else { continue };
        let ep = if dir > 0. { mins[f].o.max(lvl) } else { mins[f].o.min(lvl) };
        let ext = if dir > 0. { mins[..f].iter().map(|b| b.l).fold(f64::MAX, f64::min) } else { mins[..f].iter().map(|b| b.h).fold(f64::MIN, f64::max) };
        let (st, tg) = (ext - dir * tick, ext + dir * avg);
        if !((dir > 0. && st < ep && tg > ep) || (dir < 0. && st > ep && tg < ep)) { continue; }
        let mut done = None;
        // R4 #914: a fill at the minute's open (a gap) puts the whole minute after the entry
        for b in &mins[f + usize::from(ep != mins[f].o)..] {
            let (hs, ht) = if dir > 0. { (b.l <= st, b.h >= tg) } else { (b.h >= st, b.l <= tg) };
            if hs { done = Some((if dir > 0. { b.o.min(st) } else { b.o.max(st) }, "stop")); break; }
            if ht { done = Some((if dir > 0. { b.o.max(tg) } else { b.o.min(tg) }, "target")); break; }
        }
        let (xp, why) = match done { Some((px, w)) => (px, w), None => (mins[mins.len() - 1].c, "day end") };
        out.push(day_trade(dir, i, ep, i, xp, why, "stop", false));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dkfer_without_minutes_is_empty() {
        let r = super::super::sctraub::tests::bars(300);
        let x = Ctx::new(&r, &r, &[]);
        assert!(run(ID, &x, 0, r.len() - 1, &Params::new()).unwrap().is_empty());
    }
}
