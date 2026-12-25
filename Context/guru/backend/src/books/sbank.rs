//! 'The S&P BankBook Day Trading System' (research share USB HDD 2/tRADING KNO-2/S&P BankBook System/LARGE BANKBOOK MANUAL.pdf), the
//! Opening High-Low Rule (p.6) with Rules 1-5 (pp.8-9). Book id `sbank`. Run here on real 1-minute bars. Lane K4 (27 Nov 2026, Q424, row T6021).
//! Independent reference: authors/code-1123/ref/sbank_ref.py.
use crate::connors::{Ctx, Leg, ParamDef, Params, Status, StrategyDef, Trade};

pub const BOOK: &str = "sbank";
const ID: &str = "sbank_hl";

const NOTE: &str = "[Declared readings] S&P BankBook Opening High-Low Rule (the manual's other signal, the Lesser Trend / K rule, is a swing-chart rule with discretionary overrides and is not coded). If the open is above the previous day's close, buy 1 contract at the high of the first 30-minute bar; if below, sell at its low; if within 0.20 points of the previous close, no trade that day (printed). A protective stop 10 points from the fill and a market-on-close exit (printed, Rules 2-3); after a 20-point profit the stop moves to the entry price and then trails 20 points (Rule 4); no new entry in the last 3/4 hour (Rule 5). One trade a day: the manual allows one signal from each designated close once per day and the Opening High-Low signal is that single level. Four numbered unstated choices (R4 #400): (1) the open is the first minute's open and the previous close the previous session's last minute close; (2) the 20-point trail follows the highest price reached (lowest for shorts): stop = max(entry, highest - 20 points) once the high is 20 points over the entry; (3) the stop and the trail are live from the minute after the fill minute and move with each minute's extreme for the next minute; (4) when a minute's open is through the entry level the fill is the open (stop-order convention). Declared adaptation (#340, not counted): S&P points become percentages of the price at the manual's 1,450 example (10 points 0.6897%, 20 points 1.3793%, 0.20 points 0.0138%); the 3:30 pm ET cut-off (45 minutes before the close) becomes 14:45 IST on NIFTY 50 and NIFTYBANK 1-minute bars; the first bar is 09:15-09:45. The clock times of the 09:15 open hold since 18 Oct 2010. Before that NSE opened at 09:55 (to 31 Dec 2009) and at 09:00 (4 Jan to 15 Oct 2010), and the first bar is the 30 minutes from that open (09:55-10:25, 09:00-09:30); the 14:45 last entry is a clock time on every day.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "S&P BankBook: opening high-low rule with 10-point stop and 20-point trail", group: "BankBook · S&P BankBook Day Trading System", session: 0,
        dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK,
        rules: &[
            "F|\"If the opening price is higher than the previous days close, place a buy order for 1 contract at the high of the first 30 minute price bar ... If the opening price is lower than the previous days close, place a sell order for 1 contract at the low of the first 30 minute price bar ... If the opening price is within .20 points of the previous days close ... don't trade this signal this day.\"",
            "E|\"place a buy order for 1 contract at the high of the first 30 minute price bar. When your order is hit\"  (and No new entry trades to be taken during last 3/4 hours of trading, Rule 5)",
            "X|\"protective sell stop 10 points lower than your fill price, along with an M.O.C. ... If your trade goes your way to the tune of a 20 point profit, pull your stop loss order up to your entry price. From there on, carry a 20 point trailing stop till your MOC order is filled\""],
        notes: NOTE, claim: None }]
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if id != ID { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("stp", "Protective stop, % of the fill (printed 10 points at the 1,450 example = 0.6897%)", 0.6897, 0.1, 2., 0.01),
              p("trl", "Break-even trigger and trail, % of the fill (printed 20 points = 1.3793%)", 1.3793, 0.2, 4., 0.01),
              p("dead", "No trade when the open is within this % of the previous close (printed 0.20 points = 0.0138%)", 0.0138, 0., 0.2, 0.001)])
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == ID).then_some(("sbank_hl", "S&P BankBook opening high-low", "first 30-minute bar breakout with a 10-point stop and 20-point trail"))
}

const FIRST: u16 = 30;   // minutes in the first bar
const LAST_ENTRY: u16 = 14 * 60 + 45; // clock time (R4 #662): no new entry from 14:45 IST

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if id != ID { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d);
    let (stp, trl, dead) = (g("stp", 0.6897) / 100., g("trl", 1.3793) / 100., g("dead", 0.0138) / 100.);
    let mut out = Vec::new();
    let mut prev_close: Option<f64> = None;
    for j in from..=to.min(x.r.len().saturating_sub(1)) {
        let Some(b) = crate::intraday_w2b::day(x, j) else { continue };
        let Some(first) = b.first() else { continue };
        let (m0, o) = (crate::intraday::session_open(&x.r[j].ticker, &x.r[j].date), first.o); // grid from the session open (R4 #662)
        let pc = prev_close; prev_close = Some(b[b.len() - 1].c);
        let Some(pc) = pc else { continue };
        if (o - pc).abs() <= dead * pc { continue; }
        let long = o > pc;
        let fb: Vec<_> = b.iter().filter(|z| z.m.saturating_sub(m0) < FIRST).collect();
        if fb.is_empty() { continue; }
        let lvl = if long { fb.iter().fold(f64::MIN, |a, z| a.max(z.h)) } else { fb.iter().fold(f64::MAX, |a, z| a.min(z.l)) };
        let mut pos: Option<(f64, f64, usize)> = None; // (fill, stop, entry minute) with the running extreme in `ext`
        let mut ext: f64 = 0.;
        let dir = if long { 1. } else { -1. };
        use crate::intraday_ep::Fill; // R4 #725: register the fill minutes
        let push = |out: &mut Vec<Trade>, ei: usize, en: f64, xp: f64, why: &str, xm: (u16, Fill)| out.push(crate::intraday::filled(&x.r[j].ticker, Trade { dir, legs: vec![Leg { i: j, px: en, w: 1.0 }], exit_i: j, exit_px: xp, reason: why.into(), entry_kind: "stop", signal_i: j, open: false, exits: vec![] }, (b[ei].m, Fill::level(&b[ei], en)), xm));
        let mut done = false;
        for (ix, z) in b.iter().enumerate() {
            if z.m.saturating_sub(m0) < FIRST { continue; }
            if let Some((en, sp, ei)) = pos {
                if ix > ei {
                    let hit = if long { z.l <= sp } else { z.h >= sp };
                    if hit { let fill = if long { z.o.min(sp) } else { z.o.max(sp) }; push(&mut out, ei, en, fill, "stop", (z.m, Fill::level(z, fill))); pos = None; done = true; break; }
                    ext = if long { ext.max(z.h) } else { ext.min(z.l) };
                    let ns = if long { if ext >= en * (1. + trl) { en.max(ext - en * trl) } else { sp } } else if ext <= en * (1. - trl) { en.min(ext + en * trl) } else { sp };
                    pos = Some((en, if long { sp.max(ns) } else { sp.min(ns) }, ei));
                }
                continue;
            }
            if z.m >= LAST_ENTRY { break; }
            let reached = if long { z.h >= lvl } else { z.l <= lvl };
            if reached {
                let fill = if long { z.o.max(lvl) } else { z.o.min(lvl) };
                ext = fill;
                pos = Some((fill, if long { fill - stp * fill } else { fill + stp * fill }, ix));
            }
        }
        if let (Some((en, _, ei)), false) = (pos, done) { push(&mut out, ei, en, b[b.len() - 1].c, "close", (b[b.len() - 1].m, Fill::Close)); }
    }
    Some(out)
}
