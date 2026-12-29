//! Chris Kacher and Gil Morales: "Trade Like an O'Neil Disciple" (Wiley 2010; book id `kmtld`), "In the Trading Cockpit with the O'Neil
//! Disciples" (Wiley 2013; `kmitc`) and "Short-Selling with the O'Neil Disciples" (Wiley 2015; `kmssd`). Reading:
//! claude-continuation-20261020/authors/kacher/agents/. Catalogue only: the buy points are taken in fundamentally strong leading stocks
//! with 'constructive' bases judged on the chart, the sell guide (10- or 50-day line) depends on the stock's 'character', and the
//! market timing model is not disclosed.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};

pub fn catalogue() -> Vec<StrategyDef> {
    let nt = |id, name, group, book, why, rules| StrategyDef { id, name, group, session: 0, dir: "Long/Short", status: Status::NotTestable(why),
        needs_volume: false, needs_vix: false, needs_series: &[], book, rules, notes: "Held after the 2026-10-24 reading (authors/kacher/agents).", claim: None };
    vec![
        nt("kmtld_pocket_pivot", "Pocket pivot buy point", "Trade Like an O'Neil Disciple · Ch.5 (p.127-163)", "kmtld",
           "the volume signature is exact (up-volume above the largest down-volume of the prior 10 days, price above the 50-day line) but the trade is only for 'fundamentally strong stocks with constructive basing action', the base quality is judged on the chart and improper pocket pivots are excluded by judgement; the exit (10-day or 50-day line) depends on the stock's 'character'",
           &["E|\"On the pocket pivot you want to see up-volume equal to or greater than the largest down-volume day over the prior 10 days\" (p.133)", "F|\"pocket pivots should only be bought when they occur above the 50-day moving average\" (p.132)"]),
        nt("kmitc_seven_week", "Seven-week rule and moving-average violations (sell guides)", "In the Trading Cockpit · Introduction, Ch.4", "kmitc",
           "an exit rule only, coded by kmtldpp_sevenweek (K3, 4 counted readings, live) and reused by the held gap-up card kmitc_buyable_gap_up (kmgap.rs, 5 counted readings); this entry only links to them",
           &["X|\"whether the stock is able to hold above its 10-day moving average for at least seven weeks following a buy point without ever violating the moving average\" (p.xxvi)", "X|violation = a close below the line, then \"on next day or over the next few days\" a trade below that day's intraday low (p.101)"]),
        nt("kmtld_mdm", "Dr. K's Market Direction Model", "Trade Like an O'Neil Disciple · Ch.7 (p.226-259)", "kmtld",
           "the model's rules are not disclosed and depend on the 'quality' of NASDAQ/S&P base formations judged by experience ('a programmer would have a difficult if not impossible time programming the model', p.244)",
           &[]),
        nt("kmssd_setups", "Short-sale set-ups (head and shoulders, late-stage failed base, punchbowl of death)", "Short-Selling with the O'Neil Disciples · Ch.3-4", "kmssd",
           "re-checked under R4 #486-#495 (K1, 17 Dec 2026): not codable, the anchor is a chart pattern recognised by eye, not a count of readings. The late-stage failed base needs a 'late-stage base' and its breakout pivot identified on the chart (Ch.3 pp.61-62), the head-and-shoulders top and the punchbowl of death are named shapes, and the authors say not to 'get overly textbook about these chart pattern labels' (pdf p.68). The only numbers are exits: Rule #5 stops of 3-5 percent (3 percent when the stock rallies on above-average volume) and covering thirds at 3, 5 and 7 percent 'or any other permutations', which is a risk guide with no entry to attach to; position size under 1 percent of the average daily volume is a sizing guide. No short entry is stated that a rule can test",
           &["E|short the late-stage failed base or the right shoulder of a head-and-shoulders top in a former leader (Ch.3)"]),
        nt("kmtld_rules", "Trading commandments, case studies, psychology", "Trade Like an O'Neil Disciple · Ch.1-4, 8-10", "kmtld",
           "trading history, principles and psychology; no separate rule",
           &[]),
    ]
}

// its own ids only: the live cards kmitc_buyable_gap_up (kmgap.rs) and kmtldpp_* (kmtld.rs) share the prefixes
fn mine(id: &str) -> bool { ["kmtld_pocket_pivot", "kmitc_seven_week", "kmtld_mdm", "kmssd_setups", "kmtld_rules"].contains(&id) }

pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if mine(id) { Some(("kmoneil_nt", "Kacher & Morales (held)", "-")) } else { None }
}

pub fn params(id: &str) -> Option<Vec<ParamDef>> { if mine(id) { Some(vec![]) } else { None } }

pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }
