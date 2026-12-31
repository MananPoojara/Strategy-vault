//! John L. Momsen, "Seasonal Trades And The Channel Breakout System", Technical Analysis of Stocks & Commodities V.18:2 (2000)
//! pp.36-43 (research share Trading Courses,Seminars,Videos/Stocks & Commodities Magazine CD 6.21 (traders.com)/volumes/V18/C02/
//! 012SEA.pdf), sidebar "Soybean seasonal trade" (printed TradeStation code). Book id `scjmsb`. Lane K3 (23 Nov 2026).
//! Runs on the Norgate soybean continuous contract only (futures.rs card); the article trades the November contract.
//! Independent check authors/conv-1123/k3w/scjmsb_ref.py.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use super::tselhs::{stop_fill, Book};

pub const REVIEWED: &[&str] = &["scjmsb_soy"];
pub fn reviewed(id: &str) -> bool { REVIEWED.contains(&id) }

const NOTE: &str = "[Article text and printed TradeStation code; unverified] 'Input: EntStop(16), ProtStop(5), ProfSt(11); Condition1 = Month(d) = 5 and DayOfMonth(d) > 14; Condition2 = Month(d) = 6; Condition3 = Month(d) = 7; If (Condition1 or Condition2 or Condition3) then sell (\"Short\") tomorrow at Lowest(L,EntStop) - 6 points stop; ExitShort from entry (\"Short\") next bar at Highest(H,ProtStop) + 1 point stop; (not active on the day of entry) If EntryPrice > Highest(H,ProfSt) + 1 point then ExitShort at Highest(H,ProfSt) + 1 point stop; If Month(d) = 8 and DayOfMonth(d) > 12 then ExitShort on close'. Read literally on daily bars: from a close after 14 May through July a sell stop is placed 6 points under the lowest low of the last 16 bars for the next bar (the article: a 1.5 cent penetration); from the day after entry a buy stop sits one point over the highest high of the five days known when the entry order was placed (the bar before the entry and the four before it) and does not change; once one point over the last eleven highs (recomputed daily) is under the entry price, that level replaces it where it is lower. The article: 'Place your protective stop at 1 tick (0.25 cent) above the high of the last five trading days. This protective stop price does not change until it is replaced by the declining trailing profit stop'; the sidebar comment on the order: 'Figure this protective stop price by hand'. The printed program line recomputes the five-day high every day; that is the labelled option. The worked trade (short 21 May 1999 at 478.5, stop 495.25, out at the trailing stop 440 in mid-July) takes this course only with the fixed stop: our run on the nearby contract has one trade 18 May to 21 July 1999 (+$1,575), the printed program is stopped on 28 May and sells again on 24 June. The article names a $3,500 money stop only as a possible backup: it is not coded; a stop fills at its level, or at the open when the day opens through it; the position is covered at the close of any session after 12 August. One point = one tick = 0.25 cent (the article: 'Place your protective stop at 1 tick (0.25 cent) above the high' and '11/2 cents' = 6 points). Re-entry on a later bar is allowed (the article: 're-enter the trade at the new 16-day low less 11/2 cents'); no re-entry on the day of an exit; one position at a time. The entry day has only the entry order and later days only buy orders. The article trades the November contract 1977-1999 and prints a 23-year table (net $44,268); this card runs on the Norgate continuous contract (back-adjusted), a labelled adaptation of the November-contract file.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: "scjmsb_soy", name: "Momsen soybean seasonal short: 16-day channel-low sell stop (mid-May to July), 5-day / 11-day high stops, out after 12 August (soybean futures)", group: "S&C: seasonal trades and the channel breakout (Momsen, V.18:2)", session: 0, dir: "Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: "scjmsb", rules: &[
            "E|\"Condition1 = Month(d) = 5 and DayOfMonth(d) > 14; Condition2 = Month(d) = 6; Condition3 = Month(d) = 7; If (Condition1 or Condition2 or Condition3) then sell (\\\"Short\\\") tomorrow at Lowest(L,EntStop) - 6 points stop;\" (V.18:2 sidebar, PDF p.4)",
            "X|\"Place your protective stop at 1 tick (0.25 cent) above the high of the last five trading days. This protective stop price does not change until it is replaced by the declining trailing profit stop\" (V.18:2 PDF p.4): the five days are those known when the entry order is placed, and the level stays fixed",
            "X|\"ExitShort from entry (\\\"Short\\\") next bar at Highest(H,ProtStop) + 1 point stop;\" \"{Notice: this stop is not active on the day of entry. Figure this protective stop price by hand.}\" (sidebar)",
            "X|\"If EntryPrice > Highest(H,ProfSt) + 1 point then ExitShort at Highest(H,ProfSt) + 1 point stop;\" (sidebar)",
            "X|\"If Month(d) = 8 and DayOfMonth(d) > 12 then ExitShort on close;\" (sidebar)",
            "F|\"a 16-day channel low for entering the trade, a five-day channel high for the initial protective stop, and an 11-day channel high for the trailing profit stop\" (V.18:2 p.39)"],
        notes: NOTE, claim: None }]
}

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { reviewed(id).then_some(("scjmsb_soy", "Momsen soybean seasonal (S&C)", "soybeans")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    reviewed(id).then(|| vec![
        ParamDef { key: "ent", label: "Entry channel: lowest low of the last N bars (EntStop)", def: 16., min: 2., max: 40., step: 1. },
        ParamDef { key: "prot", label: "Protective stop: highest high of the last N bars (ProtStop)", def: 5., min: 2., max: 20., step: 1. },
        ParamDef { key: "prof", label: "Trailing profit stop: highest high of the last N bars (ProfSt)", def: 11., min: 2., max: 40., step: 1. },
        ParamDef { key: "printed", label: "Protective stop: 0 = fixed at entry (the article text); 1 = as in the printed program, five-day high recomputed every day", def: 0., min: 0., max: 1., step: 1. }])
}

fn md(x: &Ctx, i: usize) -> (u32, u32) { let d = &x.r[i].date; (d[5..7].parse().unwrap_or(0), d[8..10].parse().unwrap_or(0)) }
fn hi(v: &[f64], t: usize, n: usize) -> f64 { v[t + 1 - n..=t].iter().copied().fold(f64::MIN, f64::max) }
fn lo(v: &[f64], t: usize, n: usize) -> f64 { v[t + 1 - n..=t].iter().copied().fold(f64::MAX, f64::min) }

pub fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    if !reviewed(id) || from > to || to >= x.r.len() { return None; }
    let g = |k: &str, d: f64| p.get(k).copied().unwrap_or(d).round().max(2.) as usize;
    let (ent, prot_n, prof_n) = (g("ent", 16.), g("prot", 5.), g("prof", 11.));
    let printed = p.get("printed").copied().unwrap_or(0.) > 0.5;
    let tick = x.market_tick();
    let warm = ent.max(prot_n).max(prof_n);
    let mut pos = Book::new();
    for i in from.max(warm)..=to {
        let t = i - 1; // orders placed at the close of bar t for bar i
        if pos.side() < 0. {
            let e = pos.entry_bar().unwrap_or(i);
            if e < i {
                // R4 #979: the article fixes the stop at the price figured with the entry order (bars through e - 1)
                let prot = hi(&x.h, if printed { t } else { e - 1 }, prot_n) + x.dollars(t, tick);
                let prof = hi(&x.h, t, prof_n) + x.dollars(t, tick);
                let stop = if pos.entry_px() > prof { prot.min(prof) } else { prot };
                if let Some(px) = stop_fill(x, i, 1., stop) { pos.exit(i, px, "channel stop"); continue; }
            }
            let (mi, di) = md(x, i);
            if mi == 8 && di > 12 { pos.exit(i, x.c[i], "after 12 August: on close"); }
            continue;
        }
        let (m, d) = md(x, t);
        if (m == 5 && d > 14 || m == 6 || m == 7) && i < to {
            if let Some(px) = stop_fill(x, i, -1., lo(&x.l, t, ent) - x.dollars(i, 6. * tick)) { pos.enter(-1., i, px, "stop"); }
        }
    }
    Some(pos.done(to, x.c[to]))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn summer_entries_and_august_exits() {
        let r = super::super::sctraub::tests::bars(2600);
        let x = Ctx::new(&r, &r, &[]);
        let t = run("scjmsb_soy", &x, 0, r.len() - 1, &Params::new()).unwrap();
        assert!(!t.is_empty());
        for z in &t {
            let e = z.legs[0].i;
            assert!(z.dir < 0. && matches!(&r[e].date[5..7], "05" | "06" | "07" | "08"));
            assert!(z.exit_i > e);
        }
    }
    #[test]
    fn protective_stop_is_fixed_at_the_entry_order() {
        // 40 flat bars from 2001-04-02; bar 34 (May 18) breaks the 16-day low, high 103 on the entry bar itself
        let mut r = super::super::sctraub::tests::bars(2600);
        r.retain(|b| b.date.as_str() >= "2001-04-02");
        r.truncate(50);
        for b in r.iter_mut() { (b.open, b.high, b.low, b.close) = (100., 101., 99., 100.); }
        let e = r.iter().position(|b| b.date.as_str() >= "2001-05-18").unwrap();
        (r[e].high, r[e].low) = (103., 97.);
        for b in r[e + 1..].iter_mut() { (b.open, b.high, b.low, b.close) = (98., 98.5, 97.5, 98.); }
        r[e + 7].high = 100.; // above the recomputed five-day high, below the fixed 101 + tick
        r[e + 9].high = 102.; // above 101 + tick, below the entry bar's 103
        let x = Ctx::new(&r, &r, &[]);
        let go = |p: &Params| { let t = run("scjmsb_soy", &x, 0, r.len() - 1, p).unwrap(); (t[0].legs[0].i, t[0].exit_i, t[0].exit_px) };
        let (i, j, px) = go(&Params::new());
        assert_eq!((i, j), (e, e + 9));
        assert!((px - 101.01).abs() < 1e-9);
        let mut p = Params::new(); p.insert("printed".into(), 1.);
        assert_eq!(go(&p).1, e + 7);
    }
    /// hand-run dump for the pandas reference: SBM_DIR=<norgate dir> SBM_OUT=<file> cargo test --release scjmsb_dump -- --ignored
    #[test]
    #[ignore]
    fn scjmsb_dump() {
        use std::io::Write;
        let mut data = std::collections::BTreeMap::new();
        crate::futures::load(std::path::Path::new(&std::env::var("SBM_DIR").unwrap()), &mut data);
        let rows = &data["Soybeans (Norgate &ZS)"];
        let x = Ctx::new(rows, &[], &[]);
        let mut f = std::io::BufWriter::new(std::fs::File::create(std::env::var("SBM_OUT").unwrap()).unwrap());
        writeln!(f, "dir,entry_date,entry_px,exit_date,exit_px,open").unwrap();
        for z in run("scjmsb_soy", &x, 0, rows.len() - 1, &Params::new()).unwrap() {
            writeln!(f, "{},{},{},{},{},{}", z.dir, rows[z.legs[0].i].date, z.legs[0].px, rows[z.exit_i].date, z.exit_px, z.open).unwrap();
        }
    }
}
