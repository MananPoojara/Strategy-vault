//! Trend Dynamics: wide-range breakout (WRB) through the 18-day point of change (D050973 pp.37-41, 43, 50-54; D050974 pp.25, 62-66), R4 #572. Book id `tdwrb`.
//! Spec and independent check: authors/conv-1123/D050974-spec.md, authors/conv-1123/tdwrb/ref.py. Lane K1.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "tdwrb";
pub const IDS: [(&str, &str, f64); 3] = [("tdwrb_1x", "1x", 1.), ("tdwrb_15x", "1.5x", 1.5), ("tdwrb_2x", "2x", 2.)];
/// The book's study markets held by the vault (p.62 footnote; DM and HU are not held; "SO" read as silver).
pub const SYMS: &[&str] = &["&SP", "&ZB", "&ZN", "&6A", "&6B", "&6C", "&6J", "&6S", "&DX", "&GC", "&SI", "&HG", "&ZL", "&ZC", "&CT", "&KC", "&OJ", "&ZO", "&ZS", "&SB", "&ZM", "&ZW", "&CL", "&HO", "&NG"];
pub fn reviewed(id: &str) -> bool { IDS.iter().any(|v| v.0 == id) }

pub const NOTE: &str = "[4 unstated choices (R4 #339), one per item] (1) The \"18D range\" is the trailing 18 bars before the day, not the range since the last swing extreme. (2) The point of change is always the last 18-day swing bottom (top) and moves as soon as a new one forms. (3) The entry bar is the first day that qualifies while price closes beyond the point of change; Table 18's 1 to 4 units of line pressure are not applied, because the count is reset by judgment (\"not a clearly shallow line change\", p.44, with no measure of shallow). (4) One trade for each point of change, no re-entry after a stop. Conventions: trend starts with the first 18-day line turn; if one daily bar holds both stop and target the stop is taken first; a gap past either fills at the open. Every qualifying breakout is traded, also while an earlier one is still open (the study counts each one), each with one full allocation. Stop and target on the same daily bar, stop taken: 1.58% of trades at 1x, 0.99% at 1.5x, 0.79% at 2x. Target reached 1969-1998: 51.1 / 43.2 / 37.7% of 507 trades (book Table 18: 56.99 / 47.67 / 40.16% of 386; its trades are limited to 1-4 units of line pressure). Run on Norgate back-adjusted continuous daily futures of the study's markets (DM and HU are not held).";

pub fn catalogue() -> Vec<StrategyDef> {
    IDS.iter().map(|&(id, label, _)| StrategyDef { id, name: match label { "1x" => "Trend Dynamics wide-range breakout through the 18-day point of change, target 1x risk", "1.5x" => "Trend Dynamics wide-range breakout through the 18-day point of change, target 1.5x risk", _ => "Trend Dynamics wide-range breakout through the 18-day point of change, target 2x risk" }, group: "Trend Dynamics · Wide-range breakout through the 18D point of change",
        session: 0, dir: "Long/Short", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"A period's thrust through the POC such that the true range of the WRB period is at least twice the actual range of the period immediately preceding it\" (Vol.1 March 1994 pp.11-12); \"each closes above the POC at twice the range of the previous period\" (May 1995 p.3); enter at the close, against the 18-day trend",
            "F|18-day line turns when price passes the 18-bar range by 10% of that range or 3 ticks, whichever is greater; the point of change is the last 18-day swing bottom (uptrend) or top (downtrend); trend changes after 9 consecutive whole bars beyond it",
            "X|\"a stop three tics above or below the true range of the day prior to a WRB\"; target 1, 1.5 or 2 times the distance from that stop to the entry close (May/June 1999 pp.127-128)"],
        notes: NOTE, claim: None }).collect()
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { IDS.iter().find(|v| v.0 == id).map(|v| ("tdwrb", "Trend Dynamics wide-range breakout", v.1)) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> { reviewed(id).then(Vec::new) }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, _p: &Params) -> Option<Vec<Trade>> {
    let k = IDS.iter().find(|v| v.0 == id)?.2;
    if from >= to || to >= x.r.len() || !SYMS.contains(&crate::futures::ctx_market(x)?.sym) { return None; }
    Some(trades(&x.o, &x.h, &x.l, &x.c, x.market_tick(), k, from, to))
}

fn trades(o: &[f64], h: &[f64], l: &[f64], c: &[f64], tick: f64, k: f64, from: usize, to: usize) -> Vec<Trade> {
    const E: f64 = 1e-9;
    let mut out = vec![];
    // line state (+1 up, -1 down), its extreme so far, last swing top and bottom as (price, bar it formed), trend
    let (mut line, mut ext, mut top, mut bot, mut trend) = (0i8, 0f64, None::<(f64, usize)>, None::<(f64, usize)>, 0i8);
    let (mut beyond, mut used) = (0usize, None::<usize>);
    for i in 18..=to {
        let poc = match trend { 1 => bot, -1 => top, _ => None };
        // entry, on what was known before bar i
        if let Some((p, sw)) = poc {
            let d = -(trend as f64);
            let tr = h[i].max(c[i - 1]) - l[i].min(c[i - 1]);
            if used != Some(sw) && d * (c[i] - p) > E && tr > E && tr >= 2. * (h[i - 1] - l[i - 1]) - E {
                let stop = if d > 0. { l[i - 1].min(c[i - 2]) - 3. * tick } else { h[i - 1].max(c[i - 2]) + 3. * tick };
                let risk = d * (c[i] - stop);
                if risk > E {
                    used = Some(sw);
                    if i >= from && i < to {
                        let tgt = c[i] + d * k * risk;
                        let mut t = mk(d, i, c[i], "close", to, c[to], "open", true, to);
                        for j in i + 1..=to {
                            let (adv, fav) = if d > 0. { (l[j], h[j]) } else { (h[j], l[j]) };
                            let hit = if d * (o[j] - stop) <= E { Some((o[j], "stop")) }
                                else if d * (o[j] - tgt) >= -E { Some((o[j], "target")) }
                                else if d * (adv - stop) <= E { Some((stop, if d * (fav - tgt) >= -E { "stop (target on the same bar)" } else { "stop" })) }
                                else if d * (fav - tgt) >= -E { Some((tgt, "target")) }
                                else { None };
                            if let Some((px, why)) = hit { t = mk(d, i, c[i], "close", j, px, why, false, j); break; }
                        }
                        out.push(t);
                    }
                }
            }
        }
        // 18-day line
        let ll = l[i - 18..i].iter().copied().fold(f64::MAX, f64::min);
        let hh = h[i - 18..i].iter().copied().fold(f64::MIN, f64::max);
        let pad = (0.1 * (hh - ll)).max(3. * tick);
        let (dn, up) = (l[i] <= ll - pad + E, h[i] >= hh + pad - E);
        if dn && line != -1 && !(line == 0 && up) {
            if line == 1 { top = Some((ext.max(h[i]), i)); }
            line = -1; ext = l[i];
            if trend == 0 { trend = -1; }
        } else if up && line != 1 && !(line == 0 && dn) {
            if line == -1 { bot = Some((ext.min(l[i]), i)); }
            line = 1; ext = h[i];
            if trend == 0 { trend = 1; }
        } else if line == 1 { ext = ext.max(h[i]); } else if line == -1 { ext = ext.min(l[i]); }
        // whole bars beyond the point of change
        let now = match trend { 1 => bot, -1 => top, _ => None };
        if now.map(|v| v.1) != poc.map(|v| v.1) { beyond = 0; }
        if let Some((p, _)) = now {
            let whole = if trend == 1 { h[i].max(c[i - 1]) <= p + E } else { l[i].min(c[i - 1]) >= p - E };
            beyond = if whole { beyond + 1 } else { 0 };
            if beyond >= 9 { trend = -trend; beyond = 0; }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn breakout_through_the_swing_bottom_is_sold_with_the_stop_above_the_day_before() {
        // 18 flat bars, line up, down, up (swing bottom 80), then a wide day closing under 80, then a fall to target
        let mut b: Vec<[f64; 4]> = vec![[100., 101., 99., 100.]; 18];
        b.push([101., 120., 101., 119.]);
        b.push([119., 119., 80., 81.]);
        b.push([81., 125., 81., 124.]);
        b.push([124., 124., 122., 123.]);
        b.push([123., 123., 70., 75.]);
        b.push([75., 76., 0., 1.]);
        let col = |k: usize| b.iter().map(|r| r[k]).collect::<Vec<f64>>();
        let t = trades(&col(0), &col(1), &col(2), &col(3), 0.1, 1., 0, b.len() - 1);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].dir, t[0].legs[0].i, t[0].legs[0].px), (-1., 22, 75.));
        assert_eq!(t[0].exit_i, 23);
        assert!((t[0].exit_px - (75. - (124.3 - 75.))).abs() < 1e-9);
    }
}
