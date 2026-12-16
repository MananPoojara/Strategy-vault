//! Bill Eykyn, "Price Action Trading: Day-Trading the T-Bonds off PAT" (Harriman House 2003; research share VIKAS/Study Material/b/Bill Eykyn - Price Action Trading/Bill Eykyn - Price Action Trading.pdf, D001503),
//! ch.7 "The Oops trade" (pdf p.87) and glossary p.160: "If the market opens below Yesterday's Low and trades back to Yesterday's Low, then buy Yesterday's Low" (Larry Williams' rule), a day trade, flat before the close (p.22, p.154).
//! Book id `eykpa`. Lane K5 (16 Dec 2026). One card on the Norgate continuous T-bond (the book's market) and on the FTSE 100 future (the book's other examples), futures.rs CARDS_K5EY.
//! Not the same rule as `baboops` (Babcock's Oops tests with gap and hi/lo ticks, both sides) or `ats_10pct_oops` / `btp2_10pct_oops_*` (the close-in-bottom-10% filter), so a new card.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::rbtie::mk;

pub const BOOK: &str = "eykpa";
pub const ID: &str = "eykpa_oops";
pub fn reviewed(id: &str) -> bool { id == ID }

const NOTE: &str = "[Printed rule; unverified] \"Today's market opened below YL and traded back to YL, then you should buy YL. A really simple formula\" (ch.7 p.73 printed, pdf p.87); glossary p.160: \"Coined by Larry Williams, the rule is: 'If the market opens below Yesterday's Low and trades back to Yesterday's Low, then buy Yesterday's Low.' The concept does not usually work the other way round i.e. selling Yesterday's High\" (long side only). Day trading means flat before the close, \"you are never in the market over night\" (p.22; 'a nice little trade to MOC', p.90). 4 unstated choices (R4 #339), each a labelled reading: (1) the open is the daily bar's open and YL the previous bar's low, so the day is the exchange's full session in the Norgate bars, not the book's 7:20 CST day session; (2) the entry is a buy at YL as soon as the day's high reaches YL (a buy stop fills at YL because the day opened below it); (3) no protective stop and no profit target (the book places a stop behind a support line by eye and a target at the next line; none is objective), the trade is closed at the close; (4) none of the author's stand-asides (scheduled reports, FOMC, First Friday) are applied. Tick and point values are the Norgate continuous contract's own. The book's own stop and target for this trade are discretionary (the audit calls the rule borderline), so none is applied here.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Oops trade: buy yesterday's low when the day opens below it and trades back up to it, flat at the close", group: "Eykyn Price Action Trading · Oops trade", session: 0, dir: "Long", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules: &[
            "E|\"if Today's market opened below YL and traded back to YL, then you should buy YL\" (ch.7); glossary: \"If the market opens below Yesterday's Low and trades back to Yesterday's Low, then buy Yesterday's Low\" (p.160); long side only (\"the concept does not usually work the other way round\")",
            "X|a day trade: \"you are never in the market over night\" (p.22), offset before the close of the same day (p.154), \"a nice little trade to MOC\" (p.90); no objective stop or target is given, so none is used"],
        notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some((ID, "Eykyn Price Action Trading · Oops trade", "gap-fill day trade")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![ParamDef { key: "gap_ticks", label: "Minimum gap below yesterday's low, in ticks (book: any open below YL = 0)", def: 0., min: 0., max: 20., step: 1. }])
}

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from >= to || to >= x.r.len() { return None; }
    let gap = p.get("gap_ticks").copied().unwrap_or(0.).max(0.).round() * x.market_tick();
    let (o, h, c) = (&x.o, &x.h, &x.c);
    let mut out = vec![];
    for i in from.max(1)..=to {
        let yl = x.l[i - 1];
        if o[i] < yl - gap && h[i] >= yl { out.push(mk(1., i, yl, "stop", i, c[i], "flat at the close", false, i)); }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    #[test]
    fn buys_yesterdays_low_only_after_an_open_below_it_and_exits_at_the_close() {
        let mut rows = vec![];
        for i in 0..60 { let b = 100. + (i % 7) as f64 - if i % 5 == 0 { 3. } else { 0. }; rows.push(Row { ticker: "T".into(), date: format!("{}", i), open: b, high: b + 2., low: b - 2., close: b + 0.5, volume: None }); }
        let x = Ctx::new(&rows, &rows, &[]);
        let t = run(ID, &x, 0, rows.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty());
        for z in &t { let i = z.legs[0].i; assert!(x.o[i] < x.l[i - 1] && x.h[i] >= x.l[i - 1]); assert_eq!(z.legs[0].px, x.l[i - 1]); assert_eq!(z.exit_i, i); assert_eq!(z.exit_px, x.c[i]); }
        assert!(run("eykpa_x", &x, 0, 5, &Params::new()).is_none());
    }
}
