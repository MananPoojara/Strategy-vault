//! Robert Borowski, "Forex Sailing: Long Lasting Trades For Maximum Profits" (Rapid Forex / Evergreen Forex 2005), "Netless Teeny Day"
//! (pp.133-137 with the Netless Candle mechanics pp.114-115 and the AdR of pp.48-49); research share Trading Knowledge III/Rapid Forex Trading
//! Systems/Rapid Forex Sailing.pdf; catalogue book D049210, audit report authors/catalog-1214/audit-reads/reports/D049210.md. Book id `rbfsail` (the existing Forex Sailing book; this card is the Netless Teeny Day, rborowski.rs has the S.E.X. lines).
//! Lane K2 (catalogue 1214, 16 Dec 2026). Independent check authors/catalog-1214/K2w/fxsail_ref.py. Daily FX rule: run on the Norgate Euro FX
//! continuous contract (&6E, back-adjusted; ranges are unchanged by the additive adjustment), registered in futures.rs.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const REVIEWED: &[&str] = &["fxsail_teeny"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings; 4 card-specific unstated choices, numbered one per item] (1) A teeny day = a daily range (high minus low) of 50 pips or less, 0.0050 on the euro future (the book's 'certainly go for it' level; 'may be different for different pairs', so the card is run on the euro only). (2) The book's advice to avoid a cluster of teeny candles in a tight consolidation has no stated size and is not applied. (3) The straddle is placed after the teeny day's close for the next day only (an unfilled straddle lapses and the next day is judged afresh; the harami re-placement is not coded); the opposite level is kept as a hard stop (the other netless order offsets the trade, so the loss is the candle's range); a bar that opens through a level fills at the open. (4) Same-bar order on daily data: the level nearer the open fills first when both levels are reached, and a bar that reaches both the stop and the limit is taken as the stop first. Entry = a stop at the teeny day's high (buy) or low (sell short); target = a limit one AdR from the entry, AdR = the 240-day simple average of the daily range (high minus low, p.46/48: 112 pips on EUR/USD when written), fixed at the signal; one unit, flat before a new straddle, no costs. The author's preferred exit is a discretionary trail and a split exit (p.146); only the 'Roulette' AdR limit option of p.137 is coded.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "fxsail_teeny", name: "Forex Sailing Netless Teeny Day: straddle a daily candle of 50 pips or less at its high and low, stop at the opposite side, limit one AdR (240-day average range) away", group: "Forex Sailing (Netless Teeny Day, pp.133-137)",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "rbfsail", rules: &[
            "F|\"a day that has moved much less than 100 pips ... If you find a 50 pip or smaller day (on EUR/USD; may be different for different pairs) then certainly go for it\" (pp.135-136)",
            "E|\"After the close of a DAY candle (after 5pm EST) ... place a 'Netless Straddle', one trade on the high of the now 'yesterday' candle (to buy long), and the other trade on the low of yesterday's candle (to sell short)\"; \"You simply straddle the candle and hope for the best!\" (pp.133, 136)",
            "X|\"if the market ends up reversing then the other entry order on the other end of the candle will act as a stop\" (p.133); \"I'd at least use the 'Average Daily Movement' ... as the limit (say 112 pips)\" (p.137); AdR = ATR 240 of the daily range (pp.48-49)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "fxsail_teeny").then_some(("fxsail_teeny", "Forex Sailing Netless Teeny Day", "straddle a teeny day, AdR limit"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("teeny", "Teeny day: range at or under (0.0050 = 50 pips on the euro)", 0.005, 0.001, 0.02, 0.0005), p("adr_n", "AdR: days in the average daily range (240)", 240., 20., 500., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| schema.iter().find(|d| d.key == k).unwrap().def);
    let (teeny, n) = (g("teeny"), g("adr_n").round().max(2.) as usize);
    let (o, h, l, c) = (&x.o, &x.h, &x.l, &x.c);
    let mut out = vec![];
    let mut pend: Option<(f64, f64, f64, usize)> = None; // straddle high, low, AdR, signal bar
    let mut pos: Option<(f64, usize, f64, f64, f64, usize)> = None; // dir, entry bar, entry px, stop, limit, signal bar
    for i in from.max(n)..=to {
        if pos.is_none() {
            if let Some((hi, lo, adr, sg)) = pend.take() {
                let (bt, st) = (h[i] >= hi, l[i] <= lo);
                let d = if o[i] >= hi { 1. } else if o[i] <= lo { -1. } else if bt && st { if hi - o[i] <= o[i] - lo { 1. } else { -1. } } else if bt { 1. } else if st { -1. } else { 0. };
                if d > 0. { let ep = o[i].max(hi); pos = Some((1., i, ep, lo, ep + adr, sg)); }
                else if d < 0. { let ep = o[i].min(lo); pos = Some((-1., i, ep, hi, ep - adr, sg)); }
            }
        }
        if let Some((d, e, ep, st, lm, sg)) = pos {
            let hit_s = if d > 0. { l[i] <= st || o[i] <= st } else { h[i] >= st || o[i] >= st };
            let hit_l = if d > 0. { h[i] >= lm } else { l[i] <= lm };
            if hit_s || hit_l {
                let (px, why) = if hit_s { (if d * (o[i] - st) <= 0. { o[i] } else { st }, "opposite side stop") } else { (if d * (o[i] - lm) >= 0. { o[i] } else { lm }, "AdR limit") };
                out.push(mk(d, e, ep, "stop", i, px, why, false, sg));
                pos = None;
            }
        }
        if pos.is_none() && i < to && h[i] - l[i] <= teeny {
            let adr = (i + 1 - n..=i).map(|j| h[j] - l[j]).sum::<f64>() / n as f64;
            pend = Some((h[i], l[i], adr, i));
        }
    }
    if let Some((d, e, ep, _, _, sg)) = pos { out.push(mk(d, e, ep, "stop", to, c[to], "open", true, sg)); }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn straddles_teeny_days_and_exits_at_the_other_side_or_the_limit() {
        let r: Vec<Row> = (0..1200).map(|i| { let f = i as f64; let c = 1.1 + 0.08 * (f / 37.).sin() + 0.01 * (f / 3.).cos(); let w = if i % 7 == 0 { 0.002 } else { 0.012 };
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c - 0.001, high: c + w, low: c - w, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("fxsail_teeny", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(t.len() > 5 && t.iter().any(|z| z.dir > 0.) && t.iter().any(|z| z.dir < 0.));
        for z in &t { assert!(z.legs[0].i > z.signal_i && z.exit_i >= z.legs[0].i); }
        assert!(run("fxsail_x", &x, 0, 5, &Params::new()).is_none());
    }
}
