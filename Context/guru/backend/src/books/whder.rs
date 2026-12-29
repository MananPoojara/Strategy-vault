//! Robert E. Whaley, Derivatives: Markets, Valuation, and Risk Management (Wiley 2006), reverse soybean crush spread
//! (pdf p.788-790). Lane K4, R4 #1031 point 4. Three legs on the spread account (crate::spread): &ZS is the context,
//! &ZM and &ZL are attached by futures::LEG2.
use crate::connors::{Ctx, ParamDef, Params, Status, StrategyDef, Trade};
use crate::spread::{self, Leg};

pub const ID: &str = "whder_reverse_crush";
pub fn is_spread(id: &str) -> bool { id == ID }

const NOTE: &str = "The book reports no result. [Choices] (1) The book's \"actual processing margin\" has no number: it is taken as the average crush spread of the previous 252 days (option: a fixed level). (2) \"Back to a higher level\" = the spread closes at or above that same average (option: a fixed level). (3) Norgate continuous contracts: each leg rolls on its own date and no roll cost is charged; the spread level uses unadjusted prices, profit and loss the back-adjusted ones. Signal and fill at the same close.";

pub fn catalogue() -> Vec<StrategyDef> {
    vec![StrategyDef { id: ID, name: "Reverse soybean crush: sell soybeans, buy meal and oil", group: "Ch.21 · Commodity spreads", session: 0, dir: "Long/Short",
        status: Status::Live, needs_volume: false, needs_vix: false, needs_series: &[], book: "whder",
        rules: &[
            "E|\"When the crush spread becomes less than the actual processing margin, it may be advantageous to put on a reverse crush spread—sell the soybean futures and simultaneously buy meal and oil futures\" (pdf p.789)",
            "X|\"When markets revert back to normal, the reverse spread position can be closed at a profit\" (pdf p.789)",
            "F|10 soybean, 11 meal and 9 oil contracts (\"the 10:11:9 ratio\", pdf p.788); one bushel gives 44 lb of meal and 11 lb of oil (pdf p.788)",
        ], notes: NOTE, claim: None }]
}
pub fn family_of(id: &str) -> Option<(&'static str, &'static str, &'static str)> { is_spread(id).then_some((ID, "Whaley reverse soybean crush", "10:11:9 / 252")) }
pub fn params(id: &str) -> Option<Vec<ParamDef>> {
    if !is_spread(id) { return None; }
    let p = |key, label, def, min, max, step| ParamDef { key, label, def, min, max, step };
    Some(vec![p("n", "Days in the average crush spread (default 252)", 252., 20., 1260., 1.),
        p("margin", "Enter below this spread, US$/bushel (0 = the average)", 0., 0., 3., 0.05),
        p("back", "Exit at or above this spread, US$/bushel (0 = the average)", 0., 0., 3., 0.05)])
}
pub fn run(_id: &str, _x: &Ctx, _from: usize, _to: usize, _p: &Params) -> Option<Vec<Trade>> { None }

/// Gross processing margin, US$ per bushel: soybeans in cents per bushel, meal in US$ per short ton, oil in cents per pound.
fn crush(beans: f64, meal: f64, oil: f64) -> f64 { meal * 44. / 2000. + oil * 11. / 100. - beans / 100. }

/// (entry, exit, still open) as indices into `s`: enter below the entry level, leave at or above the exit level.
/// A level of 0 means the average of the `n` values before the day.
fn signals(s: &[f64], n: usize, margin: f64, back: f64, first: usize) -> Vec<(usize, usize, bool)> {
    let (mut out, mut entry) = (vec![], None);
    for k in n..s.len() {
        let avg = s[k - n..k].iter().sum::<f64>() / n as f64;
        let level = |v: f64| if v > 0. { v } else { avg };
        match entry {
            Some(e) if s[k] >= level(back) => { out.push((e, k, false)); entry = None; }
            None if k >= first && s[k] < level(margin) => entry = Some(k),
            _ => {}
        }
    }
    if let Some(e) = entry { out.push((e, s.len() - 1, true)); }
    out
}

pub fn positions(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Result<Vec<crate::options::Pos>, String>> {
    is_spread(id).then(|| trade(x, from, to, p))
}
fn trade(x: &Ctx, from: usize, to: usize, p: &Params) -> Result<Vec<crate::options::Pos>, String> {
    let beans = crate::futures::ctx_market(x).filter(|m| m.sym == "&ZS")
        .ok_or("not_testable: the crush spread runs only in the Norgate &ZS context, with &ZM and &ZL as the other legs")?;
    let get = |k: &str| x.series(k).ok_or_else(|| format!("needs_data: {k} is not loaded"));
    let (c1, raw1) = (&x.c[..], get("RAW.Close")?);
    let (c2, raw2, c3, raw3) = (get("&ZM.Close")?, get("&ZM.RAW.Close")?, get("&ZL.Close")?, get("&ZL.RAW.Close")?);
    let market = |sym: &str| crate::futures::MARKETS.iter().find(|m| m.sym == sym).ok_or_else(|| format!("needs_data: the {sym} contract is not defined"));
    let (meal, oil) = (market("&ZM")?, market("&ZL")?);
    let v = |k: &str, d: f64| p.get(k).copied().filter(|v| v.is_finite()).unwrap_or(d);
    let (n, margin, back) = (v("n", 252.).round().max(1.) as usize, v("margin", 0.), v("back", 0.));
    let j: Vec<usize> = spread::joint(&[c1, raw1, c2, raw2, c3, raw3]).into_iter().filter(|&i| i <= to).collect();
    let s: Vec<f64> = j.iter().map(|&i| crush(raw1[i], raw2[i], raw3[i])).collect();
    signals(&s, n, margin, back, j.partition_point(|&i| i < from)).into_iter().map(|(a, b, open)| {
        let (e, xi) = (j[a], j[b]);
        let date = &x.r[e].date;
        let usd = |m| crate::futures::usd_per_point(m, date).ok_or_else(|| format!("needs_data: no contract multiplier on {date}"));
        let legs = [Leg { qty: -10., px: c1, base: raw1, mult: usd(beans)? }, Leg { qty: 11., px: c2, base: raw2, mult: usd(meal)? },
            Leg { qty: 9., px: c3, base: raw3, mult: usd(oil)? }];
        let why = if open { "still open at the last bar (marked at its close)".into() } else { format!("exit at the {} close: crush spread back at {:.4}", x.r[xi].date, s[b]) };
        let reason = format!("sell 10 soybean, buy 11 meal and 9 oil at the {date} close (crush spread {:.4} US$/bushel); {why}", s[a]);
        spread::position(&legs, 1., e, xi, reason, open).ok_or_else(|| format!("calculation_unavailable: no positive gross exposure on {date}"))
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_crush_is_wired_as_a_spread() {
        assert!(crate::spread::is_rule(ID));
    }
    #[test]
    fn crush_matches_the_book_example() {
        assert!((crush(515.25, 154.90, 19.43) - 0.3926).abs() < 1e-4); // pdf p.788, March 2005
    }
    #[test]
    fn enters_below_the_average_and_leaves_on_the_way_back() {
        let s = [1., 1., 0.5, 0.8, 1., 1., 0.2];
        assert_eq!(signals(&s, 2, 0., 0., 0), vec![(2, 3, false), (6, 6, true)]);
        assert_eq!(signals(&s, 2, 0.55, 0.9, 0), vec![(2, 4, false), (6, 6, true)]);
        assert_eq!(signals(&s, 2, 0., 0., 3), vec![(6, 6, true)]);
    }
    #[test]
    fn both_product_legs_are_attached_to_soybeans() {
        assert!(crate::futures::LEG2.contains(&("&ZS", "&ZM")) && crate::futures::LEG2.contains(&("&ZS", "&ZL")));
    }
}
