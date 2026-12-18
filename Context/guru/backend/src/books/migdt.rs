//! Giuseppe Migliorino, "Day Trade - I segreti dello short-term trading e delle tecniche intraday" (Italian), chapter 10 'Le tendenze iniziano da un'esplosione di prezzi' (printed pp.67-70, pdf pp.32-33): an upward explosion day is a day whose
//! price exceeds the previous day's volatility (the larger of high minus close and close minus low) added to the day's open, a downward one a day whose price falls below the open less that volatility; "buy (long) or sell (short) on these signals
//! and close the position on the first opposite signal, with a stop-loss equal to 50 percent of the previous day's volatility". Catalogue book D056794, text D056794.txt. Book id `migdt`. Lane K2 (catalogue 1214, 17 Dec 2026).
//! Independent check authors/catalog-1214/K2w/migdt_cmp.py. SPY 1-minute bars only (daily bars cannot give the order of the entry level and the stop); WITHHELD at 5.25% order dependence (R4 #175).
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;
use crate::intraday::{fill_px, session_open, Level};

pub const BOOK: &str = "migdt";
pub const ID: &str = "migdt_explosion";
pub fn reviewed(id: &str) -> bool { id == ID }

pub const NOTE: &str = "[Declared adaptation (R4 #340, #476) + 4 card-specific unstated choices (R4 #339), numbered one per item] Book rule (ch.10, pp.67-70): volatility = the larger of the previous day's (high - close) and (close - low); an upward explosion day is when price goes above the open plus that volatility, a downward one when it goes below the open minus it; 'buy or sell short on these signals and close the position on the first opposite signal, with a stop-loss equal to 50 percent of the previous day's volatility'; the author states the approach 'would have produced profits every year' (no table is printed). On DAILY bars the stop is always inside the entry day's range (the entry level lies a whole volatility above the open and the stop half of it), so the order of the entry and the stop cannot be read from daily data; the card is therefore run on the 1-minute bars of SPY (09:30-16:00; the open is the first minute's open, the volatility comes from the previous regular-session day of the same file) and the order is read from the minute path. (1) Entry and reversal fill at the explosion level (a stop order; the minute's open when it opens through), and a minute that reaches both levels gives no signal. (2) The stop is 50 percent of the volatility of the entry day (the previous day's) measured from the entry level, tested from the next minute, a gap fills at the open; it stays live overnight with the position. (3) After a stop-out the card stays flat until a new explosion signal (no re-entry rule is printed); a signal in the direction already held changes nothing. (4) The book works on the Mibtel index and Italian futures; the card is SPY only. Labelled engine conventions, not counted: within a minute the stop is tested before a signal, one position at a time, no costs.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Migliorino price-explosion system: open plus the previous day's volatility, reverse on the first opposite signal, stop at 50 percent of the volatility", group: "Migliorino · Day Trade",
        session: 0, dir: "Long/Short", status: Status::NotTestable("coded on the 1-minute bars of SPY (R4 #476) and checked against an independent reference (0 mismatches over 3,332 trades, 1993-01-29..2026-12-15), but 175 minutes (5.25% of the trades) hold both explosion levels or a stop and a signal at once, so the order inside the minute decides them, over the 5% limit of decision 175; no result is published. On daily bars the stop is always inside the entry day range (100% order dependent), so no daily run is offered. Not a reproduction of the book claim either: 10 of 26 years are profitable on SPY minutes, CAGR -2.1%"), needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "F|volatility = the larger of the previous day's (high - close) and (close - low) in absolute value; upward explosion day: price above that volatility added to the day's open, downward: price below the open less it (ch.10, p.67-70)",
            "E|\"comprare (long) o vendere (short) sui segnali prima detti\": buy on an upward explosion, sell short on a downward one",
            "X|\"chiudere la posizione sul primo segnale in direzione contraria, con uno stop-loss pari al 50% della volatilità del giorno precedente\""],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some(("migdt", "Migliorino price explosion", "open plus the previous day's volatility")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![ParamDef { key: "stop", label: "Stop, share of the previous day's volatility (0.5)", def: 0.5, min: 0., max: 3., step: 0.1 }, ParamDef { key: "mult", label: "Explosion level, times the volatility (1)", def: 1., min: 0.25, max: 3., step: 0.25 }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    if x.r.first().map_or(true, |r| r.ticker != "SPY") { return None; } // SPY 1-minute bars only (R4 #476)
    let mm = x.minutes?;
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (sk, mult) = (g("stop"), g("mult"));
    let (h, l, c) = (&x.h, &x.l, &x.c);
    struct Pos { d: f64, e: usize, ep: f64, stop: f64 }
    let mut pos: Option<Pos> = None;
    let mut out = vec![];
    for i in from.max(1)..=to {
        let vol = (h[i - 1] - c[i - 1]).max(c[i - 1] - l[i - 1]).abs();
        let date = &x.r[i].date;
        let Some(min) = mm.day(date) else { continue };
        let open = session_open(&x.r[i].ticker, date);
        let bars: Vec<_> = min.into_iter().filter(|m| m.m >= open && m.m < 16 * 60).collect();
        let Some(first) = bars.first() else { continue };
        if vol <= 0. { continue; }
        let (up, dn) = (first.o + mult * vol, first.o - mult * vol);
        for b in &bars {
            if let Some(q) = pos.as_ref() {
                if sk > 0. && ((q.d > 0. && b.l <= q.stop) || (q.d < 0. && b.h >= q.stop)) {
                    let px = fill_px(b, Level { up: q.d < 0., px: q.stop });
                    out.push(mk(q.d, q.e, q.ep, "open", i, px, "stop", false, q.e)); pos = None;
                }
            }
            let (hit_up, hit_dn) = (b.h >= up, b.l <= dn);
            if hit_up == hit_dn { continue; }
            let d = if hit_up { 1. } else { -1. };
            if pos.as_ref().map_or(false, |q| q.d == d) { continue; }
            let ep = fill_px(b, Level { up: hit_up, px: if hit_up { up } else { dn } });
            if let Some(q) = pos.take() { out.push(mk(q.d, q.e, q.ep, "open", i, ep, "opposite signal", false, q.e)); }
            pos = Some(Pos { d, e: i, ep, stop: ep - d * sk * vol });
        }
    }
    if let Some(q) = pos { out.push(mk(q.d, q.e, q.ep, "open", to, c[to], "open", true, q.e)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_id_is_refused() {
        let r: Vec<crate::Row> = (0..40).map(|i| crate::Row { ticker: "X".into(), date: format!("{:05}", i), open: 100., high: 101., low: 99., close: 100., volume: None }).collect();
        let x = Ctx::new(&r, &r, &[]);
        assert!(run("migdt_x", &x, 0, 30, &Params::new()).is_none());
    }
}

pub const ADMISSION: crate::instrument_policy::Admission = crate::instrument_policy::Admission {
    reviewed: |def: &crate::connors::StrategyDef| def.book == BOOK && def.id == ID,
    label: "The book shows the price-explosion system on the Mibtel index and Italian index futures; run on the 1-minute bars of SPY (the stop and the entry level lie in the same day, so daily bars cannot give their order), a declared adaptation (R4 #340, #476); every other instrument is refused.",
    basis: "Migliorino, Day Trade (Italian), chapter 10 (pp.67-70); independent check authors/catalog-1214/K2w/migdt_cmp.py",
};
