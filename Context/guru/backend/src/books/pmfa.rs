//! Jake Bernstein, "Power Momentum Formula ADVANCED: A Detailed Study of Advanced Precision Timing with Divergence" (2004), chapter 3 Setup, Trigger and
//! Follow-Through, the key reversal up with a close-above-high trigger tested on Swiss Franc futures 1974-2002 (printed pp.67-68, Figures 3-1 and 3-2); research share
//! Trading Knowledge I/Jack Bernstein - Power Momentum Formula Advanced; catalogue book D044637, audit report authors/catalog-1214/audit-reads/reports/D044637.md.
//! Book id `pmfa`. Lane K2 (catalogue 1214, 16 Dec 2026). Independent check authors/catalog-1214/K2w/pmfa_ref.py. Daily currency-future rule (Norgate &6S, back-adjusted), futures.rs.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const REVIEWED: &[&str] = &["pmfa_krt"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Declared readings; 3 card-specific unstated choices, numbered one per item] (1) Fill = the close of day 3, the day the trigger is met (the book's trigger is a close above the key-reversal day's high, so the earliest price is that close). (2) The hold is n days (the book tabulates 1 to 5 days after the trigger; the default is the first, 1 day, and n is a parameter, not an optimisation), sold at the close of day 3 + n; a new setup inside an open hold is skipped (one position at a time). (3) No commission, slippage or roll adjustment (the book's table excludes costs). Setup: day 2 high above day 1 high, day 2 low under day 1 low, day 2 close above day 1 close (a key reversal up); trigger: day 3 close above day 2 high. The book's results on Swiss Franc futures 1974-2002 are 106, 106, 104, 104 and 102 trades for 1 to 5 days with 50.94 to 58.65 percent winners and an average $35.26 to $129.04 a trade (printed p.67); the Norgate Swiss Franc series starts in 1979 and is back-adjusted, so the card is set beside them as a count and win-rate in the gate row, not matched (R4 #368).";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "pmfa_krt", name: "Bernstein key reversal up with a close-above-high trigger, long, held 1 to 5 days (Swiss Franc futures)", group: "Power Momentum Formula Advanced (Setup, Trigger, Follow-Through)",
        session: 0, dir: "Long", status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "pmfa", rules: &[
            "F|\"SET UP High day 2 > High day 1, Low day 2 < Low day 1, Close day 2 > Close day 1\" (p.68)",
            "E|\"TRIGGER Close day 3 > High day 2\" (p.68): a close above the high of the key reversal day",
            "X|\"what happened from day through 9 days AFTER a key reversal up\" (p.67): fixed holding periods of 1 to 5 days after the trigger tabulated"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    (id == "pmfa_krt").then_some(("pmfa_krt", "Bernstein key reversal up with trigger", "key reversal + close above its high"))
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    reviewed(id).then(|| vec![p("hold", "Days held after the trigger close (1 to 5 tabulated, first printed = 1)", 1., 1., 9., 1.)])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let schema = params(id)?;
    let n = p.get("hold").copied().unwrap_or_else(|| schema[0].def).round().max(1.) as usize;
    let (h, l, c) = (&x.h, &x.l, &x.c);
    let (mut out, mut busy) = (vec![], 0usize);
    for t in from.max(2)..=to {
        if t < busy { continue; }
        if h[t - 1] > h[t - 2] && l[t - 1] < l[t - 2] && c[t - 1] > c[t - 2] && c[t] > h[t - 1] {
            if t + n <= to { out.push(mk(1., t, c[t], "close", t + n, c[t + n], "time exit", false, t)); busy = t + n; }
            else { out.push(mk(1., t, c[t], "close", to, c[to], "open", true, t)); busy = to + 1; }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn buys_the_trigger_close_and_sells_after_n_days() {
        let mut st = 12345u64; let mut c = 100.;
        let r: Vec<Row> = (0..1500).map(|i| { st = st.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); let u = ((st >> 33) as f64) / (1u64 << 31) as f64; c += (u - 0.5) * 3.; st = st.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); let w = 0.5 + ((st >> 33) as f64) / (1u64 << 31) as f64 * 2.;
            Row { ticker: "T".into(), date: format!("{:05}", i), open: c + 0.3, high: c + w, low: c - w, close: c, volume: None } }).collect();
        let x = Ctx::new(&r, &r, &[]);
        let t = run("pmfa_krt", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty());
        for z in t.iter().filter(|z| !z.open) { assert_eq!(z.exit_i, z.legs[0].i + 1); assert!(x.c[z.legs[0].i] > x.h[z.legs[0].i - 1]); }
        assert!(run("pmfa_x", &x, 0, 5, &Params::new()).is_none());
    }
}
